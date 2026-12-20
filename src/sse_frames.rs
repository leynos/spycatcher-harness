//! Pure kernel locating Server-Sent Events dispatch boundaries in bytes.
//!
//! The replay domain replays a recorded stream transcript. In raw-transcript
//! mode it must re-emit the recorded bytes exactly, split into HTTP body chunks
//! that end only where a conformant client would dispatch an event. This module
//! owns that decision and nothing else: it takes a byte slice and returns the
//! frame ends. It performs no I/O, holds no state, and knows nothing about
//! Axum, `bytes`, or `tokio`, so the body adapter and a future timing feature
//! (roadmap task `3.1.1`) can both call it.
//!
//! # Abstract model
//!
//! Write `LF` for 0x0A and `CR` for 0x0D, and let `s` be a byte sequence of
//! length `n`. A position `p` with `1 <= p <= n` is an *end-of-line end*
//! (`eol_end(s, p)`) when `s[p-1] == LF`, or when `s[p-1] == CR` and either
//! `p == n` or `s[p] != LF`. This is the WHATWG `end-of-line = cr lf / cr / lf`
//! rule read greedily: a CR immediately before an LF belongs to one CRLF
//! terminator.
//!
//! For an end-of-line end `p`, its start is `p - 2` when `s[p-1] == LF`,
//! `p >= 2`, and `s[p-2] == CR`; otherwise it is `p - 1`. A *dispatch end*
//! (`dispatch_end(s, p)`) is an end-of-line end whose line is empty: either
//! `eol_start(s, p) == 0`, or `eol_end(s, eol_start(s, p))`. It is the byte
//! position just after the blank line that makes a WHATWG parser dispatch.
//!
//! Let `D(s)` be the set of dispatch ends of `s`. The kernel returns `ends`,
//! where `ends.len() == 0` when `n == 0`, and otherwise `ends` is the sorted
//! elements of `D(s)` followed by `n` when `n` is not already an element. With
//! `prev(0) = 0` and `prev(k) = ends[k-1]`, the frames are
//! `s[prev(k)..ends[k]]`.
//!
//! The four postconditions below hold for every input. They are stated in
//! *gap form*: together they say that `ends` is exactly the sorted dispatch
//! ends plus the final position, without naming the set.
//!
//! 1. `frames_ordered`: `prev(k) < ends[k] <= n` for every `k < ends.len()`.
//! 2. `frames_terminated`: `n == 0` if and only if `ends.len() == 0`, and when `n > 0` the last end
//!    equals `n`.
//! 3. `frames_sound`: every end but the last is a dispatch end.
//! 4. `frames_gap_free`: no position strictly between two consecutive ends is a dispatch end.
//!
//! Every input is admissible, including invalid UTF-8 and transcripts whose
//! final event is incomplete: byte faithfulness requires replaying malformed
//! input as recorded, and such a transcript's last frame is simply the
//! remainder. The one deliberate deviation from WHATWG is that a leading BOM
//! is not stripped, matching `src/sse.rs`; the skipped dispatch point would
//! have an empty data buffer and so dispatch nothing.
//!
//! The production body below is the function `verus/lib.rs` includes with
//! `#[path]`, so a completed proof would constrain the shipped code. That proof
//! is not complete: the checked-in scaffold has the specification, the
//! witnesses and the kernel's loop invariants, but no discharged obligation, so
//! the exhaustive, property and negative-control tests carry the kernel today
//! (see ADR 0005, which is Proposed).
//!
//! # Returned offsets
//!
//! Each returned offset is one past the terminator of an empty line (a
//! dispatch point), and the final offset is the transcript length. The offsets
//! are strictly increasing, so slicing between consecutive values yields
//! non-empty frames that concatenate to the whole input. A transcript with no
//! bytes yields no offsets.
//!
//! # Examples
//!
//! ```text
//! event_frame_ends(b"data: a\n\n")     == [9]
//! event_frame_ends(b"data: a\r\n\r\n") == [11]
//! event_frame_ends(b"data: a")          == [7]   // incomplete final event
//! event_frame_ends(b"")                 == []
//! ```

#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[macro_use]
#[path = "sse_frames_macros.rs"]
mod sse_frames_macros;

verified_kernel_function! {
/// Returns the offsets at which `transcript` may be split for replay.
#[must_use]
#[expect(
    clippy::indexing_slicing,
    reason = "every index is guarded by the loop bound cursor < length; the proof is incomplete"
)]
pub(crate) fn event_frame_ends(transcript: &[u8]) -> Vec<usize>;
ensures(result =>
    crate::frames_spec::frames_ordered(transcript@, result@),
    crate::frames_spec::frames_terminated(transcript@, result@),
    crate::frames_spec::frames_sound(transcript@, result@),
    crate::frames_spec::frames_gap_free(transcript@, result@),
);
before {
    let length = transcript.len();
    let mut ends: Vec<usize> = Vec::new();
    // Start of the line being scanned. Every line boundary updates it, so a
    // dispatch is simply a line terminator whose line start is the cursor.
    let mut line_start: usize = 0;
    let mut cursor: usize = 0;
}
while (cursor < length) invariant(
    line_start <= cursor,
    cursor <= length,
) decreases(length - cursor) {
    let byte = transcript[cursor];
    if byte == b'\n' || byte == b'\r' {
        // A CR directly followed by an LF is one CRLF terminator, so the frame
        // end is past both bytes and never splits the pair.
        let line_end = cursor + terminator_len(transcript, cursor);
        if cursor == line_start {
            ends.push(line_end);
        }
        cursor = line_end;
        line_start = line_end;
    } else {
        cursor += 1;
    }
}
after {
    if length > 0 && ends.last() != Some(&length) {
        ends.push(length);
    }
    ends
}
}

/// Returns the length of the line terminator beginning at `cursor`.
///
/// A CR directly followed by an LF is one CRLF terminator; every other
/// terminator is one byte. `cursor` must be within the transcript.
fn terminator_len(transcript: &[u8], cursor: usize) -> usize {
    let is_crlf =
        transcript.get(cursor) == Some(&b'\r') && transcript.get(cursor + 1) == Some(&b'\n');
    if is_crlf { 2 } else { 1 }
}

#[cfg(test)]
#[path = "sse_frames_oracles.rs"]
pub(crate) mod oracles;

#[cfg(test)]
#[path = "sse_frames_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "sse_frames_properties.rs"]
mod properties;

#[cfg(test)]
#[path = "sse_frames_transcript.rs"]
mod transcript;
