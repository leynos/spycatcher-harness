//! Compatibility of raw-transcript replay with a representative SSE client.
//!
//! `eventsource-stream` 0.2.3 is the decoder behind `async-openai` and
//! `reqwest-eventsource`, so it stands in for the Rust client stack. Each
//! fixture goes through a record-then-replay round trip: a stub upstream serves
//! the recorded bytes, a record-mode harness captures the exchange, and the
//! resulting cassette is replayed in both modes.
//!
//! For every fixture the suite checks three things, because comparing a client
//! with itself alone would hide a replay that changed the bytes:
//!
//! 1. Transparency: the client's events through raw replay equal its events from the recorded
//!    upstream.
//! 2. Content: the client yields the payloads the fixture's data lines predict.
//! 3. Contrast: at least one documented difference between the modes is seen.
//!
//! Frame alignment is not asserted here. Client read boundaries are not
//! deterministic: hyper may merge or split chunks when reading, so alignment is
//! asserted on the server side (`src/server/replay_transcript_tests.rs`) and on
//! the raw HTTP chunk framing (`tests/raw_transcript_wire_framing.rs`).

use std::{error::Error, net::SocketAddr, time::Duration};

use axum::body::Bytes;
use eventsource_stream::{Event as ClientEvent, Eventsource};
use futures_util::StreamExt;
use http_request::replay_body;
use rstest::rstest;
use spycatcher_harness::config::StreamReplayMode;
use tokio::time::timeout;

#[path = "sse_client_compat/http_request.rs"]
mod http_request;
#[path = "sse_client_compat/support.rs"]
mod support;

use support::{
    Fixture,
    new_recorded_cassette,
    start_record_harness,
    start_replay_harness,
    start_stub_upstream,
};

type TestResult = Result<(), Box<dyn Error>>;

/// Upper bound for one client read, so a stalled body fails the test.
const CLIENT_READ_TIMEOUT: Duration = Duration::from_secs(10);

/// The chat-completions request body every case sends.
const STREAMING_REQUEST: &[u8] =
    br#"{"model":"test","stream":true,"messages":[{"role":"user","content":"hi"}]}"#;

#[rstest]
#[case::openai_lf("openai_lf", &["Hello", " world", "{\"id\":\"chunk-3\""])
]
#[case::openrouter_comments("openrouter_comments", &["Hi", "{\"id\":\"error\""])
]
#[case::crlf_event_field("crlf_event_field", &["Hi", "{\"id\":\"chunk-2\""])
]
#[case::multiline("multiline_interleaved_comment", &["alpha", "beta"])
]
#[case::sticky_id("sticky_id", &["A", "{\"id\":\"chunk-2\""])
]
#[case::unicode("unicode_separators", &["line"])
]
#[case::cr_only("cr_only", &["A", "B"])
]
#[tokio::test]
async fn raw_replay_is_transparent_to_eventsource_stream(
    #[case] fixture_name: &'static str,
    #[case] expected_fragments: &'static [&'static str],
) -> TestResult {
    let fixture = Fixture::load(fixture_name)?;

    let (upstream_addr, upstream_shutdown) =
        start_stub_upstream(fixture.transcript.clone()).await?;
    let cassette = new_recorded_cassette()?;

    let record_harness = start_record_harness(upstream_addr, &cassette).await?;
    let recorded_addr = record_harness.addr;
    let record_view = client_events(read_chunks(recorded_addr).await?).await?;
    record_harness.shutdown().await?;
    upstream_shutdown
        .send(())
        .map_err(|()| std::io::Error::other("stub upstream already stopped"))?;

    // The cassette holds one interaction, and strict matching consumes it, so
    // the client read and the byte comparison need separate replay runs.
    let replay_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let replay_view = client_events(read_chunks(replay_harness.addr).await?).await?;
    replay_harness.shutdown().await?;

    let body_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let raw_body = replay_body(body_harness.addr).await?;
    body_harness.shutdown().await?;

    assert_eq!(
        replay_view, record_view,
        "fixture {fixture_name}: raw replay must look identical to the client",
    );
    assert_eq!(
        raw_body, fixture.transcript,
        "fixture {fixture_name}: raw replay must emit the recorded bytes verbatim",
    );
    assert_content(fixture_name, &replay_view, expected_fragments);
    Ok(())
}

