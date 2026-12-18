//! Unit tests for incremental SSE parsing.
//!
//! Besides the line-ending and fragmented-transcript cases, these tests pin
//! the parser's linear scan: a long line split across many chunks resumes from
//! the saved offset instead of re-reading the buffered prefix on every feed.

use proptest::prelude::*;
use rstest::rstest;
use serde_json::json;

use super::*;

#[rstest]
#[case::single_json(
    b"data: {\"id\":\"chunk\"}\n\n".as_slice(),
    vec![StreamEvent::Data {
        raw: "{\"id\":\"chunk\"}".to_owned(),
        parsed_json: Some(json!({"id": "chunk"})),
    }],
)]
#[case::multiple_data_lines(
    b"data: hello\ndata: world\n\n".as_slice(),
    vec![StreamEvent::Data {
        raw: "hello\nworld".to_owned(),
        parsed_json: None,
    }],
)]
#[case::comment_only(
    b": OPENROUTER PROCESSING\n\n".as_slice(),
    vec![StreamEvent::Comment {
        text: "OPENROUTER PROCESSING".to_owned(),
    }],
)]
#[case::done_marker(
    b"data: [DONE]\n\n".as_slice(),
    vec![StreamEvent::Data {
        raw: "[DONE]".to_owned(),
        parsed_json: None,
    }],
)]
#[case::usage_chunk(
    concat!(
        "data: {\"choices\":[],",
        "\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":1,\"total_tokens\":2}}\n\n",
    )
    .as_bytes(),
    vec![StreamEvent::Data {
        raw: concat!(
            "{\"choices\":[],",
            "\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":1,\"total_tokens\":2}}",
        )
        .to_owned(),
        parsed_json: Some(json!({
            "choices": [],
            "usage": {
                "prompt_tokens": 1,
                "completion_tokens": 1,
                "total_tokens": 2,
            },
        })),
    }],
)]
fn parser_handles_common_events(#[case] transcript: &[u8], #[case] expected: Vec<StreamEvent>) {
    let mut parser = SseParser::default();

    let mut events = parser.feed(transcript).expect("transcript should parse");
    events.extend(parser.finish().expect("transcript should be complete"));
    assert_eq!(events, expected);
}

#[rstest]
#[case(b"data: one\n\n")]
#[case(b"data: one\r\n\r\n")]
#[case(b"data: one\r\r")]
fn parser_handles_line_endings(#[case] transcript: &[u8]) {
    let mut parser = SseParser::default();

    let mut events = parser.feed(transcript).expect("line ending should parse");
    events.extend(parser.finish().expect("transcript should be complete"));
    assert_eq!(
        events,
        vec![StreamEvent::Data {
            raw: "one".to_owned(),
            parsed_json: None,
        }],
    );
}

#[rstest]
fn parser_defers_trailing_cr_until_next_chunk() {
    let mut parser = SseParser::default();
    let first_fragment = b"data: {\"id\":\"chunk\"}\r";

    let first = parser
        .feed(first_fragment)
        .expect("first fragment should wait for CRLF completion");
    assert_eq!(first, Vec::<StreamEvent>::new());
    assert_eq!(
        parser.scanned,
        first_fragment.len() - 1,
        "the trailing CR must stay the resume point so its CRLF partner is not skipped",
    );

    let second = parser
        .feed(b"\n\n")
        .expect("second fragment should complete the event");
    assert_eq!(
        parser.scanned, 0,
        "the completed lines must leave no scan offset behind",
    );
    let mut events = first;
    events.extend(second);
    events.extend(parser.finish().expect("transcript should be complete"));

    assert_eq!(
        events,
        vec![StreamEvent::Data {
            raw: "{\"id\":\"chunk\"}".to_owned(),
            parsed_json: Some(json!({"id": "chunk"})),
        }],
    );
}

#[rstest]
fn line_scan_starts_at_the_saved_offset() {
    // `scanned` is a parser-private invariant: every byte before it has been
    // ruled out as a terminator. A fake newline inside that prefix makes a
    // scan that restarts at zero report a line, while a resumed scan keeps
    // looking past the offset.
    let mut buffer = b"already\nchecked".to_vec();
    let mut scanned = buffer.len();
    buffer.extend_from_slice(&[b'a'; 1024]);

    let result = line_bounds(&buffer, &mut scanned);

    assert!(
        result.is_none(),
        "the scanner must resume at the saved offset, not re-read the prefix: {result:?}",
    );
    assert_eq!(
        scanned,
        buffer.len(),
        "an unterminated scan must leave the offset at the end of the buffer",
    );
}

