//! Contract test for the Verus proof wiring.
//!
//! The proof lives outside this repository's gates: `make verus` is not in
//! `make all`, `make test`, or `make lint`, and the `Proofs` workflow is its
//! only automated caller. That makes the wiring — the pinned tool, the target
//! that runs the proof, and the workflow triggers and step that invoke it — the
//! only thing between a merged change and an unrun proof. If `make verus` became
//! a no-op, if the workflow stopped calling it, or if a path filter were
//! dropped, the workflow would still pass while proving nothing.
//!
//! This test holds that wiring. It reads the real `Makefile` and
//! `.github/workflows/proofs.yml` as text and asserts the properties that make
//! the proof run and re-run. Its validator is exercised against fixed fixtures,
//! including neutered ones, so the fixtures and the real checks share one
//! definition of "wired".
//!
//! File access goes through a `cap_std` directory handle rooted at the crate
//! manifest directory, like `build_standard_ci.rs`.

use std::{error::Error, path::Path};

use cap_std::{ambient_authority, fs::Dir};
use rstest::rstest;

#[path = "verus_wiring/reader.rs"]
mod reader;

use reader::{Makefile, Trigger, WATCHED_PATHS, Workflow};

/// The result of a read, which the tests unwrap.
type Read<T> = Result<T, Box<dyn Error>>;

/// Reads a file relative to the crate manifest directory.
fn read(path: impl AsRef<Path>) -> Read<String> {
    let root = Dir::open_ambient_dir(env!("CARGO_MANIFEST_DIR"), ambient_authority())?;
    Ok(root.read_to_string(path)?)
}

/// The two files the wiring contract reads.
struct Wiring {
    /// The parsed `Makefile`.
    makefile: Makefile,
    /// The parsed `workflow`.
    workflow: Workflow,
}

impl Wiring {
    /// Reads both files from the repository.
    fn read() -> Read<Self> {
        Ok(Self::new(
            read("Makefile")?,
            read(".github/workflows/proofs.yml")?,
        ))
    }

    /// Wraps the two file texts.
    fn new(makefile: String, workflow: String) -> Self {
        Self {
            makefile: Makefile::new(makefile),
            workflow: Workflow::new(workflow),
        }
    }
}

/// The result of one property check: `Ok` when it holds, otherwise the message
/// naming the defect.
type Verdict = Result<(), String>;

/// The failure message for a property that simply did not hold.
/// Requires the tool to be pinned to a revision of `rust-prover-tools`.
fn tool_is_pinned(wiring: &Wiring) -> Verdict {
    match wiring.makefile.prover_tools_source() {
        Some(source) if source.starts_with("git+") && source.contains("rust-prover-tools@") => {
            Ok(())
        }
        Some(source) => Err(format!(
            "PROVER_TOOLS_SOURCE is not a pinned tool: {source}"
        )),
        None => Err("the Makefile never sets PROVER_TOOLS_SOURCE".to_owned()),
    }
}

/// Requires the proof flags to select a file under `verus/`.
fn flags_name_a_proof(wiring: &Wiring) -> Verdict {
    match wiring.makefile.verus_flags() {
        Some(flags) if flags.contains("--proof-file") && flags.contains("verus/") => Ok(()),
        Some(flags) => Err(format!(
            "VERUS_FLAGS names no proof file under verus/: {flags}"
        )),
        None => Err("the Makefile never sets VERUS_FLAGS".to_owned()),
    }
}

/// Requires the prover command to invoke the `prover-tools` CLI.
///
/// The CLI name lives in that variable, not in the recipe line, so it is checked
/// apart from the target that uses it.
fn cli_is_invoked(wiring: &Wiring) -> Verdict {
    match wiring.makefile.prover_tools_command() {
        Some(command) if command.contains("prover-tools") => Ok(()),
        _ => Err("the Makefile never invokes the prover-tools CLI".to_owned()),
    }
}

/// Requires the `verus` target to run the proof with its flags.
fn target_runs_the_proof(wiring: &Wiring) -> Verdict {
    let runs = wiring
        .makefile
        .recipe("verus")
        .into_iter()
        .any(|line| line.contains("verus run") && line.contains("VERUS_FLAGS"));
    if runs {
        Ok(())
    } else {
        Err("the `verus` target does not run `verus run` with VERUS_FLAGS".to_owned())
    }
}

/// Requires the workflow to run `make verus`.
fn workflow_runs_the_target(wiring: &Wiring) -> Verdict {
    if wiring.workflow.runs_make_verus() {
        Ok(())
    } else {
        Err("the Proofs workflow never runs `make verus`".to_owned())
    }
}

/// Requires the workflow to install the prover through the pinned shared action.
fn workflow_installs_the_prover(wiring: &Wiring) -> Verdict {
    if wiring.workflow.installs_the_prover() {
        Ok(())
    } else {
        Err("the Proofs workflow installs no pinned prover".to_owned())
    }
}

/// Requires a trigger's filters to be present and to cover every watched path.
fn trigger_covers(trigger: Trigger, wiring: &Wiring) -> Verdict {
    let name = trigger.name();
    let filters = trigger.paths(&wiring.workflow);
    if filters.is_empty() {
        return Err(format!("the `{name}` trigger has no `paths:` filters"));
    }
    WATCHED_PATHS
        .into_iter()
        .find(|wanted| !filters.contains(wanted))
        .map_or(Ok(()), |missing| {
            Err(format!("`{name}` path filters omit {missing}"))
        })
}

