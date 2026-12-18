//! The fixture files and the negative cases the wiring contract is tested with.
//!
//! Each case neuters one part of the wiring in one way, including the bypasses
//! a substring check would accept, and every case runs through the same
//! validators the real files use.

use rstest::rstest;

use self::good::{GOOD_MAKEFILE, GOOD_WORKFLOW};
use super::{Makefile, Wiring, gate_problem, wiring_problem};

#[path = "assignment_cases.rs"]
mod assignment_cases;

#[path = "cases.rs"]
mod cases;

#[path = "filter_cases.rs"]
mod filter_cases;

#[path = "make_cases.rs"]
mod make_cases;

#[path = "good.rs"]
mod good;

/// The validator accepts the good wiring, so the fixtures below fail only for
/// the defect each one introduces.
#[test]
fn the_validator_accepts_the_good_wiring() {
    let wiring = wiring_problem(&Wiring::new(GOOD_MAKEFILE, GOOD_WORKFLOW.to_owned()));
    assert_eq!(
        wiring, None,
        "the validator rejected the good wiring: {wiring:?}"
    );
    let gates = gate_problem(&Makefile::new(GOOD_MAKEFILE));
    assert_eq!(
        gates, None,
        "the validator rejected the good gates: {gates:?}"
    );
}

/// A continued `VERUS_FLAGS` is one value to Make, whether it spans two
/// physical lines or three, so both forms must validate.
#[rstest]
#[case::two_lines("VERUS_FLAGS ?= --proof-file \\\n\tverus/smoke/main.rs\n")]
#[case::three_lines("VERUS_FLAGS ?= \\\n\t--proof-file \\\n\tverus/smoke/main.rs\n")]
fn a_continued_value_is_joined(#[case] replacement: &str) {
    let makefile = GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        replacement,
    );
    let problem = wiring_problem(&Wiring::new(&makefile, GOOD_WORKFLOW.to_owned()));
    assert_eq!(
        problem, None,
        "a continued VERUS_FLAGS was not joined: {problem:?}"
    );
}

/// Forms that are still correctly wired must stay accepted, so a stricter
/// reader does not reject the repository's own spelling or a harmless sibling
/// directory that merely shares a prefix with a watched path.
#[rstest]
#[case::trigger_key_with_a_comment(
    GOOD_WORKFLOW.replace(
        "  pull_request:\n",
        "  pull_request: # the pull-request gate\n"
    )
)]
#[case::negative_sibling_directory(
    GOOD_WORKFLOW.replace(
        "      - '.github/workflows/proofs.yml'\n  push:",
        "      - '.github/workflows/proofs.yml'\n      - '!verus-archive/**'\n  push:"
    )
)]
#[case::blank_line_between_steps(
    GOOD_WORKFLOW.replace("      - run: make verus\n", "\n      - run: make verus\n")
)]
#[case::commented_path_entry(
    GOOD_WORKFLOW.replacen(
        "      - 'verus/**'\n",
        "      - 'verus/**' # the proof tree\n",
        1
    )
)]
#[case::block_scalar_body_is_not_a_condition(
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        concat!(
            "      - run: make verus\n",
            "        env:\n",
            "          SCRIPT: |\n",
            "            if: false\n",
        )
    )
)]
#[case::nested_mapping_is_not_a_condition(
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus\n        env:\n          if: false\n"
    )
)]
#[case::run_block_containing_if_false(
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        concat!(
            "      - run: |\n",
            "          cat <<'EOF'\n",
            "          if: false\n",
            "          EOF\n",
            "      - run: make verus\n",
        )
    )
)]
#[case::block_scalar_step_before_the_proof(
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        concat!(
            "      - name: Prepare\n",
            "        run: |\n",
            "          echo ready\n",
            "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        )
    )
)]
#[case::step_like_text_in_a_scalar_body(
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        concat!(
            "      - run: |\n",
            "          cat <<'EOF'\n",
            "          - run: make verus\n",
            "          if: false\n",
            "          EOF\n",
            "      - run: make verus\n",
        )
    )
)]
#[case::double_quoted_negative_sibling_directory(
    // A double-quoted negation names a different directory, so it excludes
    // nothing under `verus/` and must stay accepted.
    GOOD_WORKFLOW.replace(
        "      - '.github/workflows/proofs.yml'\n  push:",
        "      - '.github/workflows/proofs.yml'\n      - \"!verus-archive/**\"\n  push:"
    )
)]
#[case::double_quoted_positive_path_entry(
    // YAML accepts double quotes around a positive path filter too.
    GOOD_WORKFLOW.replace("      - 'verus/**'\n", "      - \"verus/**\"\n")
)]
#[case::installer_pin_with_a_version_comment(
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f # v1.2.3\n"
    )
)]
#[case::quoted_installer_pin(
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        "      - uses: \"leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\"\n"
    )
)]
fn the_validator_accepts_still_valid_wiring(#[case] workflow: String) {
    let problem = wiring_problem(&Wiring::new(GOOD_MAKEFILE, workflow));
    assert_eq!(
        problem, None,
        "the validator rejected still-valid wiring: {problem:?}"
    );
}

