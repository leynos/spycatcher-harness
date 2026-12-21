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

#[path = "verus_wiring/filters.rs"]
mod filters;
#[path = "verus_wiring/fixtures.rs"]
mod fixtures;
#[path = "verus_wiring/makefile_text.rs"]
mod makefile_text;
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
#[path = "verus_wiring/targets.rs"]
mod targets;
#[path = "verus_wiring/workflow.rs"]
mod workflow;
#[path = "verus_wiring/workflow_shell.rs"]
mod workflow_shell;
#[path = "verus_wiring/workflow_step.rs"]
mod workflow_step;
#[path = "verus_wiring/workflow_yaml.rs"]
mod workflow_yaml;

use filters::{Pattern, WATCHED_PATHS, excludes_after};
use paths::Trigger;
use reader::{Makefile, RecipeLine};
use recipe::runs_prover;
use workflow::Workflow;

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
            &read("Makefile")?,
            read(".github/workflows/proofs.yml")?,
        ))
    }

    /// Wraps the two file texts.
    #[must_use]
    pub fn new(makefile: &str, workflow: String) -> Self {
        Self {
            makefile: Makefile::new(makefile),
            workflow: Workflow::new(workflow),
        }
    }
}

/// The result of one property check: `Ok` when it holds, otherwise the message
/// naming the defect.
type Verdict = Result<(), String>;

/// Requires the tool source to name a full 40-character commit revision.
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

/// Requires no target-specific assignment to override a proof variable.
///
/// A target-specific binding such as `verus: PROVER_TOOLS = :` changes the
/// command Make runs only for that target, so the top-level binding would
/// still look correct while the proof is disabled. The reader does not model
/// target-specific bindings, so any override of a proof variable is rejected.
fn no_proof_variable_is_target_specific(wiring: &Wiring) -> Verdict {
    wiring
        .makefile
        .proof_target_override()
        .map_or(Ok(()), |conflict| {
            Err(format!(
                "a target-specific assignment overrides a proof variable: {conflict}"
            ))
        })
}

/// Requires a trigger's filters to be present and to cover every watched path.
fn trigger_covers(trigger: Trigger, wiring: &Wiring) -> Verdict {
    let name = trigger.name();
    let entries = wiring.workflow.paths(trigger);
    if entries.is_empty() {
        return Err(format!("the `{name}` trigger has no `paths:` filters"));
    }
    if entries
        .iter()
        .any(|entry| workflow_yaml::has_yaml_escape(entry))
    {
        return Err(format!(
            "`{name}` path filters contain unsupported YAML escapes"
        ));
    }
    let patterns: Vec<Pattern<'_>> = entries.into_iter().map(Pattern::new).collect();
    if let Some(missing) = WATCHED_PATHS.into_iter().find(|listed| {
        let wanted = Pattern::new(listed);
        !patterns.iter().any(|entry| entry.covers(wanted))
    }) {
        return Err(format!("`{name}` path filters omit {missing}"));
    }
    // A listed path is not covered if a later negation removes it, or any part
    // of the tree it stands for, after the last positive entry that covers the
    // whole path. An earlier negation is re-included by that later cover.
    WATCHED_PATHS
        .into_iter()
        .find_map(|listed| {
            let wanted = Pattern::new(listed);
            let last_cover = patterns.iter().rposition(|entry| entry.covers(wanted))?;
            excludes_after(&patterns, last_cover, wanted)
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
const CHECKS: [fn(&Wiring) -> Verdict; 8] = [
    tool_is_pinned,
    flags_name_a_proof,
    cli_is_invoked,
    no_proof_variable_is_target_specific,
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
    if wiring.makefile.has_conditionals() {
        return Some("Make conditionals cannot establish proof execution".to_owned());
    }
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
    if makefile.has_conditionals() {
        return Some("Make conditionals cannot establish gate separation".to_owned());
    }
    let proof_targets = ["verus", "install-verus"];
    for gate in ["all", "lint", "test"] {
        let Some(reached) = reachable_targets(makefile, gate) else {
            return Some(format!(
                "`{gate}` reaches a recipe with invalid shell quoting"
            ));
        };
        if let Some(word) = reached
            .iter()
            .skip(1)
            .find(|target| proof_targets.contains(&target.as_str()))
        {
            return Some(format!("`{gate}` depends on `{word}`"));
        }
        if let Some(problem) = proof_recipe(makefile, gate, &reached) {
            return Some(problem);
        }
    }
    None
}

/// Returns targets reached through prerequisites and local recursive Make calls.
///
/// A gate reaches the proof through a helper target just as surely as directly,
/// so the whole prerequisite chain is followed rather than only the gate's own
/// prerequisites. The gate itself comes first.
fn reachable_targets(makefile: &Makefile, gate: &str) -> Option<Vec<String>> {
    let mut reached = vec![gate.to_owned()];
    let mut next = 0;
    while let Some(target) = reached.get(next).cloned() {
        next += 1;
        for word in makefile
            .prerequisites(&target)
            .into_iter()
            .map(str::to_owned)
            // Direct proof calls have their own recipe diagnostic.
            .chain(
                makefile
                    .recursive_targets(&target)?
                    .into_iter()
                    .filter(|name| !name.contains("verus")),
            )
        {
            if !reached.contains(&word) {
                reached.push(word);
            }
        }
    }
    Some(reached)
}

/// Returns why a gate or a prerequisite of it runs a Verus step, if it does.
///
/// A helper target's recipe is part of the gate's work, so a `make verus` there
/// puts the proof inside the gate exactly as a direct recipe line does.
fn proof_recipe(makefile: &Makefile, gate: &str, reached: &[String]) -> Option<String> {
    for target in reached {
        for line in makefile.expanded_recipe(target) {
            let subject = if target == gate {
                format!("`{gate}`")
            } else {
                format!("`{gate}` reaches `{target}`, which")
            };
            let text = match line {
                RecipeLine::Known(text) => text,
                RecipeLine::Unknown(raw) => {
                    return Some(format!(
                        "{subject} has a recipe that cannot be expanded: {raw}"
                    ));
                }
            };
            if text.contains("verus") {
                return Some(format!("{subject} runs a Verus step: {text}"));
            }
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
    let text = read("Makefile").expect("read Makefile");
    let makefile = Makefile::new(&text);
    let problem = gate_problem(&makefile);
    assert_eq!(
        problem, None,
        "a Verus target is inside the commit gates: {problem:?}"
    );
}
