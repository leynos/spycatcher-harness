//! Unit tests for mode-driven replay response shaping.

use rstest::rstest;

use super::{
    NonStreamReplayParts,
    StreamBodyOutcome,
    StreamReplayParts,
    non_stream_response,
    stream_response,
};
use crate::{
    cassette::StreamEvent,
    config::StreamReplayMode,
    replay::{RawTranscriptBody, ReplayBody, ReplayResponse},
};

#[rstest]
fn parsed_mode_clones_recorded_events_and_ignores_the_transcript() {
    let events = sample_events();

    let outcome = stream_response(
        parts(&events, b"event: chunk\r\ndata:{\"a\":1}\r\n\r\n"),
        StreamReplayMode::ParsedEvents,
    );

    assert_eq!(
        outcome,
        StreamBodyOutcome::Body(ReplayBody::Events(events)),
        "parsed mode must re-serialize the recorded events",
    );
}

#[rstest]
fn raw_mode_replays_the_transcript_and_counts_the_events() {
    let events = sample_events();
    let transcript = b"event: chunk\r\ndata:{\"a\":1}\r\n\r\n";

    let outcome = stream_response(parts(&events, transcript), StreamReplayMode::RawTranscript);

    assert_eq!(
        outcome,
        StreamBodyOutcome::Body(ReplayBody::Transcript(RawTranscriptBody {
            bytes: transcript.to_vec(),
            event_count: 2,
        })),
        "raw mode must carry the recorded bytes and the recorded event count",
    );
}

#[rstest]
fn raw_mode_ignores_events_that_disagree_with_the_transcript() {
    let edited_events = sample_events();
    let transcript = b"data: untouched\n\n";

    let outcome = stream_response(
        parts(&edited_events, transcript),
        StreamReplayMode::RawTranscript,
    );

    assert_eq!(
        outcome,
        StreamBodyOutcome::Body(ReplayBody::Transcript(RawTranscriptBody {
            bytes: transcript.to_vec(),
            event_count: 2,
        })),
        "raw mode must take bytes from the transcript, never from the events",
    );
}

#[rstest]
fn raw_mode_rejects_events_without_a_transcript() {
    let events = sample_events();

    let outcome = stream_response(parts(&events, b""), StreamReplayMode::RawTranscript);

    assert_eq!(
        outcome,
        StreamBodyOutcome::UnsupportedTranscript,
        "a recording with events and no bytes cannot be replayed faithfully",
    );
}

#[rstest]
fn raw_mode_replays_an_empty_body_when_nothing_was_recorded() {
    let no_events: [StreamEvent; 0] = [];
    let outcome = stream_response(parts(&no_events, b""), StreamReplayMode::RawTranscript);

    assert_eq!(
        outcome,
        StreamBodyOutcome::Body(ReplayBody::Transcript(RawTranscriptBody {
            bytes: Vec::new(),
            event_count: 0,
        })),
        "a recording with neither events nor bytes genuinely streamed nothing",
    );
}

#[rstest]
fn parsed_mode_replays_an_empty_event_list() {
    let no_events: [StreamEvent; 0] = [];
    let outcome = stream_response(parts(&no_events, b""), StreamReplayMode::ParsedEvents);

    assert_eq!(
        outcome,
        StreamBodyOutcome::Body(ReplayBody::Events(Vec::new())),
        "parsed mode keeps its existing empty-stream behaviour",
    );
}

#[rstest]
fn non_stream_response_retains_status_headers_and_bytes() {
    let response = non_stream_response(NonStreamReplayParts {
        status: 201,
        headers: &[("x-replay".to_owned(), "yes".to_owned())],
        body: b"recorded",
    });

    assert_eq!(
        response,
        ReplayResponse {
            status: 201,
            headers: vec![("x-replay".to_owned(), "yes".to_owned())],
            body: ReplayBody::OneShot(b"recorded".to_vec()),
        },
        "a non-stream recording keeps its status, headers, and bytes",
    );
}

/// Returns two recorded events, one comment and one data frame.
fn sample_events() -> Vec<StreamEvent> {
    vec![
        StreamEvent::Comment {
            text: "OPENROUTER PROCESSING".to_owned(),
        },
        StreamEvent::Data {
            raw: "{\"a\":1}".to_owned(),
            parsed_json: None,
        },
    ]
}

/// Builds stream parts borrowing `events` and `transcript`.
fn parts<'a>(events: &'a [StreamEvent], transcript: &'a [u8]) -> StreamReplayParts<'a> {
    StreamReplayParts {
        status: 200,
        headers: &[],
        events,
        raw_transcript: transcript,
    }
}
