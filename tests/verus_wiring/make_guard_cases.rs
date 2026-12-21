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
#[case::inactive_replacement(
    format!("{GOOD_MAKEFILE}verus: ; @echo skipped\nifeq (0,1)\nverus:\n\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\nendif\n"),
    "Make conditionals"
)]
#[case::tabbed_conditional_outside_recipe(
    format!(
        "{GOOD_MAKEFILE}{}",
        concat!(
            "verus: ; @echo skipped\nCONDITIONAL_TEST := 1\n\tifeq (0,1)\n",
            "verus:\n\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n\tendif\n",
        )
    ),
    "Make conditionals"
)]
#[case::conditional_command(
    format!("{GOOD_MAKEFILE}ifdef OMIT\nPROVER_TOOLS = :\nendif\n"),
    "Make conditionals"
)]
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
#[case::override_append_sets_priority(
    format!(
        "{GOOD_MAKEFILE}PROVER_TOOLS = :\noverride PROVER_TOOLS += :\nPROVER_TOOLS = uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    ),
    "never invokes the prover-tools CLI"
)]
#[case::computed_target_name(
    format!("{GOOD_MAKEFILE}PROOF_TARGET := verus\n$(PROOF_TARGET): PROVER_TOOLS = :\n"),
    "target-specific assignment overrides a proof variable"
)]
#[case::computed_target_variable(
    format!("{GOOD_MAKEFILE}PROOF_NAME = PROVER_TOOLS\nverus: $(PROOF_NAME) = :\n"),
    "target-specific assignment overrides a proof variable"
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
#[case::target_specific_private_proof_override(
    format!("{GOOD_MAKEFILE}\nverus: private PROVER_TOOLS = :\n"),
    "target-specific assignment overrides a proof variable"
)]
#[case::target_specific_private_override_order(
    format!("{GOOD_MAKEFILE}\nverus: private override PROVER_TOOLS = :\n"),
    "target-specific assignment overrides a proof variable"
)]
#[case::target_specific_override_private_order(
    format!("{GOOD_MAKEFILE}\nverus: override private VERUS_FLAGS = --proof-file verus/other.rs\n"),
    "target-specific assignment overrides a proof variable"
)]
#[case::target_specific_export_private_order(
    format!("{GOOD_MAKEFILE}\nverus: export private PROVER_TOOLS = :\n"),
    "target-specific assignment overrides a proof variable"
)]
#[case::target_specific_transitive_proof_override(
    format!(
        "{}\nverus: BIN = :\n",
        GOOD_MAKEFILE.replace(
            "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
            concat!(
                "BIN ?= prover-tools\n",
                "UV ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" $(BIN)\n",
                "PROVER_TOOLS ?= $(UV)\n",
            )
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

/// Returns the good Makefile without the `all` aggregate gate.
fn without_all_target() -> String { GOOD_MAKEFILE.replace("all: check-fmt lint test\n", "") }

#[rstest]
#[case::ordinary_append_ignored_by_override_append(format!(
    "{GOOD_MAKEFILE}{}",
    concat!(
        "PROVER_TOOLS = uv tool run --from \"$(PROVER_TOOLS_SOURCE)\"\n",
        "override PROVER_TOOLS += prover-tools\n",
        "PROVER_TOOLS += --help\n",
    )
))]
#[case::computed_unrelated_target(format!(
    "{GOOD_MAKEFILE}OTHER := yamllint\n$(OTHER): SHELL := bash\n$(OTHER): helper\n"
))]
#[case::computed_prerequisite(format!("{GOOD_MAKEFILE}verus: $(EXTRA_DEPS)\n"))]
#[case::blank_line_redefinition(format!("{GOOD_MAKEFILE}\nverus:\n\n"))]
#[case::inline_proof_recipe(format!(
    "{GOOD_MAKEFILE}\nverus: ; @$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n"
))]
#[case::later_override_replaces_earlier_override(format!(
    "{GOOD_MAKEFILE}override PROVER_TOOLS = :\noverride PROVER_TOOLS = uv tool run --from \
     \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
))]
#[case::non_proof_target_assignment(format!(
    "{GOOD_MAKEFILE}\nyamllint: SHELL := bash\n"
))]
#[case::undefined_variable_expands_to_empty_text(GOOD_MAKEFILE.replace(
    "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
    concat!(
        "PREFIX := $(UNDEFINED)\n",
        "PROVER_TOOLS ?= $(PREFIX) uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
    ),
))]
#[case::later_override_replaces_override_append(format!(
    "{GOOD_MAKEFILE}PROVER_TOOLS = :\noverride PROVER_TOOLS += :\noverride PROVER_TOOLS = uv tool \
     run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
))]
#[case::variable_named_private_is_accepted(GOOD_MAKEFILE.replace(
    "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
    concat!(
        "private ?= uv\n",
        "PROVER_TOOLS ?= $(private) tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
    ),
))]
#[case::transitive_proof_command_is_accepted(GOOD_MAKEFILE.replace(
    "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
    concat!(
        "BIN ?= prover-tools\n",
        "UV ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" $(BIN)\n",
        "PROVER_TOOLS ?= $(UV)\n",
    ),
))]
fn accepted_makefile_variants_validate(#[case] makefile: String) { assert_accepted(&makefile); }

#[rstest]
#[case::recursive_quoted_helper(
    format!("{}lint:\n\t@$(MAKE) \"helper\"\nhelper: verus\n", without_all_target()),
    "depends on `verus`"
)]
#[case::recursive_mixed_quotes(
    format!("{}lint:\n\tmake 'hel'per\nhelper: verus\n", without_all_target()),
    "depends on `verus`"
)]
#[case::recursive_escaped_helper(
    format!("{}lint:\n\tmake hel\\per\nhelper: verus\n", without_all_target()),
    "depends on `verus`"
)]
#[case::recursive_unclosed_quote(
    format!("{}lint:\n\tmake 'helper\n", without_all_target()),
    "invalid shell quoting"
)]
#[case::recursive_silent_helper(
    format!("{}lint:\n\t@$(MAKE) --no-print-directory helper\nhelper: verus\n", without_all_target()),
    "depends on `verus`"
)]
#[case::recursive_helper_prerequisite(
    format!("{}lint:\n\tmake helper\nhelper: verus\n", without_all_target()),
    "depends on `verus`"
)]
#[case::recursive_helper_recipe(
    format!("{}lint:\n\t$(MAKE) helper\nhelper:\n\tmake verus\n", without_all_target()),
    "runs a Verus step"
)]
#[case::gate_recipe_expands_to_verus(
    format!(
        "{}PROOF_TARGET = verus\nlint:\n\t$(MAKE) $(PROOF_TARGET)\n",
        without_all_target()
    ),
    "`lint` runs a Verus step"
)]
#[case::unknown_gate_variable_cannot_hide_proof(
    format!(
        "{}PROOF_TARGET != printf verus\nlint:\n\t$(MAKE) $(PROOF_TARGET)\n",
        without_all_target()
    ),
    "`lint` has a recipe that cannot be expanded"
)]
fn gate_recipe_problems_are_rejected(#[case] makefile: String, #[case] problem: &str) {
    let found = gate_problem(&Makefile::new(&makefile))
        .expect("the policy check accepted a broken gate recipe");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}

/// A gate recipe that expands to a non-Verus helper is still accepted.
#[test]
fn a_non_verus_expanded_gate_recipe_is_accepted() {
    let makefile = format!(
        "{}PROOF_TARGET = helper\nlint:\n\t$(MAKE) $(PROOF_TARGET)\nhelper:\n\tcargo check\n",
        without_all_target()
    );
    let problem = gate_problem(&Makefile::new(&makefile));
    assert_eq!(
        problem, None,
        "a non-Verus expanded gate recipe was rejected: {problem:?}"
    );
}

/// Traversal terminates when recursive calls form a cycle without a proof.
#[test]
fn recursive_helper_cycles_are_accepted() {
    let makefile = format!(
        "{}lint:\n\tmake helper\nhelper:\n\tmake lint\n",
        without_all_target()
    );
    let problem = gate_problem(&Makefile::new(&makefile));
    assert_eq!(
        problem, None,
        "a proof-free cycle was rejected: {problem:?}"
    );
}
