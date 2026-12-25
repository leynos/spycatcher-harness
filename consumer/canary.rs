//! Fresh-consumer canary: use the public API as a new dependant would.
//!
//! The default configuration replays a cassette. Pointing it at a directory
//! that does not exist must report the missing cassette, so this program needs
//! no network, credential or fixture.

use spycatcher_harness::{HarnessConfig, HarnessError, start_harness};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let config = HarnessConfig {
        cassette_dir: "consumer-canary-absent".into(),
        ..HarnessConfig::default()
    };
    let result = start_harness(config).await;
    assert!(
        matches!(result, Err(HarnessError::CassetteNotFound { .. })),
        "expected a missing cassette, got {result:?}"
    );
}
