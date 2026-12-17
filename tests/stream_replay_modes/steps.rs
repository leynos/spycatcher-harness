//! Step definitions for the stream replay mode feature.
//!
//! Each scenario builds its own cassette from a CRLF transcript and requests it
//! through an in-process harness, so the mode is exercised end to end rather
//! than at a shaping helper.

use std::error::Error;

use camino::Utf8PathBuf;
use cap_std::{ambient_authority, fs_utf8::Dir};
use rstest_bdd_macros::{given, then, when};
use spycatcher_harness::{
    HarnessConfig,
    RunningHarness,
    cassette::{
        Cassette,
        CassetteFormatVersion,
        IgnorePathConfig,
        Interaction,
        InteractionMetadata,
        RecordedRequest,
        RecordedResponse,
        StreamEvent,
    },
    config::StreamReplayMode,
    start_harness,
};

use crate::{
    chat_completions_replay::{harness_config::make_replay_config, world::ReplayWorld},
    record_helpers::{ClientResponse, send_request, unique_cassette_path},
    stream_modes_support::{
        CANONICAL_BODY,
        CRLF_TRANSCRIPT,
        assert_byte_equality,
        assert_error_kind,
        response_headers_contain,
    },
};

const STREAMING_REQUEST: &[u8] =
    br#"{"model":"gpt-test","stream":true,"messages":[{"role":"user","content":"hi"}]}"#;

#[given("a stream cassette whose raw transcript uses CRLF line endings and an event field")]
fn a_crlf_stream_cassette(replay_world: &ReplayWorld) -> Result<(), Box<dyn Error>> {
    write_cassette(replay_world, CRLF_TRANSCRIPT, crlf_events())
}

#[given("a stream cassette whose raw transcript is empty but whose events are not")]
fn an_empty_transcript_cassette(replay_world: &ReplayWorld) -> Result<(), Box<dyn Error>> {
    write_cassette(replay_world, b"", crlf_events())
}

#[given("the replay harness uses the {mode} stream mode")]
fn the_replay_harness_uses_stream_mode(
    replay_world: &ReplayWorld,
    mode: String,
) -> Result<(), Box<dyn Error>> {
    let stream_mode = parse_mode(&mode)?;
    start_replay_harness(replay_world, stream_mode)
}

#[given("the replay harness uses the default stream mode")]
fn the_replay_harness_uses_default_mode(replay_world: &ReplayWorld) -> Result<(), Box<dyn Error>> {
    start_replay_harness(replay_world, StreamReplayMode::default())
}

#[when("a client requests the streamed chat completion")]
fn a_client_requests_the_stream(replay_world: &ReplayWorld) -> Result<(), Box<dyn Error>> {
    send_to_replay_harness(replay_world, &replay_world.replay_response)
}

#[when("a client requests the streamed chat completion twice")]
fn a_client_requests_the_stream_twice(replay_world: &ReplayWorld) -> Result<(), Box<dyn Error>> {
    send_to_replay_harness(replay_world, &replay_world.replay_response)?;
    send_to_replay_harness(replay_world, &replay_world.replay_response_after_rejection)
}

#[then("the response status is {status}")]
fn the_response_status_is(replay_world: &ReplayWorld, status: u16) -> Result<(), Box<dyn Error>> {
    let response = replay_response(replay_world)?;
    check_equal(&response.status, &status, "response status")
}

#[then("the response content type is text/event-stream")]
fn the_response_content_type_is_event_stream(
    replay_world: &ReplayWorld,
) -> Result<(), Box<dyn Error>> {
    let response = replay_response(replay_world)?;
    response_headers_contain(&response, "content-type", "text/event-stream")
}

#[then("the response body equals the recorded raw transcript")]
fn the_response_body_equals_the_transcript(
    replay_world: &ReplayWorld,
) -> Result<(), Box<dyn Error>> {
    let response = replay_response(replay_world)?;
    assert_byte_equality(&response.body, CRLF_TRANSCRIPT, "raw replay body")
}

#[then("the response body equals the canonical serialization of the recorded events")]
fn the_response_body_equals_the_canonical_events(
    replay_world: &ReplayWorld,
) -> Result<(), Box<dyn Error>> {
    let response = replay_response(replay_world)?;
    assert_byte_equality(&response.body, CANONICAL_BODY, "parsed-mode body")
}

#[then("both responses have status {status}")]
fn both_responses_have_status(
    replay_world: &ReplayWorld,
    status: u16,
) -> Result<(), Box<dyn Error>> {
    for response in both_responses(replay_world)? {
        check_equal(&response.status, &status, "rejection status")?;
    }
    Ok(())
}

#[then("both responses have error kind {kind}")]
fn both_responses_have_error_kind(
    replay_world: &ReplayWorld,
    kind: String,
) -> Result<(), Box<dyn Error>> {
    for response in both_responses(replay_world)? {
        assert_error_kind(&response.body, &kind)?;
    }
    Ok(())
}

