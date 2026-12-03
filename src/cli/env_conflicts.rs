//! Process-backed environment conflict detection.
//!
//! `CsvEnv` rejects a parent key supplied both as a scalar and as an object,
//! but the process-backed loader keeps Figment's value parsing for
//! compatibility. This module runs `CsvEnv` over the selected subcommand
//! namespace as a validator before the merge, so the conflict contract and its
//! diagnostic are identical without changing how values are parsed.

use ortho_config::{
    CsvEnv,
    SharedScanEnvSource,
    figment::{
        Error,
        Profile,
        Provider,
        value::{Dict, Map},
    },
    process_scan_env_source,
    subcommand::Prefix,
};

use super::CliConfigError;

/// Renders the environment namespace the selected subcommand reads.
///
/// This mirrors `OrthoConfig`'s internal subcommand prefix so the validation
/// reads exactly the variables the merge layer later consumes. The configured
/// prefix keeps at most one trailing underscore.
fn subcommand_environment_prefix(prefix: &Prefix, subcommand: &str) -> String {
    let raw = prefix.raw();
    let raw_without_suffix = raw.strip_suffix('_').unwrap_or(raw);
    format!(
        "{raw_without_suffix}_CMDS_{}_",
        subcommand.replace('-', "_").to_ascii_uppercase()
    )
}

/// Rejects a scalar parent key that also has nested overrides.
///
/// The process-backed loader keeps Figment's value parsing, so `CsvEnv` runs
/// only as a validator here: it performs the same key normalization, recursive
/// merge, and scalar/object conflict detection as the explicit-source loader,
/// then discards the parsed values. For example, setting `..._UPSTREAM` to
/// plain text alongside `..._UPSTREAM__BASE_URL` returns a merge error naming
/// `upstream`.
pub(super) fn validate_environment_conflicts(
    prefix: &Prefix,
    subcommand: &'static str,
) -> Result<(), CliConfigError> {
    scan_environment_conflicts(prefix, subcommand, process_scan_env_source()).map(|_| ())
}

/// Runs the conflict scan against an injected environment source.
///
/// Production callers pass `process_scan_env_source()`; tests pass a `MapEnv`
/// so generated environments are independent of the process environment. The
/// parsed data is returned so tests can prove that accepted values survive.
fn scan_environment_conflicts(
    prefix: &Prefix,
    subcommand: &'static str,
    source: SharedScanEnvSource,
) -> Result<Map<Profile, Dict>, CliConfigError> {
    let env_prefix = subcommand_environment_prefix(prefix, subcommand);
    CsvEnv::prefixed(&env_prefix)
        .csv(false)
        .split("__")
        .with_source(source)
        .data()
        .map_err(|error| environment_conflict_failure(subcommand, &error))
}

/// Builds the merge error from the validator's diagnostic.
fn environment_conflict_failure(subcommand: &'static str, error: &Error) -> CliConfigError {
    let message = error.to_string();
    tracing::warn!(subcommand, %message, "environment configuration conflict");
    CliConfigError::Merge {
        subcommand,
        message,
    }
}

#[cfg(test)]
mod tests {
    //! Property coverage for the pre-merge conflict scan.
    //!
    //! Generated environments vary path depth, sibling names, and ASCII casing
    //! for both the prefix and the path. The properties prove that a scalar
    //! parent with any nested child always conflicts, and that disjoint sibling
    //! objects merge with both values retained.

    use std::sync::Arc;

    use ortho_config::{MapEnv, SharedScanEnvSource, figment::value::Dict, subcommand::Prefix};
    use proptest::prelude::*;

    use super::{CliConfigError, scan_environment_conflicts};

    /// Prefix the harness binary uses for its subcommand configuration.
    const PREFIX: &str = "SPYCATCHER_HARNESS_";

    /// Generates one normalized path segment without separators.
    fn segment() -> impl Strategy<Value = String> {
        "[a-zA-Z][a-zA-Z0-9]{0,7}".prop_map(String::from)
    }

    /// Generates a parent path of one to three segments.
    fn parent_path() -> impl Strategy<Value = Vec<String>> {
        proptest::collection::vec(segment(), 1..=3)
    }

    /// Generates one or two additional segments below a parent path.
    fn child_suffix() -> impl Strategy<Value = Vec<String>> {
        proptest::collection::vec(segment(), 1..=2)
    }

