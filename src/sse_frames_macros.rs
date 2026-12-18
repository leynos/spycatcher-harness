//! Dual-expansion macros for the Server-Sent Events frame-boundary kernel.
//!
//! This module is the child of `src/sse_frames.rs`, which declares it with
//! `#[macro_use]`. It provides the single `verified_kernel_function!` macro
//! that module invokes to define `event_frame_ends` once for both compilers: a
//! kernel writes its body once. Cargo compiles the plain Rust form; Verus
//! compiles the same body inside `verus!` with its contract, loop invariant, and
//! `decreases` clause. Every attribute the kernel may carry is matched
//! literally, so a kernel cannot smuggle in an annotation that only one
//! expansion ever sees.
//!
//! The loop shape is fixed (`before` / `while invariant decreases` / `after`)
//! because Verus must place the invariant and `decreases` tokens itself; a plain
//! `while ... invariant` written inside the body is rejected by the Rust parser
//! before the proof ever runs.
//!
//! The single accepted attribute is `#[expect(clippy::indexing_slicing, ...)]`.
//! The kernel indexes a byte slice by a scanned cursor, and the `get`-and-`match`
//! rewrite that Clippy prefers produces closures and control flow the Verus
//! subset handles poorly. The suppression is item-scoped and its reason comes
//! from the kernel, so it cannot silently spread.
//!
//! `verus_keep_ghost`, declared as a check-cfg value in `Cargo.toml`, selects
//! the arm: `prover-tools verus run` sets it for proof builds, while ordinary
//! Cargo builds take the plain arm.

/// Emits the plain Rust form of a frame kernel for Cargo builds.
#[cfg(not(verus_keep_ghost))]
macro_rules! verified_kernel_function {
    (
        $(#[doc = $doc:expr])*
        $(#[must_use])?
        #[expect(clippy::indexing_slicing, reason = $reason:expr)]
        $visibility:vis fn $name:ident($($arguments:tt)*) -> $result:ty;
        ensures($result_name:ident => $($postcondition:tt)*);
        before { $($before:tt)* }
        while ($condition:expr) invariant($($invariant:tt)*) decreases($($decreases:tt)*) {
            $($loop_body:tt)*
        }
        after { $($after:tt)* }
    ) => {
        $(#[doc = $doc])*
        #[must_use]
        #[expect(clippy::indexing_slicing, reason = $reason)]
        $visibility fn $name($($arguments)*) -> $result {
            $($before)*
            while $condition {
                $($loop_body)*
            }
            $($after)*
        }
    };
}

/// Emits the same kernel body inside `verus!` with its contract and invariants.
#[cfg(verus_keep_ghost)]
macro_rules! verified_kernel_function {
    (
        $(#[doc = $doc:expr])*
        $(#[must_use])?
        #[expect(clippy::indexing_slicing, reason = $reason:expr)]
        $visibility:vis fn $name:ident($($arguments:tt)*) -> $result:ty;
        ensures($result_name:ident => $($postcondition:tt)*);
        before { $($before:tt)* }
        while ($condition:expr) invariant($($invariant:tt)*) decreases($($decreases:tt)*) {
            $($loop_body:tt)*
        }
        after { $($after:tt)* }
    ) => {
        verus! {
            $(#[doc = $doc])*
            #[must_use]
            #[expect(clippy::indexing_slicing, reason = $reason)]
            $visibility fn $name($($arguments)*) -> ($result_name: $result)
                ensures $($postcondition)*
            {
                $($before)*
                while $condition
                    invariant $($invariant)*
                    decreases $($decreases)*
                {
                    $($loop_body)*
                }
                $($after)*
            }
        }
    };
}
