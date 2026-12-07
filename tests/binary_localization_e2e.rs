//! End-to-end tests for binary-owned startup localization.
//!
//! These tests execute the compiled `spycatcher-harness` binary so coverage
//! includes `main`, Clap argument parsing, layered configuration loading,
//! language-loader construction, and user-facing error rendering.

use std::process::{Command, Output};

#[path = "common/coverage_profile.rs"]
mod coverage_profile;
#[path = "common/process_env.rs"]
mod process_env;
#[path = "binary_localization_e2e/support.rs"]
mod support;

use eyre::WrapErr as _;
use rstest::rstest;
use spycatcher_harness::cli::localizer::{DISABLE_LOCALIZATION_ENV, build_cli_localizer};
use support::{
    PRIMARY_LOCALE_ENV,
    assert_default_locale_fallback_help,
    assert_falsy_diagnostic_help,
    assert_primary_locale_fallback_help,
    assert_translated_help,
    assert_truthy_diagnostic_help,
    diagnostic_help,
};

/// Executes the binary with an empty child environment.
/// For example, `localized_cli_output(&["--help"])` captures localized help on
/// stdout without changing the test process's environment or working directory.
///
/// # Errors
///
/// Propagates an I/O error if launching or collecting the child process fails.
fn localized_cli_output(args: &[&str]) -> std::io::Result<Output> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
    command.env_clear().args(args);
    coverage_profile::preserve_coverage_profile(&mut command);
    command.output()
}

/// Runs `args` in a fresh temporary directory with no inherited environment.
///
/// The temporary directory supplies the child's home and configuration roots,
/// so the developer's files cannot change the expected error. `environment`
/// adds child-only settings such as the early locale.
///
/// # Errors
///
/// Returns an error when the temporary directory cannot be created or the
/// child process cannot run.
fn isolated_cli_output(args: &[&str], environment: &[(&str, &str)]) -> eyre::Result<Output> {
    let directory = tempfile::tempdir().wrap_err("create isolated CLI directory")?;
    let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
    command
        .env_clear()
        .current_dir(directory.path())
        .env("HOME", directory.path())
        .env("XDG_CONFIG_HOME", directory.path())
        .env("XDG_CONFIG_DIRS", directory.path())
        .args(args);
    for (key, value) in environment {
        command.env(key, value);
    }
    coverage_profile::preserve_coverage_profile(&mut command);
    command.output().wrap_err("execute isolated CLI subprocess")
}

