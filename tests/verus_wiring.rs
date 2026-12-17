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

#[path = "verus_wiring/fixtures.rs"]
mod fixtures;
#[path = "verus_wiring/paths.rs"]
mod paths;
#[path = "verus_wiring/property.rs"]
mod property;
#[path = "verus_wiring/reader.rs"]
mod reader;
#[path = "verus_wiring/recipe.rs"]
mod recipe;
#[path = "verus_wiring/shell.rs"]
mod shell;
#[path = "verus_wiring/workflow.rs"]
mod workflow;

use paths::Trigger;
use reader::Makefile;
use recipe::runs_prover;
use workflow::Workflow;

/// The repository-relative paths the workflow must watch: the proof files, the
/// release pins, the Makefile that runs them, and the workflow itself.
pub const WATCHED_PATHS: [&str; 4] = [
    "'verus/**'",
    "'tools/verus/**'",
    "'Makefile'",
    "'.github/workflows/proofs.yml'",
];

/// The result of a read, which the tests unwrap.
type Read<T> = Result<T, Box<dyn Error>>;

/// Reads a file relative to the crate manifest directory.
fn read(path: impl AsRef<Path>) -> Read<String> {
    let root = Dir::open_ambient_dir(env!("CARGO_MANIFEST_DIR"), ambient_authority())?;
    Ok(root.read_to_string(path)?)
}

/// The two files the wiring contract reads.
pub struct Wiring {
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
    #[must_use]
    pub fn new(makefile: String, workflow: String) -> Self {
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
/// Requires the tool source to name a full commit revision.
fn tool_is_pinned(wiring: &Wiring) -> Verdict {
    match wiring.makefile.pinned_prover_tools_revision() {
        Some(_) => Ok(()),
        None => Err("PROVER_TOOLS_SOURCE does not pin a commit revision".to_owned()),
    }
}

/// Requires the flags to pass a proof file under `verus/`.
fn flags_name_a_proof(wiring: &Wiring) -> Verdict {
    match wiring.makefile.proof_file() {
        Some(file) if file.starts_with("verus/") => Ok(()),
        Some(file) => Err(format!("VERUS_FLAGS names no file under verus/: {file}")),
        None => Err("VERUS_FLAGS passes no --proof-file value".to_owned()),
    }
}

/// Requires the prover command to invoke the `prover-tools` CLI.
fn cli_is_invoked(wiring: &Wiring) -> Verdict {
    if wiring.makefile.prover_tools_invoked() {
        Ok(())
    } else {
        Err("the Makefile never invokes the prover-tools CLI".to_owned())
    }
}

/// Requires the `verus` target to run `verus run` with its flags.
///
/// Only the recipe Make would run counts, so a later definition that replaced
/// the proof recipe is caught.
fn target_runs_the_proof(wiring: &Wiring) -> Verdict {
    let runs = wiring.makefile.recipe("verus").into_iter().any(runs_prover);
    if runs {
        Ok(())
    } else {
        Err("the `verus` target does not run `verus run`".to_owned())
    }
}

/// Requires the workflow to run `make verus` as a step command.
fn workflow_runs_the_target(wiring: &Wiring) -> Verdict {
    if wiring.workflow.runs_make("verus") {
        Ok(())
    } else {
        Err("the Proofs workflow never runs `make verus`".to_owned())
    }
}

/// Requires the workflow to install the prover through the pinned action.
fn workflow_installs_the_prover(wiring: &Wiring) -> Verdict {
    if wiring.workflow.installs_the_prover() {
        Ok(())
    } else {
        Err("the Proofs workflow installs no pinned prover".to_owned())
    }
}

/// Returns a workflow path pattern without its surrounding quotes.
fn unquote(pattern: &str) -> &str { pattern.trim_matches('\'') }

/// Returns whether a filter pattern covers some part of a watched path.
///
/// A trigger runs when any changed file matches, so a positive pattern that
/// names a watched path or a directory inside it keeps that path covered. The
/// `**` suffix is what this repository's patterns use, and it matches a path and
/// everything below it, which is why `'verus/**'` covers `verus/smoke/main.rs`.
fn covers(filter: &str, wanted: &str) -> bool {
    let target = unquote(wanted).trim_end_matches("/**");
    let entry = unquote(filter);
    entry == unquote(wanted) || entry.trim_end_matches("/**") == target
}

/// Returns whether a filter pattern excludes some part of a watched path.
///
/// GitHub evaluates the list in order and a later `!pattern` removes what an
/// earlier positive matched, so excluding `verus/smoke/**` stops a change to
/// the proof from re-running it even though `'verus/**'` is still listed.
///
/// The negative must reach the watched prefix on a path boundary. A sibling
/// such as `!verus-archive/**` shares the leading characters but names a
/// different directory, so it excludes nothing under `verus/`.
fn excludes(filter: &str, wanted: &str) -> bool {
    let target = unquote(wanted).trim_end_matches("/**");
    unquote(filter).strip_prefix('!').is_some_and(|negative| {
        negative == target
            || negative
                .strip_prefix(target)
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// Requires a trigger's filters to be present and to cover every watched path.
fn trigger_covers(trigger: Trigger, wiring: &Wiring) -> Verdict {
    let name = trigger.name();
    let filters = wiring.workflow.paths(trigger);
    if filters.is_empty() {
        return Err(format!("the `{name}` trigger has no `paths:` filters"));
    }
    if let Some(missing) = WATCHED_PATHS
        .into_iter()
        .find(|wanted| !filters.iter().any(|filter| covers(filter, wanted)))
    {
        return Err(format!("`{name}` path filters omit {missing}"));
    }
    // A listed path is not covered if a later negation removes it, or any part
    // of the tree it stands for, so both whole-path and subpath exclusions are
    // rejected.
    WATCHED_PATHS
        .into_iter()
        .find_map(|wanted| {
            filters
                .iter()
                .any(|filter| excludes(filter, wanted))
                .then(|| format!("`{name}` path filters exclude {wanted}"))
        })
        .map_or(Ok(()), Err)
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
#[must_use]
pub fn wiring_problem(wiring: &Wiring) -> Option<String> {
    CHECKS.into_iter().find_map(|check| check(wiring).err())
}

/// Returns why a proof target is inside the commit gates, or `None` when the
/// targets stay outside them.
///
/// Keeping the proof out of `all`, `lint` and `test` is what stops an unrelated
/// change from waiting on a compiler fork and a solver. The developers' guide
/// states that policy; this reads it from the Makefile it describes.
#[must_use]
pub fn gate_problem(makefile: &Makefile) -> Option<String> {
    // A prerequisite pulls the proof into a gate just as surely as a recipe
    // line, so both are inspected.
    let proof_targets = ["verus", "install-verus"];
    for gate in ["all", "lint", "test"] {
        if let Some(word) = makefile
            .prerequisites(gate)
            .into_iter()
            .find(|word| proof_targets.contains(word))
        {
            return Some(format!("`{gate}` depends on `{word}`"));
        }
        if let Some(line) = makefile
            .recipe(gate)
            .into_iter()
            .find(|line| line.contains("verus"))
        {
            return Some(format!("`{gate}` runs a Verus step: {line}"));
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
