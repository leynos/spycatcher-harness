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

use std::error::Error;

use cap_std::{ambient_authority, fs::Dir};
use rstest::rstest;

/// The result of a read, which the tests unwrap.
type Read<T> = Result<T, Box<dyn Error>>;

/// Reads a file relative to the crate manifest directory.
fn read(path: &str) -> Read<String> {
    let root = Dir::open_ambient_dir(env!("CARGO_MANIFEST_DIR"), ambient_authority())?;
    Ok(root.read_to_string(path)?)
}

/// The repository-relative paths the workflow must watch: the proof files, the
/// release pins, the Makefile that runs them, and the workflow itself.
const WATCHED_PATHS: [&str; 4] = [
    "'verus/**'",
    "'tools/verus/**'",
    "'Makefile'",
    "'.github/workflows/proofs.yml'",
];

/// Returns the text of a Make variable's default assignment, if it has one.
///
/// Both the lazy `?=` and the plain `=` forms are read, because either leaves the
/// value as written. A `:=` assignment still yields the same text for these
/// variables, so it is accepted too. Backslash continuations are joined, because
/// this repository wraps long values across lines and the wrapped part is as
/// much evidence as the first line.
fn make_variable(makefile: &str, name: &str) -> Option<String> {
    let mut lines = makefile.lines().skip_while(|line| {
        !line
            .strip_prefix(name)
            .is_some_and(|rest| rest.starts_with([' ', '\t']))
    });
    let first = lines.next()?;
    let assigned = first.strip_prefix(name)?.trim_start();
    let mut value = assigned
        .strip_prefix("?=")
        .or_else(|| assigned.strip_prefix(":="))
        .or_else(|| assigned.strip_prefix('='))?
        .trim()
        .to_owned();
    let mut continues = value.ends_with('\\');
    while continues {
        let next = lines.next()?.trim();
        value.truncate(value.len() - 1);
        value = value.trim_end().to_owned();
        continues = next.ends_with('\\');
        let part = next.strip_suffix('\\').unwrap_or(next).trim_end();
        value.push(' ');
        value.push_str(part);
    }
    Some(value)
}

/// Returns every recipe line of a Make target, across all of its definitions.
///
/// A target may be defined more than once; Make runs each definition's recipe in
/// turn, so every definition is evidence and none may be skipped.
fn make_recipe<'a>(makefile: &'a str, target: &str) -> Vec<&'a str> {
    let head = format!("{target}:");
    let mut recipe = Vec::new();
    let mut lines = makefile.lines().peekable();
    while let Some(line) = lines.next() {
        if line.starts_with(&head) {
            recipe.extend(lines.by_ref().take_while(|next| next.starts_with('\t')));
        }
    }
    recipe
}

/// Returns the `paths:` entries of one trigger of a workflow.
///
/// The reader is deliberately narrow: it reads the run of `- '...'` items that
/// follows a `paths:` key inside the named top-level trigger, which is the only
/// form this repository uses for a filter.
fn path_filters<'a>(workflow: &'a str, trigger: &str) -> Vec<&'a str> {
    let head = format!("{trigger}:");
    let mut filters = Vec::new();
    let mut in_trigger = false;
    let mut in_paths = false;
    for line in workflow.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let is_top_level = line.len() - line.trim_start().len() == 2;
        if is_top_level {
            in_trigger = trimmed == head;
            in_paths = false;
            continue;
        }
        if !in_trigger {
            continue;
        }
        if trimmed == "paths:" {
            in_paths = true;
        } else if in_paths {
            match trimmed.strip_prefix("- ") {
                Some(entry) => filters.push(entry.trim()),
                None => in_paths = false,
            }
        }
    }
    filters
}

