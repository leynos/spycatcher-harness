//! Workflow-reader guard cases added for review follow-up.
//!
//! These cover filter ordering and metacharacters, spaced YAML control keys,
//! nested job fields, top-level `jobs:` scoping, effective shell resolution,
//! and Make options that ignore failures or print help.

use rstest::rstest;

use super::{
    super::{Wiring, wiring_problem},
    good::{GOOD_MAKEFILE, GOOD_WORKFLOW},
};

/// Asserts the workflow validator rejects a workflow with the expected problem.
#[track_caller]
fn assert_rejected(workflow: &str, problem: &str) {
    let found = wiring_problem(&Wiring::new(GOOD_MAKEFILE, workflow.to_owned()))
        .expect("the validator accepted broken wiring");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}

/// Asserts the workflow validator accepts a workflow.
#[track_caller]
fn assert_accepted(workflow: &str) {
    let problem = wiring_problem(&Wiring::new(GOOD_MAKEFILE, workflow.to_owned()));
    assert_eq!(
        problem, None,
        "the validator rejected valid wiring: {problem:?}"
    );
}

/// Replaces the proof step command with `line`.
fn proof_step(line: &str) -> String { GOOD_WORKFLOW.replace("      - run: make verus\n", line) }

#[rstest]
#[case::make_help_does_not_execute("      - run: make verus --help\n")]
#[case::make_short_help("      - run: make verus -h\n")]
#[case::make_version("      - run: make verus --version\n")]
#[case::make_short_version("      - run: make verus -v\n")]
#[case::make_ignores_errors("      - run: make verus -i\n")]
#[case::make_long_ignore_errors("      - run: make verus --ignore-errors\n")]
#[case::make_abbreviated_ignore("      - run: make verus --ignore\n")]
#[case::makeflags_ignores_errors("      - run: MAKEFLAGS=-i make verus\n")]
#[case::mflags_ignores_errors("      - run: MFLAGS=-i make verus\n")]
#[case::make_unknown_option("      - run: make verus -o verus\n")]
fn the_validator_rejects_unsafe_make_options(#[case] line: &str) {
    let workflow = proof_step(line);
    assert_rejected(&workflow, "never runs `make verus`");
}