    /// Builds a subcommand environment key for `segments`.
    ///
    /// `prefix_upper` and `path_upper` select the conventional spellings. The
    /// other branches exercise a lower-case prefix and mixed-case path segments,
    /// proving that key matching ignores ASCII case in both positions.
    fn environment_key(segments: &[String], prefix_upper: bool, path_upper: bool) -> String {
        let canonical_prefix = format!("{PREFIX}CMDS_RECORD_");
        let prefix = if prefix_upper {
            canonical_prefix
        } else {
            canonical_prefix.to_ascii_lowercase()
        };
        let path = segments
            .iter()
            .map(|segment| {
                if path_upper {
                    segment.to_ascii_uppercase()
                } else {
                    segment.clone()
                }
            })
            .collect::<Vec<_>>()
            .join("__");
        format!("{prefix}{path}")
    }

    /// Wraps generated variables in the shared scan source type.
    fn source(vars: &[(String, String)]) -> SharedScanEnvSource {
        let mut env = MapEnv::new();
        for (key, value) in vars {
            env.insert(key.clone(), value);
        }
        Arc::new(env)
    }

    /// Returns the normalized dictionary the scan parsed from `vars`.
    fn scan_dict(vars: &[(String, String)]) -> Result<Dict, TestCaseError> {
        let data = scan_environment_conflicts(&Prefix::new(PREFIX), "record", source(vars))
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        data.into_values()
            .next()
            .ok_or_else(|| TestCaseError::fail("the scan returned no profile data"))
    }

    /// Normalizes a generated path the way the scan normalizes keys.
    fn normalized_path(path: &[String]) -> Vec<String> {
        path.iter()
            .map(|segment| segment.to_ascii_lowercase())
            .collect()
    }

    proptest! {
        #[test]
        fn scalar_parent_with_nested_child_always_conflicts(
            parents in parent_path(),
            children in child_suffix(),
            prefix_upper in any::<bool>(),
            path_upper in any::<bool>(),
        ) {
            let child_segments: Vec<String> =
                parents.iter().chain(children.iter()).cloned().collect();
            let parent_key = environment_key(&parents, prefix_upper, path_upper);
            let child_key = environment_key(&child_segments, prefix_upper, path_upper);
            let env_source = source(&[
                (parent_key, "scalar".to_owned()),
                (child_key, "leaf".to_owned()),
            ]);

            let result = scan_environment_conflicts(&Prefix::new(PREFIX), "record", env_source);
            match result {
                Err(CliConfigError::Merge { subcommand, message }) => {
                    prop_assert_eq!(subcommand, "record");
                    let parent = normalized_path(&parents).join(".");
                    prop_assert!(
                        message.to_ascii_lowercase().contains(&parent),
                        "diagnostic should name the parent path {:?}: {message}",
                        parent
                    );
                }
                other => prop_assert!(
                    false,
                    "a scalar parent with a nested child must conflict, got {other:?}"
                ),
            }
        }

        #[test]
        fn disjoint_sibling_objects_preserve_both_values(
            first in parent_path(),
            second in parent_path(),
            first_child in segment(),
            second_child in segment(),
            prefix_upper in any::<bool>(),
            path_upper in any::<bool>(),
        ) {
            let first_path = normalized_path(&first);
            let second_path = normalized_path(&second);
            prop_assume!(
                !first_path.starts_with(&second_path) && !second_path.starts_with(&first_path)
            );

            let mut first_segments = first.clone();
            first_segments.push(first_child.clone());
            let mut second_segments = second.clone();
            second_segments.push(second_child.clone());
            let vars = [
                (
                    environment_key(&first_segments, prefix_upper, path_upper),
                    "one".to_owned(),
                ),
                (
                    environment_key(&second_segments, prefix_upper, path_upper),
                    "two".to_owned(),
                ),
            ];

            let dict = scan_dict(&vars)?;
            let json = serde_json::to_value(&dict)
                .map_err(|error| TestCaseError::fail(format!("serialize scan data: {error}")))?;
            let first_pointer = format!(
                "/{}/{}",
                first_path.join("/"),
                first_child.to_ascii_lowercase()
            );
            let second_pointer = format!(
                "/{}/{}",
                second_path.join("/"),
                second_child.to_ascii_lowercase()
            );
            prop_assert_eq!(
                json.pointer(&first_pointer).and_then(|value| value.as_str()),
                Some("one"),
                "the first sibling value should survive at {}",
                first_pointer
            );
            prop_assert_eq!(
                json.pointer(&second_pointer).and_then(|value| value.as_str()),
                Some("two"),
                "the second sibling value should survive at {}",
                second_pointer
            );
        }
    }
}
