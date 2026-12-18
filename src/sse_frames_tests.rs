//! Unit tests for the Server-Sent Events frame-boundary kernel.
//!
//! Three kinds of evidence live here. Named `rstest` cases pin each line-ending
//! class and each malformed-transcript shape by hand. An exhaustive loop over
//! every string of length 0 to 10 over `{CR, LF, 'a'}` checks the kernel,
//! [`local_oracle`], and [`sequential_oracle`] agree exactly, which covers every
//! local pattern because a dispatch decision depends only on the bytes around
//! the cursor. The negative controls then prove the oracle comparison can fail:
//! each mutant kernel must be reported under a named predicate.

use googletest::prelude::{assert_that, elements_are, eq};
use pretty_assertions::assert_eq as assert_eq_pretty;
use rstest::rstest;

use super::*;
use crate::sse_frames::{
    oracles::{
        PREDICATE_GAP_FREE,
        PREDICATE_SOUND,
        PREDICATE_TERMINATED,
        frame_violation,
        local_oracle,
        sequential_oracle,
    },
    properties::{alignment_violation, deferred_dispatch_count},
};

/// Largest exhaustive input length, in bytes.
const EXHAUSTIVE_MAX_LENGTH: usize = 10;

#[rstest]
#[case::empty(b"".as_slice(), vec![])]
#[case::one_lf_event(b"a\n\n", vec![3])]
#[case::one_crlf_event(b"a\r\n\r\n", vec![5])]
#[case::cr_only_events(b"a\r\r", vec![3])]
#[case::cr_then_crlf(b"\r\r\n", vec![1, 3])]
#[case::single_lf(b"\n", vec![1])]
#[case::lf_then_cr(b"\n\r", vec![1, 2])]
#[case::lf_then_crlf(b"a\n\r\n", vec![4])]
#[case::two_lf(b"\n\n", vec![1, 2])]
#[case::leading_blank_line(b"\na\n\n", vec![1, 4])]
#[case::two_events(b"data: a\n\ndata: b\n\n", vec![9, 18])]
#[case::trailing_comment_without_blank(b"data: a\n\n: c\n", vec![9, 13])]
#[case::incomplete_final_event(b"data: a\r", vec![8])]
#[case::cr_at_very_end(b"data: a\n\r", vec![9])]
#[case::invalid_utf8(b"data: \xff\n\n", vec![9])]
#[case::bom_then_two_events(b"\xEF\xBB\xBF\n\ndata: a\n\n", vec![5, 14])]
fn named_transcripts_produce_exact_frame_ends(
    #[case] transcript: &[u8],
    #[case] expected: Vec<usize>,
) {
    let ends = event_frame_ends(transcript);
    // Escaped strings so a line-ending regression reads as `\r\n` against
    // `\n` instead of two opaque byte slices.
    let rendered: Vec<String> = ends.iter().map(usize::to_string).collect();
    let expected_rendered: Vec<String> = expected.iter().map(usize::to_string).collect();
    assert_eq_pretty!(
        rendered,
        expected_rendered,
        "frame ends for {:?}",
        transcript.escape_ascii().to_string(),
    );
}

#[rstest]
fn exhaustive_three_way_agreement_covers_every_short_transcript() {
    let mut cases = 0usize;
    for length in 0..=EXHAUSTIVE_MAX_LENGTH {
        for ordinal in 0..3usize.pow(u32::try_from(length).expect("length fits in u32")) {
            let transcript = transcript_from_ordinal(ordinal, length);
            assert_exact_agreement(&transcript);
            cases += 1;
        }
    }

    let expected_cases: usize = (0..=EXHAUSTIVE_MAX_LENGTH)
        .map(|length| 3usize.pow(u32::try_from(length).expect("length fits in u32")))
        .sum();
    assert_eq!(
        cases, expected_cases,
        "the exhaustive loop must visit every enumerated transcript",
    );
    assert_eq!(
        expected_cases, 88_573,
        "the enumerated domain covers all strings over three bytes up to length 10",
    );
}

#[rstest]
fn long_input_scans_far_from_the_start() {
    // One frame end, then a long payload with no dispatch point, then a final
    // dispatch: the scanner state must survive far past its starting region.
    let mut transcript = Vec::from(b"\n".as_slice());
    transcript.extend(std::iter::repeat_n(b'a', 100_000));
    transcript.extend_from_slice(b"\n\n");
    let length = transcript.len();

    assert_eq!(
        event_frame_ends(&transcript),
        vec![1, length],
        "the scanner must keep its state across the long payload",
    );
}