/// Parses the quoted-or-bare mode name used by the feature file.
fn parse_mode(mode: &str) -> Result<StreamReplayMode, Box<dyn Error>> {
    match mode.trim_matches('"') {
        "raw_transcript" => Ok(StreamReplayMode::RawTranscript),
        "parsed_events" => Ok(StreamReplayMode::ParsedEvents),
        other => {
            Err(std::io::Error::other(format!("unknown stream mode in scenario: {other}")).into())
        }
    }
}

/// Writes a cassette holding one stream interaction with the given parts.
fn write_cassette(
    replay_world: &ReplayWorld,
    transcript: &[u8],
    events: Vec<StreamEvent>,
) -> Result<(), Box<dyn Error>> {
    let path = unique_cassette_path("stream-mode");
    let cassette = build_cassette(transcript, events)?;
    let root = Dir::open_ambient_dir(".", ambient_authority())?;
    if let Some(parent) = path.parent() {
        root.create_dir_all(parent)?;
    }
    let file = root.create(&path)?;
    cassette.write_to(file.into_std())?;
    replay_world.cassette_path.set(path);
    Ok(())
}

/// Builds a cassette whose single request matches [`STREAMING_REQUEST`].
fn build_cassette(transcript: &[u8], events: Vec<StreamEvent>) -> Result<Cassette, Box<dyn Error>> {
    let mut request = RecordedRequest {
        method: "POST".to_owned(),
        path: "/v1/chat/completions".to_owned(),
        query: String::new(),
        headers: vec![("content-type".to_owned(), "application/json".to_owned())],
        body: STREAMING_REQUEST.to_vec(),
        parsed_json: serde_json::from_slice(STREAMING_REQUEST).ok(),
        canonical_request: None,
        stable_hash: None,
    };
    request.populate_canonical_fields(&IgnorePathConfig::default())?;
    Ok(Cassette {
        format_version: CassetteFormatVersion::SUPPORTED,
        interactions: vec![Interaction {
            request,
            response: RecordedResponse::Stream {
                status: 200,
                headers: Vec::new(),
                events,
                raw_transcript: transcript.to_vec(),
                timing: None,
            },
            metadata: InteractionMetadata {
                protocol_id: "openai.chat_completions.v1".to_owned(),
                upstream_id: "test".to_owned(),
                recorded_at: "2026-12-16T00:00:00Z".to_owned(),
                relative_offset_ms: 0,
            },
        }],
    })
}

/// Starts a replay harness over the scenario's cassette in `mode`.
fn start_replay_harness(
    replay_world: &ReplayWorld,
    mode: StreamReplayMode,
) -> Result<(), Box<dyn Error>> {
    replay_world.ensure_runtime()?;
    let path: Utf8PathBuf = replay_world
        .cassette_path
        .with_ref(Clone::clone)
        .ok_or_else(|| std::io::Error::other("cassette path must be set"))?;
    let mut cfg: HarnessConfig = make_replay_config(&path)?;
    cfg.replay.stream_mode = mode;
    let harness = replay_world
        .runtime
        .with_ref(|runtime| runtime.block_on(start_harness(cfg)))
        .ok_or_else(|| std::io::Error::other("runtime must be set"))??;
    replay_world.replay_harness.set(harness);
    Ok(())
}

/// Sends the streaming request to the running replay harness.
fn send_to_replay_harness(
    replay_world: &ReplayWorld,
    response_slot: &rstest_bdd::Slot<ClientResponse>,
) -> Result<(), Box<dyn Error>> {
    let addr = replay_world
        .replay_harness
        .with_ref(|harness: &RunningHarness| harness.addr)
        .ok_or_else(|| std::io::Error::other("replay harness must be running"))?;
    let response = replay_world
        .runtime
        .with_ref(|runtime| send_request(runtime, addr, STREAMING_REQUEST, &[]))
        .ok_or_else(|| std::io::Error::other("runtime must be set"))??;
    response_slot.set(response);
    Ok(())
}

/// Returns the first replayed response.
fn replay_response(replay_world: &ReplayWorld) -> Result<ClientResponse, Box<dyn Error>> {
    replay_world
        .replay_response
        .with_ref(Clone::clone)
        .ok_or_else(|| std::io::Error::other("replay response must be stored").into())
}

/// Returns both replayed responses, in request order.
fn both_responses(replay_world: &ReplayWorld) -> Result<Vec<ClientResponse>, Box<dyn Error>> {
    let first = replay_response(replay_world)?;
    let second = replay_world
        .replay_response_after_rejection
        .with_ref(Clone::clone)
        .ok_or_else(|| std::io::Error::other("second replay response must be stored"))?;
    Ok(vec![first, second])
}

/// Compares two values, reporting the field on mismatch.
fn check_equal<T: PartialEq + std::fmt::Debug>(
    actual: &T,
    expected: &T,
    field: &str,
) -> Result<(), Box<dyn Error>> {
    if actual == expected {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("{field}: expected {expected:?}, got {actual:?}")).into())
    }
}

/// Returns the CRLF transcript's three events.
fn crlf_events() -> Vec<StreamEvent> {
    vec![
        StreamEvent::Data {
            raw: "{\"id\":\"chunk-1\",\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}".to_owned(),
            parsed_json: None,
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
