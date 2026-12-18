//! Step definitions for replay stream-mode layering scenarios.
//!
//! These steps are declared beside the other CLI layering steps so the
//! scenario state type is shared, but they live in their own module to keep
//! each file within the repository's size limit.

use rstest_bdd_macros::{given, then};
use spycatcher_harness::config;

use super::{CliLayeringWorld, cli_layering_helpers::*};

#[given("config file sets replay stream_mode to {stream_mode}")]
fn config_sets_replay_stream_mode(cli_layering_world: &CliLayeringWorld, stream_mode: String) {
    let stream_mode_value = trim_surrounding_quotes(&stream_mode);
    append_config(
        cli_layering_world,
        &format!("[cmds.replay]\nstream_mode = \"{stream_mode_value}\"\n"),
    );
}

#[given("environment sets replay stream_mode to {stream_mode}")]
fn env_sets_replay_stream_mode(cli_layering_world: &CliLayeringWorld, stream_mode: String) {
    let stream_mode_value = trim_surrounding_quotes(&stream_mode);
    push_env(
        cli_layering_world,
        "SPYCATCHER_HARNESS_CMDS_REPLAY_STREAM_MODE",
        &stream_mode_value,
    );
}

#[given("the command line sets replay stream_mode to {stream_mode}")]
fn cli_sets_replay_stream_mode(cli_layering_world: &CliLayeringWorld, stream_mode: String) {
    set_flag_command(
        cli_layering_world,
        Subcommand::Replay,
        CliFlag::StreamMode,
        &trim_surrounding_quotes(&stream_mode),
    );
}

#[then("replay stream_mode is {stream_mode}")]
fn replay_stream_mode_is(cli_layering_world: &CliLayeringWorld, stream_mode: String) {
    let expected = match trim_surrounding_quotes(&stream_mode).as_str() {
        "parsed_events" => config::StreamReplayMode::ParsedEvents,
        "raw_transcript" => config::StreamReplayMode::RawTranscript,
        other => panic!("unexpected stream mode in scenario: {other}"),
    };
    let loaded_config = expect_loaded_config(cli_layering_world, "replay");

    assert_eq!(
        loaded_config.replay.stream_mode, expected,
        "the scenario's higher-priority layer must select {expected:?}",
    );
    assert_eq!(
        loaded_config.mode,
        config::Mode::Replay,
        "the replay scenario must load in replay mode",
    );
}
