//! HTTP request helpers shared by the client suites that read a replay body.
//!
//! Only `sse_client_compat` and `raw_transcript_wire_framing` send a request
//! and read the whole body; the Python suite lets the SDK send its own. Keeping
//! these helpers separate stops that suite compiling code it cannot use.

use std::{error::Error, net::SocketAddr, time::Duration};

use tokio::time::timeout;

use crate::support::Fixture;

/// Upper bound for one client read, so a stalled body fails the test.
const CLIENT_READ_TIMEOUT: Duration = Duration::from_secs(10);

/// The production eager-body limit, mirrored because it is crate-private.
///
/// `src/server/replay_stream.rs` owns the real constant. The large fixture has
/// to cross it for these cases to exercise the streaming path at all, so the
/// mirror is asserted against the fixture rather than trusted silently; if the
/// production limit moves, the fixture assertion is what fails.
const EAGER_STREAM_LIMIT_BYTES: usize = 64 * 1024;

/// The chat-completions request body every case sends.
const STREAMING_REQUEST: &[u8] =
    br#"{"model":"test","stream":true,"messages":[{"role":"user","content":"hi"}]}"#;

/// Number of generated events in the large fixture.
///
/// Each event is about 23 bytes, so this count keeps the transcript well past
/// the 64 KiB eager limit; the unit test asserts that rather than trusting the
/// arithmetic to survive an edit to the payload shape.
pub(crate) const LARGE_FIXTURE_EVENTS: usize = 3_500;

/// Posts one streaming request to `addr` and returns the whole body.
///
/// # Errors
///
/// Returns an error when the request fails.
pub(crate) async fn replay_body(addr: SocketAddr) -> Result<Vec<u8>, Box<dyn Error>> {
    let client = reqwest::Client::builder().build()?;
    let response = client
        .post(format!("http://{addr}/v1/chat/completions"))
        .header("content-type", "application/json")
        .header("accept", "text/event-stream")
        .body(STREAMING_REQUEST.to_vec())
        .send()
        .await?;
    let body = timeout(CLIENT_READ_TIMEOUT, response.error_for_status()?.bytes()).await??;
    Ok(body.to_vec())
}

/// Builds the generated large fixture, which exceeds the eager body limit.
///
/// It lives here rather than on `Fixture` because the Python SDK suite, which
/// also uses `Fixture`, has no case that reads the body directly and so would
/// compile an unused method.
pub(crate) fn large_fixture() -> Fixture {
    let mut transcript = Vec::with_capacity(70 * 1024);
    for index in 0..LARGE_FIXTURE_EVENTS {
        transcript.extend_from_slice(format!("data: {{\"index\":{index}}}\n\n").as_bytes());
    }
    assert!(
        transcript.len() > EAGER_STREAM_LIMIT_BYTES,
        "the large fixture must exceed the eager limit: {} bytes is not above {}",
        transcript.len(),
        EAGER_STREAM_LIMIT_BYTES,
    );
    Fixture { transcript }
}
