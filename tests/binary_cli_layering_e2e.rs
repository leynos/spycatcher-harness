//! Process-level coverage for the normal CLI configuration loader.
//!
//! These tests isolate each binary invocation and verify that its
//! process-backed file, environment, and explicit CLI inputs retain their
//! precedence without mutating the test process environment.

use std::{io::Write as _, process::Command};

use cap_std::{
    ambient_authority,
    fs_utf8::{Dir, camino::Utf8Path},
};
use eyre::{Result, WrapErr as _, ensure};
use rstest::{fixture, rstest};

#[path = "common/coverage_profile.rs"]
mod coverage_profile;
#[path = "common/process_env.rs"]
mod process_env;

const RECORD_LOCALE_ENV: &str = "SPYCATCHER_HARNESS_CMDS_RECORD_LOCALIZATION__LOCALE";
/// Environment key for the record cassette name.
const RECORD_CASSETTE_NAME_ENV: &str = "SPYCATCHER_HARNESS_CMDS_RECORD_CASSETTE_NAME";
/// Environment key for the upstream object itself.
const RECORD_UPSTREAM_ENV: &str = "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM";
/// Environment key for the upstream base URL leaf.
const RECORD_UPSTREAM_BASE_URL_ENV: &str = "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL";

/// One isolated child process and the directory that owns its inputs.
struct IsolatedCli {
    /// Temporary directory retained for the child's working directory.
    directory: tempfile::TempDir,
    /// Harness command with a cleared environment and isolated roots.
    command: Command,
}

/// Creates an isolated child process for one configuration scenario.
///
/// The fixture keeps the temporary directory alive, clears the child
/// environment, sets `HOME` and both XDG roots, and forwards the coverage
/// profile. Each test adds only its scenario-specific variables and arguments.
#[fixture]
fn isolated_cli() -> Result<IsolatedCli> {
    let directory = tempfile::tempdir().wrap_err("create configuration directory")?;
    let config_root = directory
        .path()
        .to_str()
        .ok_or_else(|| eyre::eyre!("temporary configuration path should be UTF-8"))?;
    let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
    command
        .env_clear()
        .current_dir(directory.path())
        .env("HOME", directory.path())
        .env("XDG_CONFIG_HOME", config_root)
        .env("XDG_CONFIG_DIRS", config_root);
    coverage_profile::preserve_coverage_profile(&mut command);
    Ok(IsolatedCli { directory, command })
}

/// One process-backed precedence scenario.
struct PrecedenceCase {
    /// Locale written to the configuration file, if any.
    file_locale: Option<&'static str>,
    /// Locale supplied through the environment, if any.
    environment_locale: Option<&'static str>,
    /// Locale supplied on the command line, if any.
    cli_locale: Option<&'static str>,
    /// Expected stderr fragment.
    expected_error: &'static str,
}

