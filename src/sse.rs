//! Incremental parser for Server-Sent Events byte transcripts.
//!
//! The recorder feeds upstream byte chunks into this parser while preserving
//! the original bytes separately. The parser owns only SSE framing policy:
//! comments are emitted as comment events, `data:` lines are joined according
//! to the `EventSource` rules, and valid JSON data payloads are parsed for
//! cassette consumers.

use std::str::Utf8Error;

use crate::cassette::StreamEvent;

/// Incremental parser for UTF-8 Server-Sent Events streams.
#[derive(Debug, Default)]
pub(crate) struct SseParser {
    /// Incomplete bytes retained across upstream chunks.
    buffer: Vec<u8>,
    /// Offset into `buffer` before which no line terminator has been found.
    ///
    /// Resuming the scan here keeps a single long line split across many
    /// chunks to one pass over its bytes instead of one pass per chunk.
    scanned: usize,
    /// Data fields awaiting a blank-line event dispatch.
    data_lines: Vec<String>,
}

/// Parser failures for malformed SSE byte streams.
#[derive(Debug, thiserror::Error)]
pub(crate) enum SseParseError {
    /// A line in the stream was not valid UTF-8.
    #[error("SSE stream contained invalid UTF-8: {0}")]
    InvalidUtf8(#[from] Utf8Error),
    /// The stream ended while a line or event was still incomplete.
    #[error("SSE stream ended before the final event was complete")]
    IncompleteEvent,
}

impl SseParser {
    /// Feeds one byte fragment and returns completed events.
    ///
    /// # Errors
    ///
    /// Returns [`SseParseError::InvalidUtf8`] when a completed line is not
    /// UTF-8.
    pub(crate) fn feed(&mut self, bytes: &[u8]) -> Result<Vec<StreamEvent>, SseParseError> {
        self.buffer.extend_from_slice(bytes);
        let mut events = Vec::new();
        while let Some(line) = self.pop_line()? {
            self.consume_line(&line, &mut events);
        }
        Ok(events)
    }

    /// Completes parsing after upstream EOF.
    ///
    /// Returns any events held back by a deferred trailing carriage return.
    ///
    /// # Errors
    ///
    /// Returns [`SseParseError::IncompleteEvent`] if bytes or data fields were
    /// left pending without a blank-line dispatch.
    pub(crate) fn finish(&mut self) -> Result<Vec<StreamEvent>, SseParseError> {
        let mut events = Vec::new();
        if self.buffer.as_slice() == *b"\r" {
            self.buffer.clear();
            self.scanned = 0;
            self.dispatch_event(&mut events);
        }
        if self.buffer.is_empty() && self.data_lines.is_empty() {
            Ok(events)
        } else {
            Err(SseParseError::IncompleteEvent)
        }
    }

    /// Removes one complete UTF-8 line while retaining an incomplete suffix.
    /// For example, buffering `b"data:x\nnext"` returns `Ok(Some("data:x".to_owned()))`
    /// and retains `b"next"` for a later chunk.
    fn pop_line(&mut self) -> Result<Option<String>, SseParseError> {
        let Some((line_end, drain_to)) = line_bounds(&self.buffer, &mut self.scanned) else {
            return Ok(None);
        };
        let line_bytes = self.buffer.get(..line_end).unwrap_or_default();
        let line = std::str::from_utf8(line_bytes)?.to_owned();
        self.buffer.drain(..drain_to);
        // The next line starts at the front of the remaining buffer.
        self.scanned = 0;
        Ok(Some(line))
    }

    /// Interprets a completed SSE line and appends any emitted event.
    /// For example, consuming `"data: hello"` queues `"hello"`; a subsequent empty
    /// line dispatches an event containing those data bytes.
    fn consume_line(&mut self, line: &str, events: &mut Vec<StreamEvent>) {
        if line.is_empty() {
            self.dispatch_event(events);
        } else if let Some(comment) = line.strip_prefix(':') {
            events.push(StreamEvent::Comment {
                text: strip_optional_space(comment).to_owned(),
            });
        } else if let Some(value) = field_value(line, "data") {
            self.data_lines.push(value.to_owned());
        }
    }

    /// Emits pending data fields as one event after a blank line.
    /// For example, pending `"hello"` and `"world"` fields emit one event with bytes
    /// `b"hello\nworld"`, then clear the pending fields.
    fn dispatch_event(&mut self, events: &mut Vec<StreamEvent>) {
        if self.data_lines.is_empty() {
            return;
        }
        let raw = self.data_lines.join("\n");
        let parsed_json = serde_json::from_str(&raw).ok();
        events.push(StreamEvent::Data { raw, parsed_json });
        self.data_lines.clear();
    }
}

/// Returns a named SSE field's value after its optional leading space.
///
/// For example, `field_value("data: hello", "data")` returns `Some("hello")`,
/// whereas `field_value("event: update", "data")` returns `None` because the
/// requested field is absent.
fn field_value<'a>(line: &'a str, expected_field: &str) -> Option<&'a str> {
    let (field, value) = line.split_once(':').map_or((line, ""), |(field, value)| {
        (field, strip_optional_space(value))
    });
    (field == expected_field).then_some(value)
}

/// Removes only the single optional space allowed after an SSE colon.
///
/// For example, `strip_optional_space(" value")` returns `"value"`, while
/// `strip_optional_space("  value")` returns `" value"`, retaining the second space.
fn strip_optional_space(value: &str) -> &str { value.strip_prefix(' ').unwrap_or(value) }

/// Locates a complete line and its terminator, resuming from `scanned`.
///
/// The first offset excludes the terminator; the second is the number of bytes
/// consumed including it. If no complete line is present, `scanned` is left at
/// the resume offset: the start of a trailing CR, which the next chunk may
/// complete as CRLF, or the end of the buffer.
///
/// For example, with `scanned == 0`, `line_bounds(b"data:x\r\n", &mut scanned)`
/// returns `Some((6, 8))`, while `line_bounds(b"data:x\r", &mut scanned)`
/// returns `None` and leaves `scanned == 6` until the next chunk establishes
/// whether the trailing CR starts a CRLF terminator.
fn line_bounds(buffer: &[u8], scanned: &mut usize) -> Option<(usize, usize)> {
    let mut index = *scanned;
    while let Some(byte) = buffer.get(index) {
        match *byte {
            b'\n' => return Some((index, index + 1)),
            b'\r' => {
                let next = index + 1;
                return match buffer.get(next) {
                    Some(&b'\n') => Some((index, index + 2)),
                    Some(_) => Some((index, index + 1)),
                    // A trailing CR may be the first half of CRLF split across chunks;
                    // keep it as the resume point so the next feed re-examines it.
                    None => {
                        *scanned = index;
                        None
                    }
                };
            }
            _ => index += 1,
        }
    }
    *scanned = index;
    None
}

#[cfg(test)]
#[path = "sse_tests.rs"]
mod tests;
