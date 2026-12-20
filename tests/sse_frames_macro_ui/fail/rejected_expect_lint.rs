//! Rejects a kernel expecting a lint other than `clippy::indexing_slicing`.

#[macro_use]
#[path = "../../../src/sse_frames_macros.rs"]
mod sse_frames_macros;

verified_kernel_function! {
    #[expect(
        clippy::needless_return,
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
