//! Pure response shaping for replay, independent of matching and logging.
//!
//! The replay service owns matching, commit, and rejection logging. This module
//! owns only how a matched recording becomes a [`ReplayResponse`], so the mode
//! choice can be tested without an engine, a lock, or telemetry.
//!
//! Raw-transcript mode reports an unusable recording as
//! [`StreamBodyOutcome::UnsupportedTranscript`] rather than an error: the caller
//! decides how to log and reject, keeping the rejection outcome label at the
//! orchestration boundary where the other rejection outcomes already live.

pub(crate) use super::replay_types::RawTranscriptBody;
use super::replay_types::{ReplayBody, ReplayResponse};
use crate::{cassette::StreamEvent, config::StreamReplayMode};

/// Borrowed cassette fields used to build a stream replay response.
#[derive(Clone, Copy)]
pub(crate) struct StreamReplayParts<'a> {
    /// Status code recorded in the cassette.
    pub(crate) status: u16,
    /// Headers recorded in their original order.
    pub(crate) headers: &'a [(String, String)],
    /// Parsed stream events recorded in the cassette.
    pub(crate) events: &'a [StreamEvent],
    /// Raw upstream stream bytes recorded in the cassette.
    pub(crate) raw_transcript: &'a [u8],
}

/// Borrowed cassette fields used to build a non-stream replay response.
#[derive(Clone, Copy)]
pub(crate) struct NonStreamReplayParts<'a> {
    /// Status code recorded in the cassette.
    pub(crate) status: u16,
    /// Headers recorded in their original order.
    pub(crate) headers: &'a [(String, String)],
    /// Response bytes recorded in the cassette.
    pub(crate) body: &'a [u8],
}

/// Result of shaping a matched stream recording into a replay body.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum StreamBodyOutcome {
    /// The body to replay.
    Body(ReplayBody),
    /// Raw mode was requested but the recording holds events and no transcript.
    UnsupportedTranscript,
}

/// Builds a stream response in the selected mode.
///
/// In [`StreamReplayMode::ParsedEvents`] the recorded events are cloned and the
/// transcript is ignored. In [`StreamReplayMode::RawTranscript`] the recorded
/// bytes are cloned and the events are consulted only for their count. A
/// recording with events but no transcript is reported as unsupported; one with
/// neither replays an empty body.
///
/// # Examples
///
/// ```text
/// stream_response(parts, ParsedEvents)  -> Body(Events([...]))
/// stream_response(parts, RawTranscript) -> Body(Transcript { bytes, event_count })
/// ```
pub(crate) fn stream_response(
    parts: StreamReplayParts<'_>,
    stream_mode: StreamReplayMode,
) -> StreamBodyOutcome {
    match stream_mode {
        StreamReplayMode::ParsedEvents => {
            StreamBodyOutcome::Body(ReplayBody::Events(parts.events.to_vec()))
        }
        StreamReplayMode::RawTranscript => raw_transcript_response(parts),
    }
}

/// Builds a raw-transcript body, or reports that none can be produced.
///
/// An empty transcript with recorded events cannot be replayed faithfully. An
/// empty transcript with no events is an empty body: the recording genuinely
/// streamed nothing, and replaying nothing is faithful.
fn raw_transcript_response(parts: StreamReplayParts<'_>) -> StreamBodyOutcome {
    if parts.raw_transcript.is_empty() && !parts.events.is_empty() {
        return StreamBodyOutcome::UnsupportedTranscript;
    }
    StreamBodyOutcome::Body(ReplayBody::Transcript(RawTranscriptBody {
        bytes: parts.raw_transcript.to_vec(),
        event_count: parts.events.len(),
    }))
}

/// Builds a non-stream replay response, retaining status, headers, and bytes.
///
/// # Examples
///
/// ```text
/// non_stream_response(parts with body b"recorded")
///     -> ReplayResponse { body: OneShot(b"recorded"), .. }
/// ```
pub(crate) fn non_stream_response(parts: NonStreamReplayParts<'_>) -> ReplayResponse {
    ReplayResponse {
        status: parts.status,
        headers: parts.headers.to_vec(),
        body: ReplayBody::OneShot(parts.body.to_vec()),
    }
}

#[cfg(test)]
#[path = "replay_response_tests.rs"]
mod tests;
