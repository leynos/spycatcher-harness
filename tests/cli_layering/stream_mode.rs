//! Precedence tests for the replay `stream_mode` setting.
//!
//! The setting is the first replay option reachable from all three layers, so
//! these cases pin the precedence order and the rejection of an unknown value
//! at each layer. Every pairwise row sets the higher layer to the *opposite*
//! value, so any wrong ordering selects a different mode and fails.

use rstest::rstest;
use spycatcher_harness::config::{Mode, StreamReplayMode};

use super::support::load_with_sources;

const STREAM_MODE_ENV: &str = "SPYCATCHER_HARNESS_CMDS_REPLAY_STREAM_MODE";

/// One precedence row: file value, environment value, CLI value, expected mode.
type PrecedenceRow = (
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    StreamReplayMode,
);

#[rstest]
#[case::default((
    None,
    None,
    None,
    StreamReplayMode::ParsedEvents,
))]
#[case::file_only((
    Some("raw_transcript"),
    None,
    None,
    StreamReplayMode::RawTranscript,
))]
#[case::file_raw_environment_parsed((
    Some("raw_transcript"),
    Some("parsed_events"),
    None,
    StreamReplayMode::ParsedEvents,
))]
#[case::environment_raw_cli_parsed((
    Some("parsed_events"),
    Some("raw_transcript"),
    Some("parsed_events"),
    StreamReplayMode::ParsedEvents,
))]
#[case::file_raw_cli_parsed((
    Some("raw_transcript"),
    None,
    Some("parsed_events"),
    StreamReplayMode::ParsedEvents,
))]
#[case::cli_raw_over_everything((
    Some("parsed_events"),
    Some("parsed_events"),
    Some("raw_transcript"),
    StreamReplayMode::RawTranscript,
))]
fn stream_mode_precedence(#[case] test_case: PrecedenceRow) {
    let (file_value, environment_value, cli_value, expected) = test_case;
    let config_file = file_value.map(|value| format!("[cmds.replay]\nstream_mode = \"{value}\"\n"));
    let env_vars: Vec<(&str, &str)> = environment_value
        .map(|value| vec![(STREAM_MODE_ENV, value)])
        .unwrap_or_default();
    let mut argv = vec!["spycatcher-harness", "replay"];
    if let Some(value) = cli_value {
        argv.extend_from_slice(&["--stream-mode", value]);
    }

    let loaded = load_with_sources(&argv, config_file.as_deref(), &env_vars)
        .expect("replay configuration should load");

    assert_eq!(
        loaded.replay.stream_mode, expected,
        "layer precedence must select {expected:?}",
    );
    assert_eq!(
        loaded.mode,
        Mode::Replay,
        "selecting a stream mode must not change the operating mode",
    );
}

/// One invalid-value row: config file, environment value, CLI value, marker.
type InvalidRow = (
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    &'static str,
);

#[rstest]
#[case::file((
    Some("[cmds.replay]\nstream_mode = \"verbatim\"\n"),
    None,
    None,
    "stream_mode",
))]
#[case::environment((None, Some("verbatim"), None, "stream_mode"))]
#[case::cli((None, None, Some("verbatim"), "stream_mode"))]
fn invalid_stream_mode_is_rejected_by_its_layer(#[case] test_case: InvalidRow) {
    let (config_file, environment_value, cli_value, expected_fragment) = test_case;
    let env_vars: Vec<(&str, &str)> = environment_value
        .map(|value| vec![(STREAM_MODE_ENV, value)])
        .unwrap_or_default();
    let mut argv = vec!["spycatcher-harness", "replay"];
    if let Some(value) = cli_value {
        argv.extend_from_slice(&["--stream-mode", value]);
    }

    let error = load_with_sources(&argv, config_file, &env_vars)
        .expect_err("an unknown stream mode must fail to load");
    let message = error.to_string().to_ascii_lowercase();

    // The failing layer spells the field its own way: the environment reports
    // `STREAM_MODE`, the file and CLI report `stream_mode`. The assertion is
    // that the field is named, not which casing its layer chose.
    assert!(
        message.contains(expected_fragment),
        "the error should name {expected_fragment:?}: {message}",
    );
}

#[rstest]
fn stream_mode_is_replay_only() {
    let config_file = "[cmds.record]\nstream_mode = \"raw_transcript\"\n";

    let loaded = load_with_sources(&["spycatcher-harness", "record"], Some(config_file), &[])
        .expect("record configuration should ignore an unrelated replay setting");

    assert_eq!(
        loaded.replay.stream_mode,
        StreamReplayMode::ParsedEvents,
        "a replay-only setting must not leak into record mode",
    );
}