/// Requires both triggers to watch every path whose change needs a proof run.
fn triggers_watch_the_proof(wiring: &Wiring) -> Verdict {
    trigger_covers(Trigger::PullRequest, wiring)?;
    trigger_covers(Trigger::Push, wiring)
}

/// The properties the wiring must hold. Each is checked in order and the first
/// failure names itself, so a broken file reports the one defect that matters.
const CHECKS: [fn(&Wiring) -> Verdict; 7] = [
    tool_is_pinned,
    flags_name_a_proof,
    cli_is_invoked,
    target_runs_the_proof,
    workflow_runs_the_target,
    workflow_installs_the_prover,
    triggers_watch_the_proof,
];

/// Returns why the proof wiring is broken, or `None` when it holds.
///
/// This is the one validator behind both the real files and every fixture, so a
/// fixture that fails it is a fixture the real check would fail.
fn wiring_problem(wiring: &Wiring) -> Option<String> {
    CHECKS.into_iter().find_map(|check| check(wiring).err())
}

/// Returns why a proof target is inside the commit gates, or `None` when the
/// targets stay outside them.
///
/// Keeping the proof out of `all`, `lint` and `test` is what stops an unrelated
/// change from waiting on a compiler fork and a solver. The developers' guide
/// states that policy; this reads it from the Makefile it describes.
fn gate_problem(makefile: &Makefile) -> Option<String> {
    let all = makefile.mentions_header("all:");
    if let Some(word) = all.and_then(|line| {
        line.split_whitespace()
            .find(|word| matches!(*word, "verus" | "install-verus"))
    }) {
        return Some(format!("`all` runs `{word}`"));
    }
    for target in ["lint", "test"] {
        if let Some(line) = makefile
            .recipe(target)
            .into_iter()
            .find(|line| line.contains("verus"))
        {
            return Some(format!("`{target}` runs a Verus step: {line}"));
        }
    }
    None
}

/// The real files must be wired.
#[test]
fn proofs_workflow_runs_the_pinned_proof() {
    let wiring = Wiring::read().expect("read the wiring files");
    let problem = wiring_problem(&wiring);
    assert_eq!(
        problem, None,
        "the real Verus wiring is broken: {problem:?}"
    );
}

/// The real Makefile must keep the proof out of the commit gates.
#[test]
fn proof_targets_stay_outside_the_commit_gates() {
    let makefile = Makefile::new(read("Makefile").expect("read Makefile"));
    let problem = gate_problem(&makefile);
    assert_eq!(
        problem, None,
        "a Verus target is inside the commit gates: {problem:?}"
    );
}

/// A good fixture the neutered cases are derived from.
const GOOD_MAKEFILE: &str = concat!(
    "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@592558f\n",
    "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
    "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
    "\n",
    "all: check-fmt lint test\n",
    "\n",
    "lint:\n",
    "\tcargo clippy\n",
    "\n",
    "test:\n",
    "\tcargo test\n",
    "\n",
    "verus:\n",
    "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
);

/// A good workflow the neutered cases are derived from.
const GOOD_WORKFLOW: &str = concat!(
    "name: Proofs\n",
    "'on':\n",
    "  pull_request:\n",
    "    paths:\n",
    "      - 'verus/**'\n",
    "      - 'tools/verus/**'\n",
    "      - 'Makefile'\n",
    "      - '.github/workflows/proofs.yml'\n",
    "  push:\n",
    "    branches: [main]\n",
    "    paths:\n",
    "      - 'verus/**'\n",
    "      - 'tools/verus/**'\n",
    "      - 'Makefile'\n",
    "      - '.github/workflows/proofs.yml'\n",
    "  workflow_dispatch:\n",
    "jobs:\n",
    "  verus:\n",
    "    steps:\n",
    "      - uses: leynos/shared-actions/.github/actions/install-prover-tools@46fdc68\n",
    "      - run: make verus\n",
);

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

/// Each fixture neuters one part of the wiring in one way, and the validator that
/// checks the real files must name the defect.
#[rstest]
#[case::proof_step_removed(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace("      - run: make verus\n", "      - run: echo skipped\n"),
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
    "never sets PROVER_TOOLS_SOURCE"
)]
#[case::flags_name_no_proof(
    GOOD_MAKEFILE.replace(
        "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
        "VERUS_FLAGS ?=\n"
    ),
    GOOD_WORKFLOW.to_owned(),
    "names no proof file"
)]
#[case::prover_not_installed(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replace(
        "leynos/shared-actions/.github/actions/install-prover-tools@46fdc68",
        "org/some-action@46fdc68"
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
#[case::all_runs_verus("all: check-fmt lint test verus\n", "`all` runs `verus`")]
#[case::lint_runs_verus("lint:\n\tcargo clippy\n\tmake verus\n", "`lint` runs a Verus step")]
#[case::test_runs_verus("test:\n\tcargo test\n\tmake verus\n", "`test` runs a Verus step")]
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
