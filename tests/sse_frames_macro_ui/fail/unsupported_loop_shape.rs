//! Rejects a kernel whose loop omits the invariant and decreases clauses.

#[macro_use]
#[path = "../../../src/sse_frames_macros.rs"]
mod sse_frames_macros;

verified_kernel_function! {
    #[expect(
        clippy::indexing_slicing,
        reason = "the loop bound keeps cursor inside bytes"
    )]
    fn rejected(bytes: &[u8]) -> usize;
    ensures(result => result <= bytes.len());
    before {
        let mut result = 0usize;
    }
    while (result < bytes.len()) {
        result += 1;
    }
    after {
        result
    }
}

fn main() {}
