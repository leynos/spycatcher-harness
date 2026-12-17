//! Independent oracles and a violation predicate for the frame kernel.
//!
//! These helpers exist only for tests. Three of them check the kernel from
//! different directions, so a specification error must fool all three rather
//! than merely agreeing with itself:
//!
//! - [`local_oracle`] transcribes the abstract model's definitions (`eol_end`, `eol_start`,
//!   `dispatch_end`) literally and tests every position, which is quadratic but obviously faithful
//!   to the definitions.
//! - [`sequential_oracle`] transcribes the WHATWG "collect a line, dispatch on an empty line"
//!   procedure. It walks lines without reference to `eol_start`, so it validates the model rather
//!   than restating it.
//! - [`frame_violation`] reports the first broken postcondition by name. The negative-control tests
//!   feed it deliberately wrong kernels, so a passing oracle comparison is known to reject a wrong
//!   implementation.
//!
//! All three are compiled out of production builds.

/// A one-based offset into a transcript, where `1` is the first byte's end.
///
/// The abstract model talks about positions rather than indices; naming the
/// distinction stops a byte offset and a frame end being confused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Position(pub(crate) usize);

impl Position {
    /// Returns the zero-based offset of the byte this position ends.
    const fn index(self) -> Option<usize> { self.0.checked_sub(1) }

    /// Returns the raw one-based value.
    const fn value(self) -> usize { self.0 }
}

/// Name of the `frames_ordered` postcondition.
pub(crate) const PREDICATE_ORDERED: &str = "frames_ordered";
/// Name of the `frames_terminated` postcondition.
pub(crate) const PREDICATE_TERMINATED: &str = "frames_terminated";
/// Name of the `frames_sound` postcondition.
pub(crate) const PREDICATE_SOUND: &str = "frames_sound";
/// Name of the `frames_gap_free` postcondition.
pub(crate) const PREDICATE_GAP_FREE: &str = "frames_gap_free";

/// Reports whether `position` is an end-of-line end under the model.
///
/// `position` is `1..=transcript.len()`. A CR directly before an LF belongs to
/// one CRLF terminator, so the CR's position is not an end-of-line end.
///
/// # Examples
///
/// ```text
/// is_eol_end(b"a\r\n", 2) == false   // the CR belongs to the CRLF
/// is_eol_end(b"a\r\n", 3) == true    // the LF ends the line
/// is_eol_end(b"a\r", 2)   == true    // a trailing lone CR terminates
/// ```
pub(crate) fn is_eol_end(transcript: &[u8], position: Position) -> bool {
    let Some(previous) = position.index().and_then(|index| transcript.get(index)) else {
        return false;
    };
    match *previous {
        b'\n' => true,
        b'\r' => !matches!(transcript.get(position.value()), Some(b'\n')),
        _ => false,
    }
}

/// Returns the offset at which the line ending at `position` begins.
///
/// The argument must be an end-of-line end. A CRLF terminator starts two bytes
/// before its end; every other terminator starts one byte before.
///
/// # Examples
///
/// ```text
/// eol_start(b"ab\r\n", 4) == 2
/// eol_start(b"ab\n", 3)   == 2
/// ```
pub(crate) fn eol_start(transcript: &[u8], position: Position) -> Position {
    let value = position.value();
    let is_crlf = value >= 2
        && transcript.get(value - 1) == Some(&b'\n')
        && transcript.get(value - 2) == Some(&b'\r');
    Position(if is_crlf { value - 2 } else { value - 1 })
}

/// Reports whether `position` is a dispatch end under the model.
///
/// An end-of-line end dispatches when it closes an empty line, meaning the line
/// starts at offset zero or the byte before its first byte also terminates a
/// line.
///
/// # Examples
///
/// ```text
/// is_dispatch_end(b"a\n\n", 3) == true    // the second LF closes an empty line
/// is_dispatch_end(b"a\n", 2)   == false   // the line holds "a"
/// ```
pub(crate) fn is_dispatch_end(transcript: &[u8], position: Position) -> bool {
    if !is_eol_end(transcript, position) {
        return false;
    }
    let start = eol_start(transcript, position);
    start.value() == 0 || is_eol_end(transcript, start)
}

/// Computes the expected frame ends directly from the model's definitions.
///
/// This is the quadratic reference: it tests every position against
/// [`is_dispatch_end`] and appends the transcript length when it is not the
/// last dispatch end.
///
/// # Examples
///
/// ```text
/// local_oracle(b"a\n\nb\n\n") == [3, 6]
/// local_oracle(b"")           == []
/// ```
pub(crate) fn local_oracle(transcript: &[u8]) -> Vec<usize> {
    let length = transcript.len();
    let mut ends: Vec<usize> = (1..=length)
        .map(Position)
        .filter(|position| is_dispatch_end(transcript, *position))
        .map(Position::value)
        .collect();
    push_length_unless_last(&mut ends, length);
    ends
}

