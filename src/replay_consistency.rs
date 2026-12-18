//! Start-up consistency check between recorded stream transcripts and events.
//!
//! Raw-transcript replay takes its bytes from `raw_transcript`, so an edit to
//! `events` has no effect in that mode. Examples of edits that silently stop
//! mattering are a redaction pass that scrubs a payload from the events but not
//! from the transcript, or a hand-tuned event list left behind after the bytes
//! were re-recorded.
//!
//! Raw mode therefore checks each stream interaction once at start-up by
//! re-parsing its transcript with the same [`SseParser`] that recorded it and
//! comparing the result with the stored events. The check never rejects the
//! cassette: a mismatch is a warning about which of the two representations is
//! authoritative, and refusing to start would block a suite that never reaches
//! the interaction.
//!
//! The report separates the four reasons a transcript can disagree, so an
//! operator can tell a truncated recording from a stale event list without
//! reading the bytes:
//!
//! - `empty_transcript`: the event list is non-empty but no bytes were saved.
//! - `invalid_utf8`: the bytes are not valid UTF-8, so no parse is possible.
//! - `incomplete_transcript`: the bytes end mid-event.
//! - `events_differ`: the bytes parse, but into different events.

use crate::{
    cassette::{Cassette, RecordedResponse, StreamEvent},
    sse::{SseParseError, SseParser},
};

/// Transcript bytes handed to the parser at once.
///
/// Feeding in bounded fragments keeps the parser's buffer small while its line
/// scan resumes from the previous offset, and compaction happens once per
/// line, so the start-up check stays linear in the transcript length. It is
/// smaller than a network read so a long transcript never sits in the parser
/// buffer whole.
const TRANSCRIPT_FEED_BYTES: usize = 8 * 1024;

/// Why a recorded transcript disagrees with its recorded events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InconsistencyReason {
    /// The interaction records events but no transcript bytes.
    EmptyTranscript,
    /// The transcript is not valid UTF-8.
    InvalidUtf8,
    /// The transcript ends before its final event is complete.
    IncompleteTranscript,
    /// The transcript parses into a different event list.
    EventsDiffer,
}

impl InconsistencyReason {
    /// Returns the fixed, low-cardinality label for this reason.
    ///
    /// # Examples
    ///
    /// ```text
    /// InconsistencyReason::EmptyTranscript.as_str() == "empty_transcript"
    /// InconsistencyReason::EventsDiffer.as_str()    == "events_differ"
    /// ```
    #[must_use]
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::EmptyTranscript => "empty_transcript",
            Self::InvalidUtf8 => "invalid_utf8",
            Self::IncompleteTranscript => "incomplete_transcript",
            Self::EventsDiffer => "events_differ",
        }
    }
}

/// One stream interaction whose transcript does not match its events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Inconsistency {
    /// Zero-based interaction index in the cassette.
    pub(crate) interaction_index: usize,
    /// Why the transcript and events disagree.
    pub(crate) reason: InconsistencyReason,
}

/// The result of checking every stream interaction in a cassette.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ConsistencyReport {
    /// Inconsistent interactions in cassette order.
    pub(crate) inconsistencies: Vec<Inconsistency>,
    /// Number of stream interactions examined.
    pub(crate) checked: usize,
}

impl ConsistencyReport {
    /// Returns the number of inconsistent interactions.
    ///
    /// # Examples
    ///
    /// ```text
    /// ConsistencyReport::default().inconsistent_count() == 0
    /// ```
    #[must_use]
    pub(crate) const fn inconsistent_count(&self) -> usize { self.inconsistencies.len() }
}

/// Checks every stream interaction's transcript against its recorded events.
///
/// Non-stream interactions are skipped. Every input is admissible: a cassette
/// whose transcripts are all empty simply reports each one, and the caller
/// decides how many warnings to emit.
///
/// # Examples
///
/// ```text
/// // A consistent cassette reports nothing.
/// check_raw_transcripts(&consistent).inconsistent_count() == 0
/// // A cassette with edited events names the interaction and the reason.
/// check_raw_transcripts(&edited).inconsistencies
///     == [Inconsistency { interaction_index: 0, reason: EventsDiffer }]
/// ```
pub(crate) fn check_raw_transcripts(cassette: &Cassette) -> ConsistencyReport {
    let mut report = ConsistencyReport::default();
    for (interaction_index, interaction) in cassette.interactions.iter().enumerate() {
        let RecordedResponse::Stream { .. } = &interaction.response else {
            continue;
        };
        report.checked += 1;
        if let Some(reason) = stream_inconsistency(&interaction.response) {
            report.inconsistencies.push(Inconsistency {
                interaction_index,
                reason,
            });
        }
    }
    report
}

/// Returns why one recorded response's transcript disagrees with its events.
///
/// Returns `None` for a consistent stream interaction or a non-stream one.
fn stream_inconsistency(response: &RecordedResponse) -> Option<InconsistencyReason> {
    let RecordedResponse::Stream {
        events,
        raw_transcript,
        ..
    } = response
    else {
        return None;
    };
    if raw_transcript.is_empty() {
        // An empty transcript with no events is consistent: nothing was
        // streamed, and replaying nothing is faithful.
        return (!events.is_empty()).then_some(InconsistencyReason::EmptyTranscript);
    }
    match parse_transcript(raw_transcript) {
        Err(ParseFailure::InvalidUtf8) => Some(InconsistencyReason::InvalidUtf8),
        Err(ParseFailure::Incomplete) => Some(InconsistencyReason::IncompleteTranscript),
        Ok(parsed_events) if parsed_events == *events => None,
        Ok(_) => Some(InconsistencyReason::EventsDiffer),
    }
}

/// Why re-parsing a recorded transcript failed.
enum ParseFailure {
    /// The bytes are not valid UTF-8.
    InvalidUtf8,
    /// The bytes end before the final event completes.
    Incomplete,
}

impl From<SseParseError> for ParseFailure {
    fn from(error: SseParseError) -> Self {
        match error {
            SseParseError::InvalidUtf8(_) => Self::InvalidUtf8,
            SseParseError::IncompleteEvent => Self::Incomplete,
        }
    }
}

/// Re-parses a recorded transcript with the recording parser.
///
/// The transcript is fed in bounded fragments rather than as one slice.
/// `SseParser::pop_line` drains the front of its buffer per line, so feeding a
/// multi-megabyte recording whole would make start-up quadratic; recording
/// feeds bounded network chunks for the same reason. A fragment can split a
/// UTF-8 character or a CRLF, and the parser holds the partial line until its
/// terminator arrives, so the split cannot change the parsed events.
fn parse_transcript(raw_transcript: &[u8]) -> Result<Vec<StreamEvent>, ParseFailure> {
    let mut parser = SseParser::default();
    let mut events = Vec::new();
    for fragment in raw_transcript.chunks(TRANSCRIPT_FEED_BYTES) {
        events.extend(parser.feed(fragment)?);
    }
    events.extend(parser.finish()?);
    Ok(events)
}

#[cfg(test)]
#[path = "replay_consistency_tests.rs"]
mod tests;