/// Proves the process-backed loader applies CLI over environment over file
/// precedence for localization settings.
#[rstest]
#[case::defaults(PrecedenceCase {
    file_locale: None,
    environment_locale: None,
    cli_locale: None,
    expected_error: "upstream configuration is required",
})]
#[case::file_over_default(PrecedenceCase {
    file_locale: Some("from_file"),
    environment_locale: None,
    cli_locale: None,
    expected_error: "from_file",
})]
#[case::environment_over_file(PrecedenceCase {
    file_locale: Some("from_file"),
    environment_locale: Some("from_env"),
    cli_locale: None,
    expected_error: "from_env",
})]
#[case::cli_over_environment(PrecedenceCase {
    file_locale: Some("from_file"),
    environment_locale: Some("from_env"),
    cli_locale: Some("en-GB"),
    expected_error: "upstream configuration is required",
})]
fn process_backed_cli_preserves_configuration_precedence(
    #[case] case: PrecedenceCase,
    isolated_cli: Result<IsolatedCli>,
) -> Result<()> {
    let PrecedenceCase {
        file_locale,
        environment_locale,
        cli_locale,
        expected_error,
    } = case;
    let mut cli = isolated_cli?;
    if let Some(locale) = file_locale {
        let utf8_path = Utf8Path::from_path(cli.directory.path())
            .ok_or_else(|| eyre::eyre!("temporary configuration path should be UTF-8"))?;
        let config_dir = Dir::open_ambient_dir(utf8_path, ambient_authority())
            .wrap_err("open configuration directory")?;
        let mut file = config_dir
            .create(".spycatcher_harness.toml")
            .wrap_err("create configuration file")?;
        write!(file, "[cmds.record.localization]\nlocale = \"{locale}\"\n")
            .wrap_err("write configuration file")?;
    }

    cli.command.arg("record");
    if let Some(locale) = environment_locale {
        cli.command.env(RECORD_LOCALE_ENV, locale);
    }
    if let Some(locale) = cli_locale {
        cli.command.args(["--locale", locale]);
    }
    let output = cli.command.output().wrap_err("execute CLI process")?;

    ensure!(
        output.status.code() == Some(1),
        "startup should fail cleanly"
    );
    ensure!(output.stdout.is_empty(), "startup errors belong on stderr");
    let stderr = String::from_utf8(output.stderr).wrap_err("stderr should be UTF-8")?;
    ensure!(
        stderr.contains(expected_error),
        "stderr should contain {expected_error:?}: {stderr}"
    );
    for lower_priority_locale in [file_locale, environment_locale].into_iter().flatten() {
        if Some(lower_priority_locale) != cli_locale && lower_priority_locale != expected_error {
            ensure!(
                !stderr.contains(lower_priority_locale),
                "lower-priority locale {lower_priority_locale:?} leaked into stderr: {stderr}"
            );
        }
    }
    Ok(())
}

/// One scalar-parent conflict scenario.
struct ConflictCase {
    /// Environment key for the scalar parent.
    parent_env: &'static str,
    /// Environment key for the nested child.
    child_env: &'static str,
    /// Scalar value assigned to the parent.
    parent_value: &'static str,
    /// Scalar kind expected in the diagnostic.
    expected_kind: &'static str,
}

/// Proves the process-backed loader reports a nested environment conflict.
///
/// Figment matches environment prefixes case-insensitively, so the lower-case
/// spelling must be validated too.
#[rstest]
#[case(ConflictCase {
    parent_env: RECORD_UPSTREAM_ENV,
    child_env: RECORD_UPSTREAM_BASE_URL_ENV,
    parent_value: "not-an-object",
    expected_kind: "string",
})]
#[case(ConflictCase {
    parent_env: "spycatcher_harness_cmds_record_upstream",
    child_env: "spycatcher_harness_cmds_record_upstream__base_url",
    parent_value: "not-an-object",
    expected_kind: "string",
})]
#[case(ConflictCase {
    parent_env: RECORD_UPSTREAM_ENV,
    child_env: RECORD_UPSTREAM_BASE_URL_ENV,
    parent_value: "42",
    expected_kind: "number",
})]
fn process_backed_loader_reports_nested_environment_conflict(
    #[case] case: ConflictCase,
    isolated_cli: Result<IsolatedCli>,
) -> Result<()> {
    let ConflictCase {
        parent_env,
        child_env,
        parent_value,
        expected_kind,
    } = case;
    let mut cli = isolated_cli?;
    cli.command
        .env(parent_env, parent_value)
        .env(child_env, "https://example.invalid/api")
        .arg("record");
    let output = cli.command.output().wrap_err("execute CLI process")?;

    ensure!(
        output.status.code() == Some(1),
        "a configuration merge conflict should exit one"
    );
    ensure!(
        output.stdout.is_empty(),
        "configuration errors belong on stderr"
    );
    let stderr = String::from_utf8(output.stderr).wrap_err("stderr should be UTF-8")?;
    ensure!(
        stderr.contains("conflicts"),
        "stderr should report the environment conflict: {stderr}"
    );
    ensure!(
        stderr.contains("upstream"),
        "stderr should name the conflicting path: {stderr}"
    );
    ensure!(
        stderr.contains(expected_kind),
        "stderr should report the scalar kind {expected_kind}: {stderr}"
    );
    Ok(())
}

