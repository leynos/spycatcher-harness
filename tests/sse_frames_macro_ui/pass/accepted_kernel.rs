//! Accepted plain-arm expansion of `verified_kernel_function!`.
//!
//! The fixture loads the macro's real source through `#[path]`, so the Cargo
//! arm's accepted grammar is proved without exporting the macro publicly.

#[macro_use]
#[path = "../../../src/sse_frames_macros.rs"]
mod sse_frames_macros;

verified_kernel_function! {
    /// Counts the line-feed bytes in `bytes`.
    #[must_use]
    #[expect(
        clippy::indexing_slicing,
        reason = "the loop bound keeps cursor inside bytes"
    )]
    fn count_line_feeds(bytes: &[u8]) -> usize;
    ensures(result => result <= bytes.len());
    before {
        let mut count = 0usize;
        let mut cursor = 0usize;
    }
    while (cursor < bytes.len()) invariant(cursor <= bytes.len()) decreases(bytes.len() - cursor) {
        if bytes[cursor] == b'\n' {
            count += 1;
        }
        cursor += 1;
    }
    after {
        count
    }
}

fn main() {
    assert_eq!(count_line_feeds(b"a\nb\n"), 2);
    assert_eq!(count_line_feeds(b""), 0);
}
