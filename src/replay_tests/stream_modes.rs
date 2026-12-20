//! Stream replay mode selection at the domain boundary.
//!
//! These cases drive a real [`ReplayService`] with a real match engine, so they
//! exercise the peek-build-commit path rather than a shaping helper in
//! isolation. The transcripts are deliberately non-canonical, so a mode that
//! accidentally serialized events would fail the byte comparison.

use rstest::rstest;

use super::*;
use crate::config::StreamReplayMode;

/// A CRLF transcript with an `event:` field and no space after `data:`.
const CRLF_TRANSCRIPT: &[u8] =
    b"event: chunk\r\ndata:{\"choices\":[]}\r\n\r\n: OPENROUTER PROCESSING\r\n\r\ndata: [DONE]\r\n\r\n";

#[rstest]
fn raw_mode_returns_the_recorded_transcript_bytes() {
    let request = sample_observed_request(br#"{"model":"test","stream":true,"messages":[]}"#);
    let service = service_for(
        request.clone(),
        CRLF_TRANSCRIPT,
        sample_events(),
        StreamReplayMode::RawTranscript,
    );

    let response = service
        .handle_chat_completions(request)
        .expect("raw mode should replay a recorded transcript");

    assert_eq!(
        response.body,
        ReplayBody::Transcript(RawTranscriptBody {
            bytes: CRLF_TRANSCRIPT.to_vec(),
            event_count: 3,
        }),
        "raw mode must carry exactly the recorded bytes and event count",
    );
}

#[rstest]
fn parsed_mode_stays_the_default() {
    let request = sample_observed_request(br#"{"model":"test","stream":true,"messages":[]}"#);
    let cassette = cassette_for_stream(request.clone(), CRLF_TRANSCRIPT, sample_events())
        .expect("request should canonicalize");
    let engine = ReplayMatchEngine::new(cassette, MatchMode::SequentialStrict)
        .expect("cassette should build replay engine");
    let service = ReplayService::with_context(engine, ReplayContext::default());

    let response = service
        .handle_chat_completions(request)
        .expect("default mode should replay the events");

    assert_eq!(
        response.body,
        ReplayBody::Events(sample_events()),
        "the default mode must keep replaying parsed events",
    );
}

#[rstest]
fn raw_mode_does_not_consult_the_recorded_events() {
    let request = sample_observed_request(br#"{"model":"test","stream":true,"messages":[]}"#);
    // Events edited after recording no longer describe the bytes.
    let edited_events = vec![StreamEvent::Data {
        raw: "redacted".to_owned(),
        parsed_json: None,
    }];
    let service = service_for(
        request.clone(),
        CRLF_TRANSCRIPT,
        edited_events,
        StreamReplayMode::RawTranscript,
    );

    let response = service
        .handle_chat_completions(request)
        .expect("raw mode should replay the transcript");

    assert_eq!(
        response.body,
        ReplayBody::Transcript(RawTranscriptBody {
            bytes: CRLF_TRANSCRIPT.to_vec(),
            event_count: 1,
        }),
        "raw mode must replay bytes even when the events were edited",
    );
}

#[rstest]
fn raw_mode_rejects_events_without_a_transcript_without_consuming_the_match() {
    let request = sample_observed_request(br#"{"model":"test","stream":true,"messages":[]}"#);
    let service = service_for(
        request.clone(),
        b"",
        sample_events(),
        StreamReplayMode::RawTranscript,
    );

    let first = service
        .handle_chat_completions(request.clone())
        .expect_err("a transcript-less recording must be rejected");
    let second = service
        .handle_chat_completions(request)
        .expect_err("the rejection must not consume the interaction");

    assert_eq!(
        first,
        ReplayError::UnsupportedStream,
        "a recording with no transcript must be unsupported in raw mode",
    );
    assert_eq!(
        second,
        ReplayError::UnsupportedStream,
        "a second identical request must be rejected the same way",
    );
    assert_eq!(
        service.counters(),
        (0, 0),
        "neither rejection may count as a match or a mismatch",
    );
}

#[rstest]
fn raw_mode_replays_an_empty_body_when_nothing_was_recorded() {
    let request = sample_observed_request(br#"{"model":"test","stream":true,"messages":[]}"#);
    let service = service_for(
        request.clone(),
        b"",
        Vec::new(),
        StreamReplayMode::RawTranscript,
    );

    let response = service
        .handle_chat_completions(request)
        .expect("a recording with no bytes is replayable as an empty body");

    assert_eq!(
        response.body,
        ReplayBody::Transcript(RawTranscriptBody {
            bytes: Vec::new(),
            event_count: 0,
        }),
        "an empty recording replays as an empty body, not as an error",
    );
    assert_eq!(
        service.counters(),
        (1, 0),
        "an empty recording must consume its interaction without a mismatch",
    );
}

/// Returns three events matching [`CRLF_TRANSCRIPT`].
fn sample_events() -> Vec<StreamEvent> {
    vec![
        StreamEvent::Data {
            raw: "{\"choices\":[]}".to_owned(),
            parsed_json: Some(serde_json::json!({"choices": []})),
        },
        StreamEvent::Comment {
            text: "OPENROUTER PROCESSING".to_owned(),
        },
        StreamEvent::Data {
            raw: "[DONE]".to_owned(),
            parsed_json: None,
        },
    ]
}

/// Builds a cassette holding one stream interaction and wraps it in a service.
fn service_for(
    request: ObservedRequest,
    transcript: &[u8],
    events: Vec<StreamEvent>,
    stream_mode: StreamReplayMode,
) -> ReplayService {
    let cassette =
        cassette_for_stream(request, transcript, events).expect("request should canonicalize");
    let engine = ReplayMatchEngine::new(cassette, MatchMode::SequentialStrict)
        .expect("cassette should build replay engine");
    ReplayService::with_context_and_mode(engine, ReplayContext::default(), stream_mode)
}

/// Builds a cassette holding one stream interaction with the supplied parts.
fn cassette_for_stream(
    request: ObservedRequest,
    transcript: &[u8],
    events: Vec<StreamEvent>,
) -> Result<Cassette, crate::cassette::CanonicalError> {
    cassette_for_request(
        request,
        RecordedResponse::Stream {
            status: 200,
            headers: Vec::new(),
            events,
            raw_transcript: transcript.to_vec(),
            timing: None,
        },
    )
}
