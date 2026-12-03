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
use rstest::rstest;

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

/// Proves the process-backed loader applies CLI over environment over file
/// precedence for localization settings.
///
/// The child runs with an isolated home and XDG roots, so only the values
/// written by this case can influence the result.
#[rstest]
#[case::defaults(None, None, None, "upstream configuration is required")]
#[case::file_over_default(Some("from_file"), None, None, "from_file")]
#[case::environment_over_file(Some("from_file"), Some("from_env"), None, "from_env")]
#[case::cli_over_environment(
    Some("from_file"),
    Some("from_env"),
    Some("en-GB"),
    "upstream configuration is required"
)]
fn process_backed_cli_preserves_configuration_precedence(
    #[case] file_locale: Option<&str>,
    #[case] environment_locale: Option<&str>,
    #[case] cli_locale: Option<&str>,
    #[case] expected_error: &str,
) {
    let directory = tempfile::tempdir().expect("configuration directory should be created");
    let utf8_path = Utf8Path::from_path(directory.path())
        .expect("temporary configuration path should be UTF-8");
    let config_dir = Dir::open_ambient_dir(utf8_path, ambient_authority())
        .expect("configuration directory should open");
    if let Some(locale) = file_locale {
        let mut file = config_dir
            .create(".spycatcher_harness.toml")
            .expect("configuration file should be created");
        write!(file, "[cmds.record.localization]\nlocale = \"{locale}\"\n")
            .expect("configuration file should be written");
    }

    let config_root = directory
        .path()
        .to_str()
        .expect("temporary configuration path should be UTF-8");
    let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
    command
        .env_clear()
        .current_dir(directory.path())
        .env("HOME", directory.path())
        .env("XDG_CONFIG_HOME", config_root)
        .env("XDG_CONFIG_DIRS", config_root)
        .arg("record");
    if let Some(locale) = environment_locale {
        command.env(RECORD_LOCALE_ENV, locale);
    }
    if let Some(locale) = cli_locale {
        command.args(["--locale", locale]);
    }
    coverage_profile::preserve_coverage_profile(&mut command);
    let output = command.output().expect("CLI process should execute");

    assert_eq!(output.status.code(), Some(1), "startup should fail cleanly");
    assert!(output.stdout.is_empty(), "startup errors belong on stderr");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert!(
        stderr.contains(expected_error),
        "stderr should contain {expected_error:?}: {stderr}"
    );
    for lower_priority_locale in [file_locale, environment_locale].into_iter().flatten() {
        if Some(lower_priority_locale) != cli_locale && lower_priority_locale != expected_error {
            assert!(
                !stderr.contains(lower_priority_locale),
                "lower-priority locale {lower_priority_locale:?} leaked into stderr: {stderr}"
            );
        }
    }
}

/// Proves the process-backed loader reports a nested environment conflict.
///
/// The child receives an isolated home and XDG roots, so only the variables
/// this case sets can influence startup. A scalar parent and a nested child
/// must fail loudly rather than let enumeration order choose a winner. Figment
/// matches environment prefixes case-insensitively, so the lower-case spelling
/// must be validated too.
#[rstest]
#[case(RECORD_UPSTREAM_ENV, RECORD_UPSTREAM_BASE_URL_ENV)]
#[case(
    "spycatcher_harness_cmds_record_upstream",
    "spycatcher_harness_cmds_record_upstream__base_url"
)]
fn process_backed_loader_reports_nested_environment_conflict(
    #[case] parent_env: &str,
    #[case] child_env: &str,
) {
    let directory = tempfile::tempdir().expect("configuration directory should be created");
    let config_root = directory
        .path()
        .to_str()
        .expect("temporary configuration path should be UTF-8");
    let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
    command
        .env_clear()
        .current_dir(directory.path())
        .env("HOME", directory.path())
        .env("XDG_CONFIG_HOME", config_root)
        .env("XDG_CONFIG_DIRS", config_root)
        .env(parent_env, "not-an-object")
        .env(child_env, "https://example.invalid/api")
        .arg("record");
    coverage_profile::preserve_coverage_profile(&mut command);
    let output = command.output().expect("CLI process should execute");

    assert_eq!(
        output.status.code(),
        Some(1),
        "a configuration merge conflict should exit one"
    );
    assert!(
        output.stdout.is_empty(),
        "configuration errors belong on stderr"
    );
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert!(
        stderr.contains("conflicts"),
        "stderr should report the environment conflict: {stderr}"
    );
    assert!(
        stderr.contains("upstream"),
        "stderr should name the conflicting path: {stderr}"
    );
}

/// Proves an inline-object parent merges with nested overrides.
///
/// The parent value is an object, not a scalar, so it does not conflict with
/// the nested `base_url` leaf.
#[rstest]
fn process_backed_loader_accepts_object_parent_with_nested_override() {
    let directory = tempfile::tempdir().expect("configuration directory should be created");
    let config_root = directory
        .path()
        .to_str()
        .expect("temporary configuration path should be UTF-8");
    let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
    command
        .env_clear()
        .current_dir(directory.path())
        .env("HOME", directory.path())
        .env("XDG_CONFIG_HOME", config_root)
        .env("XDG_CONFIG_DIRS", config_root)
        .env(RECORD_UPSTREAM_ENV, "{api_key_env=\"OBJECT_KEY\"}")
        .env(RECORD_UPSTREAM_BASE_URL_ENV, "https://example.invalid/api")
        .args(["record", "--listen", "127.0.0.1:0"]);
    coverage_profile::preserve_coverage_profile(&mut command);
    let output = command.output().expect("CLI process should execute");

    assert_eq!(
        output.status.code(),
        Some(0),
        "an object parent with a nested override should start: {}",
        String::from_utf8_lossy(&output.stderr)
    );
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
fn process_backed_loader_preserves_string_cassette_names(#[case] cassette_name: &str) {
    let directory = tempfile::tempdir().expect("configuration directory should be created");
    let config_root = directory
        .path()
        .to_str()
        .expect("temporary configuration path should be UTF-8");
    let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
    command
        .env_clear()
        .current_dir(directory.path())
        .env("HOME", directory.path())
        .env("XDG_CONFIG_HOME", config_root)
        .env("XDG_CONFIG_DIRS", config_root)
        .env(RECORD_UPSTREAM_BASE_URL_ENV, "https://example.invalid/api")
        .env(RECORD_CASSETTE_NAME_ENV, cassette_name)
        .args(["record", "--listen", "127.0.0.1:0"]);
    coverage_profile::preserve_coverage_profile(&mut command);
    let output = command.output().expect("CLI process should execute");

    assert_eq!(
        output.status.code(),
        Some(0),
        "a boolean-like cassette name should start successfully: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let root = Utf8Path::from_path(directory.path())
        .expect("temporary configuration path should be UTF-8");
    let temp_dir = Dir::open_ambient_dir(root, ambient_authority())
        .expect("temporary configuration directory should open");
    assert!(
        temp_dir.is_file(format!("fixtures/llm/{cassette_name}")),
        "the recorded cassette should use the boolean-like name"
    );
}