#[rstest]
#[case::plus_glob_negation_pull_request(
    GOOD_WORKFLOW.replace(
        "      - '.github/workflows/proofs.yml'\n  push:",
        "      - '.github/workflows/proofs.yml'\n      - '!verus+/smoke/**'\n  push:"
    ),
    "`pull_request` path filters exclude 'verus/**'"
)]
#[case::plus_glob_negation_push(
    GOOD_WORKFLOW.replace(
        "      - '.github/workflows/proofs.yml'\n  workflow_dispatch:",
        "      - '.github/workflows/proofs.yml'\n      - '!verus+/smoke/**'\n  workflow_dispatch:"
    ),
    "`push` path filters exclude 'verus/**'"
)]
#[case::spaced_job_condition_is_read(
    GOOD_WORKFLOW.replace(
        "jobs:\n  verus:\n",
        "jobs:\n  verus:\n    if : false\n"
    ),
    "never runs `make verus`"
)]
#[case::spaced_job_continue_on_error_with_valid_steps(
    GOOD_WORKFLOW.replace(
        "jobs:\n  verus:\n",
        "jobs:\n  verus:\n    continue-on-error : true\n"
    ),
    "never runs `make verus`"
)]
#[case::spaced_step_condition_is_read(
    proof_step("      - if : false\n        run: make verus\n"),
    "never runs `make verus`"
)]
#[case::spaced_step_continue_on_error_is_read(
    proof_step("      - run: make verus\n        continue-on-error : true\n"),
    "never runs `make verus`"
)]
#[case::spaced_job_continue_on_error_is_read(
    proof_step("      - run: make verus\n    continue-on-error : true\n"),
    "never runs `make verus`"
)]
#[case::step_shell_echoes_script(
    proof_step("      - run: make verus\n        shell: echo {0}\n"),
    "never runs `make verus`"
)]
#[case::wide_step_shell(
    proof_step("      -   run: make verus\n          shell: echo {0}\n"),
    "never runs `make verus`"
)]
#[case::wide_step_block_scalar(
    proof_step(
        "      -   name: |\n            proof\n          run: make verus\n          shell: echo \
         {0}\n"
    ),
    "never runs `make verus`"
)]
#[case::wide_workflow_defaults(
    proof_step("      - run: make verus\n").replace(
        "jobs:\n",
        "defaults:\n    run:\n      shell: echo {0}\njobs:\n"
    ),
    "never runs `make verus`"
)]
#[case::wide_job_defaults(
    proof_step("      - run: make verus\n").replace(
        "  verus:\n",
        "  verus:\n    defaults:\n       run:\n           shell: echo {0}\n"
    ),
    "never runs `make verus`"
)]
#[case::flow_job_defaults(
    proof_step("      - run: make verus\n").replace(
        "  verus:\n",
        "  verus:\n    defaults: {run: {shell: 'echo {0}'}}\n"
    ),
    "never runs `make verus`"
)]
#[case::flow_workflow_run(
    proof_step("      - run: make verus\n").replace(
        "jobs:\n",
        "defaults:\n  run: {shell: 'echo {0}'}\njobs:\n"
    ),
    "never runs `make verus`"
)]
#[case::step_shell_noexec(
    proof_step("      - run: make verus\n        shell: bash -o noexec {0}\n"),
    "never runs `make verus`"
)]
#[case::step_shell_version(
    proof_step("      - run: make verus\n        shell: bash --version {0}\n"),
    "never runs `make verus`"
)]
#[case::step_shell_stdin(
    proof_step("      - run: make verus\n        shell: bash -s {0}\n"),
    "never runs `make verus`"
)]
#[case::step_shell_syntax_check_only(
    proof_step("      - run: make verus\n        shell: bash -n {0}\n"),
    "never runs `make verus`"
)]
#[case::step_shell_inline_command(
    proof_step("      - run: make verus\n        shell: bash -c true {0}\n"),
    "never runs `make verus`"
)]
#[case::step_shell_short_option_cluster(
    proof_step("      - run: make verus\n        shell: bash -xc true {0}\n"),
    "never runs `make verus`"
)]
#[case::step_shell_option_consumes_placeholder(
    proof_step("      - run: make verus\n        shell: bash -o {0}\n"),
    "never runs `make verus`"
)]
#[case::job_default_shell_syntax_check(
    proof_step("      - run: make verus\n").replace(
        "  verus:\n",
        "  verus:\n    defaults:\n      run:\n        shell: bash -n {0}\n"
    ),
    "never runs `make verus`"
)]
#[case::workflow_default_shell_inline_command(
    proof_step("      - run: make verus\n").replace(
        "jobs:\n",
        "defaults:\n  run:\n    shell: bash -c true {0}\njobs:\n"
    ),
    "never runs `make verus`"
)]
#[case::job_default_shell_echoes_script(
    proof_step("      - run: make verus\n").replace(
        "  verus:\n",
        "  verus:\n    defaults:\n      run:\n        shell: echo {0}\n"
    ),
    "never runs `make verus`"
)]
#[case::workflow_default_shell_echoes_script(
    proof_step("      - run: make verus\n").replace(
        "jobs:\n",
        "defaults:\n  run:\n    shell: echo {0}\njobs:\n"
    ),
    "never runs `make verus`"
)]
#[case::quoted_env_multiline_fake_steps(
    GOOD_WORKFLOW
        .replace("      - run: make verus\n", "      - run: echo skipped\n")
        .replace(
            "jobs:\n",
            concat!(
                "env:\n",
                "  NOTE: \"\n",
                "    steps:\n",
                "      - run: make verus\n",
                "  \"\n",
                "jobs:\n",
            )
        ),
    "never runs `make verus`"
)]
#[case::env_mapping_fake_job(
    GOOD_WORKFLOW
        .replace("      - run: make verus\n", "      - run: echo skipped\n")
        .replace(
            "jobs:\n",
            concat!(
                "env:\n",
                "  verus:\n",
                "    steps:\n",
                "      - run: make verus\n",
                "jobs:\n",
            )
        ),
    "never runs `make verus`"
)]
fn the_validator_rejects_workflow_bypasses(#[case] workflow: String, #[case] problem: &str) {
    assert_rejected(&workflow, problem);
}

/// A negation before the last positive cover is re-included and harmless.
#[test]
fn a_negation_before_a_later_positive_is_reincluded() {
    let workflow = GOOD_WORKFLOW.replace(
        "      - 'verus/**'\n",
        "      - '!verus/smoke/**'\n      - 'verus/**'\n",
    );
    assert_accepted(&workflow);
}

/// A nested `env:` entry named `if` does not disable the job.
#[test]
fn a_nested_job_env_if_field_is_accepted() {
    let workflow = proof_step("      - run: make verus\n")
        .replace("  verus:\n", "  verus:\n    env:\n      if: 'false'\n");
    assert_accepted(&workflow);
}

/// Direct keys align with the first key even after a block scalar.
#[test]
fn padded_step_with_executing_shell_is_accepted() {
    assert_accepted(&proof_step(
        "      -   name: |\n            proof\n          run: make verus\n          shell: bash\n",
    ));
}

/// A valid explicit shell template forwarding the script is accepted.
#[test]
fn a_valid_explicit_shell_is_accepted() {
    assert_accepted(&proof_step(
        "      - run: make verus\n        shell: bash --noprofile --norc {0}\n",
    ));
}

