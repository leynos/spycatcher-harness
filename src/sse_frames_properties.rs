//! Property tests for the frame kernel and its refinement to the SSE parser.
//!
//! Two families live here. The frame properties restate the postconditions over
//! arbitrary bytes: frames are non-empty, concatenate to the input, and match
//! both oracles. The alignment properties generate structured transcripts whose
//! frames are each fed to a fresh [`SseParser`], the parser replay and recording
//! already share, so a frame end that split an event shows up as a parse
//! difference rather than as an abstract-model disagreement.

use proptest::prelude::*;

use super::*;
use crate::{
    cassette::StreamEvent,
    sse::SseParser,
    sse_frames::oracles::{frame_violation, local_oracle, sequential_oracle},
};

proptest! {
    #[test]
    fn frames_concatenate_to_the_transcript(
        transcript in proptest::collection::vec(any::<u8>(), 0usize..4096),
    ) {
        let ends = event_frame_ends(&transcript);
        let mut cursor = 0;
        let mut rebuilt = Vec::with_capacity(transcript.len());
        for end in &ends {
            prop_assert!(*end > cursor, "frame ends must strictly increase");
            prop_assert!(*end <= transcript.len(), "frame ends must stay in bounds");
            let frame = transcript.get(cursor..*end).unwrap_or_default();
            rebuilt.extend_from_slice(frame);
            cursor = *end;
        }
        prop_assert_eq!(rebuilt, transcript, "frames must rebuild the transcript exactly");
    }

    #[test]
    fn frames_satisfy_every_postcondition(
        transcript in proptest::collection::vec(any::<u8>(), 0usize..4096),
    ) {
        let ends = event_frame_ends(&transcript);
        prop_assert_eq!(frame_violation(&transcript, &ends), None);
    }

    #[test]
    fn kernel_agrees_with_both_oracles(
        transcript in proptest::collection::vec(any::<u8>(), 0usize..1024),
    ) {
        let ends = event_frame_ends(&transcript);
        prop_assert_eq!(&ends, &local_oracle(&transcript));
        prop_assert_eq!(&ends, &sequential_oracle(&transcript));
    }

    #[test]
    fn byte_class_invariance_holds(
        pattern in proptest::collection::vec(0u8..3, 0usize..64),
        // Exclude the two terminators: a filler equal to CR or LF would change
        // the byte's class, which is a different input rather than the same
        // class under a different value.
        filler in any::<u8>().prop_filter("filler must not be a terminator", |byte| {
            *byte != b'\r' && *byte != b'\n'
        }),
    ) {
        // The kernel distinguishes only CR and LF from every other byte, so
        // replacing the filler byte must not change the frame ends.
        let with_letter = render_pattern(&pattern, b'a');
        let with_filler = render_pattern(&pattern, filler);
        prop_assert_eq!(event_frame_ends(&with_letter), event_frame_ends(&with_filler));
    }

    #[test]
    fn frame_count_is_bounded_by_terminators(
        transcript in proptest::collection::vec(any::<u8>(), 0usize..4096),
    ) {
        let ends = event_frame_ends(&transcript);
        let terminators = transcript
            .iter()
            .filter(|byte| **byte == b'\n' || **byte == b'\r')
            .count();
        prop_assert!(
            ends.len() <= terminators + 1,
            "each frame end must come from a terminator or the final position",
        );
    }
}

proptest! {
    #[test]
    fn every_frame_is_a_parseable_event_group(transcript in structured_transcript()) {
        let ends = event_frame_ends(&transcript);
        let frames = frames_of(&transcript, &ends);
        prop_assert!(!frames.is_empty(), "a non-empty transcript has at least one frame");

        let whole = parse_whole(&transcript).expect("generated transcripts must parse");
        let mut combined = Vec::new();
        let mut rebuilt = Vec::with_capacity(transcript.len());
        for frame in &frames {
            prop_assert!(!frame.is_empty(), "frames are non-empty");
            let parsed = parse_frame(frame).expect("every generated frame must parse alone");
            combined.extend(parsed);
            rebuilt.extend_from_slice(frame);
        }
        prop_assert_eq!(rebuilt, transcript);
        prop_assert_eq!(
            combined,
            whole,
            "concatenating per-frame events must equal parsing the whole transcript",
        );
    }
}

