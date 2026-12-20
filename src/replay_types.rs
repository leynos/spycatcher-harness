//! Adapter-neutral replay response, failure, and observability contracts.
//!
//! For example, a recorded 200 response keeps its status and body in
//! `ReplayResponse`, while an unmatched request carries a `ReplayError`.

use crate::{
    cassette::{MismatchDiagnostic, StreamEvent},
    protocol::CHAT_COMPLETIONS_PROTOCOL_ID,
};

/// Contextual fields shared by replay-mode observability events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReplayContext {
    /// Configured cassette name.
    pub(crate) cassette: String,
    /// Protocol identifier served by this replay service.
    pub(crate) protocol: &'static str,
}

impl ReplayContext {
    /// Creates replay context from a configured cassette name.
    #[must_use]
    pub(crate) const fn new(cassette: String) -> Self {
        Self {
            cassette,
            protocol: CHAT_COMPLETIONS_PROTOCOL_ID,
        }
    }
}

impl Default for ReplayContext {
    /// Creates context for an unknown cassette using the chat-completions protocol.
    /// For example, `ReplayContext::default().cassette` is `"unknown"`.
    fn default() -> Self { Self::new("unknown".to_owned()) }
}

/// Replay response data independent of the inbound HTTP framework.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReplayResponse {
    /// HTTP status code recorded in the cassette.
    pub(crate) status: u16,
    /// Persisted selected response headers in recorded order.
    pub(crate) headers: Vec<(String, String)>,
    /// Recorded body data.
    pub(crate) body: ReplayBody,
}

/// Replay body data independent of the inbound HTTP framework.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ReplayBody {
    /// Raw recorded body bytes for non-stream responses.
    OneShot(Vec<u8>),
    /// Parsed stream events preserved in observed order.
    Events(Vec<StreamEvent>),
    /// Recorded upstream stream bytes replayed verbatim.
    Transcript(RawTranscriptBody),
}

/// A recorded upstream stream transcript and its recorded event count.
///
/// The event count travels with the bytes so the stream delivery histogram can
/// keep reporting events in raw mode, where the bytes rather than the events
/// determine the body. The body adapter re-frames the bytes; the domain does
/// not, so no frame boundary is ever computed while the match engine is locked.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RawTranscriptBody {
    /// Recorded upstream stream bytes, replayed verbatim.
    pub(crate) bytes: Vec<u8>,
    /// Number of recorded parsed events, reported to the delivery histogram.
    pub(crate) event_count: usize,
}

/// Request-level replay failures reported to the HTTP adapter.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ReplayError {
    /// The observed request does not match the next replayable interaction.
    Mismatch(MismatchDiagnostic),
    /// Raw-transcript replay was requested but the recording has no transcript.
    ///
    /// Only a hand-authored cassette can reach this: record mode always
    /// persists the bytes it parsed. Raw mode refuses to guess rather than
    /// silently falling back to parsed events, which would hide the gap.
    UnsupportedStream,
    /// A streaming request matched a non-stream cassette interaction.
    StreamCassetteRequiredForStreamRequest,
    /// Chat completions replay requires a valid JSON request body.
    MalformedJson,
    /// An internal replay invariant or lock failed.
    Internal,
}
