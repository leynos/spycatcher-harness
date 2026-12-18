//! Make-reader guard cases added for review follow-up.
//!
//! These cover Make semantic edges the original fixtures missed: inline and
//! tab-only recipes, `override` priority, target-specific proof overrides,
//! shell comments in the CLI prefix, missing variables, repository identity,
//! and flags carrying shell operators.

use rstest::rstest;

use super::{
    super::{Makefile, Wiring, gate_problem, wiring_problem},
    good::{GOOD_MAKEFILE, GOOD_WORKFLOW},
};

/// Asserts the validator rejects a Makefile and names the expected defect.
#[track_caller]
fn assert_rejected(makefile: &str, problem: &str) {
    let found = wiring_problem(&Wiring::new(makefile, GOOD_WORKFLOW.to_owned()))
        .expect("the validator accepted broken wiring");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}

/// Asserts the validator accepts a Makefile.
#[track_caller]
fn assert_accepted(makefile: &str) {
    let problem = wiring_problem(&Wiring::new(makefile, GOOD_WORKFLOW.to_owned()));
    assert_eq!(
        problem, None,
        "the validator rejected valid wiring: {problem:?}"
    );
}

#[rstest]
#[case::flags_mask_failure(
    GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs || true\n"
    ),
    "passes no --proof-file value"
)]
#[case::comment_in_cli_prefix_consumes_proof(
    // The escaped Make hash becomes a shell comment that swallows `verus run`.
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools \\# note\n"
    ),
    "never invokes the prover-tools CLI"
)]
#[case::inline_empty_recipe_replaces_proof(
    format!("{GOOD_MAKEFILE}\nverus: ;\n"),
    "does not run `verus run`"
)]
#[case::tab_only_recipe_replaces_proof(
    format!("{GOOD_MAKEFILE}\nverus:\n\t\n"),
    "does not run `verus run`"
)]
#[case::override_value_beats_later_ordinary(
    format!(
        "{GOOD_MAKEFILE}override PROVER_TOOLS = :\nPROVER_TOOLS = uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    ),
    "never invokes the prover-tools CLI"
)]
#[case::ordinary_append_ignored_by_override(
    format!(
        "{GOOD_MAKEFILE}override PROVER_TOOLS = :\nPROVER_TOOLS += uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    ),
    "never invokes the prover-tools CLI"
)]
#[case::target_specific_proof_override(
    format!("{GOOD_MAKEFILE}\nverus: PROVER_TOOLS = :\n"),
    "target-specific assignment overrides a proof variable"
)]
#[case::target_specific_flags_override(
    format!("{GOOD_MAKEFILE}\nverus: VERUS_FLAGS = --proof-file verus/other.rs\n"),
    "target-specific assignment overrides a proof variable"
)]
#[case::target_specific_referenced_variable_override(
    format!(
        "{}\nverus: UV = :\n",
        GOOD_MAKEFILE.replace(
            "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
            "UV ?= uv\nPROVER_TOOLS ?= $(UV) tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
        )
    ),
    "target-specific assignment overrides a proof variable"
)]
#[case::different_repository_with_full_hash(
    GOOD_MAKEFILE.replace(
        "git+https://github.com/leynos/rust-prover-tools@",
        "git+https://github.com/other/rust-prover-tools@"
    ),
    "does not pin a commit revision"
)]
fn the_validator_rejects_makefile_bypasses(#[case] makefile: String, #[case] problem: &str) {
    assert_rejected(&makefile, problem);
}

/// Blank line after a repeated header must not replace the earlier recipe.
#[test]
fn a_blank_line_redefinition_keeps_the_proof_recipe() {
    assert_accepted(&format!("{GOOD_MAKEFILE}\nverus:\n\n"));
}

/// An inline recipe after `;` is still a recipe Make runs.
#[test]
fn an_inline_proof_recipe_is_accepted() {
    let makefile = format!("{GOOD_MAKEFILE}\nverus: ; @$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n");
    assert_accepted(&makefile);
}

/// A later `override` replaces an earlier override binding.
#[test]
fn a_later_override_replaces_an_earlier_override() {
    let makefile = format!(
        "{GOOD_MAKEFILE}override PROVER_TOOLS = :\noverride PROVER_TOOLS = uv tool run --from \
         \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    );
    assert_accepted(&makefile);
}

/// Non-proof target-specific variables remain valid, as real `yamllint` uses.
#[test]
fn a_non_proof_target_assignment_is_accepted() {
    assert_accepted(&format!("{GOOD_MAKEFILE}\nyamllint: SHELL := bash\n"));
}

/// An undefined Make variable expands to empty text, so a valid prefix works.
#[test]
fn an_undefined_variable_expands_to_empty_text() {
    let makefile = GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "PREFIX := $(UNDEFINED)\n",
            "PROVER_TOOLS ?= $(PREFIX) uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" \
             prover-tools\n",
        ),
    );
    assert_accepted(&makefile);
}

/// A gate recipe that becomes `verus` through a variable is rejected.
#[test]
fn a_gate_recipe_is_expanded_before_the_verus_check() {
    let without_all = GOOD_MAKEFILE.replace("all: check-fmt lint test\n", "");
    let makefile = format!("{without_all}PROOF_TARGET = verus\nlint:\n\t$(MAKE) $(PROOF_TARGET)\n");
    let found = gate_problem(&Makefile::new(&makefile))
        .expect("the policy check accepted a variable-based Verus gate");
    assert!(
        found.contains("`lint` runs a Verus step"),
        "expected the gate rejection in {found:?}"
    );
}

/// A gate recipe that expands to a non-Verus helper is still accepted.
#[test]
fn a_non_verus_expanded_gate_recipe_is_accepted() {
    let without_all = GOOD_MAKEFILE.replace("all: check-fmt lint test\n", "");
    let makefile = format!(
        "{without_all}PROOF_TARGET = helper\nlint:\n\t$(MAKE) $(PROOF_TARGET)\nhelper:\n\tcargo \
         check\n"
    );
    let problem = gate_problem(&Makefile::new(&makefile));
    assert_eq!(
        problem, None,
        "a non-Verus expanded gate recipe was rejected: {problem:?}"
    );
}