/// Renders a three-symbol pattern with `filler` standing in for `'a'`.
fn render_pattern(pattern: &[u8], filler: u8) -> Vec<u8> {
    pattern
        .iter()
        .map(|symbol| match symbol {
            0 => b'\r',
            1 => b'\n',
            _ => filler,
        })
        .collect()
}

/// Returns the frames described by `ends`.
fn frames_of(transcript: &[u8], ends: &[usize]) -> Vec<Vec<u8>> {
    let mut frames = Vec::with_capacity(ends.len());
    let mut cursor = 0;
    for end in ends {
        frames.push(transcript.get(cursor..*end).unwrap_or_default().to_vec());
        cursor = *end;
    }
    frames
}

/// Parses a complete transcript with the production SSE parser.
fn parse_whole(transcript: &[u8]) -> Result<Vec<StreamEvent>, crate::sse::SseParseError> {
    let mut parser = SseParser::default();
    let mut events = parser.feed(transcript)?;
    events.extend(parser.finish()?);
    Ok(events)
}

/// Parses one frame with a fresh parser, returning `None` when it is incomplete.
fn parse_frame(frame: &[u8]) -> Option<Vec<StreamEvent>> {
    let mut parser = SseParser::default();
    let mut events = parser.feed(frame).ok()?;
    events.extend(parser.finish().ok()?);
    Some(events)
}

/// Generates a complete SSE transcript with one terminator style.
///
/// Each transcript picks a style (LF, CRLF, CR, or mixed) and at least two
/// events, so multi-frame cases are generated by construction. Generation rules
/// keep every transcript parseable by `SseParser::finish`: a blank LF line never
/// follows a CR-terminated line (that would fuse into one CRLF), and the final
/// line is terminated by LF or CRLF because `finish` reports a CR-terminated
/// trailing non-blank line as incomplete.
fn structured_transcript() -> impl Strategy<Value = Vec<u8>> {
    (0u8..4, 2usize..6)
        .prop_flat_map(|(style, event_count)| {
            (
                Just(style),
                proptest::collection::vec(
                    proptest::collection::vec(field_line(), 1usize..4),
                    event_count,
                ),
            )
        })
        .prop_map(|(style, events)| render_transcript(style, &events))
}

/// Generates one SSE field line from the kinds the parser accepts.
fn field_line() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z]{0,8}".prop_map(|payload| format!("data: {payload}")),
        "[a-z]{0,8}".prop_map(|payload| format!("data:{payload}")),
        "[A-Z ]{0,8}".prop_map(|text| format!(": {text}")),
        "[a-z]{0,8}".prop_map(|name| format!("event: {name}")),
        "[0-9]{1,4}".prop_map(|id| format!("id: {id}")),
        "[0-9]{1,4}".prop_map(|delay| format!("retry: {delay}")),
        "[a-z]{0,8}".prop_map(|value| format!("unknown: {value}")),
    ]
}

/// Returns the terminator text for the chosen style at a given line.
fn terminator(style: u8, line_index: usize) -> &'static str {
    match style {
        0 => "\n",
        1 => "\r\n",
        2 => "\r",
        // Alternate between CRLF and LF without a remainder operation, which
        // this crate denies.
        _ if line_index.trailing_zeros() != 0 || line_index == 0 => "\r\n",
        _ => "\n",
    }
}

/// Renders a complete transcript, ending each event with an LF blank line.
fn render_transcript(style: u8, events: &[Vec<String>]) -> Vec<u8> {
    let mut transcript = String::new();
    let mut line_index = 0;
    for event in events {
        let last_field = event.len().saturating_sub(1);
        for (field_index, line) in event.iter().enumerate() {
            transcript.push_str(line);
            // A CR-terminated final field would fuse with the blank line's LF.
            let field_style = if style == 2 && field_index == last_field {
                0
            } else {
                style
            };
            transcript.push_str(terminator(field_style, line_index));
            line_index += 1;
        }
        transcript.push_str(terminator(0, line_index));
        line_index += 1;
    }
    transcript.into_bytes()
}
