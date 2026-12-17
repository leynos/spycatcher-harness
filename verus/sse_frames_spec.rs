//! Specification of the Server-Sent Events frame-boundary kernel.
//!
//! The predicates here restate the abstract model in `src/sse_frames.rs` in
//! Verus's specification language. They are defined over `Seq<u8>` so the
//! kernel's slice view and this model share one representation.

use vstd::prelude::*;

verus! {

/// Byte value of a line feed.
pub open spec fn lf() -> u8 { 0x0Au8 }

/// Byte value of a carriage return.
pub open spec fn cr() -> u8 { 0x0Du8 }

/// Whether `position` (1..=len) is an end-of-line end under the WHATWG rule.
///
/// A CR directly before an LF belongs to the same CRLF terminator, so the CR's
/// own position is not an end.
pub open spec fn eol_end(s: Seq<u8>, position: int) -> bool {
    1 <= position <= s.len() && (
        s[position - 1] == lf()
        || (s[position - 1] == cr()
            && (position == s.len() || s[position] != lf()))
    )
}

/// Start offset of the line that ends at `position`.
pub open spec fn eol_start(s: Seq<u8>, position: int) -> int {
    if position >= 2 && s[position - 1] == lf() && s[position - 2] == cr() {
        position - 2
    } else {
        position - 1
    }
}

/// Whether `position` is a dispatch end: an end-of-line end on an empty line.
pub open spec fn dispatch_end(s: Seq<u8>, position: int) -> bool {
    eol_end(s, position) && {
        let start = eol_start(s, position);
        start == 0 || eol_end(s, start)
    }
}

/// Number of dispatch ends at or before `position`.
pub open spec fn dispatch_count_up_to(s: Seq<u8>, position: int) -> int
    decreases position
{
    if position <= 0 {
        0
    } else {
        dispatch_count_up_to(s, position - 1)
            + if dispatch_end(s, position) { 1int } else { 0int }
    }
}

/// The end of the frame beginning at `prev`, i.e. the least dispatch end after
/// `prev`, or `s.len()` when no dispatch end follows.
pub open spec fn next_end(s: Seq<u8>, prev: int) -> int
    decreases s.len() - prev
{
    if prev >= s.len() {
        s.len() as int
    } else if dispatch_end(s, prev + 1) {
        prev + 1
    } else {
        next_end(s, prev + 1)
    }
}

/// Postcondition 1: frame ends strictly increase and stay within the input.
pub open spec fn frames_ordered(s: Seq<u8>, ends: Seq<usize>) -> bool {
    forall|k: int| 0 <= k < ends.len() ==> {
        let prev = if k == 0 { 0int } else { #[trigger] ends[k - 1] as int };
        prev < #[trigger] ends[k] as int <= s.len()
    }
}

/// Postcondition 2: emptiness agrees with the input, and a non-empty input's
/// last frame ends at its length.
pub open spec fn frames_terminated(s: Seq<u8>, ends: Seq<usize>) -> bool {
    (s.len() == 0 <==> ends.len() == 0)
    && (s.len() > 0 ==> ends[ends.len() - 1] as int == s.len())
}

/// Postcondition 3: every frame end but the last is a dispatch end.
pub open spec fn frames_sound(s: Seq<u8>, ends: Seq<usize>) -> bool {
    forall|k: int| 0 <= k < ends.len() - 1 ==> dispatch_end(s, #[trigger] ends[k] as int)
}

/// Postcondition 4: no dispatch end lies strictly inside a frame.
pub open spec fn frames_gap_free(s: Seq<u8>, ends: Seq<usize>) -> bool {
    forall|k: int| 0 <= k < ends.len() ==> {
        let prev = if k == 0 { 0int } else { #[trigger] ends[k - 1] as int };
        forall|p: int| prev < p < #[trigger] ends[k] as int ==> !dispatch_end(s, p)
    }
}

/// All four postconditions together.
pub open spec fn frames_correct(s: Seq<u8>, ends: Seq<usize>) -> bool {
    frames_ordered(s, ends)
    && frames_terminated(s, ends)
    && frames_sound(s, ends)
    && frames_gap_free(s, ends)
}

} // verus!
