//! Unit tests for the raw-transcript body adapter.

use axum::body::{Body, Bytes, to_bytes};
use rstest::rstest;

use super::*;
use crate::{
    protocol::{CHAT_COMPLETIONS_PATH, CHAT_COMPLETIONS_PROTOCOL_ID},
    server::test_metrics::StreamMetricRecorder,
    test_tracing::RecordedEvents,
};

#[rstest]
#[tokio::test]
async fn frames_are_the_kernel_slices_for_a_small_transcript() {
    let transcript = b"event: chunk\r\ndata:{\"a\":1}\r\n\r\n: c\r\n\r\ndata: [DONE]\r\n\r\n";

    let frames = drain(body_for(transcript, 2)).await;

    let expected = expected_frames(transcript);
    assert_eq!(
        frames, expected,
        "each body frame must equal one kernel slice of the transcript",
    );
    assert_eq!(
        concatenated(&frames),
        transcript,
        "the frames must rebuild the recorded bytes",
    );
}

#[rstest]
#[tokio::test]
async fn empty_transcript_produces_an_empty_body() {
    let frames = drain(body_for(b"", 0)).await;

    assert!(
        frames.is_empty(),
        "a recording that streamed nothing produces no frames",
    );
}

#[rstest]
#[tokio::test]
async fn single_unterminated_event_is_one_frame() {
    let transcript = b"data: unfinished";

    let frames = drain(body_for(transcript, 1)).await;

    assert_eq!(
        frames,
        vec![Bytes::from_static(transcript)],
        "an incomplete final event is replayed as one remainder frame",
    );
}

#[rstest]
#[tokio::test]
async fn seventy_kibibyte_transcript_stays_frame_aligned() {
    let mut transcript = Vec::new();
    for index in 0..4_000 {
        transcript.extend_from_slice(format!("data: chunk-{index}\n\n").as_bytes());
    }
    assert!(
        transcript.len() > 64 * 1024,
        "the transcript must exceed the eager stream limit",
    );

    let frames = drain(body_for(&transcript, 4_000)).await;

    assert_eq!(
        frames.len(),
        transcript
            .windows(2)
            .filter(|window| *window == b"\n\n")
            .count(),
        "one frame per blank line, past the eager limit as before it",
    );
    assert_eq!(
        concatenated(&frames),
        transcript,
        "past the eager limit the frames must still rebuild the recorded bytes",
    );
}

#[rstest]
#[tokio::test]
async fn pathological_line_feeds_yield_one_frame_per_line_feed() {
    let transcript = vec![b'\n'; 4096];

    let frames = drain(body_for(&transcript, 0)).await;

    assert_eq!(
        frames.len(),
        transcript.len(),
        "each line feed dispatches, so each is its own frame",
    );
    assert_eq!(
        concatenated(&frames),
        transcript,
        "a pathological transcript still replays byte for byte",
    );
}

#[rstest]
#[tokio::test]
async fn one_megabyte_transcript_still_concatenates() {
    // The plan's 1 MiB case, drained frame by frame: `to_bytes` would cap the
    // read, so this asserts on the concatenation rather than one eager body.
    let transcript = vec![b'\n'; 1024 * 1024];

    let body = body_for(&transcript, 0);
    let total = drain_and_count(body).await;

    assert_eq!(
        total,
        transcript.len(),
        "a 1 MiB transcript must replay every byte exactly once",
    );
}

#[rstest]
#[tokio::test]
async fn raw_framed_delivery_is_recorded_with_the_event_count() {
    let recorder = StreamMetricRecorder::default();
    let _recorder_guard = metrics::set_default_local_recorder(&recorder);

    let _frames = drain(body_for(b"data: a\n\n", 7)).await;

    assert!(
        recorder.has_counter_with_label(
            "spycatcher.replay.stream.delivery.total",
            "delivery",
            StreamDeliveryMode::RawFramed.as_str(),
        ),
        "raw framing must be distinguishable from eager and streamed delivery",
    );
    assert_eq!(
        recorder.increment_summary(
            "spycatcher.replay.stream.delivery.total",
            &[("delivery", "raw_framed"), ("outcome", "replayed")],
        ),
        (1, 1),
        "raw framing must increment the delivery counter exactly once",
    );
    assert_eq!(
        recorder.histogram_values("spycatcher.replay.stream.events"),
        vec![7.0],
        "the recorded event count must reach the histogram through the real emitter",
    );
}

#[rstest]
#[tokio::test]
async fn rendered_body_equals_the_transcript_byte_for_byte() {
    let transcript = b"\xEF\xBB\xBF\n\ndata: \xff\r\rdata: a\r\n\r\n";

    let body = body_for(transcript, 2);
    let rendered = to_bytes(body, 1024)
        .await
        .expect("the body should be readable");

    assert_eq!(
        rendered.as_ref(),
        transcript,
        "the HTTP body bytes must equal the recorded transcript exactly",
    );
}

