//! Root entry point for the production-used Verus kernels.
//!
//! The frame kernel is included from its production module with `#[path]`
//! rather than reimplemented: a proof about a parallel model would prove
//! nothing about the bytes replay actually emits.

use vstd::prelude::*;

verus! {

/// The frame specification. Declared first because the kernel's contracts name
/// its predicates through the crate root.
#[path = "sse_frames_spec.rs"]
pub mod frames_spec;

/// The production frame kernel, included so the specification constrains the
/// body the replay adapter calls.
#[path = "../src/sse_frames.rs"]
pub mod production_frames;

#[path = "sse_frames_witnesses.rs"]
mod frames_witnesses;

} // verus!

fn main() {}
