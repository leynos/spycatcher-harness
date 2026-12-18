//! Unit tests for the transcript/event consistency check.

use rstest::rstest;

use super::*;
use crate::cassette::{
    CassetteFormatVersion,
    Interaction,
    InteractionMetadata,
    RecordedRequest,
    RecordedResponse,
    StreamEvent,
};

#[rstest]
fn consistent_cassette_reports_nothing() {
    let cassette = cassette_with_streams(vec![stream(b"data: a\n\n", vec![data("a")])]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistent_count(),
        0,
        "a transcript that parses to its recorded events is consistent",
    );
    assert_eq!(
        report.checked, 1,
        "the stream interaction is still examined"
    );
}

#[rstest]
fn empty_transcript_with_events_is_reported() {
    let cassette = cassette_with_streams(vec![stream(b"", vec![data("a")])]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistencies,
        vec![Inconsistency {
            interaction_index: 0,
            reason: InconsistencyReason::EmptyTranscript,
        }],
        "events without bytes name the empty-transcript reason",
    );
}

#[rstest]
fn empty_transcript_without_events_is_consistent() {
    let cassette = cassette_with_streams(vec![stream(b"", Vec::new())]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistent_count(),
        0,
        "a recording that streamed nothing is consistent with itself",
    );
}

/// A cassette whose transcript and events disagree, and the reason it names.
#[rstest]
#[case::edited_events(
    b"data: original\n\n".as_slice(),
    "redacted",
    InconsistencyReason::EventsDiffer,
)]
#[case::invalid_utf8(
    b"data: \xff\n\n".as_slice(),
    "\u{fffd}",
    InconsistencyReason::InvalidUtf8,
)]
#[case::incomplete(
    b"data: unfinished".as_slice(),
    "unfinished",
    InconsistencyReason::IncompleteTranscript,
)]
fn a_disagreeing_transcript_names_its_reason(
    #[case] transcript: &[u8],
    #[case] recorded_event: &str,
    #[case] expected: InconsistencyReason,
) {
    let cassette = cassette_with_streams(vec![stream(transcript, vec![data(recorded_event)])]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistencies.first().map(|entry| entry.reason),
        Some(expected),
        "the report must name {expected:?} for this transcript",
    );
}

#[rstest]
fn non_stream_interactions_are_skipped() {
    let cassette = Cassette {
        format_version: CassetteFormatVersion::SUPPORTED,
        interactions: vec![non_stream_interaction()],
    };

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.checked, 0,
        "non-stream interactions are not examined"
    );
    assert_eq!(
        report.inconsistent_count(),
        0,
        "a cassette with nothing examined cannot report an inconsistency",
    );
}

/// A transcript far larger than the feed fragment stays consistent.
#[rstest]
fn a_large_transcript_is_parsed_across_many_fragments() {
    let events = 10_000;
    let transcript = "data: chunk\n\n".repeat(events);
    let recorded = vec![data("chunk"); events];

    let cassette = cassette_with_streams(vec![stream(transcript.as_bytes(), recorded)]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistent_count(),
        0,
        "a transcript spanning many feed fragments must parse to its recorded events",
    );
    assert_eq!(
        report.checked, 1,
        "the large interaction is still examined exactly once",
    );
}

/// A multi-byte character split by a fragment boundary still parses.
#[rstest]
#[case::straddling_the_boundary(TRANSCRIPT_FEED_BYTES - 7)]
#[case::ending_before_the_boundary(TRANSCRIPT_FEED_BYTES - 8)]
#[case::starting_on_the_boundary(TRANSCRIPT_FEED_BYTES - 6)]
fn a_utf8_character_split_across_fragments_is_consistent(#[case] head_len: usize) {
    let head = "a".repeat(head_len);
    let payload = format!("{head}\u{e9}");
    let transcript = format!("data: {payload}\n\n");

    let cassette = cassette_with_streams(vec![stream(transcript.as_bytes(), vec![data(&payload)])]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistent_count(),
        0,
        "a character split by the {head_len}-byte prefix must still parse",
    );
}

#[rstest]
fn interaction_index_points_at_the_inconsistent_interaction() {
    let cassette = cassette_with_streams(vec![
        stream(b"data: a\n\n", vec![data("a")]),
        stream(b"", vec![data("b")]),
    ]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistencies,
        vec![Inconsistency {
            interaction_index: 1,
            reason: InconsistencyReason::EmptyTranscript,
        }],
        "the report names the second interaction, not the first",
    );
    assert_eq!(report.checked, 2, "both stream interactions are examined");
}

#[rstest]
#[case::empty_transcript(InconsistencyReason::EmptyTranscript, "empty_transcript")]
#[case::invalid_utf8(InconsistencyReason::InvalidUtf8, "invalid_utf8")]
#[case::incomplete(InconsistencyReason::IncompleteTranscript, "incomplete_transcript")]
#[case::events_differ(InconsistencyReason::EventsDiffer, "events_differ")]
fn reason_labels_are_stable_and_low_cardinality(
    #[case] reason: InconsistencyReason,
    #[case] expected: &str,
) {
    assert_eq!(
        reason.as_str(),
        expected,
        "the warning label for {reason:?} must stay stable",
    );
}

/// Builds a data event with no parsed JSON.
fn data(raw: &str) -> StreamEvent {
    StreamEvent::Data {
        raw: raw.to_owned(),
        parsed_json: None,
    }
}

/// Builds a stream response with the supplied transcript and events.
fn stream(raw_transcript: &[u8], events: Vec<StreamEvent>) -> RecordedResponse {
    RecordedResponse::Stream {
        status: 200,
        headers: Vec::new(),
        events,
        raw_transcript: raw_transcript.to_vec(),
        timing: None,
    }
}

/// Wraps responses in a cassette with placeholder request metadata.
fn cassette_with_streams(responses: Vec<RecordedResponse>) -> Cassette {
    Cassette {
        format_version: CassetteFormatVersion::SUPPORTED,
        interactions: responses
            .into_iter()
            .enumerate()
            .map(|(index, response)| Interaction {
                request: placeholder_request(),
                response,
                metadata: metadata(index),
            })
            .collect(),
    }
}

/// Builds a non-stream interaction that the check must skip.
fn non_stream_interaction() -> Interaction {
    Interaction {
        request: placeholder_request(),
        response: RecordedResponse::NonStream {
            status: 200,
            headers: Vec::new(),
            body: b"hello".to_vec(),
            parsed_json: None,
        },
        metadata: metadata(0),
    }
}

/// Returns a request with no canonical fields; the check never reads them.
fn placeholder_request() -> RecordedRequest {
    RecordedRequest {
        method: "POST".to_owned(),
        path: "/v1/chat/completions".to_owned(),
        query: String::new(),
        headers: Vec::new(),
        body: Vec::new(),
        parsed_json: None,
        canonical_request: None,
        stable_hash: None,
    }
}

/// Returns interaction metadata for `index`.
fn metadata(index: usize) -> InteractionMetadata {
    InteractionMetadata {
        protocol_id: "openai.chat_completions.v1".to_owned(),
        upstream_id: "test".to_owned(),
        recorded_at: "2026-05-08T00:00:00Z".to_owned(),
        relative_offset_ms: u64::try_from(index).unwrap_or_default(),
    }
}
