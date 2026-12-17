//! Process-level coverage for the replay `stream_mode` setting.
//!
//! The binary starts the harness and immediately shuts it down, so these cases
//! can check configuration wiring but cannot send a request. That is enough:
//! the library-level suites prove the mode's behaviour, and these prove the
//! process reads the file, environment, and command-line layers the same way.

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

const STREAM_MODE_ENV: &str = "SPYCATCHER_HARNESS_CMDS_REPLAY_STREAM_MODE";

/// Proves an unknown stream mode is a clean startup failure naming the field.
#[rstest]
#[case::environment(None, Some("verbatim"), None, "stream_mode")]
#[case::file(Some("verbatim"), None, None, "stream_mode")]
#[case::cli(None, None, Some("verbatim"), "stream_mode")]
fn invalid_stream_mode_fails_startup(
    #[case] file_value: Option<&str>,
    #[case] environment_value: Option<&str>,
    #[case] cli_value: Option<&str>,
    #[case] expected_fragment: &str,
) {
    let fixture = ReplayFixture::new();
    if let Some(value) = file_value {
        fixture.write_config(&format!("[cmds.replay]\nstream_mode = \"{value}\"\n"));
    }
    let mut command = fixture.replay_command();
    if let Some(value) = environment_value {
        command.env(STREAM_MODE_ENV, value);
    }
    if let Some(value) = cli_value {
        command.args(["--stream-mode", value]);
    }

    let output = command.output().expect("CLI process should execute");

    // clap exits 2 for a parse error; the merged-configuration layers exit 1.
    let expected_code = if cli_value.is_some() { 2 } else { 1 };
    assert_eq!(
        output.status.code(),
        Some(expected_code),
        "an unknown stream mode should exit with clap's parse-error status or a/config error",
    );
    assert!(
        output.stdout.is_empty(),
        "startup diagnostics belong on stderr, not stdout",
    );
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    // The error names the field in the spelling of the layer that supplied it:
    // the environment variable is reported as `STREAM_MODE`, the file and CLI
    // as `stream_mode`. Compare case-insensitively so the assertion is about
    // the field being named, not its layer's casing.
    assert!(
        stderr.to_ascii_lowercase().contains(expected_fragment),
        "stderr should name {expected_fragment:?}: {stderr}",
    );
}

/// Proves a valid raw-transcript mode from the environment starts and stops.
#[rstest]
fn raw_transcript_mode_from_the_environment_starts_cleanly() {
    let fixture = ReplayFixture::new();
    fixture.write_cassette();
    let mut command = fixture.replay_command();
    command.env(STREAM_MODE_ENV, "raw_transcript");

    let output = command.output().expect("CLI process should execute");

    assert_eq!(
        output.status.code(),
        Some(0),
        "a valid raw-transcript mode should start and shut down: {}",
        String::from_utf8_lossy(&output.stderr),
    );
}

/// Proves the command-line flag starts the harness in raw-transcript mode.
#[rstest]
fn raw_transcript_mode_from_the_flag_starts_cleanly() {
    let fixture = ReplayFixture::new();
    fixture.write_cassette();
    let mut command = fixture.replay_command();
    command.args(["--stream-mode", "raw_transcript"]);

    let output = command.output().expect("CLI process should execute");

    assert_eq!(
        output.status.code(),
        Some(0),
        "the raw_transcript flag should be accepted: {}",
        String::from_utf8_lossy(&output.stderr),
    );
}

/// An isolated replay fixture with a private home, XDG root, and cassette.
struct ReplayFixture {
    /// Temporary directory owning every file the child may read or write.
    directory: tempfile::TempDir,
}

impl ReplayFixture {
    /// Creates the fixture directory and its cassette directory.
    fn new() -> Self {
        let directory = tempfile::tempdir().expect("fixture directory should be created");
        std::fs::create_dir_all(directory.path().join("fixtures"))
            .expect("cassette directory should be created");
        Self { directory }
    }

    /// Writes a configuration file into the fixture's XDG root.
    fn write_config(&self, contents: &str) {
        let directory = open_utf8_dir(self.directory.path());
        let mut file = directory
            .create(".spycatcher_harness.toml")
            .expect("configuration file should be created");
        file.write_all(contents.as_bytes())
            .expect("configuration file should be written");
    }

    /// Writes an empty cassette so replay can load it.
    fn write_cassette(&self) {
        std::fs::write(
            self.directory.path().join("fixtures").join("default.json"),
            "{\"format_version\":1,\"interactions\":[]}\n",
        )
        .expect("cassette should be written");
    }

    /// Builds a hermetic `replay` invocation for the fixture.
    fn replay_command(&self) -> Command {
        let config_root = self
            .directory
            .path()
            .to_str()
            .expect("fixture path should be UTF-8");
        let mut command = Command::new(env!("CARGO_BIN_EXE_spycatcher-harness"));
        command
            .env_clear()
            .current_dir(self.directory.path())
            .env("HOME", self.directory.path())
            .env("XDG_CONFIG_HOME", config_root)
            .env("XDG_CONFIG_DIRS", config_root)
            .arg("replay")
            .arg("--listen")
            .arg("127.0.0.1:0")
            .arg("--cassette-dir")
            .arg("fixtures")
            .arg("--cassette-name")
            .arg("default.json");
        coverage_profile::preserve_coverage_profile(&mut command);
        command
    }
}

/// Opens a system path as a `cap_std` UTF-8 directory.
fn open_utf8_dir(path: &std::path::Path) -> Dir {
    let utf8_path = Utf8Path::from_path(path).expect("fixture path should be UTF-8");
    Dir::open_ambient_dir(utf8_path, ambient_authority()).expect("fixture directory should open")
}
