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

use cap_std::{ambient_authority, fs_utf8::Dir};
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
#[ignore = "needs uv and network; run by make test-sse-clients"]
#[tokio::test]
async fn openai_python_sdk_is_transparent_to_raw_replay(
    #[case] fixture_name: &'static str,
) -> TestResult {
    let fixture = Fixture::load(fixture_name)?;
    let (upstream_addr, upstream_shutdown) =
        start_stub_upstream(fixture.transcript.clone()).await?;
    let cassette = new_recorded_cassette()?;

    let record_harness = start_record_harness(upstream_addr, &cassette).await?;
    let record_result = run_python_sdk(record_harness.addr).await?;
    record_harness.shutdown().await?;
    upstream_shutdown
        .send(())
        .map_err(|()| std::io::Error::other("stub upstream already stopped"))?;

    // The cassette holds one interaction, and the SDK's request consumes it,
    // so the transparency comparison is the whole check here. The byte-for-byte
    // assertion, and the transcript past the eager limit, live in
    // `sse_client_compat`, which starts a fresh harness for each read.
    let replay_harness = start_replay_harness(&cassette, StreamReplayMode::RawTranscript).await?;
    let replay_result = run_python_sdk(replay_harness.addr).await?;
    replay_harness.shutdown().await?;

    assert_eq!(
        replay_result, record_result,
        "fixture {fixture_name}: the SDK must observe raw replay exactly as it observed the \
         recorded upstream",
    );
    assert_sdk_content(fixture_name, &replay_result);
    Ok(())
}

/// Asserts the SDK produced a coherent, named outcome for this fixture.
///
/// Equality between the two runs alone would pass if the SDK produced nothing
/// in both, so name what each fixture must produce. The synthetic fixtures are
/// not schema-complete `OpenAI` chunks, so the SDK either yields content from
/// the lines it can parse or raises a named exception; either way the outcome
/// must be the same through raw replay, and it must not be silent success with
/// no content and no error.
fn assert_sdk_content(fixture_name: &str, result: &serde_json::Value) {
    assert_eq!(
        sdk_content_problem(fixture_name, result),
        None,
        "fixture {fixture_name}: the SDK outcome must match the recorded expectation",
    );
}

/// Names how `result` differs from this fixture's recorded expectation.
///
/// Returns `Some` with a description on any mismatch, so the assertion lives
/// in the test and this helper never panics.
fn sdk_content_problem(fixture_name: &str, result: &serde_json::Value) -> Option<String> {
    // Expectations recorded from the pinned SDK's own output, not guessed. The
    // synthetic fixtures are not schema-complete chunks, so the SDK's precise
    // reaction to each is part of the fixture's defined behaviour, and raw
    // replay must reproduce it exactly.
    let Some(chunks) = result.get("chunks").and_then(serde_json::Value::as_array) else {
        return Some("the SDK result has no chunk list".to_owned());
    };
    let observed: Vec<&str> = chunks
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    let error = result.get("error").and_then(serde_json::Value::as_str);

    let (expected_chunks, expected_error): (&[&str], Option<&str>) = match fixture_name {
        // Clean streams: the SDK yields the deltas and completes.
        "openai_lf" => (&["Hello", " world"], None),
        "crlf_event_field" => (&["Hi"], None),
        "sticky_id" => (&["A"], None),
        // A mid-stream error chunk makes the SDK raise.
        "openrouter_comments" => (&[], Some("APIError")),
        // Two data lines in one event are not valid JSON, so the SDK raises.
        "multiline_interleaved_comment" => (&[], Some("JSONDecodeError")),
        // The BOM is not valid JSON either; the SDK stops without a class.
        "bom" => (&[], None),
        other => return Some(format!("no expectations recorded for fixture {other}")),
    };

    if observed != expected_chunks {
        return Some(format!(
            "expected deltas {expected_chunks:?}, observed {observed:?}"
        ));
    }
    if error != expected_error {
        return Some(format!(
            "expected error {expected_error:?}, observed {error:?}"
        ));
    }
    None
}

/// Runs the `OpenAI` Python SDK once against `addr` and returns its JSON output.
async fn run_python_sdk(addr: std::net::SocketAddr) -> Result<serde_json::Value, Box<dyn Error>> {
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sse_clients/openai_python_stream.py");
    let output_file = tempfile::NamedTempFile::new()?;
    let output_path = output_file
        .path()
        .to_str()
        .ok_or_else(|| std::io::Error::other("temporary path should be UTF-8"))?
        .to_owned();
    // The file lives in the system temporary directory, outside the process
    // working directory, so the capability is rooted at its parent.
    let output_directory = output_file
        .path()
        .parent()
        .and_then(std::path::Path::to_str)
        .ok_or_else(|| std::io::Error::other("temporary directory should be UTF-8"))?
        .to_owned();
    let output_name = output_file
        .path()
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or_else(|| std::io::Error::other("temporary file name should be UTF-8"))?
        .to_owned();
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
    let root = Dir::open_ambient_dir(&output_directory, ambient_authority())?;
    let mut file = root.open(&output_name)?;
    let mut contents = Vec::new();
    std::io::Read::read_to_end(&mut file, &mut contents)?;
    Ok(serde_json::from_slice(&contents)?)
}
