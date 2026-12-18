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

#[path = "sse_client_compat/support.rs"]
mod support;

#[path = "sse_python_client/child_process.rs"]
mod child_process;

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
#[case::sticky_id("sticky_id")]
#[case::cr_only("cr_only")]
#[case::unicode_separators("unicode_separators")]
#[case::bom("bom")]
#[case::content_without_done("content_without_done")]
#[case::done_without_content("done_without_content")]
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

    // A fresh harness starts a fresh match engine, so the cassette's single
    // interaction is available again for the parsed-mode comparison.
    let parsed_harness = start_replay_harness(&cassette, StreamReplayMode::ParsedEvents).await?;
    let parsed_result = run_python_sdk(parsed_harness.addr).await?;
    parsed_harness.shutdown().await?;

    assert_eq!(
        replay_result, record_result,
        "fixture {fixture_name}: the SDK must observe raw replay exactly as it observed the \
         recorded upstream",
    );
    assert_sdk_content(fixture_name, &replay_result);
    assert_parsed_mode_view(fixture_name, &replay_result, &parsed_result);
    Ok(())
}

/// Asserts the parsed-mode view the fixture is documented to produce.
///
/// Canonical re-serialization ends lines with LF instead of replaying the
/// recorded CR or CRLF, writes `data:` with one space, and drops `event:` and
/// `id:` fields. The SDK's decoder ignores all three differences: it splits on
/// any line ending, strips one optional space, and reads neither `event:` nor
/// `id:`. It ignores comments too, and a multi-line event is delivered joined
/// by LF in both modes, because the recorder's event model already stores one
/// event per blank line and re-serialization splits it back into the same data
/// lines. The parsed view therefore equals the raw view for every fixture
/// except `sticky_id`, which is the Python client's client-visible mode
/// contrast: raw mode keeps the `id:` line, so the SDK retains it and turns the
/// blank line after the comment into an empty-data event that fails JSON
/// decoding; parsed mode drops `id:`, so that same blank line carries no state
/// and the stream yields its content and sentinel.
fn assert_parsed_mode_view(
    fixture_name: &str,
    raw_result: &serde_json::Value,
    parsed_result: &serde_json::Value,
) {
    if fixture_name == "sticky_id" {
        let expected = serde_json::json!({
            "chunks": ["A"],
            "done": true,
            "error": null,
            "error_detail": null,
        });
        assert_eq!(
            parsed_result, &expected,
            "fixture {fixture_name}: parsed mode drops `id:`, so the SDK completes with content",
        );
        assert_ne!(
            parsed_result, raw_result,
            "fixture {fixture_name}: raw mode must keep the sticky-id failure the parsed mode \
             loses",
        );
        return;
    }
    assert_eq!(
        parsed_result, raw_result,
        "fixture {fixture_name}: canonical re-serialization must not change what the SDK observes",
    );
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
    let Some(done) = result.get("done").and_then(serde_json::Value::as_bool) else {
        return Some("the SDK result has no `done` flag".to_owned());
    };

    let (expected_chunks, expected_error, expected_done): (&[&str], Option<&str>, bool) =
        match fixture_name {
            // Clean streams: the SDK yields the deltas, sees `[DONE]`, completes.
            "openai_lf" => (&["Hello", " world"], None, true),
            "crlf_event_field" => (&["Hi"], None, true),
            // CR-only endings carry the same events; the SDK's line decoder
            // splits on a lone CR, so content and the sentinel both arrive.
            "cr_only" => (&["A", "B"], None, true),
            // U+2028 and U+0085 are ordinary characters inside a JSON string,
            // so the SDK yields the delta unchanged.
            "unicode_separators" => (&["line\u{2028}sep and \u{85}next"], None, true),
            // A mid-stream error chunk makes the SDK raise before `[DONE]`.
            "openrouter_comments" => (&[], Some("APIError"), false),
            // Two data lines in one event are not valid JSON, so the SDK raises.
            // A sticky `id:` likewise makes the blank line after a comment
            // dispatch an event with empty data, which is invalid JSON too. The
            // script records chunks only when iteration completes, so both
            // failing runs report no chunks.
            "multiline_interleaved_comment" | "sticky_id" => (&[], Some("JSONDecodeError"), false),
            // The BOM makes the first line's field name `\u{feff}data`, which
            // the SDK ignores as unknown, so no content arrives; a sentinel-only
            // transcript likewise carries no content. Both still yield `[DONE]`,
            // so the sentinel is observed without any delta.
            "bom" | "done_without_content" => (&[], None, true),
            // Content can arrive without a sentinel, which is why the two
            // halves are observed separately: replay that drops only `[DONE]`
            // is then visible.
            "content_without_done" => (&["no sentinel"], None, false),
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
    if done != expected_done {
        return Some(format!(
            "expected [DONE] receipt {expected_done}, observed {done}"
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

    let output = child_process::run_with_deadline(command, PYTHON_TIMEOUT).await?;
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