#[rstest]
fn every_line_feed_is_its_own_frame() {
    let transcript = vec![b'\n'; 4];

    let ends = event_frame_ends(&transcript);

    // `elements_are!` reports the first differing position and both values,
    // which a vector equality on a thousand entries buries.
    assert_that!(ends, elements_are![eq(&1), eq(&2), eq(&3), eq(&4)]);
}

#[rstest]
fn mutant_kernel_reporting_every_line_end_fails_alignment() {
    // Splitting a two-line event at its inner line end leaves the first frame
    // holding a data field with no blank line. Fresh-parsed alone, that frame
    // is incomplete, so the property's per-frame clause rejects the mutant.
    let transcript = b"data: a\ndata: b\n\n";

    let violation = alignment_violation(transcript, &every_line_end(transcript));

    assert!(
        violation
            .as_deref()
            .is_some_and(|reason| reason.contains("must parse alone")),
        "splitting a two-line event at its inner line end must fail the per-frame parse, got \
         {violation:?}",
    );
}

#[rstest]
fn cr_terminated_frames_defer_exactly_one_dispatch() {
    // The deferred-dispatch clause is only meaningful if a frame really does
    // defer, so pin the measurement on the shape the CR style generates: two
    // events whose blank lines are lone CRs, with the final blank line an LF so
    // the transcript is complete.
    let transcript = b"data: a\r\rdata: b\n\n";
    let first_frame = transcript
        .get(..9)
        .expect("the first frame is the 9-byte CR-terminated event");

    // The kernel's first frame is `data: a\r\r`: the data line's CR, then the
    // blank line's CR, which the parser cannot resolve until the next byte.
    assert_eq!(
        event_frame_ends(transcript),
        vec![9, 18],
        "the CR-terminated event must end its own frame",
    );
    assert_eq!(
        deferred_dispatch_count(first_frame),
        Some(1),
        "a frame ending in a lone CR must hold back exactly its blank-line dispatch",
    );
    assert_eq!(
        deferred_dispatch_count(b"data: a\n\n"),
        Some(0),
        "a frame ending in an LF has nothing left for finish",
    );
}

#[rstest]
fn alignment_accepts_a_final_frame_that_ends_in_a_lone_cr() {
    // The kernel may end the final frame at a transcript whose blank line is a
    // lone CR. Nothing follows it, so the parser's `finish` releases the event
    // the trailing CR held back, and the clause must count that as deferred
    // rather than as a boundary that crossed an event.
    let transcript = b"data: a\r\r";
    let ends = event_frame_ends(transcript);

    assert_eq!(
        ends,
        vec![9],
        "a CR-terminated final event must end its frame",
    );
    assert_eq!(
        alignment_violation(transcript, &ends),
        None,
        "a final lone-CR frame must satisfy the alignment lemma",
    );
}

#[rstest]
fn mutant_kernel_pushing_every_line_end_fails_sound() {
    let transcript = b"data: a\n\n";

    let violation = frame_violation(transcript, &every_line_end(transcript));

    // Over-reporting line ends produces a frame end that is not a dispatch
    // point (the end of `data: a`), which breaks soundness. Over-reporting can
    // never break gap freedom, because gap freedom constrains only positions
    // *inside* the reported frames.
    assert_eq!(
        violation,
        Some(PREDICATE_SOUND),
        "reporting each line end instead of each dispatch end must break soundness",
    );
}

#[rstest]
fn mutant_kernel_dispatching_only_after_line_feeds_fails_gap_free() {
    // A lone-CR line ending is a dispatch point; a mutant that only dispatches
    // after LF terminates the frame later, leaving dispatch points inside it.
    let transcript = b"\r\r";

    let violation = frame_violation(transcript, &lf_only_dispatch(transcript));

    assert_eq!(
        violation,
        Some(PREDICATE_GAP_FREE),
        "missing a lone-CR dispatch point must break gap freedom",
    );
}

#[rstest]
fn mutant_kernel_splitting_crlf_fails_sound() {
    let transcript = b"a\r\n\r\n";

    let violation = frame_violation(transcript, &crlf_split(transcript));

    assert_eq!(
        violation,
        Some(PREDICATE_SOUND),
        "a frame ending between CR and LF is not a dispatch end",
    );
}

