//! Wire-level evidence that raw replay writes one HTTP chunk per SSE frame.
//!
//! Server-side frame tests prove the body yields the kernel's frames; client
//! tests prove a real decoder is transparent. Neither shows what the socket
//! carried, because a client library is free to merge or split chunks when it
//! reads. This suite speaks HTTP/1.1 over a `TcpStream`, decodes the chunked
//! transfer encoding itself, and compares the chunk payloads with expected
//! frames written out by hand.
//!
//! The expected offsets are literal byte counts, not values the kernel
//! computed: a test that asked the kernel where the boundaries were could not
//! detect a wrong kernel.

use std::{error::Error, net::SocketAddr};

use rstest::rstest;
use spycatcher_harness::config::StreamReplayMode;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::{Duration, timeout},
};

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

/// The chat-completions request body every case sends.
const STREAMING_REQUEST: &[u8] =
    br#"{"model":"test","stream":true,"messages":[{"role":"user","content":"hi"}]}"#;

type TestResult = Result<(), Box<dyn Error>>;

/// A fixture paired with the literal chunk payloads raw replay must write.
struct WireCase {
    /// Fixture file stem.
    fixture: &'static str,
    /// Expected chunk payloads, written out by hand.
    expected: Vec<&'static [u8]>,
}

#[rstest]
#[case::crlf_event_field(WireCase {
    fixture: "crlf_event_field",
    expected: vec![
        b"event: chunk\r\ndata:{\"id\":\"chunk-1\",\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\r\n\r\n",
        b"event: chunk\r\ndata:{\"id\":\"chunk-2\",\"choices\":[]}\r\n\r\n",
        b"event: done\r\ndata: [DONE]\r\n\r\n",
    ],
})]
#[case::multiline_interleaved_comment(WireCase {
    fixture: "multiline_interleaved_comment",
    expected: vec![
        b"data: {\"id\":\"chunk-1\",\"choices\":[{\"delta\":{\"content\":\"alpha\"}}]}\ndata: {\"id\":\"chunk-2\",\"choices\":[{\"delta\":{\"content\":\"beta\"}}]}\n\n",
        b": OPENROUTER PROCESSING\n\n",
        b"data: {\"id\":\"chunk-3\",\"choices\":[]}\n\n",
        b"data: [DONE]\n\n",
    ],
})]
#[tokio::test]
async fn raw_replay_writes_one_http_chunk_per_sse_frame(#[case] case: WireCase) -> TestResult {
    let fixture = Fixture::load(case.fixture)?;
    let cassette = record_fixture(&fixture).await?;

    let harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let addr = harness.addr;
    let (headers, chunks) = read_chunked_response(addr).await?;
    harness.shutdown().await?;

    assert!(
        headers
            .to_ascii_lowercase()
            .contains("transfer-encoding: chunked"),
        "raw replay must use chunked transfer encoding: {headers}",
    );
    assert_eq!(
        chunks.len(),
        case.expected.len(),
        "fixture {}: raw replay must write one HTTP chunk per SSE dispatch: {:?}",
        case.fixture,
        chunks
            .iter()
            .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
            .collect::<Vec<_>>(),
    );
    for (index, (actual, expected)) in chunks.iter().zip(&case.expected).enumerate() {
        assert_eq!(
            actual, expected,
            "fixture {}: chunk {index} must equal the handwritten frame",
            case.fixture,
        );
    }
    Ok(())
}

#[rstest]
#[tokio::test]
async fn raw_replay_writes_one_chunk_per_frame_past_the_eager_limit() -> TestResult {
    // The generated large fixture exercises the same wire path at a size the
    // parsed-mode eager body would otherwise take, proving raw mode still
    // frames per dispatch rather than buffering.
    let fixture = http_request::large_fixture();
    let cassette = record_fixture(&fixture).await?;

    let harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let (headers, chunks) = read_chunked_response(harness.addr).await?;
    harness.shutdown().await?;

    assert!(
        headers
            .to_ascii_lowercase()
            .contains("transfer-encoding: chunked"),
        "raw replay must use chunked transfer encoding: {headers}",
    );
    assert_eq!(
        chunks.len(),
        1_500,
        "the large fixture must produce one chunk per dispatch point",
    );
    let concatenated: Vec<u8> = chunks.into_iter().flatten().collect();
    assert_eq!(
        concatenated, fixture.transcript,
        "the chunk payloads must concatenate to the recorded transcript",
    );
    Ok(())
}

/// Records `fixture` through a stub upstream and returns the cassette.
async fn record_fixture(fixture: &Fixture) -> Result<support::RecordedCassette, Box<dyn Error>> {
    let (upstream_addr, upstream_shutdown) =
        start_stub_upstream(fixture.transcript.clone()).await?;
    let cassette = new_recorded_cassette()?;
    let record_harness = start_record_harness(upstream_addr, &cassette).await?;
    let _ = http_request::replay_body(record_harness.addr).await?;
    record_harness.shutdown().await?;
    upstream_shutdown
        .send(())
        .map_err(|()| std::io::Error::other("stub upstream already stopped"))?;
    Ok(cassette)
}

/// Sends a raw HTTP/1.1 request and decodes the chunked body.
///
/// Returns the response headers and the chunk payloads in arrival order.
async fn read_chunked_response(addr: SocketAddr) -> Result<(String, Vec<Vec<u8>>), Box<dyn Error>> {
    let mut stream = TcpStream::connect(addr).await?;
    let request = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: {addr}\r\nContent-Type: \
         application/json\r\nAccept: text/event-stream\r\nContent-Length: {}\r\nConnection: \
         close\r\n\r\n",
        STREAMING_REQUEST.len(),
    );
    stream.write_all(request.as_bytes()).await?;
    stream.write_all(STREAMING_REQUEST).await?;
    stream.flush().await?;

    let mut raw = Vec::new();
    timeout(Duration::from_secs(10), stream.read_to_end(&mut raw)).await??;

    let header_end = find(&raw, b"\r\n\r\n").ok_or("response is missing its header terminator")?;
    let headers = String::from_utf8_lossy(raw.get(..header_end).unwrap_or_default()).into_owned();
    let body = raw.get(header_end + 4..).unwrap_or_default();
    let chunks = decode_chunked(body)?;
    Ok((headers, chunks))
}

/// Decodes an HTTP/1.1 chunked body into its chunk payloads.
fn decode_chunked(body: &[u8]) -> Result<Vec<Vec<u8>>, Box<dyn Error>> {
    let mut chunks = Vec::new();
    let mut cursor = 0;
    loop {
        let line_end = find(body.get(cursor..).unwrap_or_default(), b"\r\n")
            .ok_or("chunk size line is missing its terminator")?
            + cursor;
        let size_line =
            String::from_utf8_lossy(body.get(cursor..line_end).unwrap_or_default()).into_owned();
        let size = usize::from_str_radix(size_line.trim(), 16)?;
        cursor = line_end + 2;
        if size == 0 {
            return Ok(chunks);
        }
        let payload_end = cursor + size;
        let payload = body
            .get(cursor..payload_end)
            .ok_or("chunk payload is truncated")?;
        chunks.push(payload.to_vec());
        cursor = payload_end + 2;
    }
}

/// Returns the first offset of `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
