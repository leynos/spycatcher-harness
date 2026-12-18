//! BDD scenarios for replay stream modes.
//!
//! The feature lives in `tests/features/stream_replay_modes.feature`; the steps
//! are in `tests/stream_replay_modes/`. Each scenario writes its own cassette
//! through the shared record helpers, so none of them can observe another's
//! state.

use rstest::fixture;
use rstest_bdd_macros::scenario;

mod chat_completions_replay;
#[path = "common/env_candidates.rs"]
mod env_candidates;
#[path = "common/process_env.rs"]
mod process_env;
#[path = "chat_completions_replay/record_helpers.rs"]
mod record_helpers;
#[path = "stream_replay_modes/steps.rs"]
mod stream_modes_steps;
#[path = "stream_replay_modes/support.rs"]
mod stream_modes_support;

use chat_completions_replay::world::ReplayWorld;

#[fixture]
fn replay_world() -> ReplayWorld {
    // Keep the body multi-line: rstest re-emits it as a block expression,
    // so a collapsed one-line body trips `unused_braces`.
    ReplayWorld::default()
}

#[scenario(
    path = "tests/features/stream_replay_modes.feature",
    name = "Raw-transcript mode replays the recorded bytes exactly"
)]
fn raw_transcript_mode_replays_the_recorded_bytes_exactly(replay_world: ReplayWorld) {
    let _ = replay_world;
}

#[scenario(
    path = "tests/features/stream_replay_modes.feature",
    name = "Parsed-events mode remains the default"
)]
fn parsed_events_mode_remains_the_default(replay_world: ReplayWorld) { let _ = replay_world; }

#[scenario(
    path = "tests/features/stream_replay_modes.feature",
    name = "Raw-transcript mode rejects a stream recording without a transcript"
)]
fn raw_transcript_mode_rejects_a_recording_without_a_transcript(replay_world: ReplayWorld) {
    let _ = replay_world;
}
