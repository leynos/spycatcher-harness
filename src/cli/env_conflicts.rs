//! Process-backed environment conflict detection.
//!
//! `CsvEnv` rejects a parent key supplied both as a scalar and as an object,
//! but the process-backed loader keeps Figment's value parsing for
//! compatibility. This module scans the selected subcommand namespace before
//! the merge so the same conflict contract applies without changing how
//! ordinary values are parsed.

use std::collections::BTreeSet;

use ortho_config::{process_scan_env_source, subcommand::Prefix};

use super::CliConfigError;

/// Renders the environment namespace the selected subcommand reads.
///
/// This mirrors `OrthoConfig`'s internal subcommand prefix so the conflict
/// scan reads exactly the variables the merge layer later consumes. The
/// configured prefix keeps at most one trailing underscore.
fn subcommand_environment_prefix(prefix: &Prefix, subcommand: &str) -> String {
    let raw = prefix.raw();
    let raw_without_suffix = raw.strip_suffix('_').unwrap_or(raw);
    format!(
        "{raw_without_suffix}_CMDS_{}_",
        subcommand.replace('-', "_").to_ascii_uppercase()
    )
}

/// Rejects a parent key supplied both as a scalar and as an object.
///
/// The process-backed loader keeps Figment's value parsing, so `CsvEnv` does
/// not run on that path. Scanning the selected namespace before the merge
/// preserves the v0.12.0 conflict contract without changing how ordinary
/// values are parsed. For example, setting `..._UPSTREAM` and
/// `..._UPSTREAM__BASE_URL` returns a merge error naming `upstream`.
pub(super) fn validate_environment_conflicts(
    prefix: &Prefix,
    subcommand: &'static str,
) -> Result<(), CliConfigError> {
    let env_prefix = subcommand_environment_prefix(prefix, subcommand);
    let mut paths = BTreeSet::new();
    for (key, _value) in process_scan_env_source().scan() {
        let key_text = key.to_string_lossy();
        let Some(rest) = key_text.strip_prefix(&env_prefix) else {
            continue;
        };
        let segments = rest
            .split("__")
            .map(str::to_ascii_lowercase)
            .collect::<Vec<_>>();
        if segments.iter().any(String::is_empty) {
            continue;
        }
        paths.insert(segments);
    }

    for path in &paths {
        for depth in 1..path.len() {
            let Some(parent) = path.get(..depth) else {
                continue;
            };
            if paths.contains(parent) {
                return Err(environment_conflict_failure(subcommand, parent));
            }
        }
    }
    Ok(())
}

/// Builds the merge error for one scalar/object environment conflict.
fn environment_conflict_failure(subcommand: &'static str, path: &[String]) -> CliConfigError {
    let conflict_path = path.join(".");
    tracing::warn!(
        subcommand,
        conflict_path,
        "environment configuration conflict"
    );
    CliConfigError::Merge {
        subcommand,
        message: format!("environment key `{conflict_path}` conflicts: found object and string"),
    }
}
