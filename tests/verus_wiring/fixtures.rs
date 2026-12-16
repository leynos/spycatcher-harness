//! The fixture files and the negative cases the wiring contract is tested with.
//!
//! Each case neuters one part of the wiring in one way, including the bypasses
//! a substring check would accept, and every case runs through the same
//! validators the real files use.

use rstest::rstest;

use self::good::{GOOD_MAKEFILE, GOOD_WORKFLOW};
use super::{Makefile, Wiring, gate_problem, wiring_problem};

#[path = "good.rs"]
mod good;

/// The validator accepts the good wiring, so the fixtures below fail only for
/// the defect each one introduces.
#[test]
fn the_validator_accepts_the_good_wiring() {
    let wiring = wiring_problem(&Wiring::new(
        GOOD_MAKEFILE.to_owned(),
        GOOD_WORKFLOW.to_owned(),
    ));
    assert_eq!(
        wiring, None,
        "the validator rejected the good wiring: {wiring:?}"
    );
    let gates = gate_problem(&Makefile::new(GOOD_MAKEFILE.to_owned()));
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
    let problem = wiring_problem(&Wiring::new(makefile, GOOD_WORKFLOW.to_owned()));
    assert_eq!(
        problem, None,
        "a continued VERUS_FLAGS was not joined: {problem:?}"
    );
}

