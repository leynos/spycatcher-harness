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
#[case::proof_recipe_literal_cli(
    // A bare `prover-tools` can resolve a different executable from `PATH`
    // rather than the pinned `$(PROVER_TOOLS)` command.
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@prover-tools verus run $(VERUS_FLAGS)\n"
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
#[case::leading_space_flags_assignment(
    // GNU Make accepts an indented variable assignment at top level.
    format!("{GOOD_MAKEFILE}  VERUS_FLAGS=--proof-file Makefile\n"),
    GOOD_WORKFLOW.to_owned(),
    "names no file under verus/"
)]
#[case::leading_space_source_assignment(
    format!(
        "{GOOD_MAKEFILE}  PROVER_TOOLS_SOURCE=git+https://github.com/leynos/rust-prover-tools@main\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::leading_space_tools_assignment(
    format!("{GOOD_MAKEFILE}  PROVER_TOOLS=echo prover-tools\n"),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::appended_tools_mask_failure(
    // `+=` extends the earlier command, so the shell separator stays in force.
    format!("{GOOD_MAKEFILE}PROVER_TOOLS += || true\n"),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::appended_second_proof_file(
    // Two `--proof-file` flags make the first ambiguous, so no single proof
    // file is read from the flags.
    format!("{GOOD_MAKEFILE}VERUS_FLAGS += --proof-file Makefile\n"),
    GOOD_WORKFLOW.to_owned(),
    "passes no --proof-file value"
)]
#[case::repeated_proof_file_in_one_value(
    GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?= --proof-file Makefile --proof-file verus/smoke/main.rs\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "passes no --proof-file value"
)]
#[case::flags_hidden_by_a_comment(
    // `#` starts a Make comment, so the value is empty to Make.
    GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?= # --proof-file verus/smoke/main.rs\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "passes no --proof-file value"
)]
#[case::tools_hidden_by_a_comment(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        "PROVER_TOOLS ?= # uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::echo_variable_prefixes_the_tool(
    // `$(ECHO)` expands to `echo`, so the proof recipe would print the command.
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "ECHO := echo\n",
            "PROVER_TOOLS ?= $(ECHO) uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        ),
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::noop_variable_prefixes_the_tool(
    // `$(NOOP)` expands to `:`, so the recipe succeeds without running uv.
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "NOOP = :\n",
            "PROVER_TOOLS ?= $(NOOP) uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        ),
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::unsafe_uv_env_expansion(
    // A `UV_ENV` that expands to a command rather than assignments must fail.
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "UV ?= uv\n",
            "UV_ENV := echo\n",
            "PROVER_TOOLS ?= $(UV_ENV) $(UV) tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        ),
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::unsafe_uv_expansion(
    // A `UV` that expands to a command is not the `uv` the contract expects.
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "UV_ENV = UV_CACHE_DIR=.uv-cache UV_TOOL_DIR=.uv-tools\n",
            "UV := echo\n",
            "PROVER_TOOLS ?= $(UV_ENV) $(UV) tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        ),
    ),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::override_tools_print_command(
    // `override` still sets the value Make uses, so the line must be read.
    format!("{GOOD_MAKEFILE}override PROVER_TOOLS = echo prover-tools\n"),
    GOOD_WORKFLOW.to_owned(),
    "never invokes the prover-tools CLI"
)]
#[case::posix_simple_flags_override(
    format!("{GOOD_MAKEFILE}VERUS_FLAGS ::= --proof-file Makefile\n"),
    GOOD_WORKFLOW.to_owned(),
    "names no file under verus/"
)]
#[case::shell_flags_fail_closed(
    // `!=` produces its value by running a shell command, which the reader
    // cannot evaluate, so the wiring check rejects it.
    format!("{GOOD_MAKEFILE}VERUS_FLAGS != echo --proof-file verus/smoke/main.rs\n"),
    GOOD_WORKFLOW.to_owned(),
    "passes no --proof-file value"
)]
fn the_validator_rejects_neutered_makefile(
    #[case] makefile: String,
    #[case] workflow: String,
    #[case] problem: &str,
) {
    let found = wiring_problem(&Wiring::new(&makefile, workflow))
        .expect("the validator accepted broken wiring");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}