#[rstest]
fn parser_resumes_a_long_line_across_fragments() {
    let payload_length = 64 * 1024;
    let mut transcript = b"data: ".to_vec();
    transcript.extend(std::iter::repeat_n(b'a', payload_length));
    transcript.extend_from_slice(b"\n\n");

    let mut parser = SseParser::default();
    let mut events = Vec::new();
    let mut fed = 0usize;
    for fragment in transcript.chunks(8 * 1024) {
        events.extend(
            parser
                .feed(fragment)
                .expect("a fragment of a valid transcript must parse"),
        );
        fed += fragment.len();
        let expected_scanned = if fed < transcript.len() { fed } else { 0 };
        assert_eq!(
            parser.scanned, expected_scanned,
            "after feeding {fed} bytes the scan must resume where it stopped",
        );
    }
    events.extend(parser.finish().expect("the transcript is complete"));

    assert_eq!(events.len(), 1, "the long line must dispatch one event");
    let raw = match events.first() {
        Some(StreamEvent::Data { raw, parsed_json }) => {
            assert!(
                parsed_json.is_none(),
                "a bare token is not JSON, got {parsed_json:?}",
            );
            raw
        }
        other => panic!("the transcript must dispatch one data event, got {other:?}"),
    };
    assert_eq!(raw.len(), payload_length, "the whole payload must arrive");
    assert!(
        raw.bytes().all(|byte| byte == b'a'),
        "the payload bytes must be unchanged",
    );
}

#[rstest]
#[case::lf(
    b": OPENROUTER PROCESSING\n\ndata: {\"id\":\"chunk\"}\n\ndata: [DONE]\n\n".as_slice()
)]
#[case::crlf(
    b": OPENROUTER PROCESSING\r\n\r\ndata: {\"id\":\"chunk\"}\r\n\r\ndata: [DONE]\r\n\r\n".as_slice()
)]
fn parser_handles_frames_split_across_every_boundary(#[case] transcript: &[u8]) {
    let expected = parse_all(transcript).expect("baseline parse should succeed");
    for split in 0..=transcript.len() {
        let mut parser = SseParser::default();
        let first = transcript.get(..split).expect("split is in bounds");
        let second = transcript.get(split..).expect("split is in bounds");
        let mut events = parser.feed(first).expect("first fragment should parse");
        events.extend(parser.feed(second).expect("second fragment should parse"));
        events.extend(parser.finish().expect("split transcript should complete"));
        assert_eq!(events, expected, "split at byte {split}");
    }
}

#[rstest]
fn parser_reports_malformed_utf8_without_panicking() {
    let mut parser = SseParser::default();

    let error = parser
        .feed(b"data: \xff\n\n")
        .expect_err("invalid UTF-8 should be rejected");

    assert!(matches!(error, SseParseError::InvalidUtf8(_)));
}

#[rstest]
fn parser_reports_incomplete_final_event() {
    let mut parser = SseParser::default();

    let events = parser
        .feed(b"data: unfinished")
        .expect("pending line has not completed yet");

    assert_eq!(events, Vec::<StreamEvent>::new());
    assert!(matches!(
        parser.finish(),
        Err(SseParseError::IncompleteEvent)
    ));
}

#[rstest]
fn parser_ignores_unknown_fields() {
    let mut parser = SseParser::default();

    let events = parser
        .feed(b"event: message\nid: 1\ndata: kept\n\n")
        .expect("unknown fields should be ignored");

    assert_eq!(
        events,
        vec![StreamEvent::Data {
            raw: "kept".to_owned(),
            parsed_json: None,
        }],
    );
}

proptest! {
    #[test]
    fn fragmented_valid_transcripts_match_unfragmented(
        chunks in proptest::collection::vec("[a-z]{0,16}", 0..10),
        split_points in proptest::collection::vec(0usize..200, 0..20),
    ) {
        let transcript = build_transcript(chunks);
        let expected = parse_all(&transcript)?;

        let mut parser = SseParser::default();
        let mut events = Vec::new();
        let mut cursor = 0;
        for requested_split in split_points {
            let split = requested_split.min(transcript.len());
            if split < cursor {
                continue;
            }
            let fragment = transcript.get(cursor..split).unwrap_or_default();
            events.extend(parser.feed(fragment)?);
            cursor = split;
        }
        let remainder = transcript.get(cursor..).unwrap_or_default();
        events.extend(parser.feed(remainder)?);
        events.extend(parser.finish()?);

        prop_assert_eq!(events, expected);
    }
}

fn parse_all(transcript: &[u8]) -> Result<Vec<StreamEvent>, SseParseError> {
    let mut parser = SseParser::default();
    let mut events = parser.feed(transcript)?;
    events.extend(parser.finish()?);
    Ok(events)
}

fn build_transcript(chunks: Vec<String>) -> Vec<u8> {
    let mut transcript = String::new();
    for chunk in chunks {
        transcript.push_str("data: ");
        transcript.push_str(&chunk);
        transcript.push_str("\n\n");
    }
    transcript.into_bytes()
}
