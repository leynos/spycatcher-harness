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
    sse_frames::{
        oracles::{frame_violation, local_oracle, sequential_oracle},
        transcript::structured_transcript,
    },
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
        let violation = alignment_violation(&transcript, &ends);
        prop_assert_eq!(violation, None);
    }
}

/// Reports why `transcript` split at `ends` fails `L-FRAME-ALIGNMENT`.
///
/// The lemma has three clauses, checked here in order. Each frame is fed to a
/// fresh parser and `finish`ed, and the per-frame events must concatenate to
/// the whole transcript's events. The whole transcript is then fed to one
/// parser frame by frame: every event must arrive on the feed of the frame that
/// produced it, or exactly one feed later when that frame ends in a lone CR. The
/// converse is required too, so a framing that concatenates and parses
/// correctly still fails if its boundaries sit away from the dispatch points.
///
/// Returns `None` when the lemma holds, so callers can assert equality rather
/// than reason about a panic message.
pub(super) fn alignment_violation(transcript: &[u8], ends: &[usize]) -> Option<String> {
    let framing = Framing { transcript, ends };
    check_alignment(&framing).err()
}

/// A transcript paired with the frame ends under test.
struct Framing<'a> {
    /// The whole transcript the frames were cut from.
    transcript: &'a [u8],
    /// The frame ends to check, as exclusive byte offsets.
    ends: &'a [usize],
}

/// A description of the first clause of `L-FRAME-ALIGNMENT` that fails.
type Violation = String;

/// Runs every clause of `L-FRAME-ALIGNMENT`, stopping at the first failure.
fn check_alignment(framing: &Framing<'_>) -> Result<(), Violation> {
    let frames = frames_of(framing);
    check_partition(framing, &frames)?;
    let whole = parse_whole(framing.transcript)
        .map_err(|error| format!("the whole transcript must parse: {error:?}"))?;
    let per_frame = parse_each_frame(&frames)?;
    if per_frame.concat() != whole {
        return Err("per-frame events must equal the whole transcript's events".to_owned());
    }
    check_streaming(&frames, &per_frame, &whole)
}

/// Checks that the frames are a non-empty, exact partition of the transcript.
fn check_partition(framing: &Framing<'_>, frames: &[Vec<u8>]) -> Result<(), Violation> {
    if frames.is_empty() || frames.iter().any(Vec::is_empty) {
        return Err("frames must be non-empty and cover a non-empty transcript".to_owned());
    }
    if frames.concat() != framing.transcript {
        return Err("frames must concatenate to the transcript".to_owned());
    }
    Ok(())
}

/// Parses each frame alone, failing on the first incomplete one.
fn parse_each_frame(frames: &[Vec<u8>]) -> Result<Vec<Vec<StreamEvent>>, Violation> {
    frames
        .iter()
        .map(|frame| {
            parse_frame(frame).ok_or_else(|| {
                format!(
                    "frame {:?} must parse alone",
                    String::from_utf8_lossy(frame),
                )
            })
        })
        .collect()
}

/// Checks the whole transcript fed to one parser, frame by frame.
fn check_streaming(
    frames: &[Vec<u8>],
    per_frame: &[Vec<StreamEvent>],
    whole: &[StreamEvent],
) -> Result<(), Violation> {
    let (streamed, fresh_tags) = stream_frame_by_frame(frames, per_frame)
        .ok_or_else(|| "the frame-by-frame feed must succeed".to_owned())?;
    if streamed.iter().map(|(_, event)| event).ne(whole.iter()) {
        return Err("streaming events must equal the whole transcript's events".to_owned());
    }
    check_no_event_crosses_a_frame_end(frames, &fresh_tags, &streamed)
}

/// An event paired with the index of the feed that released it.
type StreamedEvent = (usize, StreamEvent);

/// The frame-by-frame stream and the per-event tags the fresh parses predict.
type StreamedResult = (Vec<StreamedEvent>, Vec<usize>);