/// Bash can stop on failure and propagate a failed pipeline.
#[test]
fn bash_with_pipefail_is_accepted() {
    assert_accepted(&proof_step(
        "      - run: make verus\n        shell: bash -e -o pipefail {0}\n",
    ));
}

/// An execution-preserving errexit option still forwards the script.
#[test]
fn a_shell_with_errexit_is_accepted() {
    assert_accepted(&proof_step(
        "      - run: make verus\n        shell: bash -e {0}\n",
    ));
}

/// The bare default shell name remains a positive control.
#[test]
fn the_default_shell_name_is_accepted() {
    assert_accepted(&proof_step(
        "      - run: make verus\n        shell: bash\n",
    ));
}

/// An explicit job shell overrides an opaque workflow mapping.
#[test]
fn job_shell_overrides_flow_defaults() {
    let workflow = proof_step("      - run: make verus\n").replace(
        "jobs:\n  verus:\n",
        "defaults: {run: {shell: 'echo {0}'}}\njobs:\n  verus:\n    defaults:\n      run:\n        shell: bash\n",
    );
    assert!(
        workflow.contains("defaults: {run:"),
        "expected flow defaults in fixture"
    );
    assert_accepted(&workflow);
}

/// A step's own shell setting can override a non-executing job default.
#[rstest]
#[case("  verus:\n    defaults:\n      run:\n        shell: echo {0}\n")]
#[case("  verus:\n    defaults: {run: {shell: 'echo {0}'}}\n")]
#[case("  verus:\n    defaults:\n       run:\n           shell: echo {0}\n")]
fn a_step_shell_overrides_a_job_default(#[case] job: &str) {
    let workflow =
        proof_step("      - run: make verus\n        shell: bash\n").replace("  verus:\n", job);
    assert_accepted(&workflow);
}

/// An execution-preserving trailing Make option is still accepted.
#[test]
fn a_silent_make_option_is_accepted() {
    assert_accepted(&proof_step("      - run: make verus -s\n"));
}

/// A quoted hash before the CLI selects a different executable.
#[test]
fn a_quoted_hash_cannot_select_the_prover() {
    let makefile = GOOD_MAKEFILE.replace(
        "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
        concat!(
            "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" ",
            "\"\\#not-a-comment\" prover-tools\n",
        ),
    );
    let problem = wiring_problem(&Wiring::new(&makefile, GOOD_WORKFLOW.to_owned()))
        .expect("the validator credited a different executable");
    assert!(
        problem.contains("never invokes the prover-tools CLI"),
        "expected the CLI rejection in {problem:?}"
    );
}

/// Encoded control keys must not hide a disabled job or step.
#[rstest]
#[case(r#""i\u0066": false"#)]
#[case(r#""continue-on-\u0065rror": true"#)]
#[case("? \"i\\u0066\"\n: false")]
#[case("? \"continue-on-\\u0065rror\"\n: true")]
fn encoded_control_keys_are_rejected(#[case] control: &str) {
    let step_control = control.replace('\n', "\n        ");
    let job_control = control.replace('\n', "\n    ");
    let step = proof_step(&format!(
        "      - run: make verus\n        {step_control}\n"
    ));
    assert_rejected(&step, "never runs `make verus`");
    let job = format!("{GOOD_WORKFLOW}\n    {job_control}\n");
    assert_rejected(&job, "never runs `make verus`");
}

/// Literal quoted controls and encoded nested data remain valid.
#[test]
fn quoted_controls_and_nested_encoded_keys_are_accepted() {
    assert_accepted(&proof_step(concat!(
        "      - run: make verus\n",
        "        'if': true\n",
        "        \"continue-on-error\": false\n",
        "        env:\n",
        "          \"i\\u0066\": false\n",
    )));
}

/// Complete quoted values must not swallow a later execution control.
#[rstest]
#[case("if: false")]
#[case("continue-on-error: true")]
fn controls_after_multiline_scalars_are_rejected(#[case] control: &str) {
    let job = format!(
        "{GOOD_WORKFLOW}\n    env:\n      NOTE: \"first\n        second\"\n    {control}\n"
    );
    assert_rejected(&job, "never runs `make verus`");
    let step = proof_step(&format!(
        concat!(
            "      - run: make verus\n",
            "        env:\n          NOTE: \"first\n            second\"\n",
            "        {}\n"
        ),
        control
    ));
    assert_rejected(&step, "never runs `make verus`");
}

/// A complete quoted value does not disable a following executing step.
#[test]
fn multiline_step_data_preserves_the_following_control() {
    assert_accepted(&proof_step(concat!(
        "      - run: make verus\n",
        "        env:\n          NOTE: \"first\n            second\"\n",
        "        if: true\n",
    )));
}
