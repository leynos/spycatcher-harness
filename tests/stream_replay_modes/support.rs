//! Shared fixtures and assertions for the stream replay mode feature.
//!
//! The transcript is deliberately non-canonical: CRLF terminators, an `event:`
//! field the parser discards, and no space after the first `data:`. A mode swap
//! that fell back to serializing events would therefore fail the byte
//! comparison rather than coincidentally matching.

use std::error::Error;

use crate::record_helpers::ClientResponse;

/// A CRLF transcript with an event field and a spaceless first data line.
pub(crate) const CRLF_TRANSCRIPT: &[u8] = b"event: chunk\r\ndata:{\"id\":\"chunk-1\",\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\r\n\r\n: OPENROUTER PROCESSING\r\n\r\ndata: [DONE]\r\n\r\n";

/// The canonical rendering parsed mode produces for [`CRLF_TRANSCRIPT`].
pub(crate) const CANONICAL_BODY: &[u8] = b"data: {\"id\":\"chunk-1\",\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\n: OPENROUTER PROCESSING\n\ndata: [DONE]\n\n";

/// Compares bytes, reporting both as escaped text so line endings are visible.
pub(crate) fn assert_byte_equality(
    actual: &[u8],
    expected: &[u8],
    field: &str,
) -> Result<(), Box<dyn Error>> {
    if actual == expected {
        return Ok(());
    }
    Err(std::io::Error::other(format!(
        "{field}: expected {:?}, got {:?}",
        String::from_utf8_lossy(expected),
        String::from_utf8_lossy(actual),
    ))
    .into())
}

/// Asserts a response header contains `expected` for the named header.
pub(crate) fn response_headers_contain(
    response: &ClientResponse,
    header: &str,
    expected: &str,
) -> Result<(), Box<dyn Error>> {
    let found = response.headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case(header) && value.to_ascii_lowercase().contains(expected)
    });
    if found {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "expected header {header:?} to contain {expected:?}; headers were {:?}",
            response.headers,
        ))
        .into())
    }
}

/// Asserts the replay error body names `expected_kind`.
pub(crate) fn assert_error_kind(body: &[u8], expected_kind: &str) -> Result<(), Box<dyn Error>> {
    let value: serde_json::Value = serde_json::from_slice(body)?;
    let actual = value
        .get("error")
        .and_then(|error| error.get("kind"))
        .and_then(serde_json::Value::as_str);
    if actual == Some(expected_kind) {
        return Ok(());
    }
    Err(std::io::Error::other(format!(
        "expected error kind {expected_kind:?}, got {actual:?}: {}",
        String::from_utf8_lossy(body),
    ))
    .into())
}
