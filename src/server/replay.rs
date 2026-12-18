//! Replay-mode application state for chat completions.
//!
//! This module loads a read-only cassette into the adapter-neutral replay
//! service. It deliberately owns no upstream configuration or HTTP client so
//! replay mode cannot perform outbound provider calls.

use log::info;

use crate::{
    HarnessResult,
    cassette::{CassetteReader, ReplayMatchEngine, filesystem::FilesystemCassetteStore},
    config::{HarnessConfig, StreamReplayMode},
    protocol::CHAT_COMPLETIONS_PROTOCOL_ID,
    replay::{ReplayContext, ReplayService},
    replay_consistency::check_raw_transcripts,
    replay_consistency_log::{LoggedWarnings, log_consistency_report},
};

/// Shared replay-mode application state for the inbound server.
#[derive(Debug, Clone)]
pub(crate) struct ReplayAppState {
    /// Service that matches inbound requests against recorded interactions.
    pub(crate) service: ReplayService,
}

impl ReplayAppState {
    /// Builds replay-mode state from validated harness configuration.
    ///
    /// # Errors
    ///
    /// Returns a harness error when the cassette cannot be loaded or matched.
    pub(crate) fn from_config(
        cfg: &HarnessConfig,
        store: &FilesystemCassetteStore,
    ) -> HarnessResult<Self> {
        let cassette = store.load()?;
        let interaction_count = cassette.interactions.len();
        let stream_mode = cfg.replay.stream_mode;
        // Start-up warns but never refuses the cassette: a mismatch is a
        // statement about which representation raw mode replays.
        let _warnings = log_transcript_consistency(&cassette, cfg, stream_mode);
        let engine = ReplayMatchEngine::new(cassette, cfg.match_mode)?;
        info!(
            target: "spycatcher.harness.replay",
            concat!(
                "cassette loaded mode=replay protocol={protocol} outcome=loaded ",
                "cassette={cassette_name} interaction_count={interaction_count} ",
                "stream_mode={stream_mode:?}",
            ),
            protocol = CHAT_COMPLETIONS_PROTOCOL_ID,
            cassette_name = cfg.cassette_name,
            interaction_count = interaction_count,
            stream_mode = stream_mode,
        );
        Ok(Self {
            service: ReplayService::with_context_and_mode(
                engine,
                ReplayContext::new(cfg.cassette_name.clone()),
                stream_mode,
            ),
        })
    }
}

/// Warns about stream interactions whose transcript disagrees with its events.
///
/// Only raw-transcript mode needs the check: parsed mode never reads the
/// transcript, so a stale one cannot change what a suite observes. The check
/// never fails start-up; it only tells an operator which representation raw
/// mode will actually replay.
///
/// Returns what was emitted so a test can observe the policy without a log
/// subscriber; start-up ignores the value.
fn log_transcript_consistency(
    cassette: &crate::cassette::Cassette,
    cfg: &HarnessConfig,
    stream_mode: StreamReplayMode,
) -> LoggedWarnings {
    if stream_mode != StreamReplayMode::RawTranscript {
        return LoggedWarnings::default();
    }
    let report = check_raw_transcripts(cassette);
    log_consistency_report(&report, &cfg.cassette_name)
}

#[cfg(test)]
#[path = "replay_tests.rs"]
mod tests;