#[rstest]
fn mutant_kernel_missing_final_end_fails_terminated() {
    for transcript in [b"data: a\n\n".as_slice(), b"data: a\r", b"a"] {
        let mut ends = event_frame_ends(transcript);
        ends.pop();

        assert_eq!(
            frame_violation(transcript, &ends),
            Some(PREDICATE_TERMINATED),
            "dropping the final push must break termination for {:?}",
            String::from_utf8_lossy(transcript),
        );
    }
}

#[rstest]
fn well_formed_frame_ends_satisfy_every_postcondition() {
    for transcript in [
        b"".as_slice(),
        b"a\n\n",
        b"a\r\n\r\n",
        b"\r\r\n",
        b"data: a\r",
        b"\xEF\xBB\xBF\n\ndata: a\n\n",
    ] {
        assert_eq!(
            frame_violation(transcript, &event_frame_ends(transcript)),
            None,
            "the kernel must satisfy every postcondition for {:?}",
            String::from_utf8_lossy(transcript),
        );
    }
}

/// Assert the kernel, the local oracle, and the sequential oracle agree.
fn assert_exact_agreement(transcript: &[u8]) {
    let kernel = event_frame_ends(transcript);
    assert_eq!(
        kernel,
        local_oracle(transcript),
        "kernel must equal the definitional oracle for {transcript:?}",
    );
    assert_eq!(
        kernel,
        sequential_oracle(transcript),
        "kernel must equal the sequential oracle for {transcript:?}",
    );
}

/// Decode `ordinal` as a base-3 string of `length` bytes over `[`ALPHABET`]`.
///
/// The repository denies integer division and remainder, so the place values
/// are built up front and consumed from the most significant end. At each
/// position the digit is the number of times its place fits into what remains,
/// which is always `0..3` because the input is below `3^length`.
fn transcript_from_ordinal(ordinal: usize, length: usize) -> Vec<u8> {
    let mut places = Vec::with_capacity(length);
    let mut place = 1usize;
    for _ in 0..length {
        places.push(place);
        place = place.saturating_mul(3);
    }

    let mut transcript = vec![b'\r'; length];
    let mut remaining = ordinal;
    for (byte, &position_place) in transcript.iter_mut().zip(places.iter().rev()) {
        let mut digit = 0usize;
        while remaining >= position_place && digit < 3 {
            remaining -= position_place;
            digit = digit.saturating_add(1);
        }
        *byte = match digit {
            0 => b'\r',
            1 => b'\n',
            _ => b'a',
        };
    }
    transcript
}

/// Mutant kernel: the end of every line, whether or not it dispatches.
fn every_line_end(transcript: &[u8]) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut cursor = 0;
    while cursor < transcript.len() {
        match transcript.get(cursor) {
            Some(b'\n') => {
                ends.push(cursor + 1);
                cursor += 1;
            }
            Some(b'\r') => {
                let terminator = if transcript.get(cursor + 1) == Some(&b'\n') {
                    2
                } else {
                    1
                };
                ends.push(cursor + terminator);
                cursor += terminator;
            }
            _ => cursor += 1,
        }
    }
    push_length_unless_already_last(&mut ends, transcript.len());
    ends
}

/// Mutant kernel: dispatch only after LF-terminated blank lines.
fn lf_only_dispatch(transcript: &[u8]) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut line_start = 0;
    let mut cursor = 0;
    while let Some(&byte) = transcript.get(cursor) {
        if byte == b'\n' || byte == b'\r' {
            let line_end = if byte == b'\r' && transcript.get(cursor + 1) == Some(&b'\n') {
                cursor + 2
            } else {
                cursor + 1
            };
            if cursor == line_start && byte == b'\n' {
                ends.push(line_end);
            }
            cursor = line_end;
            line_start = line_end;
        } else {
            cursor += 1;
        }
    }
    push_length_unless_already_last(&mut ends, transcript.len());
    ends
}

/// Mutant kernel: treat CR and LF as separate terminators even when adjacent.
fn crlf_split(transcript: &[u8]) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut line_start = 0;
    let mut cursor = 0;
    while let Some(&byte) = transcript.get(cursor) {
        if byte == b'\n' || byte == b'\r' {
            if cursor == line_start {
                ends.push(cursor + 1);
            }
            cursor += 1;
            line_start = cursor;
        } else {
            cursor += 1;
        }
    }
    push_length_unless_already_last(&mut ends, transcript.len());
    ends
}

/// Append `length` unless the input is empty or it is already the last end.
fn push_length_unless_already_last(ends: &mut Vec<usize>, length: usize) {
    if length > 0 && ends.last() != Some(&length) {
        ends.push(length);
    }
}
