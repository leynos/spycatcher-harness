//! Process-backed environment conflict detection.
//!
//! `CsvEnv` rejects a parent key supplied both as a scalar and as an object,
//! but the process-backed loader keeps Figment's value parsing for
//! compatibility. This module runs `CsvEnv` over the selected subcommand
//! namespace as a validator before the merge, so the conflict contract and its
//! diagnostic are identical without changing how values are parsed.

use ortho_config::{
    CsvEnv,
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
    let env_prefix = subcommand_environment_prefix(prefix, subcommand);
    CsvEnv::prefixed(&env_prefix)
        .csv(false)
        .split("__")
        .with_source(process_scan_env_source())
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
