//! Deliberately false proof: the self-test requires Verus to reject it.
//!
//! If this file ever verifies, the gate is not running the verifier, so a
//! genuine regression in the frame kernel could pass unnoticed.

use vstd::prelude::*;

verus! {

/// Asserts something false for every call, so verification must fail.
proof fn smoke() {
    assert(1u8 + 1u8 == 3u8);
}

} // verus!

fn main() {}
