//! Start-up tests for replay-mode state construction.
//!
//! `ReplayAppState::from_config` is where the transcript-consistency warning
//! is decided: only raw-transcript mode checks, and the check never fails
//! start-up. These tests drive that real entry point with a cassette on disk,
//! so the warning policy is observed where an operator would see it rather
//! than through the checker's own unit tests.

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::{ambient_authority, fs::Dir};
use rstest::rstest;
use serde_json::json;

use super::*;
use crate::{
    cassette::{
        Cassette,
        CassetteFormatVersion,
        CassetteReader,
        Interaction,
        InteractionMetadata,
        RecordedRequest,
        RecordedResponse,
        StreamEvent,
        StreamTiming,
        filesystem::FilesystemCassetteStore,
    },
    config::{HarnessConfig, ReplayConfig, StreamReplayMode},
    replay_consistency_log::LoggedWarnings,
    test_tracing::RecordedEvents,
};

/// Directory, relative to the crate root, that holds generated cassettes.
///
/// The capability-rooted store refuses a path outside its root, and cargo runs
/// a unit test with the crate root as its working directory, so the fixture has
/// to live under `target/` rather than a temporary directory.
const CASSETTE_DIR: &str = "target/replay-startup-tests";

/// Writes a cassette whose transcript and single event may disagree.
///
/// Passing the same payload for both makes the two representations agree;
/// passing different payloads is how an edited or truncated recording looks.
fn store_stream_cassette(transcript: &str, event_raw: &str) -> Utf8PathBuf {
    let path = Utf8PathBuf::from(format!("{CASSETTE_DIR}/{}.json", uuid::Uuid::new_v4()));
    let cassette = Cassette {
        format_version: CassetteFormatVersion::SUPPORTED,
        interactions: vec![stream_interaction(transcript, event_raw)],
    };
    let mut bytes = Vec::new();
    cassette
        .write_to(&mut bytes)
        .expect("the cassette should serialize");
    let root = Dir::open_ambient_dir(".", ambient_authority())
        .expect("the crate root should open as a capability");
    root.create_dir_all(CASSETTE_DIR)
        .expect("the cassette directory should be creatable");
    root.write(&path, &bytes)
        .expect("the cassette should be written");
    path
}

/// Opens a recorded cassette the way start-up does.
fn store(path: &Utf8Path) -> FilesystemCassetteStore {
    FilesystemCassetteStore::open_for_replay(path)
        .expect("the written cassette should open for replay")
}

/// Loads the cassette back so checks see what persistence produced.
fn contents(path: &Utf8Path) -> Cassette {
    store(path)
        .load()
        .expect("the written cassette should load")
}

/// Returns replay configuration selecting `stream_mode` for this cassette.
fn replay_config_for(path: &Utf8Path, stream_mode: StreamReplayMode) -> HarnessConfig {
    HarnessConfig {
        cassette_name: path
            .file_stem()
            .expect("the cassette path should have a file stem")
            .to_owned(),
        cassette_dir: path
            .parent()
            .expect("the cassette should have a parent directory")
            .to_owned(),
        replay: ReplayConfig {
            stream_mode,
            ..ReplayConfig::default()
        },
        ..HarnessConfig::default()
    }
}

/// Builds one stream interaction with a transcript and one recorded event.
///
/// The event's parsed JSON is derived from its raw payload, as the recording
/// parser derives it, so passing the transcript's own payload as `event_raw`
/// produces a consistent interaction and any other payload produces an edit.
fn stream_interaction(transcript: &str, event_raw: &str) -> Interaction {
    Interaction {
        request: RecordedRequest {
            method: "POST".to_owned(),
            path: "/v1/chat/completions".to_owned(),
            query: String::new(),
            headers: Vec::new(),
            body: br#"{"model":"gpt-test"}"#.to_vec(),
            parsed_json: Some(json!({"model": "gpt-test"})),
            canonical_request: None,
            // Start-up refuses an unhashed interaction in every mode, before
            // the consistency warning is reached, so the fixture carries one.
            stable_hash: Some("fixture-request-hash".to_owned()),
        },
        response: RecordedResponse::Stream {
            status: 200,
            headers: Vec::new(),
            events: vec![StreamEvent::Data {
                raw: event_raw.to_owned(),
                parsed_json: serde_json::from_str(event_raw).ok(),
            }],
            raw_transcript: transcript.as_bytes().to_vec(),
            timing: Some(StreamTiming {
                ttft_ms: 1,
                chunk_offsets_ms: vec![1],
            }),
        },
        metadata: InteractionMetadata {
            protocol_id: "openai.chat_completions.v1".to_owned(),
            upstream_id: "openrouter".to_owned(),
            recorded_at: "2026-03-10T00:00:00Z".to_owned(),
            relative_offset_ms: 0,
        },
    }
}

