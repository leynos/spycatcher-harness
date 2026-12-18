//! Unit tests for replay-mode HTTP response construction.

use axum::{
    body::{Body, Bytes, to_bytes},
    http::{HeaderValue, Response, StatusCode, header::CONTENT_TYPE},
};

use super::{build_replay_error_response, build_replay_response};
use crate::{
    cassette::{InteractionPosition, MismatchDiagnostic, StreamEvent},
    config::StreamReplayMode,
    protocol::{CHAT_COMPLETIONS_PATH, CHAT_COMPLETIONS_PROTOCOL_ID},
    replay::{
        RawTranscriptBody,
        ReplayBody,
        ReplayError,
        ReplayResponse,
        replay_response::{StreamBodyOutcome, StreamReplayParts, stream_response},
    },
    replay_observability::ReplayMetricLabels,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[rstest::rstest]
#[tokio::test]
async fn build_replay_response_propagates_status_headers_and_body() {
    let response = ReplayResponse {
        status: 202,
        headers: vec![
            ("content-type".to_owned(), "application/json".to_owned()),
            ("x-repeat".to_owned(), "one".to_owned()),
            ("x-repeat".to_owned(), "two".to_owned()),
        ],
        body: ReplayBody::OneShot(b"recorded bytes".to_vec()),
    };

    let built = build_replay_response(response, &labels());

    assert_eq!(built.status(), StatusCode::ACCEPTED);
    assert_eq!(built.headers().get_all("x-repeat").iter().count(), 2);
    let body = axum::body::to_bytes(built.into_body(), 1024)
        .await
        .expect("body readable");
    assert_eq!(body.as_ref(), b"recorded bytes");
}

#[rstest::rstest]
fn build_replay_response_drops_invalid_headers() {
    let response = ReplayResponse {
        status: 200,
        headers: vec![("bad header".to_owned(), "value".to_owned())],
        body: ReplayBody::OneShot(Vec::new()),
    };

    let built = build_replay_response(response, &labels());

    assert!(built.headers().get("bad header").is_none());
}

#[rstest::rstest]
fn build_replay_response_falls_back_to_502_for_invalid_status() {
    let response = ReplayResponse {
        status: 999,
        headers: vec![],
        body: ReplayBody::OneShot(Vec::new()),
    };

    let built = build_replay_response(response, &labels());

    assert_eq!(built.status(), StatusCode::BAD_GATEWAY);
}

#[rstest::rstest]
#[tokio::test]
async fn build_replay_response_streams_a_transcript_with_event_stream_content_type() {
    let transcript = b"event: chunk\r\ndata:{\"a\":1}\r\n\r\ndata: [DONE]\r\n\r\n";
    let response = ReplayResponse {
        status: 200,
        headers: Vec::new(),
        body: ReplayBody::Transcript(RawTranscriptBody {
            bytes: transcript.to_vec(),
            event_count: 2,
        }),
    };

    let built = build_replay_response(response, &labels());

    assert_eq!(
        built.status(),
        StatusCode::OK,
        "a replayed stream must be served with the recorded 200 status",
    );
    assert_eq!(
        built.headers().get(CONTENT_TYPE),
        Some(&HeaderValue::from_static("text/event-stream")),
        "a transcript body is a stream and keeps the event-stream default",
    );
    let body = to_bytes(built.into_body(), 4096)
        .await
        .expect("transcript body should be readable");
    assert_eq!(
        body.as_ref(),
        transcript,
        "the transcript body must replay the recorded bytes verbatim",
    );
}

#[rstest::rstest]
#[case::transcript(ReplayBody::Transcript(RawTranscriptBody {
    bytes: b"data: a\n\n".to_vec(),
    event_count: 1,
}))]
#[case::parsed_events(ReplayBody::Events(vec![StreamEvent::Data {
    raw: "a".to_owned(),
    parsed_json: None,
}]))]
#[tokio::test]
async fn stream_replay_drops_recorded_framing_headers(#[case] body: ReplayBody) {
    let response = ReplayResponse {
        status: 200,
        headers: vec![
            ("content-type".to_owned(), "text/event-stream".to_owned()),
            ("content-length".to_owned(), "5".to_owned()),
            ("transfer-encoding".to_owned(), "chunked".to_owned()),
        ],
        body,
    };

    let built = build_replay_response(response, &labels());

    assert!(
        built.headers().get("content-length").is_none(),
        "a stream body is framed by the adapter, so a recorded content-length must not survive",
    );
    assert!(
        built.headers().get("transfer-encoding").is_none(),
        "a stream body is framed by the adapter, so a recorded transfer-encoding must not survive",
    );
}

