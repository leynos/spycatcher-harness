//! Make assignment timing, comment parsing, and shell quoting cases.
//!
//! These fixtures pin the parts of Make and shell syntax that can hide a
//! broken command: immediate expansion, simple-variable appends, backslash
//! comment parity, and shell-expanded suppressing options.

use rstest::rstest;

use super::{
    Wiring,
    good::{GOOD_MAKEFILE, GOOD_WORKFLOW},
    wiring_problem,
};

/// Asserts that the wiring validator rejects a Makefile for its CLI command.
fn assert_prover_tools_rejected(makefile: &str) {
    let found = wiring_problem(&Wiring::new(makefile, GOOD_WORKFLOW.to_owned()))
        .expect("the validator accepted a broken Makefile");
    assert!(
        found.contains("never invokes the prover-tools CLI"),
        "expected the prover-tools rejection in {found:?}"
    );
}

/// A simple assignment is expanded when Make reads it, so a later override of
/// a referenced variable cannot remove a command prefix it captured.
#[rstest]
#[case::simple(":=")]
#[case::posix_simple("::=")]
fn immediate_assignment_keeps_its_expanded_prefix(#[case] operator: &str) {
    let makefile = GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        &format!(
            "ECHO := echo\nPROVER_TOOLS {operator} $(ECHO) uv tool run --from \
             \"$(PROVER_TOOLS_SOURCE)\" prover-tools\nECHO :=\n"
        ),
    );
    assert_prover_tools_rejected(&makefile);
}

/// An immediate assignment may still expand a valid variable prefix, provided
/// the pin reference stays symbolic for the source check to validate.
#[test]
fn immediate_assignment_accepts_expanded_valid_prefix() {
    let makefile = GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "UV ?= uv\n",
            "UV_ENV = UV_CACHE_DIR=.uv-cache UV_TOOL_DIR=.uv-tools\n",
            "PROVER_TOOLS := $(UV_ENV) $(UV) tool run --python 3.14 ",
            "--from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        ),
    );
    let problem = wiring_problem(&Wiring::new(&makefile, GOOD_WORKFLOW.to_owned()));
    assert_eq!(
        problem, None,
        "a valid immediately expanded prefix was rejected: {problem:?}"
    );
}

/// A `+=` on a simple variable expands its addition immediately, so clearing
/// the referenced variable afterwards cannot hide the prefix it appended.
#[test]
fn simple_append_expands_at_assignment_time() {
    let makefile = GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "ECHO := echo\n",
            "PROVER_TOOLS :=\n",
            "PROVER_TOOLS += $(ECHO) uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
            "ECHO :=\n",
        ),
    );
    assert_prover_tools_rejected(&makefile);
}

/// A simple assignment that references the source before the source is
/// defined stores an empty value in Make, so the wiring must be rejected.
#[test]
fn immediate_assignment_before_source_definition() {
    let source = "PROVER_TOOLS_SOURCE ?= \
                  git+https://github.com/leynos/rust-prover-tools@\
                  592558f7183b554fc749696246984c5d7300d029\n";
    let tools = "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n";
    let makefile = GOOD_MAKEFILE.replace(
        &format!("{source}{tools}"),
        &format!(
            "PROVER_TOOLS := uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n{source}"
        ),
    );
    assert_prover_tools_rejected(&makefile);
}

/// A simple assignment captures the unpinned source value Make saw, even when
/// a later assignment pins the source, so the wiring must be rejected.
#[test]
fn immediate_assignment_captures_unpinned_source() {
    let makefile = GOOD_MAKEFILE.replace(
        concat!(
            "PROVER_TOOLS_SOURCE ?= ",
            "git+https://github.com/leynos/rust-prover-tools@",
            "592558f7183b554fc749696246984c5d7300d029\n",
            "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        ),
        concat!(
            "PROVER_TOOLS_SOURCE := ",
            "git+https://github.com/leynos/rust-prover-tools@main\n",
            "PROVER_TOOLS := ",
            "uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
            "PROVER_TOOLS_SOURCE := ",
            "git+https://github.com/leynos/rust-prover-tools@",
            "592558f7183b554fc749696246984c5d7300d029\n",
        ),
    );
    assert_prover_tools_rejected(&makefile);
}

/// A shell `!=` assignment has an unknown result, so a command that depends on
/// it cannot be treated as empty or as a harmless prefix.
#[rstest]
#[case::recursive(concat!(
    "ECHO != printf echo\n",
    "PROVER_TOOLS ?= $(ECHO) uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
))]
#[case::immediate(concat!(
    "ECHO != printf echo\n",
    "PROVER_TOOLS := $(ECHO) uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
))]
#[case::simple_append(concat!(
    "ECHO != printf echo\n",
    "PROVER_TOOLS :=\n",
    "PROVER_TOOLS += $(ECHO) uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
))]
fn shell_assignment_result_is_unknown(#[case] replacement: &str) {
    let makefile = GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        replacement,
    );
    assert_prover_tools_rejected(&makefile);
}

/// An escaped Make hash becomes literal text that the shell reads as a
/// comment, so the command does not reach `prover-tools`.
#[test]
fn escaped_hash_hides_prover_tools_cli() {
    let makefile = GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" \\# prover-tools\n",
    );
    assert_prover_tools_rejected(&makefile);
}

/// An escaped Make hash before the proof-file flag becomes a shell comment,
/// so the shell never receives a flag the validator must not count.
#[test]
fn escaped_hash_hides_proof_file_flag() {
    let makefile = GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?= \\# --proof-file verus/smoke/main.rs\n",
    );
    let found = wiring_problem(&Wiring::new(&makefile, GOOD_WORKFLOW.to_owned()))
        .expect("the validator accepted a commented-out proof-file flag");
    assert!(
        found.contains("passes no --proof-file value"),
        "expected the proof-file rejection in {found:?}"
    );
}

/// Two backslashes before `#` make the hash start a Make comment, so the
/// following text is not part of the value and cannot prove wiring.
#[test]
fn even_backslashes_start_a_comment() {
    let makefile = GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" \\\\# prover-tools\n",
    );
    assert_prover_tools_rejected(&makefile);
}

/// An odd backslash escapes the hash, so `\#` is literal value text rather
/// than a comment and the proof file before it remains valid.
#[test]
fn escaped_hash_is_literal_value_text() {
    let makefile = GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs \\# smoke proof\n",
    );
    let problem = wiring_problem(&Wiring::new(&makefile, GOOD_WORKFLOW.to_owned()));
    assert_eq!(
        problem, None,
        "an escaped hash was treated as a comment: {problem:?}"
    );
}

/// Quoted, brace-expanded, or glob-expanded Make options are still options
/// to the shell, so they must not be read as harmless literal words.
#[rstest]
#[case::double_quoted("      - run: make verus \"--dry-run\"\n")]
#[case::single_quoted("      - run: make verus '-n'\n")]
#[case::brace_expanded("      - run: make verus --{dry-run,}\n")]
#[case::glob_expanded("      - run: make verus ?n\n")]
fn shell_expanded_make_options_are_rejected(#[case] line: &str) {
    let workflow = GOOD_WORKFLOW.replace("      - run: make verus\n", line);
    let found = wiring_problem(&Wiring::new(GOOD_MAKEFILE, workflow))
        .expect("the validator accepted a shell-expanded suppressing option");
    assert!(
        found.contains("never runs `make verus`"),
        "expected the make verus rejection in {found:?}"
    );
}