#[rstest]
#[case::lf_blank_line(b"data: a\n\n", true)]
#[case::crlf_blank_line(b"data: a\r\n\r\n", true)]
#[case::lone_cr_blank_line(b"data: a\r\r", true)]
#[case::blank_line_after_crlf(b"data: a\r\n\r", true)]
#[case::lf_before_crlf(b"data: a\n\r\n", true)]
#[case::single_line_feed(b"\n", true)]
#[case::single_crlf(b"\r\n", true)]
#[case::truncated_event(b"data: a", false)]
#[case::lf_terminated_but_undispatched(b"data: a\n", false)]
#[case::crlf_terminated_but_undispatched(b"data: a\r\n", false)]
#[case::cr_terminated_but_undispatched(b"data: a\r", false)]
#[case::empty(b"", false)]
fn final_frame_dispatch_detection_reads_the_transcript_boundary(
    #[case] transcript: &[u8],
    #[case] expected: bool,
) {
    assert_eq!(
        is_final_frame_a_dispatch(transcript),
        expected,
        "a transcript dispatches only when its final line is blank: {:?}",
        String::from_utf8_lossy(transcript),
    );
}

/// Offsets outside the kernel's contract are skipped, warned once, and leave
/// the accepted bytes intact.
#[rstest]
fn invalid_frame_offsets_emit_a_warning_without_dropping_bytes() {
    let transcript = Bytes::from_static(b"data: a\n\n");
    let recorder = RecordedEvents::default();
    let offsets = [usize::MAX, 3, 0, 9, 2];

    let frames = recorder.capture(|| frames_from_ends(&transcript, &offsets));

    assert_eq!(
        frames.len(),
        2,
        "only the offsets inside the contract may produce frames",
    );
    assert_eq!(
        concatenated(&frames),
        transcript.as_ref(),
        "the accepted slices must still rebuild the recorded bytes",
    );
    let lines = recorder.lines();
    assert_eq!(
        lines.len(),
        1,
        "one warning must summarise every rejected offset, got {lines:?}",
    );
    let line = lines.first().map(String::as_str).unwrap_or_default();
    assert!(
        line.contains("target=spycatcher.harness.replay_stream")
            && line.contains("byte_len=9")
            && line.contains("frame_count=5")
            && line.contains("skipped=3")
            && line.contains(&format!("first_rejected_offset={}", usize::MAX))
            && line.contains("uncovered_bytes=0")
            && line.contains("skipped transcript frame offsets"),
        "the warning must carry the offset diagnostics, got {line}",
    );
    assert!(
        !line.contains("data: a"),
        "the warning must not log transcript bytes, got {line}",
    );
}

/// Offsets that stop before the transcript end are warned once, with the
/// uncovered tail left out of the frames.
#[rstest]
fn uncovered_tail_is_reported_without_changing_the_frames() {
    let transcript = Bytes::from_static(b"data: a\n\n");
    let recorder = RecordedEvents::default();

    let frames = recorder.capture(|| frames_from_ends(&transcript, &[3]));

    assert_eq!(
        frames,
        vec![Bytes::from_static(b"dat")],
        "the accepted prefix frame must be unchanged",
    );
    let lines = recorder.lines();
    assert_eq!(
        lines.len(),
        1,
        "one warning must report the uncovered tail, got {lines:?}",
    );
    let line = lines.first().map(String::as_str).unwrap_or_default();
    assert!(
        line.contains("target=spycatcher.harness.replay_stream")
            && line.contains("byte_len=9")
            && line.contains("frame_count=1")
            && line.contains("skipped=0")
            && line.contains("uncovered_bytes=6")
            && !line.contains("first_rejected_offset"),
        "the warning must carry the uncovered tail without a rejected offset, got {line}",
    );
}

/// Builds a transcript body carrying `event_count` recorded events.
fn body_for(transcript: &[u8], event_count: usize) -> Body {
    build_transcript_body(
        RawTranscriptBody {
            bytes: transcript.to_vec(),
            event_count,
        },
        &labels(),
    )
}

/// Drains a body into its frames.
async fn drain(body: Body) -> Vec<Bytes> { collect_frames(body).await }

/// Drains a body frame by frame, returning the total byte count.
async fn drain_and_count(body: Body) -> usize {
    use futures_util::StreamExt;

    let mut stream = body.into_data_stream();
    let mut total = 0;
    while let Some(chunk) = stream.next().await {
        total += chunk.map(|bytes| bytes.len()).unwrap_or_default();
    }
    total
}

/// Returns the kernel's slices of `transcript`, as the adapter should emit them.
fn expected_frames(transcript: &[u8]) -> Vec<Bytes> {
    let bytes = Bytes::copy_from_slice(transcript);
    let ends = event_frame_ends(&bytes);
    let mut frames = Vec::with_capacity(ends.len());
    let mut cursor = 0;
    for end in ends {
        frames.push(bytes.slice(cursor..end));
        cursor = end;
    }
    frames
}

/// Concatenates frames, asserting the total length is preserved.
fn concatenated(frames: &[Bytes]) -> Vec<u8> {
    let mut combined = Vec::with_capacity(frames_len(frames));
    for frame in frames {
        combined.extend_from_slice(frame);
    }
    combined
}

/// Returns the metric labels used by raw replay.
fn labels() -> ReplayMetricLabels {
    ReplayMetricLabels::new(CHAT_COMPLETIONS_PROTOCOL_ID, CHAT_COMPLETIONS_PATH)
}