#[rstest::rstest]
#[tokio::test]
async fn stream_modes_share_the_envelope_and_differ_only_in_framing() -> TestResult {
    let transcript = b"event: chunk\r\ndata:{\"choices\":[]}\r\n\r\n: OPENROUTER PROCESSING\r\n\r\ndata: [DONE]\r\n\r\n";
    let events = vec![
        StreamEvent::Data {
            raw: "{\"choices\":[]}".to_owned(),
            parsed_json: None,
        },
        StreamEvent::Comment {
            text: "OPENROUTER PROCESSING".to_owned(),
        },
        StreamEvent::Data {
            raw: "[DONE]".to_owned(),
            parsed_json: None,
        },
    ];

    let parsed = render_mode(StreamReplayMode::ParsedEvents, &events, transcript).await?;
    let raw = render_mode(StreamReplayMode::RawTranscript, &events, transcript).await?;

    assert_eq!(
        parsed.status, raw.status,
        "both modes must share the recorded status",
    );
    assert_eq!(
        parsed.content_type, raw.content_type,
        "both modes must share the recorded/default content type",
    );

    let contrast = serde_json::json!({
        "parsed_events": parsed.frames,
        "raw_transcript": raw.frames,
    });
    insta::assert_json_snapshot!("stream_mode_contrast", contrast);
    Ok(())
}

/// Renders one recorded stream in `mode`, capturing status, content type, and frames.
async fn render_mode(
    mode: StreamReplayMode,
    events: &[StreamEvent],
    transcript: &[u8],
) -> Result<RenderedStream, Box<dyn std::error::Error>> {
    let outcome = stream_response(
        StreamReplayParts {
            status: 200,
            headers: &[("x-recorded".to_owned(), "yes".to_owned())],
            events,
            raw_transcript: transcript,
        },
        mode,
    );
    let StreamBodyOutcome::Body(body) = outcome else {
        return Err("the contrast cassette must replay in both modes".into());
    };
    let built = build_replay_response(
        ReplayResponse {
            status: 200,
            headers: vec![("x-recorded".to_owned(), "yes".to_owned())],
            body,
        },
        &labels(),
    );
    let status = built.status();
    let content_type = built
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let frames = frame_strings(built.into_body()).await?;
    Ok(RenderedStream {
        status,
        content_type,
        frames,
    })
}

/// Drains a body into escaped frame strings so a snapshot shows `\r\n`.
async fn frame_strings(body: Body) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    use futures_util::StreamExt;

    let frames: Vec<Bytes> = body
        .into_data_stream()
        .filter_map(|chunk| async move { chunk.ok() })
        .collect()
        .await;
    Ok(frames
        .iter()
        .map(|frame| frame.escape_ascii().to_string())
        .collect())
}

/// One rendered stream response, reduced to what the mode contrast asserts.
struct RenderedStream {
    /// HTTP status of the rendered response.
    status: StatusCode,
    /// Content type header actually present on the response.
    content_type: String,
    /// Body frames, each escaped so line endings are visible.
    frames: Vec<String>,
}