/// Feeds `frames` to one parser, tagging each event with the feed it arrived on.
///
/// A final tag equal to `frames.len()` means the event was released by
/// `finish`, which is the deferred dispatch of a CR-terminated final frame.
fn stream_frame_by_frame(
    frames: &[Vec<u8>],
    per_frame: &[Vec<StreamEvent>],
) -> Option<StreamedResult> {
    let mut parser = SseParser::default();
    let mut streamed = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let events = parser.feed(frame).ok()?;
        streamed.extend(events.into_iter().map(|event| (index, event)));
    }
    let released = parser.finish().ok()?;
    streamed.extend(released.into_iter().map(|event| (frames.len(), event)));
    // The fresh parses already counted each frame's events, so the tags say
    // which frame an event belongs to before the streaming feed is consulted.
    let fresh_tags = per_frame
        .iter()
        .enumerate()
        .flat_map(|(index, events)| std::iter::repeat_n(index, events.len()))
        .collect();
    Some((streamed, fresh_tags))
}

/// Checks that the only lagged events are the dispatches deferred by a lone CR.
///
/// An event may arrive at most one feed after the frame that produced it, and
/// only when that frame ends in a lone CR: the parser cannot know the trailing
/// CR ended the line until the next byte arrives. The converse is required too.
/// Each frame must defer exactly the dispatches its own trailing terminator
/// holds back, which is what [`deferred_dispatch_count`] measures, so no event
/// is carried across a frame end that does not explain it.
fn check_no_event_crosses_a_frame_end(
    frames: &[Vec<u8>],
    fresh_tags: &[usize],
    streamed: &[StreamedEvent],
) -> Result<(), Violation> {
    let lagged_counts = count_lagged_events(frames, fresh_tags, streamed)?;
    check_deferred_counts(frames, &lagged_counts)
}

/// Counts, per frame, the events that arrived one feed later than expected.
fn count_lagged_events(
    frames: &[Vec<u8>],
    fresh_tags: &[usize],
    streamed: &[StreamedEvent],
) -> Result<Vec<usize>, Violation> {
    let mut lagged_counts = vec![0usize; frames.len()];
    for (position, (feed_tag, _)) in streamed.iter().enumerate() {
        let fresh_tag = fresh_tags
            .get(position)
            .copied()
            .ok_or_else(|| format!("event {position} has no producing frame"))?;
        if *feed_tag == fresh_tag {
            continue;
        }
        if !is_deferred_by_lone_cr(frames, fresh_tag, *feed_tag) {
            return Err(format!(
                "event {position} arrived on feed {feed_tag}, not the frame {fresh_tag} that \
                 produced it",
            ));
        }
        let count = lagged_counts
            .get_mut(fresh_tag)
            .ok_or_else(|| format!("frame {fresh_tag} is out of range"))?;
        *count += 1;
    }
    Ok(lagged_counts)
}

/// Reports whether `feed_tag` is the deferred release of `fresh_tag`'s event.
fn is_deferred_by_lone_cr(frames: &[Vec<u8>], fresh_tag: usize, feed_tag: usize) -> bool {
    feed_tag == fresh_tag + 1
        && frames
            .get(fresh_tag)
            .and_then(|frame| frame.last())
            .is_some_and(|byte| *byte == b'\r')
}

/// Requires every frame to lag exactly the dispatches its terminator defers.
fn check_deferred_counts(frames: &[Vec<u8>], lagged_counts: &[usize]) -> Result<(), Violation> {
    for (index, frame) in frames.iter().enumerate() {
        let expected = deferred_dispatch_count(frame)
            .ok_or_else(|| format!("frame {index} must be complete on its own"))?;
        let lagged = lagged_counts.get(index).copied().unwrap_or_default();
        if lagged != expected {
            return Err(format!(
                "frame {index} deferred {lagged} events but its trailing terminator holds back \
                 {expected}"
            ));
        }
    }
    Ok(())
}

/// Returns how many events a frame's trailing terminator defers.
///
/// Feeding the frame releases every event its complete lines dispatch. Only a
/// trailing lone CR leaves an event for `finish`, and that one event is what a
/// streaming parser releases on the following feed.
pub(super) fn deferred_dispatch_count(frame: &[u8]) -> Option<usize> {
    let mut parser = SseParser::default();
    parser.feed(frame).ok()?;
    Some(parser.finish().ok()?.len())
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

/// Returns the frames described by the framing's ends.
fn frames_of(framing: &Framing<'_>) -> Vec<Vec<u8>> {
    let mut frames = Vec::with_capacity(framing.ends.len());
    let mut cursor = 0;
    for end in framing.ends {
        frames.push(
            framing
                .transcript
                .get(cursor..*end)
                .unwrap_or_default()
                .to_vec(),
        );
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