/// Returns why the proof wiring is broken, or `None` when it holds.
///
/// This is the one validator behind both the real files and every fixture, so a
/// fixture that fails it is a fixture the real check would fail.
fn wiring_problem(makefile: &str, workflow: &str) -> Option<String> {
    let Some(source) = make_variable(makefile, "PROVER_TOOLS_SOURCE") else {
        return Some("the Makefile never sets PROVER_TOOLS_SOURCE".to_owned());
    };
    if !(source.starts_with("git+") && source.contains("rust-prover-tools@")) {
        return Some(format!(
            "PROVER_TOOLS_SOURCE is not a pinned tool: {source}"
        ));
    }
    let Some(flags) = make_variable(makefile, "VERUS_FLAGS") else {
        return Some("the Makefile never sets VERUS_FLAGS".to_owned());
    };
    if !(flags.contains("--proof-file") && flags.contains("verus/")) {
        return Some(format!(
            "VERUS_FLAGS names no proof file under verus/: {flags}"
        ));
    }
    // The CLI name lives in `PROVER_TOOLS`, not in the recipe line, so the two
    // are checked apart: the variable must name the prover-tools CLI, and the
    // target's recipe must run `verus run` with `VERUS_FLAGS`.
    let invokes_cli =
        make_variable(makefile, "PROVER_TOOLS").is_some_and(|value| value.contains("prover-tools"));
    if !invokes_cli {
        return Some("the Makefile never invokes the prover-tools CLI".to_owned());
    }
    let runs_proof = make_recipe(makefile, "verus")
        .into_iter()
        .any(|line| line.contains("verus run") && line.contains("VERUS_FLAGS"));
    if !runs_proof {
        return Some("the `verus` target does not run `verus run` with VERUS_FLAGS".to_owned());
    }
    if !workflow.contains("make verus") {
        return Some("the Proofs workflow never runs `make verus`".to_owned());
    }
    if !workflow.contains("install-prover-tools@") {
        return Some("the Proofs workflow installs no pinned prover".to_owned());
    }
    for trigger in ["pull_request", "push"] {
        let filters = path_filters(workflow, trigger);
        if filters.is_empty() {
            return Some(format!(
                "the Proofs workflow has no `{trigger}` path filters"
            ));
        }
        if let Some(missing) = WATCHED_PATHS
            .into_iter()
            .find(|wanted| !filters.contains(wanted))
        {
            return Some(format!("the `{trigger}` path filters omit {missing}"));
        }
    }
    None
}

/// Returns why a proof target is inside the commit gates, or `None` when the
/// targets stay outside them.
///
/// Keeping the proof out of `all`, `lint` and `test` is what stops an unrelated
/// change from waiting on a compiler fork and a solver. The developers' guide
/// states that policy; this reads it from the Makefile it describes.
fn gate_problem(makefile: &str) -> Option<String> {
    let all = makefile.lines().find(|line| line.starts_with("all:"));
    if let Some(word) = all.and_then(|line| {
        line.split_whitespace()
            .find(|word| matches!(*word, "verus" | "install-verus"))
    }) {
        return Some(format!("`all` runs `{word}`"));
    }
    for target in ["lint", "test"] {
        if let Some(line) = make_recipe(makefile, target)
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
    let makefile = read("Makefile").expect("read Makefile");
    let workflow = read(".github/workflows/proofs.yml").expect("read proofs.yml");
    let problem = wiring_problem(&makefile, &workflow);
    assert_eq!(
        problem, None,
        "the real Verus wiring is broken: {problem:?}"
    );
}

/// The real Makefile must keep the proof out of the commit gates.
#[test]
fn proof_targets_stay_outside_the_commit_gates() {
    let makefile = read("Makefile").expect("read Makefile");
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
    let wiring = wiring_problem(GOOD_MAKEFILE, GOOD_WORKFLOW);
    assert_eq!(
        wiring, None,
        "the validator rejected the good wiring: {wiring:?}"
    );
    let gates = gate_problem(GOOD_MAKEFILE);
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
    let found = wiring_problem(&makefile, &workflow).expect("the validator accepted broken wiring");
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
    let makefile = GOOD_MAKEFILE.replace("all: check-fmt lint test\n", "");
    let makefile = format!("{makefile}{snippet}");
    let found = gate_problem(&makefile).expect("the policy check accepted a gated proof");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}
