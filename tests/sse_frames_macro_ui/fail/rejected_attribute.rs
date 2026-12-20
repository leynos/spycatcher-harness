//! Rejects a kernel carrying an attribute outside the accepted grammar.

#[macro_use]
#[path = "../../../src/sse_frames_macros.rs"]
mod sse_frames_macros;

verified_kernel_function! {
    #[allow(dead_code)]
    #[expect(
        clippy::indexing_slicing,
        reason = "the loop bound keeps cursor inside bytes"
    )]
    fn rejected(bytes: &[u8]) -> usize;
    ensures(result => result <= bytes.len());
    before {
        let result = 0usize;
    }
    while (false) invariant(true) decreases(0usize) {}
    after {
        result
    }
}

fn main() {}