/// Makefile forms that are still correctly wired must stay accepted.
///
/// A prerequisite-only repeat of a target keeps its recipe, a later
/// overriding assignment replaces an earlier conditional one, and the CLI may
/// be spelled directly or with brace-variable syntax.
#[rstest]
#[case::prerequisite_only_redefinition(
    format!("{GOOD_MAKEFILE}\nverus: install-verus\n")
)]
#[case::direct_cli_recipe(
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@prover-tools verus run $(VERUS_FLAGS)\n"
    )
)]
#[case::brace_variable_recipe(
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@${PROVER_TOOLS} verus run $(VERUS_FLAGS)\n"
    )
)]
#[case::unquoted_source(
    GOOD_MAKEFILE.replace(
        "--from \"$(PROVER_TOOLS_SOURCE)\"",
        "--from $(PROVER_TOOLS_SOURCE)"
    )
)]
#[case::later_conditional_does_not_override(format!(
    "{GOOD_MAKEFILE}\nPROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@main\n"
))]
#[case::later_override_repairs_an_earlier_conditional(
    GOOD_MAKEFILE.replace(
        concat!(
            "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@",
            "592558f7183b554fc749696246984c5d7300d029\n",
        ),
        concat!(
            "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@main\n",
            "PROVER_TOOLS_SOURCE := git+https://github.com/leynos/rust-prover-tools@",
            "592558f7183b554fc749696246984c5d7300d029\n",
        ),
    )
)]
#[case::make_variables_prefixing_the_tool(
    // The repository's real recipe prefixes `uv` with `$(UV_ENV)` and `$(UV)`
    // and passes `--python` before `--from`; that form must stay accepted once
    // Make's variable expansion resolves those prefixes.
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "UV ?= uv\n",
            "UV_ENV = UV_CACHE_DIR=.uv-cache UV_TOOL_DIR=.uv-tools\n",
            "PROVER_TOOLS ?= $(UV_ENV) $(UV) tool run --python 3.14 ",
            "--from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        ),
    )
)]
#[case::commented_pin(
    GOOD_MAKEFILE.replace(
        "592558f7183b554fc749696246984c5d7300d029\n",
        "592558f7183b554fc749696246984c5d7300d029 # the estate pin\n"
    )
)]
#[case::commented_flags(
    GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs # the smoke proof\n"
    )
)]
#[case::unspaced_conditional_does_not_override(format!(
    "{GOOD_MAKEFILE}PROVER_TOOLS_SOURCE?=git+https://github.com/leynos/rust-prover-tools@main\n"
))]
fn the_validator_accepts_still_valid_makefile(#[case] makefile: String) {
    let problem = wiring_problem(&Wiring::new(&makefile, GOOD_WORKFLOW.to_owned()));
    assert_eq!(
        problem, None,
        "the validator rejected still-valid wiring: {problem:?}"
    );
}

/// A gate that runs the proof can block an unrelated change on a compiler fork,
/// so the policy check must reject one.
#[rstest]
#[case::all_runs_verus("all: check-fmt lint test verus\n", "`all` depends on `verus`")]
#[case::lint_runs_verus("lint:\n\tcargo clippy\n\tmake verus\n", "`lint` runs a Verus step")]
#[case::test_runs_verus("test:\n\tcargo test\n\tmake verus\n", "`test` runs a Verus step")]
#[case::lint_depends_on_verus("lint: verus\n\tcargo clippy\n", "`lint` depends on `verus`")]
#[case::test_depends_on_install_verus("test: verus\n\tcargo test\n", "`test` depends on `verus`")]
#[case::lint_reaches_verus_through_a_helper(
    "lint: helper\nhelper: verus\n",
    "`lint` depends on `verus`"
)]
#[case::test_reaches_verus_through_a_helper_recipe(
    "test: helper\nhelper:\n\tmake verus\n",
    "`test` reaches `helper`, which runs a Verus step"
)]
#[case::lint_continued_prerequisite_reaches_verus(
    "lint: \\\n    verus\n",
    "`lint` depends on `verus`"
)]
#[case::lint_continued_prerequisite_reaches_verus_through_a_helper(
    "lint: \\\n    helper\nhelper: verus\n",
    "`lint` depends on `verus`"
)]
fn the_gate_policy_check_rejects_a_proof_in_the_gates(
    #[case] snippet: &str,
    #[case] problem: &str,
) {
    // The base has no `all` line, so each case supplies its own gate definition.
    let without_all = GOOD_MAKEFILE.replace("all: check-fmt lint test\n", "");
    let makefile = format!("{without_all}{snippet}");
    let found =
        gate_problem(&Makefile::new(&makefile)).expect("the policy check accepted a gated proof");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}

/// A continued prerequisite line that never reaches a proof target is allowed.
#[test]
fn the_gate_policy_check_accepts_a_continued_non_proof_prerequisite() {
    let makefile = "all: lint\nlint: \\\n    helper\nhelper:\n\tcargo check\n";
    let problem = gate_problem(&Makefile::new(makefile));
    assert_eq!(
        problem, None,
        "a continued non-proof prerequisite was misread: {problem:?}"
    );
}
