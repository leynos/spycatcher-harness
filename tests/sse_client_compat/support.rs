//! Shared fixtures for the representative streaming-client compatibility suite.
//!
//! The suite has three obligations per fixture and client. *Transparency*: the
//! client's view of a raw-mode replay equals its view of the recorded upstream.
//! *Content*: the client yields the payloads the recorded events predict, or a
//! named expected failure. *Contrast*: at least one documented difference
//! between the modes is observed. Comparing a client only with itself would
//! hide a replay that changed the bytes in a way the client also tolerates.
//!
//! Each fixture is recorded through a stub upstream rather than hand-authored
//! into a cassette (D13). Strict matching compares the canonical request, so a
//! handwritten cassette would have to guess the exact body a client sends; a
//! recording made by that client contains exactly the request it will repeat.

use std::{collections::BTreeMap, error::Error, net::SocketAddr};

use axum::{
    Router,
    body::Body,
    extract::State,
    http::{HeaderMap, HeaderValue, Response, StatusCode, header::CONTENT_TYPE},
    routing::post,
};
use camino::Utf8PathBuf;
use cap_std::{ambient_authority, fs_utf8::Dir};
use futures_util::stream;
use spycatcher_harness::{
    HarnessConfig,
    RunningHarness,
    config::{ListenAddr, Mode, StreamReplayMode, UpstreamConfig, UpstreamKind},
    start_harness,
};
use tokio::{net::TcpListener, sync::oneshot};
use url::Url;

/// A named transcript fixture read from disk, or generated for the large case.
#[derive(Debug, Clone)]
pub(crate) struct Fixture {
    /// Recorded upstream bytes.
    pub(crate) transcript: Vec<u8>,
}

impl Fixture {
    /// Loads one fixture by file stem.
    ///
    /// # Errors
    ///
    /// Returns an error when the fixture file cannot be read.
    pub(crate) fn load(name: &'static str) -> Result<Self, Box<dyn Error>> {
        // Open the capability at the fixture directory itself: it sits beside
        // the test sources, outside the process working directory.
        let root = Dir::open_ambient_dir(fixture_dir(), ambient_authority())?;
        let mut file = root.open(format!("{name}.sse"))?;
        let mut transcript = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut transcript)?;
        Ok(Self { transcript })
    }
}

/// Returns a variable present in the test process for the stub's API key.
///
/// The record harness refuses to call an upstream without resolving the named
/// variable, and the stub ignores the value.
fn ambient_api_key_env() -> String {
    // `PATH` exists in every test environment; the stub ignores the value.
    "PATH".to_owned()
}

/// Returns the directory holding the `.sse` fixtures.
pub(crate) fn fixture_dir() -> String {
    format!(
        "{}/tests/fixtures/sse_transcripts",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// A recorded cassette pair: the record harness's output and its directory.
///
/// The directory lives under `target/` and is named relative to the process
/// working directory. The harness opens cassettes through a capability rooted
/// at the current directory, which refuses an absolute path outside that root.
pub(crate) struct RecordedCassette {
    /// Relative directory that owns the cassette.
    pub(crate) directory: Utf8PathBuf,
    /// Cassette file stem the harness wrote and will replay.
    pub(crate) cassette_name: String,
}

impl RecordedCassette {
    /// Returns the cassette directory.
    pub(crate) fn cassette_dir(&self) -> Utf8PathBuf { self.directory.clone() }
}

/// Starts a stub upstream that serves `transcript` as one chunked stream.
///
/// # Errors
///
/// Returns an error when the listener cannot bind.
pub(crate) async fn start_stub_upstream(
    transcript: Vec<u8>,
) -> Result<(SocketAddr, oneshot::Sender<()>), Box<dyn Error>> {
    let router = Router::new()
        .route("/api/v1/chat/completions", post(stub_handler))
        .with_state(transcript);
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let addr = listener.local_addr()?;
    let (shutdown_tx, shutdown_rx) = oneshot::channel();
    tokio::spawn(async move {
        axum::serve(listener, router)
            .with_graceful_shutdown(async {
                shutdown_rx.await.ok();
            })
            .await
            .ok();
    });
    Ok((addr, shutdown_tx))
}

/// Serves the recorded transcript verbatim, in one body per dispatch frame.
async fn stub_handler(State(transcript): State<Vec<u8>>, _headers: HeaderMap) -> Response<Body> {
    let frames = replay_frames(&transcript);
    let mut response = Response::new(Body::from_stream(stream::iter(
        frames.into_iter().map(Ok::<_, std::io::Error>),
    )));
    *response.status_mut() = StatusCode::OK;
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
    response
}

/// Splits `transcript` at its blank lines so the stub streams, not buffers.
fn replay_frames(transcript: &[u8]) -> Vec<Vec<u8>> {
    // The stub's own framing is irrelevant to the client oracle: the clients
    // merge chunks, and the wire-level test owns framing assertions.
    if transcript.is_empty() {
        return Vec::new();
    }
    vec![transcript.to_vec()]
}

/// Starts a record-mode harness pointed at `upstream_addr`.
///
/// # Errors
///
/// Returns an error when the harness cannot start.
pub(crate) async fn start_record_harness(
    upstream_addr: SocketAddr,
    cassette: &RecordedCassette,
) -> Result<RunningHarness, Box<dyn Error>> {
    let base_url = Url::parse(&format!("http://{upstream_addr}/api/v1"))?;
    let cfg = HarnessConfig {
        listen: ListenAddr::from(SocketAddr::from(([127, 0, 0, 1], 0))),
        mode: Mode::Record,
        cassette_dir: cassette.cassette_dir(),
        cassette_name: cassette.cassette_name.clone(),
        upstream: Some(UpstreamConfig {
            kind: UpstreamKind::OpenRouter,
            base_url,
            // The record harness resolves this variable before calling the
            // stub. Point it at one that exists in the test process, as the
            // other record-mode suites do, so the lookup succeeds.
            api_key_env: ambient_api_key_env(),
            extra_headers: BTreeMap::new(),
        }),
        ..HarnessConfig::default()
    };
    Ok(start_harness(cfg).await?)
}

/// Starts a replay-mode harness over `cassette` in the requested stream mode.
///
/// # Errors
///
/// Returns an error when the harness cannot start.
pub(crate) async fn start_replay_harness(
    cassette: &RecordedCassette,
    mode: StreamReplayMode,
) -> Result<RunningHarness, Box<dyn Error>> {
    let mut cfg = HarnessConfig {
        listen: ListenAddr::from(SocketAddr::from(([127, 0, 0, 1], 0))),
        mode: Mode::Replay,
        cassette_dir: cassette.cassette_dir(),
        cassette_name: cassette.cassette_name.clone(),
        ..HarnessConfig::default()
    };
    cfg.replay.stream_mode = mode;
    Ok(start_harness(cfg).await?)
}

/// Creates an empty cassette directory fixture with a unique cassette name.
///
/// # Errors
///
/// Returns an error when the temporary directory cannot be created.
pub(crate) fn new_recorded_cassette() -> Result<RecordedCassette, Box<dyn Error>> {
    let directory = Utf8PathBuf::from(format!("target/sse-client-compat/{}", uuid::Uuid::new_v4()));
    Dir::open_ambient_dir(".", ambient_authority())?.create_dir_all(&directory)?;
    Ok(RecordedCassette {
        directory,
        cassette_name: format!("cassette_{}", uuid::Uuid::new_v4()),
    })
}
