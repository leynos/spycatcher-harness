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

#[rstest]
fn edited_events_are_reported_as_differing() {
    let cassette =
        cassette_with_streams(vec![stream(b"data: original\n\n", vec![data("redacted")])]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistencies.first().map(|entry| entry.reason),
        Some(InconsistencyReason::EventsDiffer),
        "events that no longer match the bytes name the events-differ reason",
    );
}

#[rstest]
fn invalid_utf8_transcript_is_reported() {
    let cassette = cassette_with_streams(vec![stream(b"data: \xff\n\n", vec![data("\u{fffd}")])]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistencies.first().map(|entry| entry.reason),
        Some(InconsistencyReason::InvalidUtf8),
        "bytes that cannot be decoded name the invalid-utf8 reason",
    );
}

#[rstest]
fn incomplete_transcript_is_reported() {
    let cassette =
        cassette_with_streams(vec![stream(b"data: unfinished", vec![data("unfinished")])]);

    let report = check_raw_transcripts(&cassette);

    assert_eq!(
        report.inconsistencies.first().map(|entry| entry.reason),
        Some(InconsistencyReason::IncompleteTranscript),
        "a transcript that ends mid-event names the incomplete reason",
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
    assert_eq!(report.inconsistent_count(), 0);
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
