//! Compile-time contract tests for the frame-kernel macro.
//!
//! `verified_kernel_function!` is crate-private and has two arms selected by
//! `cfg(verus_keep_ghost)`: Cargo compiles the plain arm, and the pinned Verus
//! driver compiles the ghost arm. These fixtures load the real macro source by
//! `#[path]`, so the plain arm's accepted grammar and its rejection of malformed
//! invocations are pinned without widening the crate's public surface. The
//! ghost arm remains covered by `make verus`.

/// Runs the compile-pass and compile-fail fixtures for the macro grammar.
#[test]
fn verified_kernel_function_grammar_is_enforced() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/sse_frames_macro_ui/pass/*.rs");
    cases.compile_fail("tests/sse_frames_macro_ui/fail/*.rs");
}
