//! Configuration types for the Spycatcher harness.
//!
//! This module defines [`HarnessConfig`] and its constituent types.
//! All types provide sensible defaults so they can be constructed in
//! tests without specifying every field. Configuration loading via
//! `OrthoConfig` is introduced in task 1.1.2.

use std::{collections::BTreeMap, net::SocketAddr};

use camino::Utf8PathBuf;
use url::Url;

/// Top-level configuration for a harness session.
///
/// Fields correspond to the design document's `HarnessConfig` definition.
/// Use [`Default::default`] for a minimal replay-mode configuration
/// suitable for smoke tests.
///
/// # Examples
///
/// ```
/// use spycatcher_harness::HarnessConfig;
///
/// let cfg = HarnessConfig::default();
/// assert_ne!(cfg.cassette_name, "");
/// ```
#[derive(Debug, Clone)]
pub struct HarnessConfig {
    /// Address and port the harness listens on.
    pub listen: ListenAddr,
    /// Operating mode (`record`, `replay`, or `verify`).
    ///
    /// `Mode::Verify` runs cassette and configuration validation flows.
    pub mode: Mode,
    /// Localization settings.
    pub localization: LocalizationConfig,
    /// Protocol to expose.
    pub protocol: Protocol,
    /// Request matching strategy for replay.
    pub match_mode: MatchMode,
    /// Directory containing cassette files.
    pub cassette_dir: Utf8PathBuf,
    /// Name of the cassette to record to or replay from.
    pub cassette_name: String,
    /// Upstream provider configuration (required for record mode).
    pub upstream: Option<UpstreamConfig>,
    /// Header redaction rules applied before persistence.
    pub redaction: RedactionConfig,
    /// Replay output and timing controls.
    pub replay: ReplayConfig,
}

impl Default for HarnessConfig {
    fn default() -> Self {
        Self {
            listen: ListenAddr::default(),
            mode: Mode::default(),
            localization: LocalizationConfig::default(),
            protocol: Protocol::default(),
            match_mode: MatchMode::default(),
            cassette_dir: Utf8PathBuf::from("fixtures/llm"),
            cassette_name: "default".to_owned(),
            upstream: None,
            redaction: RedactionConfig::default(),
            replay: ReplayConfig::default(),
        }
    }
}

/// Listen address for the harness HTTP server.
///
/// Wraps a [`SocketAddr`] with a default of `127.0.0.1:8787`.
///
/// # Examples
///
/// ```
/// use spycatcher_harness::config::ListenAddr;
///
/// let addr = ListenAddr::default();
/// assert_eq!(addr.as_socket_addr().port(), 8787);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ListenAddr(SocketAddr);

impl ListenAddr {
    /// Returns the inner [`SocketAddr`].
    #[must_use]
    pub const fn as_socket_addr(self) -> SocketAddr { self.0 }
}

impl Default for ListenAddr {
    fn default() -> Self { Self(SocketAddr::from(([127, 0, 0, 1], 8787))) }
}

impl From<SocketAddr> for ListenAddr {
    fn from(addr: SocketAddr) -> Self { Self(addr) }
}

/// Operating mode for the harness.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Proxy to upstream and record interactions.
    Record,
    /// Serve responses from a recorded cassette.
    #[default]
    Replay,
    /// Validate cassette integrity and configuration.
    Verify,
}

/// Protocol exposed by the harness HTTP server.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Protocol {
    /// `OpenAI` chat completions-compatible endpoint.
    #[default]
    OpenAiChatCompletions,
}

/// Request matching strategy for replay mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MatchMode {
    /// Replay expects requests in recorded order; mismatches fail fast.
    #[default]
    SequentialStrict,
    /// Match by request hash, consuming the next unused interaction.
    Keyed,
}

/// Upstream provider configuration for record mode.
///
/// Required when the harness operates in [`Mode::Record`].
#[derive(Debug, Clone)]
pub struct UpstreamConfig {
    /// Provider type.
    pub kind: UpstreamKind,
    /// Base URL for the upstream API.
    pub base_url: Url,
    /// Name of the environment variable containing the API key.
    pub api_key_env: String,
    /// Additional HTTP headers sent with every upstream request.
    pub extra_headers: BTreeMap<String, String>,
}

impl Default for UpstreamConfig {
    fn default() -> Self {
        let base_url = match Url::parse("https://openrouter.ai/api/v1") {
            Ok(url) => url,
            Err(error) => panic!("hardcoded base URL is invalid: {error}"),
        };
        Self {
            kind: UpstreamKind::default(),
            base_url,
            api_key_env: "OPENROUTER_API_KEY".to_owned(),
            extra_headers: BTreeMap::new(),
        }
    }
}

