//! Nested upstream environment layering tests.
//!
//! These cases pin `OrthoConfig` v0.12.0's merge contract for the
//! `cmds.record.upstream` object: sibling nested environment keys coexist,
//! file and environment objects deep-merge, accepted Serde spellings cross
//! layers, and a higher-layer spelling replaces the lower layer's value.

use rstest::rstest;
use spycatcher_harness::config::UpstreamKind;

use super::support::load_with_sources;

/// Environment key for the upstream base URL.
const BASE_URL_ENV: &str = "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL";
/// Environment key naming the variable that supplies the upstream API key.
const API_KEY_ENV_ENV: &str = "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__API_KEY_ENV";
/// Environment key for the upstream provider kind.
const KIND_ENV: &str = "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__KIND";

/// Proves sibling nested environment keys merge under one upstream object.
///
/// Collection order must not decide which sibling survives; the loader retains
/// both leaves from one environment layer.
#[rstest]
fn sibling_nested_environment_keys_merge_under_one_object() {
    let loaded = load_with_sources(
        &["spycatcher-harness", "record"],
        None,
        &[
            (BASE_URL_ENV, "https://example.invalid/env-api"),
            (API_KEY_ENV_ENV, "ENV_API_KEY"),
        ],
    )
    .expect("sibling upstream environment keys should merge");
    let upstream = loaded
        .upstream
        .expect("record configuration should contain upstream values");

    assert_eq!(
        upstream.base_url.as_str(),
        "https://example.invalid/env-api",
        "base URL should come from the environment layer"
    );
    assert_eq!(
        upstream.api_key_env, "ENV_API_KEY",
        "API-key variable should survive as a sibling of the base URL"
    );
    assert_eq!(
        upstream.kind,
        UpstreamKind::OpenRouter,
        "kind should retain its Serde default when only siblings are supplied"
    );
}

/// Proves a file-supplied object and an environment sibling deep-merge.
///
/// The environment supplies only the API-key variable, so a wholesale object
/// replacement would drop the file's base URL.
#[rstest]
fn file_object_and_environment_sibling_deep_merge() {
    let config = concat!(
        "[cmds.record.upstream]\n",
        "base_url = \"https://example.invalid/file-api\"\n",
        "api_key_env = \"FILE_API_KEY\"\n",
    );
    let loaded = load_with_sources(
        &["spycatcher-harness", "record"],
        Some(config),
        &[(API_KEY_ENV_ENV, "ENV_API_KEY")],
    )
    .expect("file object and environment sibling should merge");
    let upstream = loaded
        .upstream
        .expect("record configuration should contain upstream values");

    assert_eq!(
        upstream.base_url.as_str(),
        "https://example.invalid/file-api",
        "base URL should survive from the file layer"
    );
    assert_eq!(
        upstream.api_key_env, "ENV_API_KEY",
        "the higher environment layer should replace its own leaf"
    );
}

/// Proves nested map leaves merge across file and environment layers.
#[rstest]
fn nested_environment_map_leaves_merge_with_file_headers() {
    let config = concat!(
        "[cmds.record.upstream]\n",
        "base_url = \"https://example.invalid/file-api\"\n",
        "[cmds.record.upstream.extra_headers]\n",
        "file_only = \"file\"\n",
        "shared = \"file\"\n",
    );
    let loaded = load_with_sources(
        &["spycatcher-harness", "record"],
        Some(config),
        &[
            (
                "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__EXTRA_HEADERS__SHARED",
                "env",
            ),
            (
                "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__EXTRA_HEADERS__ENV_ONLY",
                "env",
            ),
        ],
    )
    .expect("nested map leaves should merge");
    let upstream = loaded
        .upstream
        .expect("record configuration should contain upstream values");

    assert_eq!(
        upstream.extra_headers.get("file_only").map(String::as_str),
        Some("file"),
        "file-only header should survive the merge"
    );
    assert_eq!(
        upstream.extra_headers.get("env_only").map(String::as_str),
        Some("env"),
        "environment-only header should be added"
    );
    assert_eq!(
        upstream.extra_headers.get("shared").map(String::as_str),
        Some("env"),
        "the higher environment layer should win the shared header"
    );
}

/// Proves accepted `kind` spellings cross file and environment layers.
///
/// Both `open_router` and `openrouter` are accepted, so a higher layer may
/// name the same variant with the other spelling without a duplicate-field
/// rejection.
#[rstest]
#[case::canonical_file_alias_environment("open_router", "openrouter")]
#[case::alias_file_canonical_environment("openrouter", "open_router")]
fn accepted_kind_spellings_cross_layers(#[case] file_kind: &str, #[case] env_kind: &str) {
    let config = format!(
        concat!(
            "[cmds.record.upstream]\n",
            "kind = \"{file_kind}\"\n",
            "base_url = \"https://example.invalid/file-api\"\n",
        ),
        file_kind = file_kind,
    );
    let loaded = load_with_sources(
        &["spycatcher-harness", "record"],
        Some(&config),
        &[(KIND_ENV, env_kind)],
    )
    .expect("accepted kind spellings should merge across layers");
    let upstream = loaded
        .upstream
        .expect("record configuration should contain upstream values");

    assert_eq!(
        upstream.kind,
        UpstreamKind::OpenRouter,
        "both accepted spellings should resolve to OpenRouter"
    );
    assert_eq!(
        upstream.base_url.as_str(),
        "https://example.invalid/file-api",
        "the file-supplied sibling should survive the merge"
    );
}

/// Proves the higher environment layer's kind value is the one deserialized.
///
/// An unsupported environment spelling must fail even when the file supplies a
/// valid one; otherwise the environment layer would be silently ignored.
#[rstest]
fn environment_kind_value_replaces_file_value() {
    let config = concat!(
        "[cmds.record.upstream]\n",
        "kind = \"open_router\"\n",
        "base_url = \"https://example.invalid/file-api\"\n",
    );
    let error = load_with_sources(
        &["spycatcher-harness", "record"],
        Some(config),
        &[(KIND_ENV, "unsupported_kind")],
    )
    .expect_err("the environment kind should replace the file value");
    let message = error.to_string();

    assert!(
        message.contains("unsupported_kind"),
        "error should name the rejected environment value: {message}"
    );
}