/// Returns the frame ends a line-by-line WHATWG reader would observe.
///
/// The procedure is: read one line at a time; dispatch when the line is empty.
/// Nothing here consults [`eol_start`] or [`is_dispatch_end`], so agreement
/// with the kernel is evidence about the model rather than a tautology. The
/// transcript length is appended when bytes remain, because replay must emit
/// every recorded byte even when the final event is incomplete.
///
/// # Examples
///
/// ```text
/// sequential_oracle(b"a\n\nb\n\n") == [3, 6]
/// sequential_oracle(b"a\n")        == [2]
/// ```
pub(crate) fn sequential_oracle(transcript: &[u8]) -> Vec<usize> {
    let length = transcript.len();
    let mut ends: Vec<usize> = Vec::new();
    let mut line_start = 0;
    while let Some(line_end) = line_end_after(transcript, line_start) {
        if line_start == line_end.0 {
            ends.push(line_end.1);
        }
        line_start = line_end.1;
    }
    push_length_unless_last(&mut ends, length);
    ends
}

/// Locates the next line starting at `start`, returning its content end and
/// its terminator end.
///
/// Returns `None` when no terminator remains, which leaves the trailing bytes
/// as an unterminated final line.
fn line_end_after(transcript: &[u8], start: usize) -> Option<(usize, usize)> {
    let mut cursor = start;
    while let Some(byte) = transcript.get(cursor) {
        match *byte {
            b'\n' => return Some((cursor, cursor + 1)),
            b'\r' => {
                let terminator = if transcript.get(cursor + 1) == Some(&b'\n') {
                    2
                } else {
                    1
                };
                return Some((cursor, cursor + terminator));
            }
            _ => cursor += 1,
        }
    }
    None
}

/// Appends `length` unless the input is empty or the last end already is it.
fn push_length_unless_last(ends: &mut Vec<usize>, length: usize) {
    if length > 0 && ends.last() != Some(&length) {
        ends.push(length);
    }
}

/// Reports the first broken postcondition for `transcript` and `ends`, by name.
///
/// Returns `None` when all four postconditions hold. This is the permanent
/// negative control: a mutant kernel must make it return the expected name.
///
/// # Examples
///
/// ```text
/// frame_violation(b"a\n\n", &[3])    == None
/// frame_violation(b"a\n\n", &[2, 3]) == Some("frames_sound")
/// frame_violation(b"a\n\n", &[])     == Some("frames_terminated")
/// ```
pub(crate) fn frame_violation(transcript: &[u8], ends: &[usize]) -> Option<&'static str> {
    let framing = Framing { transcript, ends };
    ordered_violation(framing)
        .or_else(|| terminated_violation(framing))
        .or_else(|| sound_violation(framing))
        .or_else(|| gap_free_violation(framing))
}

/// A transcript paired with the frame ends under test.
///
/// Grouping the two keeps each postcondition check to one argument and stops a
/// transcript being checked against another transcript's ends.
#[derive(Clone, Copy)]
struct Framing<'a> {
    /// The recorded bytes.
    transcript: &'a [u8],
    /// The frame ends being checked.
    ends: &'a [usize],
}

/// Checks `frames_ordered`: ends strictly increase and stay within the length.
fn ordered_violation(Framing { transcript, ends }: Framing<'_>) -> Option<&'static str> {
    let length = transcript.len();
    let mut previous = 0;
    for end in ends {
        if *end <= previous || *end > length {
            return Some(PREDICATE_ORDERED);
        }
        previous = *end;
    }
    None
}

/// Checks `frames_terminated`: emptiness agrees with the input, and a
/// non-empty input's last end is its length.
fn terminated_violation(Framing { transcript, ends }: Framing<'_>) -> Option<&'static str> {
    let length = transcript.len();
    if (length == 0) != ends.is_empty() {
        return Some(PREDICATE_TERMINATED);
    }
    if length > 0 && ends.last() != Some(&length) {
        return Some(PREDICATE_TERMINATED);
    }
    None
}

/// Checks `frames_sound`: every end but the last is a dispatch end.
fn sound_violation(Framing { transcript, ends }: Framing<'_>) -> Option<&'static str> {
    let non_final = ends.len().saturating_sub(1);
    for end in ends.iter().take(non_final) {
        if !is_dispatch_end(transcript, Position(*end)) {
            return Some(PREDICATE_SOUND);
        }
    }
    None
}

/// Checks `frames_gap_free`: no dispatch end lies strictly inside a frame.
fn gap_free_violation(Framing { transcript, ends }: Framing<'_>) -> Option<&'static str> {
    let mut previous = 0;
    for end in ends {
        for position in (previous + 1)..*end {
            if is_dispatch_end(transcript, Position(position)) {
                return Some(PREDICATE_GAP_FREE);
            }
        }
        previous = *end;
    }
    None
}
