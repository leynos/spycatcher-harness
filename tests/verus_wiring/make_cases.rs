//! The negative Makefile fixture table for the wiring contract.
//!
//! Each case neuters one part of the Makefile wiring in one way, including the
//! bypasses a substring check would accept. Every case runs through the same
//! validator the real files use, so a fixture that passes is a defect the real
//! check would miss.

use rstest::rstest;

use super::{
    super::{Wiring, wiring_problem},
    good::{GOOD_MAKEFILE, GOOD_WORKFLOW},
};

#[rstest]
#[case::target_not_running_the_proof(
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@echo verus\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::proof_recipe_printed_by_another_command(
    // `printf` prints the words without running the verifier, so a check that
    // only looked for the adjacent `verus run` would accept it.
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@printf verus run $(VERUS_FLAGS)\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::proof_recipe_is_a_no_op(
    // `:` succeeds without doing anything, so the proof never runs.
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@: verus run $(VERUS_FLAGS)\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::proof_recipe_ignores_failure(
    // Make's `-` prefix ignores the recipe's exit status, so a failed proof
    // still leaves the target green.
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t-@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::proof_recipe_masks_failure(
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS) || true\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::proof_recipe_echoed(
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@echo verus run $(VERUS_FLAGS)\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::later_rule_overrides_the_proof(
    // Make warns and then runs only the last recipe, so a reader that keeps
    // every definition would miss this.
    format!("{GOOD_MAKEFILE}\nverus:\n\t@echo skipped\n"),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::unpinned_tool(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029\n",
        ""
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::branch_is_not_a_pin(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029\n",
        "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@main\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::flags_name_no_proof(
    GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?=\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "passes no --proof-file value"
)]
#[case::proof_file_is_not_under_verus(
    // The trailing comment mentions a `verus/` path, which a substring check
    // would accept while the argument itself is `Makefile`.
    GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?= --proof-file Makefile # verus/\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "names no file under verus/"
)]
#[case::cli_is_only_echoed(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= echo prover-tools\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::prover_tools_missing_the_source(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= uv tool run prover-tools\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::proof_recipe_help_before_verus_run(
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@$(PROVER_TOOLS) --help verus run $(VERUS_FLAGS)\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::proof_recipe_wrong_variable(
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@$(PROVER_TOOLS_SOURCE) verus run $(VERUS_FLAGS)\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not run `verus run`"
)]
#[case::shortened_source_pin(
    GOOD_MAKEFILE.replace(
        "592558f7183b554fc749696246984c5d7300d029",
        "592558f7183b554fc749696246984c5d7300d02"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::overlong_source_pin(
    GOOD_MAKEFILE.replace(
        "592558f7183b554fc749696246984c5d7300d029",
        "592558f7183b554fc749696246984c5d7300d0299"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::non_hex_source_pin(
    GOOD_MAKEFILE.replace(
        "592558f7183b554fc749696246984c5d7300d029",
        "592558f7183b554fc749696246984c5d7300d02g"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::later_source_recursive_assignment(
    format!(
        "{GOOD_MAKEFILE}PROVER_TOOLS_SOURCE = git+https://github.com/leynos/rust-prover-tools@main\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::later_source_simple_assignment(
    format!(
        "{GOOD_MAKEFILE}PROVER_TOOLS_SOURCE := git+https://github.com/leynos/rust-prover-tools@main\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::later_flags_recursive_assignment(
    format!("{GOOD_MAKEFILE}VERUS_FLAGS = --proof-file Makefile\n"),
    GOOD_WORKFLOW.to_owned(),
    "names no file under verus/"
)]
#[case::later_flags_simple_assignment(
    format!("{GOOD_MAKEFILE}VERUS_FLAGS := --proof-file Makefile\n"),
    GOOD_WORKFLOW.to_owned(),
    "names no file under verus/"
)]
#[case::later_tools_recursive_assignment(
    format!("{GOOD_MAKEFILE}PROVER_TOOLS = echo prover-tools\n"),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::later_tools_simple_assignment(
    format!("{GOOD_MAKEFILE}PROVER_TOOLS := uv tool run prover-tools\n"),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::prover_tools_no_op(
    // `:` is a shell builtin that succeeds without running the prover, so a
    // command that only contains the right words is not evidence.
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= : run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::prover_tools_true(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= true run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::prover_tools_asks_for_help(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= uv tool run --help --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::prover_tools_order_swapped(
    // `tool run` must come directly after `uv`; swapped order is not a uv call.
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= tool run uv --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::unspaced_flags_recursive_assignment(
    // GNU Make accepts `NAME=value` without whitespace around `=`.
    format!("{GOOD_MAKEFILE}VERUS_FLAGS=--proof-file Makefile\n"),
    GOOD_WORKFLOW.to_owned(),
    "names no file under verus/"
)]
#[case::unspaced_flags_simple_assignment(
    format!("{GOOD_MAKEFILE}VERUS_FLAGS:=--proof-file Makefile\n"),
    GOOD_WORKFLOW.to_owned(),
    "names no file under verus/"
)]
#[case::unspaced_source_recursive_assignment(
    format!(
        "{GOOD_MAKEFILE}PROVER_TOOLS_SOURCE=git+https://github.com/leynos/rust-prover-tools@main\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::unspaced_tools_recursive_assignment(
    format!("{GOOD_MAKEFILE}PROVER_TOOLS=echo prover-tools\n"),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
fn the_validator_rejects_neutered_makefile(
    #[case] makefile: String,
    #[case] workflow: String,
    #[case] problem: &str,
) {
    let found = wiring_problem(&Wiring::new(makefile, workflow))
        .expect("the validator accepted broken wiring");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}
