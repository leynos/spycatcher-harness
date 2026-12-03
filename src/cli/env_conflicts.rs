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
    figment::{Error, Provider},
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
    validate_environment_conflicts_with_source(prefix, subcommand, process_scan_env_source())
}

/// Runs the conflict scan against an injected environment source.
///
/// Production callers pass `process_scan_env_source()`; tests pass a `MapEnv`
/// so generated environments are independent of the process environment.
fn validate_environment_conflicts_with_source(
    prefix: &Prefix,
    subcommand: &'static str,
    source: SharedScanEnvSource,
) -> Result<(), CliConfigError> {
    let env_prefix = subcommand_environment_prefix(prefix, subcommand);
    CsvEnv::prefixed(&env_prefix)
        .csv(false)
        .split("__")
        .with_source(source)
        .data()
        .map(|_| ())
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
    //! Generated environments vary path depth, sibling names, and ASCII casing.
    //! The properties prove that a scalar parent with any nested child always
    //! conflicts, and that disjoint sibling objects always merge.

    use std::sync::Arc;

    use ortho_config::{MapEnv, SharedScanEnvSource, subcommand::Prefix};
    use proptest::prelude::*;

    use super::{CliConfigError, validate_environment_conflicts_with_source};

    /// Prefix the harness binary uses for its subcommand configuration.
    const PREFIX: &str = "SPYCATCHER_HARNESS_";

    /// Generates one normalized path segment without separators.
    fn segment() -> impl Strategy<Value = String> {
        "[a-zA-Z][a-zA-Z0-9]{0,7}".prop_map(String::from)
    }

    /// Builds a subcommand environment key for `segments`.
    ///
    /// `uppercase` selects the conventional spelling; the other branch keeps
    /// the generated mixed-case spelling to prove prefix matching ignores case.
    fn environment_key(segments: &[&str], uppercase: bool) -> String {
        let path = segments.join("__");
        let key = format!("{PREFIX}CMDS_RECORD_{path}");
        if uppercase {
            key.to_ascii_uppercase()
        } else {
            key
        }
    }

    /// Wraps generated variables in the shared scan source type.
    fn source(vars: &[(String, String)]) -> SharedScanEnvSource {
        let mut env = MapEnv::new();
        for (key, value) in vars {
            env.insert(key.clone(), value);
        }
        Arc::new(env)
    }

    proptest! {
        #[test]
        fn scalar_parent_with_nested_child_always_conflicts(
            parent in segment(),
            child in segment(),
            uppercase in any::<bool>(),
        ) {
            let parent_key = environment_key(&[parent.as_str()], uppercase);
            let child_key = environment_key(&[parent.as_str(), child.as_str()], uppercase);
            let source = source(&[
                (parent_key, "scalar".to_owned()),
                (child_key, "leaf".to_owned()),
            ]);

            let result = validate_environment_conflicts_with_source(
                &Prefix::new(PREFIX),
                "record",
                source,
            );
            match result {
                Err(CliConfigError::Merge { subcommand, message }) => {
                    prop_assert_eq!(subcommand, "record");
                    prop_assert!(
                        message.to_ascii_lowercase().contains(&parent.to_ascii_lowercase()),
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
        fn disjoint_sibling_objects_always_merge(
            first in segment(),
            second in segment(),
            uppercase in any::<bool>(),
        ) {
            prop_assume!(!first.eq_ignore_ascii_case(&second));
            let first_key = environment_key(&[first.as_str(), "leaf"], uppercase);
            let second_key = environment_key(&[second.as_str(), "leaf"], uppercase);
            let source = source(&[
                (first_key, "one".to_owned()),
                (second_key, "two".to_owned()),
            ]);

            let result = validate_environment_conflicts_with_source(
                &Prefix::new(PREFIX),
                "record",
                source,
            );
            prop_assert!(
                result.is_ok(),
                "disjoint sibling objects should merge, got {result:?}"
            );
        }
    }
}
