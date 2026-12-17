//! Executable non-vacuity witnesses for the frame kernel specification.
//!
//! A proof whose postconditions nothing satisfies would verify vacuously. These
//! witnesses call the production kernel and assert exact results, each chosen so
//! that at least one postcondition is needed to conclude it: `\n\n` needs gap
//! freedom to exclude the interior position, `\r\r\n` needs the greedy CRLF
//! reading, and a truncated transcript needs termination to include its
//! remainder.

use vstd::prelude::*;

use crate::production_frames::event_frame_ends;
use crate::frames_spec::*;

verus! {

/// One blank line dispatches at its end and ends the single frame there.
fn witness_two_line_feeds() {
    let s: Vec<u8> = vec![b'\n', b'\n'];
    let ends = event_frame_ends(&s);
    assert(ends@ == seq![1usize, 2usize]);
    assert(frames_correct(s@, ends@));
}

/// A lone CR followed by a CRLF is two blank lines, not one.
fn witness_cr_then_crlf() {
    let s: Vec<u8> = vec![b'\r', b'\r', b'\n'];
    let ends = event_frame_ends(&s);
    assert(ends@ == seq![1usize, 3usize]);
    assert(frames_correct(s@, ends@));
}

/// A complete event ends at its blank line, which is also the transcript end.
fn witness_complete_event() {
    let s: Vec<u8> = vec![b'd', b'a', b't', b'a', b':', b' ', b'a', b'\n', b'\n'];
    let ends = event_frame_ends(&s);
    assert(ends@ == seq![9usize]);
    assert(frames_correct(s@, ends@));
}

/// A truncated transcript's final frame is the remainder.
fn witness_incomplete_final_event() {
    let s: Vec<u8> = vec![b'a', b'\r'];
    let ends = event_frame_ends(&s);
    assert(ends@ == seq![2usize]);
    assert(frames_correct(s@, ends@));
}

/// The empty transcript has no frames.
fn witness_empty() {
    let s: Vec<u8> = Vec::new();
    let ends = event_frame_ends(&s);
    assert(ends@.len() == 0);
    assert(frames_correct(s@, ends@));
}

} // verus!