/// Prompt payload shared by the agreeing and disagreeing fixtures.
const TRANSCRIPT: &str = "data: {\"chunk\": \"a\"}\n\n";

/// Runs the start-up check for `stream_mode` and returns what it logged.
fn check(path: &Utf8Path, stream_mode: StreamReplayMode) -> LoggedWarnings {
    log_transcript_consistency(
        &contents(path),
        &replay_config_for(path, stream_mode),
        stream_mode,
    )
}

/// Asserts that `stream_mode` leaves the replay log silent for `path`.
fn assert_quiet(path: &Utf8Path, stream_mode: StreamReplayMode, because: &str) {
    assert_eq!(
        check(path, stream_mode),
        LoggedWarnings::default(),
        "{stream_mode:?} must not warn: {because}",
    );
}

#[rstest]
fn raw_mode_warns_when_the_transcript_and_events_disagree() {
    let path = store_stream_cassette(TRANSCRIPT, "{\"chunk\": \"b\"}");

    let warnings = check(&path, StreamReplayMode::RawTranscript);

    assert_eq!(
        warnings.named, 1,
        "an edited event list must produce one named warning at start-up",
    );
    assert!(
        warnings.summarised,
        "the named warning must be accompanied by a summary",
    );
}

#[rstest]
fn raw_mode_is_quiet_when_the_transcript_matches_its_events() {
    let path = store_stream_cassette(TRANSCRIPT, "{\"chunk\": \"a\"}");

    assert_quiet(
        &path,
        StreamReplayMode::RawTranscript,
        "the transcript and its events agree",
    );
}

#[rstest]
fn parsed_mode_never_checks_the_transcript() {
    let path = store_stream_cassette(TRANSCRIPT, "{\"chunk\": \"b\"}");

    assert_quiet(
        &path,
        StreamReplayMode::ParsedEvents,
        "parsed mode never reads the transcript",
    );
}

#[rstest]
fn from_config_warns_when_the_transcript_and_events_disagree() {
    let path = store_stream_cassette(TRANSCRIPT, "{\"chunk\": \"b\"}");
    let config = replay_config_for(&path, StreamReplayMode::RawTranscript);
    let recorder = RecordedEvents::default();

    let state = recorder.capture(|| ReplayAppState::from_config(&config, &store(&path)));

    assert!(
        state.is_ok(),
        "an inconsistent transcript must warn, never refuse start-up, got {:?}",
        state.err(),
    );
    assert!(
        recorder.contains("raw_transcript stream replay ignores recorded events"),
        "start-up must emit the named warning through from_config, saw {:?}",
        recorder.lines(),
    );
    assert!(
        recorder.contains("raw_transcript stream replay found inconsistent interactions"),
        "start-up must emit the summary warning through from_config, saw {:?}",
        recorder.lines(),
    );
}

#[rstest]
fn from_config_is_quiet_when_the_transcript_matches_its_events() {
    let path = store_stream_cassette(TRANSCRIPT, "{\"chunk\": \"a\"}");
    let config = replay_config_for(&path, StreamReplayMode::RawTranscript);
    let recorder = RecordedEvents::default();

    let state = recorder.capture(|| ReplayAppState::from_config(&config, &store(&path)));

    assert!(
        state.is_ok(),
        "a consistent cassette must start cleanly, got {:?}",
        state.err(),
    );
    assert!(
        recorder.lines().is_empty(),
        "a consistent cassette must not log a warning through from_config, saw {:?}",
        recorder.lines(),
    );
}