/// Upstream provider type.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UpstreamKind {
    /// `OpenRouter` API.
    #[default]
    OpenRouter,
}

/// Localization settings for the harness.
#[derive(Debug, Clone)]
pub struct LocalizationConfig {
    /// Explicit locale override (e.g. `"en-GB"`).
    pub locale: Option<String>,
    /// Fallback locale when negotiation fails.
    pub fallback_locale: String,
}

impl Default for LocalizationConfig {
    fn default() -> Self {
        Self {
            locale: None,
            fallback_locale: "en-US".to_owned(),
        }
    }
}

/// Header redaction configuration applied before cassette persistence.
#[derive(Debug, Clone)]
pub struct RedactionConfig {
    /// Header names to remove from recorded interactions.
    pub drop_headers: Vec<String>,
}

impl Default for RedactionConfig {
    fn default() -> Self {
        Self {
            drop_headers: vec!["authorization".to_owned()],
        }
    }
}

/// Selects how replay emits a recorded streamed response.
///
/// The default, [`StreamReplayMode::ParsedEvents`], re-serializes the recorded
/// parsed events in one canonical form. [`StreamReplayMode::RawTranscript`]
/// replays the recorded upstream bytes verbatim, in chunks that end at SSE
/// dispatch boundaries.
///
/// # Examples
///
/// ```rust
/// use spycatcher_harness::config::StreamReplayMode;
///
/// assert_eq!(
///     StreamReplayMode::default(),
///     StreamReplayMode::ParsedEvents,
///     "the default stream replay mode must remain ParsedEvents",
/// );
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum StreamReplayMode {
    /// Re-serialize the recorded parsed events as canonical SSE frames.
    #[default]
    ParsedEvents,
    /// Replay the recorded upstream bytes verbatim in event-aligned frames.
    RawTranscript,
}

/// Replay output and timing controls.
///
/// `stream_mode` chooses how a streamed response body is produced. The timing
/// fields are recorded for a later task: the default has `simulate_timing`
/// disabled, and replay does not read the timing fields yet.
#[derive(Debug, Clone)]
pub struct ReplayConfig {
    /// Whether to simulate timing delays during replay.
    pub simulate_timing: bool,
    /// Time-to-first-token delay in milliseconds.
    pub ttft_ms: u64,
    /// Tokens per second for inter-chunk spacing.
    pub tps: u64,
    /// How a recorded streamed response is emitted.
    pub stream_mode: StreamReplayMode,
}

impl Default for ReplayConfig {
    fn default() -> Self {
        Self {
            simulate_timing: false,
            ttft_ms: 200,
            tps: 50,
            stream_mode: StreamReplayMode::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    //! Unit tests for harness configuration defaults and validation.

    use rstest::rstest;

    use super::*;

    #[rstest]
    fn default_config_has_non_empty_cassette_name() {
        let cfg = HarnessConfig::default();
        assert_ne!(cfg.cassette_name, "");
    }

    #[rstest]
    fn default_listen_addr_is_localhost_8787() {
        let addr = ListenAddr::default();
        assert_eq!(
            addr.as_socket_addr(),
            SocketAddr::from(([127, 0, 0, 1], 8787)),
        );
    }

    #[rstest]
    fn default_mode_is_replay() {
        assert_eq!(Mode::default(), Mode::Replay);
    }

    #[rstest]
    fn default_match_mode_is_sequential_strict() {
        assert_eq!(MatchMode::default(), MatchMode::SequentialStrict);
    }

    #[rstest]
    fn default_protocol_is_openai_chat_completions() {
        assert_eq!(Protocol::default(), Protocol::OpenAiChatCompletions);
    }

    #[rstest]
    fn default_replay_config_has_non_zero_tps() {
        let rc = ReplayConfig::default();
        assert!(
            rc.tps > 0,
            "default tps must be non-zero to avoid division-by-zero"
        );
    }

    #[rstest]
    fn listen_addr_from_socket_addr() {
        let sock = SocketAddr::from(([192, 168, 1, 1], 9090));
        let listen = ListenAddr::from(sock);
        assert_eq!(listen.as_socket_addr(), sock);
    }

    #[rstest]
    fn default_redaction_drops_authorization() {
        let redaction = RedactionConfig::default();
        assert!(
            redaction
                .drop_headers
                .iter()
                .any(|name| name.eq_ignore_ascii_case("authorization")),
            "default redaction should drop Authorization header"
        );
    }
}
