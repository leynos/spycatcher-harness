//! `OpenAI` Python SDK compatibility check for raw-transcript replay.
//!
//! This suite runs the official SDK through a record-then-replay round trip
//! (D13). For each fixture it starts a stub upstream serving the recorded
//! bytes, a record-mode harness pointed at that stub, and then runs the SDK
//! through the recording harness. The resulting cassette therefore holds
//! exactly the request the pinned SDK sends. It then replays that cassette in
//! raw mode and runs the SDK again; the two observations must match.
//!
//! The suite needs `uv` and, on first run, network access to fetch the SDK. It
//! is `#[ignore]`d so `make test` stays offline and fast; `make test-sse-clients`
//! runs it, and CI invokes that target separately.

use std::{
    error::Error,
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

use rstest::rstest;
use spycatcher_harness::config::StreamReplayMode;
use tokio::time::timeout;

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

/// Wall-clock budget for one Python SDK invocation.
const PYTHON_TIMEOUT: Duration = Duration::from_secs(60);

#[rstest]
#[case::openai_lf("openai_lf")]
#[case::openrouter_comments("openrouter_comments")]
#[case::crlf_event_field("crlf_event_field")]
#[case::multiline("multiline_interleaved_comment")]
#[case::bom("bom")]
#[case::large("large")]
#[ignore = "needs uv and network; run by make test-sse-clients"]
#[tokio::test]
async fn openai_python_sdk_is_transparent_to_raw_replay(
    #[case] fixture_name: &'static str,
) -> TestResult {
    let fixture = if fixture_name == "large" {
        Fixture::large()
    } else {
        Fixture::load(fixture_name)?
    };
    let (upstream_addr, upstream_shutdown) =
        start_stub_upstream(fixture.transcript.clone()).await?;
    let cassette = new_recorded_cassette()?;

    let record_harness = start_record_harness(upstream_addr, &cassette).await?;
    let record_result = run_python_sdk(record_harness.addr).await?;
    record_harness.shutdown().await?;
    upstream_shutdown
        .send(())
        .map_err(|()| std::io::Error::other("stub upstream already stopped"))?;

    let body_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let replay_addr = body_harness.addr;
    // Precondition: raw replay emits the recorded bytes before the SDK reads
    // them, so a difference here is a harness fault rather than an SDK quirk.
    let replay_body = support::replay_body(replay_addr).await?;
    body_harness.shutdown().await?;
    assert_eq!(
        replay_body, fixture.transcript,
        "fixture {fixture_name}: raw replay must emit the recorded bytes verbatim",
    );

    let replay_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let replay_result = run_python_sdk(replay_harness.addr).await?;
    replay_harness.shutdown().await?;

    assert_eq!(
        replay_result, record_result,
        "fixture {fixture_name}: the SDK must observe raw replay exactly as it observed the \
         recorded upstream",
    );
    Ok(())
}

/// Runs the `OpenAI` Python SDK once against `addr` and returns its JSON output.
async fn run_python_sdk(addr: std::net::SocketAddr) -> Result<serde_json::Value, Box<dyn Error>> {
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sse_clients/openai_python_stream.py");
    let output_file = tempfile::NamedTempFile::new()?;
    let output_path = output_file.path().to_path_buf();
    let mut command = Command::new("uv");
    command
        .arg("run")
        .arg("--quiet")
        .arg("--script")
        .arg(&script)
        .arg("--base-url")
        .arg(format!("http://{addr}/v1"))
        .arg("--output")
        .arg(&output_path)
        .env("UV_CACHE_DIR", ".uv-cache")
        .env("UV_TOOL_DIR", ".uv-tools")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    // `tokio`'s `process` feature is deliberately not enabled, so the child
    // runs on the blocking pool. The SDK bounds its own request; this outer
    // bound keeps a wedged dependency download from stalling the CI job.
    let joined = tokio::task::spawn_blocking(move || command.output());
    let output = match timeout(PYTHON_TIMEOUT, joined).await {
        Ok(result) => result??,
        Err(_) => {
            return Err(std::io::Error::other(format!(
                "the OpenAI SDK script exceeded {PYTHON_TIMEOUT:?}"
            ))
            .into());
        }
    };
    if !output.status.success() {
        return Err(std::io::Error::other(format!(
            "the OpenAI SDK script failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr),
        ))
        .into());
    }
    let contents = std::fs::read(&output_path)?;
    Ok(serde_json::from_slice(&contents)?)
}