/// Runs `args` and returns the localized stdout, rejecting diagnostics.
///
/// The fallible result keeps this helper free of `expect`, which the
/// repository reserves for code inside `#[test]` functions.
///
/// # Errors
///
/// Returns an error when the subprocess cannot start, exits unsuccessfully,
/// writes diagnostics, or emits non-UTF-8 stdout.
fn localized_stdout(args: &[&str], subject: &str) -> eyre::Result<String> {
    let output = localized_cli_output(args).wrap_err("execute localized subprocess")?;

    if !output.status.success() {
        eyre::bail!("{subject} should exit successfully");
    }
    if !output.stderr.is_empty() {
        eyre::bail!(
            "{subject} should not write diagnostics: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    String::from_utf8(output.stdout).wrap_err("localized stdout is not UTF-8")
}

/// Proves `--help` renders the bundled en-US catalogue copy.
#[test]
fn binary_emits_localized_help() -> eyre::Result<()> {
    insta::assert_snapshot!(localized_stdout(&["--help"], "help")?);
    Ok(())
}

/// Proves `--version` renders the localized version string, including the
/// interpolated binary name.
#[test]
fn binary_emits_localized_version() -> eyre::Result<()> {
    insta::assert_snapshot!(localized_stdout(&["--version"], "version")?);
    Ok(())
}

/// Proves a parse failure keeps Clap's exit status and localized wording on
/// stderr, with nothing on stdout.
#[test]
fn binary_emits_localized_unknown_argument_error() {
    let output = localized_cli_output(&["replay", "--not-a-flag"]).expect("binary should execute");

    assert_eq!(
        output.status.code(),
        Some(2),
        "Clap parse errors exit with 2"
    );
    assert!(output.stdout.is_empty(), "parse errors belong on stderr");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    insta::assert_snapshot!(stderr);
}

/// Proves the diagnostic switch restores stock Clap help text.
///
/// Support workflows rely on this to read help output that matches upstream
/// Clap documentation rather than the translated catalogue.
#[test]
fn binary_can_disable_cli_localization_for_diagnostics() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
    command
        .env_clear()
        .env(DISABLE_LOCALIZATION_ENV, "1")
        .arg("--help");
    coverage_profile::preserve_coverage_profile(&mut command);
    let output = command.output().expect("binary should execute");

    assert!(output.status.success(), "help should exit successfully");
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert!(stdout.contains("Usage: spycatcher-harness <COMMAND>"));
    assert!(!stdout.contains("records upstream LLM API traffic into cassettes"));
}

/// Runs `args` and returns the `Error:` line from record startup.
///
/// Record mode without an upstream fails before serving, so this captures the
/// harness error rendering path in the real binary. The child gets its own
/// home and XDG roots so the developer's real configuration cannot change the
/// expected error.
///
/// # Errors
///
/// Returns an error when the child fails to run, does not exit one, writes to
/// stdout, or does not emit a UTF-8 `Error:` line on stderr.
fn record_startup_error_line(args: &[&str]) -> eyre::Result<String> {
    let output = isolated_cli_output(args, &[])?;
    if output.status.code() != Some(1) {
        eyre::bail!(
            "record mode without upstream should exit one, got {:?}",
            output.status.code()
        );
    }
    if !output.stdout.is_empty() {
        eyre::bail!("startup errors belong on stderr");
    }
    let stderr = String::from_utf8(output.stderr).wrap_err("stderr should be UTF-8")?;
    stderr
        .lines()
        .find(|line| line.starts_with("Error:"))
        .map(str::to_owned)
        .ok_or_else(|| eyre::eyre!("stderr should contain an Error: line: {stderr}"))
}

/// Proves startup diagnostics honour the early locale flags.
#[test]
fn binary_uses_locale_flags_for_startup_error_rendering() {
    let error_line =
        record_startup_error_line(&["record", "--locale", "en-GB", "--fallback-locale", "en-US"])
            .expect("record startup should fail with a localized error line");

    insta::assert_snapshot!(
        error_line,
        @"Error: failed to start harness: invalid configuration: \u{2068}upstream configuration is required for record mode\u{2069}"
    );
}

/// A shipped non-English catalogue renders parse errors from the early locale.
#[test]
fn binary_localizes_parse_errors_from_the_early_locale() {
    let output = isolated_cli_output(&["replay", "--not-a-flag"], &[(PRIMARY_LOCALE_ENV, "gd")])
        .expect("isolated CLI run should start");

    assert_eq!(output.status.code(), Some(2), "parse errors must exit two");
    assert!(output.stdout.is_empty(), "parse errors belong on stderr");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert!(
        stderr.contains("argamaid neo-aithnichte"),
        "Gaelic catalogue must render the parse error: {stderr}"
    );
    assert!(
        !stderr.contains("unknown argument"),
        "parse error must not fall back to the source text: {stderr}"
    );
}

/// A valid locale with no shipped catalogue renders source help quietly.
#[test]
fn binary_falls_back_to_source_help_for_unshipped_locale() {
    let output =
        diagnostic_help(None, Some("tlh"), None).expect("unshipped locale help should run");
    let control =
        diagnostic_help(None, Some("en-US"), None).expect("en-US control help should run");

    assert_eq!(
        output.status.code(),
        Some(0),
        "unshipped locale help must exit zero"
    );
    assert_eq!(
        output.stdout, control.stdout,
        "tlh must render the en-US catalogue"
    );
    assert!(
        output.stderr.is_empty(),
        "an unshipped locale must not warn: {}",
        output.stderr
    );
}

/// A non-English `--locale` renders the harness error from that catalogue.
#[test]
fn binary_uses_locale_flag_for_translated_harness_errors() {
    let error_line =
        record_startup_error_line(&["record", "--locale", "gd", "--fallback-locale", "en-US"])
            .expect("record startup should fail with a localized error line");

    assert!(
        error_line.contains("rèiteachadh mì-dhligheach"),
        "Gaelic catalogue must render the harness error: {error_line}"
    );
    assert!(
        !error_line.contains("invalid configuration"),
        "harness error must not fall back to the source text: {error_line}"
    );
}

/// `--locale` is a subcommand option, so help keeps the early locale.
#[test]
fn binary_locale_flag_does_not_select_the_help_catalogue() {
    let output = isolated_cli_output(&["record", "--locale", "gd", "--help"], &[])
        .expect("localized subcommand help should run");
    let control = isolated_cli_output(&["record", "--help"], &[])
        .expect("control subcommand help should run");

    assert_eq!(
        output.status.code(),
        Some(0),
        "subcommand help must exit zero"
    );
    assert!(
        output.stderr.is_empty(),
        "subcommand help must not write diagnostics: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("help stdout should be UTF-8");
    let control_stdout = String::from_utf8(control.stdout).expect("control stdout should be UTF-8");
    assert_eq!(stdout, control_stdout, "--locale must not change help text");
    assert!(
        stdout.contains("Proxy to upstream and record interactions."),
        "help must remain the source text: {stdout}"
    );
}

/// Truthy diagnostic spellings retain stock help and expose the bypass warning.
#[rstest]
#[case::numeric("1")]
#[case::uppercase("TRUE")]
#[case::trimmed_yes(" YES ")]
#[case::on("on")]
fn binary_diagnostic_truthy_switch_warns_on_stderr(#[case] value: &str) -> eyre::Result<()> {
    let output = diagnostic_help(Some(value), None, None)?;
    let control = diagnostic_help(Some("1"), None, None)?;
    assert_truthy_diagnostic_help(&output, &control);
    Ok(())
}

/// Absent and falsy diagnostic settings preserve localized help without warnings.
#[rstest]
#[case::absent(None)]
#[case::empty(Some(""))]
#[case::zero(Some("0"))]
#[case::false_value(Some("false"))]
#[case::unsupported(Some("enabled"))]
fn binary_diagnostic_falsy_switch_keeps_localized_help(
    #[case] value: Option<&str>,
) -> eyre::Result<()> {
    let output = diagnostic_help(value, None, None)?;
    let control = diagnostic_help(None, None, None)?;
    assert_falsy_diagnostic_help(&output, &control);
    Ok(())
}

/// Invalid primary locale diagnostics remain separate from valid fallback help.
#[test]
fn binary_diagnostic_invalid_primary_warns_and_preserves_fallback_help() -> eyre::Result<()> {
    let output = diagnostic_help(None, Some("not_a_locale"), Some("en-GB"))?;
    let control = diagnostic_help(None, Some("en-GB"), Some("en-GB"))?;
    assert_primary_locale_fallback_help(&output, &control);
    Ok(())
}

/// Both invalid locale warnings accompany unchanged en-US fallback help.
#[test]
fn binary_diagnostic_invalid_both_warns_and_preserves_default_help() -> eyre::Result<()> {
    let output = diagnostic_help(None, Some("not_a_locale"), Some("also_invalid"))?;
    let control = diagnostic_help(None, Some("en-US"), Some("en-US"))?;
    assert_default_locale_fallback_help(&output, &control);
    Ok(())
}

/// Looks up one subcommand description in the catalogue selected for `tag`.
///
/// # Errors
///
/// Returns an error when the tag does not parse or the catalogue lacks the
/// message.
fn record_description(tag: &str) -> eyre::Result<String> {
    let locale = tag.parse().wrap_err("parse locale tag")?;
    build_cli_localizer(locale)
        .lookup("cli.record.about", None)
        .ok_or_else(|| eyre::eyre!("{tag} catalogue lacks the record description"))
}

/// Proves the early locale variable selects a shipped translation for help.
///
/// The cases cover a locale without `OrthoConfig` defaults in each script
/// family, and a regional request that must reach its language's catalogue.
#[rstest]
#[case::welsh("cy", "cy")]
#[case::scottish_gaelic("gd", "gd")]
#[case::arabic("ar", "ar")]
#[case::japanese("ja", "ja")]
#[case::canadian_french("fr-CA", "fr")]
fn binary_renders_help_from_the_requested_catalogue(
    #[case] requested: &str,
    #[case] catalogue: &str,
) -> eyre::Result<()> {
    let output = diagnostic_help(None, Some(requested), None)?;
    let translated = record_description(catalogue)?;
    let source = record_description("en-US")?;

    assert_translated_help(&output, requested, &translated, &source);
    Ok(())
}
