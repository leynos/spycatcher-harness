//! Axum body adapter for verbatim raw-transcript stream replay.
//!
//! The domain decides that a stream response is replayed verbatim and hands
//! over the recorded bytes. This module turns those bytes into an HTTP body:
//! it converts them to `Bytes` once, asks [`event_frame_ends`] where the SSE
//! dispatch boundaries are, and yields one body frame per boundary.
//!
//! Frame ends are computed before the body is constructed, and therefore never
//! while the replay engine's mutex is held: the domain cloned the bytes and
//! released the lock first. Slicing `Bytes` afterwards copies nothing.
//!
//! Raw mode always streams. The eager 64 KiB path is deliberately not used:
//! frame alignment is the point of the mode, and buffering a small transcript
//! into one `Content-Length` body would discard the boundaries the caller asked
//! for.

use axum::body::{Body, Bytes};
use futures_util::stream;
use tracing::{debug, debug_span, warn};

use crate::{
    replay::RawTranscriptBody,
    replay_observability::{
        MODE_REPLAY,
        ReplayMetricLabels,
        StreamDeliveryMode,
        record_stream_delivery,
    },
    sse_frames::event_frame_ends,
};

/// Builds an event-aligned streaming [`Body`] from recorded transcript bytes.
///
/// The body's frames are the transcript's SSE frames: each ends at a dispatch
/// boundary, and the last ends at the end of the transcript. Their
/// concatenation is exactly the recorded bytes.
///
/// # Examples
///
/// ```text
/// build_transcript_body(transcript of "a\n\nb\n\n", &labels)
///     -> body whose frames are "a\n\n" and "b\n\n"
/// ```
pub(crate) fn build_transcript_body(body: RawTranscriptBody, labels: &ReplayMetricLabels) -> Body {
    let RawTranscriptBody { bytes, event_count } = body;
    let transcript = Bytes::from(bytes);
    let ends = event_frame_ends(&transcript);
    log_render(&transcript, &ends, event_count, labels);
    let _guard = debug_span!("replay_transcript_render", mode = MODE_REPLAY).entered();
    streamed_body(&transcript, &ends)
}

/// Records the render span, the metric, and the debug line for one body.
fn log_render(transcript: &Bytes, ends: &[usize], event_count: usize, labels: &ReplayMetricLabels) {
    record_stream_delivery(labels, StreamDeliveryMode::RawFramed, event_count);
    debug!(
        target: "spycatcher.harness.replay_stream",
        delivery = StreamDeliveryMode::RawFramed.as_str(),
        event_count = event_count,
        byte_len = transcript.len(),
        frame_count = ends.len(),
        is_event_aligned = is_final_frame_a_dispatch(transcript),
        route = labels.route,
        protocol = labels.protocol,
        mode = MODE_REPLAY,
        "building raw transcript replay body"
    );
}

/// Yields the transcript's frames as an HTTP body, one frame per chunk.
fn streamed_body(transcript: &Bytes, ends: &[usize]) -> Body {
    let frames = frames_from_ends(transcript, ends);
    Body::from_stream(stream::iter(
        frames.into_iter().map(Ok::<_, std::io::Error>),
    ))
}

/// Reports whether the transcript's final frame ends on a dispatch boundary.
///
/// A dispatch boundary is the end of an *empty* line, not merely the end of a
/// line: `data: a\n` terminates its only line but never completes the blank
/// line that would dispatch it, so a client discards it. The transcript ends
/// on a dispatch boundary only when the final terminator itself terminates a
/// blank line. Recording this in the span lets an operator recognize a
/// faithfully replayed truncated recording without logging any transcript
/// content.
///
/// # Examples
///
/// ```text
/// is_final_frame_a_dispatch(b"data: a\n\n")   == true
/// is_final_frame_a_dispatch(b"data: a\r\n")   == false
/// is_final_frame_a_dispatch(b"data: a\r\n\r") == true
/// is_final_frame_a_dispatch(b"")              == false
/// ```
const fn is_final_frame_a_dispatch(transcript: &[u8]) -> bool {
    // Strip the final terminator, taking a CRLF as one terminator exactly as
    // the frame kernel does, then ask whether the line it terminated was the
    // empty second line of a dispatch pair.
    match transcript {
        [before @ .., b'\r', b'\n'] | [before @ .., b'\r' | b'\n'] => ends_a_blank_line(before),
        _ => false,
    }
}

/// Reports whether the terminator that followed `before` closed a blank line.
///
/// A blank line is either the very first line of the transcript, leaving
/// nothing before the terminator, or a line that itself followed a terminator.
const fn ends_a_blank_line(before: &[u8]) -> bool { matches!(before, [] | [.., b'\r' | b'\n']) }

/// Slices `bytes` into the frames described by `ends`.
///
/// `ends` comes from [`event_frame_ends`], whose postconditions guarantee
/// strictly increasing offsets within `bytes` and a final offset at the
/// transcript end, so every slice is non-empty and every byte is covered.
/// Offsets outside that contract are skipped rather than panicking so a
/// corrupted cassette cannot take the server task down; the body still
/// concatenates the accepted prefix, and both a skipped offset and an
/// uncovered tail are logged so a kernel defect is diagnosable.
fn frames_from_ends(bytes: &Bytes, ends: &[usize]) -> Vec<Bytes> {
    let mut frames = Vec::with_capacity(ends.len());
    let mut cursor = 0;
    let mut skipped = 0usize;
    let mut first_rejected = None;
    for end in ends {
        if *end <= cursor || *end > bytes.len() {
            if skipped == 0 {
                first_rejected = Some(*end);
            }
            skipped += 1;
            continue;
        }
        frames.push(bytes.slice(cursor..*end));
        cursor = *end;
    }
    let uncovered = bytes.len().saturating_sub(cursor);
    if skipped > 0 || uncovered > 0 {
        warn!(
            target: "spycatcher.harness.replay_stream",
            byte_len = bytes.len(),
            frame_count = ends.len(),
            skipped,
            first_rejected_offset = first_rejected,
            uncovered_bytes = uncovered,
            "skipped transcript frame offsets outside the kernel contract"
        );
    }
    frames
}

/// Returns the concatenated length of `frames`, used by tests and diagnostics.
///
/// # Examples
///
/// ```text
/// frames_len(&[Bytes::from_static(b"ab"), Bytes::from_static(b"c")]) == 3
/// ```
#[cfg(test)]
pub(crate) fn frames_len(frames: &[Bytes]) -> usize { frames.iter().map(Bytes::len).sum() }

/// Collects a body's frames, for tests that need the boundaries.
///
/// # Examples
///
/// ```text
/// collect_frames(body_of("a", "b")).await == [b"a", b"b"]
/// ```
#[cfg(test)]
pub(crate) async fn collect_frames(body: Body) -> Vec<Bytes> {
    use futures_util::StreamExt;

    let mut stream = body.into_data_stream();
    let mut frames = Vec::new();
    while let Some(chunk) = stream.next().await {
        if let Ok(bytes) = chunk {
            frames.push(bytes);
        }
    }
    frames
}

#[cfg(test)]
#[path = "replay_transcript_tests.rs"]
mod tests;
