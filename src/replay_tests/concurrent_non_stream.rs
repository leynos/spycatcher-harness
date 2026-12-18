//! Concurrent non-stream replay tests.
//!
//! These cases exercise the replay engine's peek-then-commit boundary from
//! several threads at once, so a duplicate request hash is consumed exactly
//! once per recorded interaction.

use rstest::rstest;

use super::*;

#[rstest]
fn concurrent_sequential_replay_consumes_duplicate_hashes_once_each() {
    let request = sample_observed_request(br#"{"model":"test","messages":[]}"#);
    let cassette =
        cassette_with_duplicate_requests(request.clone(), 8).expect("requests should canonicalize");
    let service = ReplayService::new(
        ReplayMatchEngine::new(cassette, MatchMode::SequentialStrict)
            .expect("cassette should build replay engine"),
    );
    let handles = (0..8)
        .map(|_| {
            let replay_service = service.clone();
            let replay_request = request.clone();
            std::thread::spawn(move || {
                replay_service
                    .handle_chat_completions(replay_request)
                    .expect("duplicate request should replay")
                    .body
            })
        })
        .collect::<Vec<_>>();

    let bodies = handles
        .into_iter()
        .map(|handle| handle.join().expect("thread should not panic"))
        .collect::<Vec<_>>();
    let mut body_bytes = bodies
        .into_iter()
        .map(|body| match body {
            ReplayBody::OneShot(bytes) => bytes,
            ReplayBody::Events(_) => panic!("duplicate non-stream responses should be bytes"),
            ReplayBody::Transcript(_) => {
                panic!("duplicate non-stream responses should not replay a transcript")
            }
        })
        .collect::<Vec<_>>();
    body_bytes.sort();

    assert_eq!(
        body_bytes,
        (0..8)
            .map(|index| format!("response-{index}").into_bytes())
            .collect::<Vec<_>>(),
        "each duplicate request should replay one distinct recorded response",
    );
    assert_eq!(
        service.counters(),
        (8, 0),
        "all eight concurrent requests must be served without a mismatch",
    );
}