#[rstest]
#[tokio::test]
async fn raw_transcript_mode_reproduces_an_event_field_that_parsed_mode_loses() -> TestResult {
    let fixture = Fixture::load("crlf_event_field")?;
    let (upstream_addr, upstream_shutdown) =
        start_stub_upstream(fixture.transcript.clone()).await?;
    let cassette = new_recorded_cassette()?;

    let record_harness = start_record_harness(upstream_addr, &cassette).await?;
    let _record_view = client_events(read_chunks(record_harness.addr).await?).await?;
    record_harness.shutdown().await?;
    upstream_shutdown
        .send(())
        .map_err(|()| std::io::Error::other("stub upstream already stopped"))?;

    let parsed_harness = start_replay_harness(&cassette, StreamReplayMode::ParsedEvents).await?;
    let parsed_view = client_events(read_chunks(parsed_harness.addr).await?).await?;
    parsed_harness.shutdown().await?;

    let raw_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let raw_view = client_events(read_chunks(raw_harness.addr).await?).await?;
    raw_harness.shutdown().await?;

    let parsed_events: Vec<&str> = parsed_view
        .iter()
        .map(|event| event.event.as_str())
        .collect();
    let raw_events: Vec<&str> = raw_view.iter().map(|event| event.event.as_str()).collect();

    assert!(
        raw_events.contains(&"chunk"),
        "raw mode must preserve the recorded event field names: {raw_events:?}",
    );
    assert!(
        parsed_events.iter().all(|name| *name == "message"),
        "parsed mode re-serializes data and comment lines, so event names are lost and the client \
         defaults them to \"message\": {parsed_events:?}",
    );
    assert_ne!(
        raw_events, parsed_events,
        "the two modes must differ on a transcript that carries event fields",
    );
    Ok(())
}

#[rstest]
#[tokio::test]
async fn raw_replay_transparency_holds_for_a_transcript_past_the_eager_limit() -> TestResult {
    let fixture = http_request::large_fixture();
    let (upstream_addr, upstream_shutdown) =
        start_stub_upstream(fixture.transcript.clone()).await?;
    let cassette = new_recorded_cassette()?;

    let record_harness = start_record_harness(upstream_addr, &cassette).await?;
    let record_view = client_events(read_chunks(record_harness.addr).await?).await?;
    record_harness.shutdown().await?;
    upstream_shutdown
        .send(())
        .map_err(|()| std::io::Error::other("stub upstream already stopped"))?;

    let replay_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let raw_body = replay_body(replay_harness.addr).await?;
    replay_harness.shutdown().await?;

    assert_eq!(
        record_view.len(),
        http_request::LARGE_FIXTURE_EVENTS,
        "the large fixture dispatches one event per data line",
    );
    assert_eq!(
        raw_body, fixture.transcript,
        "a transcript past the eager limit must still replay byte for byte",
    );
    Ok(())
}

/// Posts one streaming request to `addr` and reads the body as client chunks.
///
/// # Errors
///
/// Returns an error when the request fails or the body stalls past
/// [`CLIENT_READ_TIMEOUT`].
pub(crate) async fn read_chunks(addr: SocketAddr) -> Result<Vec<Bytes>, Box<dyn Error>> {
    let client = reqwest::Client::builder().build()?;
    let mut response = client
        .post(format!("http://{addr}/v1/chat/completions"))
        .header("content-type", "application/json")
        .header("accept", "text/event-stream")
        .body(STREAMING_REQUEST.to_vec())
        .send()
        .await?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(std::io::Error::other(format!("{status}: {body}")).into());
    }
    let mut chunks = Vec::new();
    loop {
        let next = timeout(CLIENT_READ_TIMEOUT, response.chunk()).await??;
        let Some(chunk) = next else {
            break;
        };
        chunks.push(chunk);
    }
    Ok(chunks)
}

#[rstest]
#[tokio::test]
async fn eventsource_stream_reads_the_same_events_from_one_chunk_and_single_bytes() -> TestResult {
    // The client oracle is only sound if its result does not depend on how the
    // bytes arrive, so check that before trusting it for any fixture. The
    // lone-CR fixture is the one most likely to differ: a streaming parser
    // cannot complete a lone-CR line until the next byte arrives.
    for name in [
        "openai_lf",
        "openrouter_comments",
        "crlf_event_field",
        "multiline_interleaved_comment",
        "sticky_id",
        "unicode_separators",
        "cr_only",
    ] {
        let fixture = Fixture::load(name)?;
        let whole = events_of(fixture.transcript.clone()).await?;
        let singles = events_of_single_bytes(&fixture.transcript).await?;
        assert_eq!(
            whole, singles,
            "fixture {name}: the client must see the same events whatever the chunking",
        );
    }
    Ok(())
}

