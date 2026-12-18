//! The negative fixture table for the wiring contract.
//!
//! Each case neuters one part of the wiring in one way, including the bypasses
//! a substring check would accept. Every case runs through the same validators
//! the real files use, so a fixture that passes is a defect the real check would
//! miss.

use rstest::rstest;

use super::{
    super::{Wiring, wiring_problem},
    good::{GOOD_MAKEFILE, GOOD_WORKFLOW},
};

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
#[case::prover_not_installed(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f",
        "org/some-action@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f"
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
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        "      - if: false\n        uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n"
    ),
    "installs no pinned prover"
)]
#[case::make_dry_run_only_prints(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make verus --dry-run\n"),
    "never runs `make verus`"
)]
#[case::installer_action_on_a_branch(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f",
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
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n        if: false\n"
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
#[case::make_failure_masked_without_spaces(
    // The same masking with no whitespace around the operator, which a reader
    // that compares whole words would miss.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus ||true\n"
    ),
    "never runs `make verus`"
)]
#[case::make_piped_to_cat(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make verus |cat\n"),
    "never runs `make verus`"
)]
#[case::step_tolerates_failure(
    // `continue-on-error` keeps the run green when the proof fails.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus\n        continue-on-error: true\n"
    ),
    "never runs `make verus`"
)]
#[case::job_tolerates_failure(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus\n    continue-on-error: true\n"
    ),
    "never runs `make verus`"
)]
#[case::proof_run_nested_under_env(
    // A `run:` under a sibling key is data, not a step command.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: echo ready\n        env:\n          run: make verus\n"
    ),
    "never runs `make verus`"
)]
#[case::condition_after_a_blank_line(
    // A blank line between the command and its condition must not detach it.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus\n\n        if: false\n"
    ),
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
#[case::proof_step_inside_a_scalar_body(
    // A shell body that prints a step header must not be parsed as a step, and
    // the scalar's own step still executes but runs no `make verus`.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        concat!(
            "      - run: |\n",
            "          cat <<'EOF'\n",
            "          - run: make verus\n",
            "          EOF\n",
        ),
    ),
    "never runs `make verus`"
)]
#[case::installer_step_inside_a_scalar_body(
    // A scalar body naming the pinned installer action is printed text, not a
    // step, so the installed-prover evidence is absent.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        concat!(
            "      - run: |\n",
            "          cat <<'EOF'\n",
            "          - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
            "          EOF\n",
        ),
    ),
    "installs no pinned prover"
)]
#[case::shortened_installer_pin(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f",
        "install-prover-tools@46fdc68"
    ),
    "installs no pinned prover"
)]
#[case::overlong_installer_pin(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f",
        "install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f0"
    ),
    "installs no pinned prover"
)]
#[case::non_hex_installer_pin(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f",
        "install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705g"
    ),
    "installs no pinned prover"
)]
#[case::installer_inside_a_block_scalar(
    // An embedded `uses:` in a scalar body is printed, not executed. The real
    // installer step is replaced by a block scalar that names the action, so
    // the proof step stays valid and only the installer evidence is removed.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        concat!(
            "      - run: |\n",
            "          print('uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f')\n",
        ),
    ),
    "installs no pinned prover"
)]
#[case::proof_run_in_a_nested_sequence(
    // A `- run:` item nested under another step's mapping is that step's data,
    // not a top-level step that runs the proof.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        concat!(
            "      - run: echo ready\n",
            "        with:\n",
            "          args:\n",
            "            - run: make verus\n",
        ),
    ),
    "never runs `make verus`"
)]
#[case::matrix_entry_is_not_a_step(
    // A list item under `strategy.matrix` is data, not a step, so it must not
    // satisfy the proof or installer checks.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "    steps:\n      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n      - run: make verus\n",
        concat!(
            "    strategy:\n",
            "      matrix:\n",
            "        include:\n",
            "          - run: make verus\n",
            "            uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
            "    steps:\n",
            "      - run: echo skipped\n",
        ),
    ),
    "never runs `make verus`"
)]
#[case::matrix_entry_is_not_an_installer_step(
    // The proof step is real, but the only installer reference sits in matrix
    // data, so the installer is not installed.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "    steps:\n      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n      - run: make verus\n",
        concat!(
            "    strategy:\n",
            "      matrix:\n",
            "        include:\n",
            "          - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
            "    steps:\n",
            "      - run: make verus\n",
        ),
    ),
    "installs no pinned prover"
)]
#[case::installer_reference_in_a_step_name(
    // A `name:` is not a `uses:` action reference.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
        "      - name: leynos/shared-actions/.github/actions/install-prover-tools@46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
    ),
    "installs no pinned prover"
)]
#[case::make_touch_suppresses_the_proof(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make verus -t\n"),
    "never runs `make verus`"
)]
#[case::make_long_touch_suppresses_the_proof(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make verus --touch\n"),
    "never runs `make verus`"
)]
#[case::make_abbreviated_dry_run_suppresses_the_proof(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make verus --dry\n"),
    "never runs `make verus`"
)]
#[case::makeflags_suppresses_the_proof(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: MAKEFLAGS=-n make verus\n"
    ),
    "never runs `make verus`"
)]
#[case::make_ignore_errors_hides_the_proof_failure(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: make verus -i\n"),
    "never runs `make verus`"
)]
#[case::make_long_ignore_errors_hides_the_proof_failure(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: make verus --ignore-errors\n"
    ),
    "never runs `make verus`"
)]
#[case::makeflags_ignore_errors_hides_the_proof_failure(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "      - run: make verus\n",
        "      - run: MAKEFLAGS=-i make verus\n"
    ),
    "never runs `make verus`"
)]
fn the_validator_rejects_neutered_wiring(
    #[case] makefile: String,
    #[case] workflow: String,
    #[case] problem: &str,
) {
    let found = wiring_problem(&Wiring::new(&makefile, workflow))
        .expect("the validator accepted broken wiring");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}