#[rstest::rstest]
#[tokio::test]
async fn build_replay_response_renders_stream_events_and_default_content_type() {
    let response = ReplayResponse {
        status: 201,
        headers: vec![("x-stream".to_owned(), "yes".to_owned())],
        body: ReplayBody::Events(vec![
            crate::cassette::StreamEvent::Comment {
                text: "OPENROUTER PROCESSING".to_owned(),
            },
            crate::cassette::StreamEvent::Data {
                raw: "[DONE]".to_owned(),
                parsed_json: None,
            },
        ]),
    };

    let built = build_replay_response(response, &labels());

    assert_eq!(built.status(), StatusCode::CREATED);
    assert_eq!(
        built.headers().get(CONTENT_TYPE),
        Some(&HeaderValue::from_static("text/event-stream")),
    );
    assert_eq!(
        built.headers().get("x-stream"),
        Some(&HeaderValue::from_static("yes")),
    );
    let body = axum::body::to_bytes(built.into_body(), 1024)
        .await
        .expect("body readable");
    assert_eq!(
        body.as_ref(),
        b": OPENROUTER PROCESSING\n\ndata: [DONE]\n\n"
    );
}

#[rstest::rstest]
#[tokio::test]
async fn mismatch_error_response_contains_structured_diagnostic() {
    let diagnostic = MismatchDiagnostic {
        position: InteractionPosition::Expected(3),
        expected_hash: "expected".to_owned(),
        observed_hash: "observed".to_owned(),
        diff_summary: "changed model".to_owned(),
    };

    let response = build_replay_error_response(&ReplayError::Mismatch(diagnostic));

    assert_eq!(response.status(), StatusCode::CONFLICT);
    let body = axum::body::to_bytes(response.into_body(), 2048)
        .await
        .expect("body readable");
    let value: serde_json::Value = serde_json::from_slice(&body).expect("body should be JSON");
    let error = value.get("error").expect("error field should be present");
    let position = error
        .get("position")
        .expect("position field should be present");
    assert_eq!(
        error.get("kind").and_then(serde_json::Value::as_str),
        Some("request_mismatch")
    );
    assert_eq!(
        position.get("kind").and_then(serde_json::Value::as_str),
        Some("expected"),
    );
    assert_eq!(
        position.get("index").and_then(serde_json::Value::as_u64),
        Some(3)
    );
    assert_eq!(json_str(error, "expected_hash"), Some("expected"));
    assert_eq!(json_str(error, "observed_hash"), Some("observed"));
    assert_eq!(json_str(error, "diff_summary"), Some("changed model"));
}

#[tokio::test]
async fn mismatch_error_response_matches_snapshot() -> TestResult {
    let diagnostic = MismatchDiagnostic {
        position: InteractionPosition::Expected(3),
        expected_hash: "expected".to_owned(),
        observed_hash: "observed".to_owned(),
        diff_summary: "changed model".to_owned(),
    };
    assert_error_response_snapshot(
        "mismatch",
        build_replay_error_response(&ReplayError::Mismatch(diagnostic)),
        StatusCode::CONFLICT,
    )
    .await
}

#[rstest::rstest]
#[case("malformed_json", ReplayError::MalformedJson, StatusCode::BAD_REQUEST)]
#[case(
    "stream_cassette_required",
    ReplayError::StreamCassetteRequiredForStreamRequest,
    StatusCode::NOT_IMPLEMENTED
)]
#[case(
    "unsupported_stream",
    ReplayError::UnsupportedStream,
    StatusCode::NOT_IMPLEMENTED
)]
#[case("internal", ReplayError::Internal, StatusCode::BAD_GATEWAY)]
#[tokio::test]
async fn replay_error_response_matches_snapshot(
    #[case] name: &str,
    #[case] error: ReplayError,
    #[case] expected_status: StatusCode,
) -> TestResult {
    assert_error_response_snapshot(name, build_replay_error_response(&error), expected_status).await
}

async fn assert_error_response_snapshot(
    name: &str,
    response: Response<axum::body::Body>,
    expected_status: StatusCode,
) -> TestResult {
    assert_eq!(response.status(), expected_status);
    let body = axum::body::to_bytes(response.into_body(), 2048).await?;
    let value = serde_json::json!({
        "case": name,
        "status": expected_status.as_u16(),
        "body": serde_json::from_slice::<serde_json::Value>(&body)?,
    });
    insta::assert_json_snapshot!(name, value);
    Ok(())
}

fn labels() -> ReplayMetricLabels {
    ReplayMetricLabels::new(CHAT_COMPLETIONS_PROTOCOL_ID, CHAT_COMPLETIONS_PATH)
}

fn json_str<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(serde_json::Value::as_str)
}