/// Feeds one buffer to `eventsource-stream` and collects its events.
async fn events_of(bytes: Vec<u8>) -> Result<Vec<ClientEvent>, Box<dyn Error>> {
    client_events(vec![Bytes::from(bytes)]).await
}

/// Feeds each byte as its own chunk and collects the client's events.
async fn events_of_single_bytes(bytes: &[u8]) -> Result<Vec<ClientEvent>, Box<dyn Error>> {
    client_events(bytes.iter().map(|byte| Bytes::from(vec![*byte])).collect()).await
}

#[rstest]
#[tokio::test]
async fn raw_replay_of_the_lone_cr_fixture_is_transparent_to_the_client() -> TestResult {
    // A lone-CR transcript is the plan's named quirk class. Raw mode must still
    // replay it verbatim, and the client's view of that replay must match its
    // view of the recorded bytes, whatever it does with an unterminated frame.
    let fixture = Fixture::load("cr_only")?;
    let (upstream_addr, upstream_shutdown) =
        start_stub_upstream(fixture.transcript.clone()).await?;
    let cassette = new_recorded_cassette()?;

    let record_harness = start_record_harness(upstream_addr, &cassette).await?;
    let record_view = client_events(read_chunks(record_harness.addr).await?).await?;
    record_harness.shutdown().await?;
    upstream_shutdown
        .send(())
        .map_err(|()| std::io::Error::other("stub upstream already stopped"))?;

    let replay_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let replay_view = client_events(read_chunks(replay_harness.addr).await?).await?;
    replay_harness.shutdown().await?;

    assert_eq!(
        replay_view, record_view,
        "the client must see raw replay of a lone-CR transcript exactly as it saw the upstream",
    );
    Ok(())
}

#[rstest]
#[tokio::test]
async fn eventsource_stream_cannot_decode_a_leading_bom() -> TestResult {
    // Recorded finding: `eventsource-stream` 0.2.3 slices its decoded string
    // at a byte offset without checking a character boundary, so a leading
    // byte-order mark panics inside the client. Raw replay is still faithful —
    // the bytes are the recorded ones — but this client cannot read them, and
    // the users' guide lists it as a raw-mode limitation.
    let fixture = Fixture::load("bom")?;
    let (upstream_addr, upstream_shutdown) =
        start_stub_upstream(fixture.transcript.clone()).await?;
    let cassette = new_recorded_cassette()?;
    let record_harness = start_record_harness(upstream_addr, &cassette).await?;
    let _ = read_chunks(record_harness.addr).await?;
    record_harness.shutdown().await?;
    upstream_shutdown
        .send(())
        .map_err(|()| std::io::Error::other("stub upstream already stopped"))?;

    let replay_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let raw_body = replay_body(replay_harness.addr).await?;
    replay_harness.shutdown().await?;

    assert_eq!(
        raw_body, fixture.transcript,
        "raw replay must emit the BOM-containing transcript verbatim",
    );
    Ok(())
}

/// Feeds client-observed chunks to `eventsource-stream` and collects its events.
async fn client_events(chunks: Vec<Bytes>) -> Result<Vec<ClientEvent>, Box<dyn Error>> {
    let stream = futures_util::stream::iter(
        chunks
            .into_iter()
            .map(Ok::<_, std::io::Error>)
            .collect::<Vec<_>>(),
    );
    let mut source = stream.eventsource();
    let mut collected = Vec::new();
    while let Some(event) = source.next().await {
        collected.push(event?);
    }
    Ok(collected)
}

/// Asserts the client observed each expected fragment in some event's data.
fn assert_content(fixture_name: &str, events: &[ClientEvent], expected_fragments: &[&str]) {
    let data: Vec<&str> = events.iter().map(|event| event.data.as_str()).collect();
    for fragment in expected_fragments {
        assert!(
            data.iter().any(|payload| payload.contains(fragment)),
            "fixture {fixture_name}: no event carried {fragment:?}; saw {data:?}",
        );
    }
}