/// Each fixture neuters one part of the wiring in one way, and the validator
/// that checks the real files must name the defect.
#[rstest]
#[case::proof_step_removed(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: echo skipped\n"),
    "never runs `make verus`"
)]
#[case::make_verus_only_echoed(
    // The bypass a substring check would accept: the command prints the call
    // instead of making it.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: echo make verus\n"),
    "never runs `make verus`"
)]
#[case::step_name_only(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - name: make verus\n"),
    "never runs `make verus`"
)]
#[case::target_not_running_the_proof(
    GOOD_MAKEFILE.replace(
        "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
        "\t@echo verus\n"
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
#[case::pull_request_path_filter_dropped(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replacen("      - 'verus/**'\n", "", 1),
    "`pull_request` path filters omit 'verus/**'"
)]
#[case::push_path_filter_dropped(
    GOOD_MAKEFILE.to_owned(),
    // Only the `push` block loses `Makefile`; `pull_request` keeps all four, so
    // this fixture isolates the one trigger under test.
    GOOD_WORKFLOW.replace(
        concat!(
            "  push:\n",
            "    branches: [main]\n",
            "    paths:\n",
            "      - 'verus/**'\n",
            "      - 'tools/verus/**'\n",
            "      - 'Makefile'\n",
        ),
        concat!(
            "  push:\n",
            "    branches: [main]\n",
            "    paths:\n",
            "      - 'verus/**'\n",
            "      - 'tools/verus/**'\n",
        ),
    ),
    "`push` path filters omit 'Makefile'"
)]
#[case::unpinned_tool(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@592558f\n",
        ""
    ),
    GOOD_WORKFLOW.to_owned(),
    "does not pin a commit revision"
)]
#[case::branch_is_not_a_pin(
    GOOD_MAKEFILE.replace(
        "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@592558f\n",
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
#[case::prover_not_installed(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "leynos/shared-actions/.github/actions/install-prover-tools@46fdc68",
        "org/some-action@46fdc68"
    ),
    "installs no pinned prover"
)]
#[case::compound_false_condition(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - if: false && github.event_name == 'push'\n        run: make verus\n"
    ),
    "never runs `make verus`"
)]
#[case::disabled_job(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "jobs:\n  verus:\n",
        "jobs:\n  verus:\n    if: false\n"
    ),
    "never runs `make verus`"
)]
#[case::later_disabled_job(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "jobs:\n  verus:\n",
        "jobs:\n  first:\n    steps:\n      - run: echo ready\n  verus:\n    if: false\n"
    ),
    "never runs `make verus`"
)]
#[case::disabled_proof_step(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - if: false\n        run: make verus\n"
    ),
    "never runs `make verus`"
)]
#[case::disabled_installer_step(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc68\n",
        "      - if: false\n        uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc68\n"
    ),
    "installs no pinned prover"
)]
#[case::negative_filter_excludes_the_proof(
    // Every positive entry is present, but the later exclusion overrides them.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - '.github/workflows/proofs.yml'\n  push:",
        "      - '.github/workflows/proofs.yml'\n      - '!verus/**'\n  push:"
    ),
    "path filters exclude 'verus/**'"
)]
#[case::make_dry_run_only_prints(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make verus --dry-run\n"),
    "never runs `make verus`"
)]
#[case::installer_action_on_a_branch(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "install-prover-tools@46fdc68",
        "install-prover-tools@main"
    ),
    "installs no pinned prover"
)]
#[case::condition_after_the_proof_run(
    // The `if:` arrives after the `run:`, so a reader that records a value as
    // its line arrives counts a command GitHub never runs.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus\n        if: false\n"
    ),
    "never runs `make verus`"
)]
#[case::condition_after_the_installer(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc68\n",
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc68\n        if: false\n"
    ),
    "installs no pinned prover"
)]
#[case::job_condition_after_the_steps(
    // GitHub accepts a job's `if:` after its `steps:`, so the whole job must be
    // read before any step of it counts.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus\n    if: false\n"
    ),
    "never runs `make verus`"
)]
#[case::make_failure_masked(
    // `|| true` keeps the step green when the proof fails, so the workflow
    // reports a passing proof that did not verify.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus || true\n"
    ),
    "never runs `make verus`"
)]
#[case::make_dry_run_bundled(
    // Make accepts a short-option cluster, so `-sn` suppresses the recipe just
    // as `-n` does.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make verus -sn\n"),
    "never runs `make verus`"
)]
#[case::make_question_bundled(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make -nq verus\n"),
    "never runs `make verus`"
)]
#[case::make_with_a_directory_change(
    // `-C .` is an option rather than the target, so the word after `make` is
    // not `verus` and the call does not count. The repository writes a plain
    // `make verus`, and a reader that accepted this form could also accept
    // `-C elsewhere`.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make -C . verus\n"),
    "never runs `make verus`"
)]
#[case::negative_subpath_filter_excludes_the_proof(
    // The watched directory is still listed, but a negation removes the proof
    // file inside it, so a change to the proof does not re-run.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - '.github/workflows/proofs.yml'\n  push:",
        "      - '.github/workflows/proofs.yml'\n      - '!verus/smoke/**'\n  push:"
    ),
    "path filters exclude 'verus/**'"
)]
#[case::proof_run_inside_a_block_scalar(
    // The shell only prints this text; the workflow never runs `make verus`.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        concat!(
            "      - run: |\n",
            "          cat <<'EOF'\n",
            "          run: make verus\n",
            "          EOF\n",
        ),
    ),
    "never runs `make verus`"
)]
#[case::installer_inside_a_block_scalar(
    // An embedded `uses:` in a scalar body is printed, not executed. The real
    // installer step is replaced by a block scalar that names the action, so
    // the proof step stays valid and only the installer evidence is removed.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc68\n",
        concat!(
            "      - run: |\n",
            "          print('uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc68')\n",
        ),
    ),
    "installs no pinned prover"
)]
fn the_validator_rejects_neutered_wiring(
    #[case] makefile: String,
    #[case] workflow: String,
    #[case] problem: &str,
) {
    let found = wiring_problem(&Wiring::new(makefile, workflow))
        .expect("the validator accepted broken wiring");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}

/// A gate that runs the proof can block an unrelated change on a compiler fork,
/// so the policy check must reject one.
#[rstest]
#[case::all_runs_verus("all: check-fmt lint test verus\n", "`all` depends on `verus`")]
#[case::lint_runs_verus("lint:\n\tcargo clippy\n\tmake verus\n", "`lint` runs a Verus step")]
#[case::test_runs_verus("test:\n\tcargo test\n\tmake verus\n", "`test` runs a Verus step")]
#[case::lint_depends_on_verus("lint: verus\n\tcargo clippy\n", "`lint` depends on `verus`")]
#[case::test_depends_on_install_verus("test: verus\n\tcargo test\n", "`test` depends on `verus`")]
fn the_gate_policy_check_rejects_a_proof_in_the_gates(
    #[case] snippet: &str,
    #[case] problem: &str,
) {
    // The base has no `all` line, so each case supplies its own gate definition.
    let without_all = GOOD_MAKEFILE.replace("all: check-fmt lint test\n", "");
    let makefile = format!("{without_all}{snippet}");
    let found =
        gate_problem(&Makefile::new(makefile)).expect("the policy check accepted a gated proof");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}