/// Proves an inline object's scalar leaf still conflicts with a deeper key.
///
/// The parent parses as an object overall, but its `extra_headers` value is a
/// scalar, so a nested `extra_headers.x_test` override must be rejected.
#[rstest]
fn process_backed_loader_rejects_nested_inline_object_conflict(
    isolated_cli: Result<IsolatedCli>,
) -> Result<()> {
    let mut cli = isolated_cli?;
    cli.command
        .env(RECORD_UPSTREAM_ENV, "{extra_headers=\"scalar\"}")
        .env(
            "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__EXTRA_HEADERS__X_TEST",
            "value",
        )
        .arg("record");
    let output = cli.command.output().wrap_err("execute CLI process")?;

    ensure!(
        output.status.code() == Some(1),
        "a nested inline-object conflict should exit one"
    );
    let stderr = String::from_utf8(output.stderr).wrap_err("stderr should be UTF-8")?;
    ensure!(
        stderr.contains("conflicts"),
        "stderr should report the environment conflict: {stderr}"
    );
    ensure!(
        stderr.contains("extra_headers"),
        "stderr should name the nested conflicting path: {stderr}"
    );
    Ok(())
}

/// Proves an inline-object parent merges with nested overrides.
///
/// The parent value is an object, not a scalar, so it does not conflict with
/// the nested `base_url` leaf.
#[rstest]
fn process_backed_loader_accepts_object_parent_with_nested_override(
    isolated_cli: Result<IsolatedCli>,
) -> Result<()> {
    let mut cli = isolated_cli?;
    cli.command
        .env(RECORD_UPSTREAM_ENV, "{api_key_env=\"OBJECT_KEY\"}")
        .env(RECORD_UPSTREAM_BASE_URL_ENV, "https://example.invalid/api")
        .args(["record", "--listen", "127.0.0.1:0"]);
    let output = cli.command.output().wrap_err("execute CLI process")?;

    ensure!(
        output.status.code() == Some(0),
        "an object parent with a nested override should start: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

/// Proves the process loader preserves string cassette names.
///
/// Figment parses only lowercase `true` and `false` as booleans; other
/// spellings remain strings. A comma is data because the subcommand provider
/// disables CSV splitting. Each case must start and create a cassette with the
/// exact name.
#[rstest]
#[case("TRUE")]
#[case("True")]
#[case("FALSE")]
#[case("False")]
#[case("session,a")]
fn process_backed_loader_preserves_string_cassette_names(
    #[case] cassette_name: &str,
    isolated_cli: Result<IsolatedCli>,
) -> Result<()> {
    let mut cli = isolated_cli?;
    cli.command
        .env(RECORD_UPSTREAM_BASE_URL_ENV, "https://example.invalid/api")
        .env(RECORD_CASSETTE_NAME_ENV, cassette_name)
        .args(["record", "--listen", "127.0.0.1:0"]);
    let output = cli.command.output().wrap_err("execute CLI process")?;

    ensure!(
        output.status.code() == Some(0),
        "a string cassette name should start successfully: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let root = Utf8Path::from_path(cli.directory.path())
        .ok_or_else(|| eyre::eyre!("temporary configuration path should be UTF-8"))?;
    let temp_dir = Dir::open_ambient_dir(root, ambient_authority())
        .wrap_err("open temporary configuration directory")?;
    ensure!(
        temp_dir.is_file(format!("fixtures/llm/{cassette_name}")),
        "the recorded cassette should use the string name {cassette_name}"
    );
    Ok(())
}
