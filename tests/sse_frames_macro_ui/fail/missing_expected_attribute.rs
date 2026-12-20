//! Rejects a kernel that omits the required indexing-slicing expectation.

#[macro_use]
#[path = "../../../src/sse_frames_macros.rs"]
mod sse_frames_macros;

verified_kernel_function! {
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
