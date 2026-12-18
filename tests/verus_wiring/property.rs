//! Property tests for the wiring readers and the validator.
//!
//! The `rstest` tables in `fixtures.rs` name one example per defect. They are an
//! example set, not the whole input space, so these properties generate the
//! shapes a handwritten case is likely to miss — wrapped values, option order,
//! whitespace, bundled flags, and reordered path lists — and assert that each
//! reader agrees with a small reference model of the contract.
//!
//! Every generator is deliberately biased toward the forms this repository
//! writes, so a failure names a real risk rather than a syntax the workflow
//! cannot contain.

use proptest::prelude::*;

use super::{Makefile, Wiring, gate_problem, wiring_problem};

/// The proof file the reference Makefile names.
const PROOF: &str = "verus/smoke/main.rs";

/// The watched paths the reference workflow must cover.
const WATCHED: [&str; 4] = [
    "'verus/**'",
    "'tools/verus/**'",
    "'Makefile'",
    "'.github/workflows/proofs.yml'",
];

/// Builds a Makefile whose parts vary under test.
///
/// The proof recipe is parameterised so a property can assert that a recipe
/// which stops running `verus run` is rejected however the rest is spelled.
///
/// The arguments are named explicitly: a format string expanded from `concat!`
/// cannot capture surrounding variables implicitly.
fn makefile_with(source: &str, flags: &str, proof_recipe: &str) -> String {
    format!(
        concat!(
            "PROVER_TOOLS_SOURCE ?= ",
            "{source}\n",
            "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
            "VERUS_FLAGS ?= ",
            "{flags}\n",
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
            "\t",
            "{proof_recipe}\n",
        ),
        source = source,
        flags = flags,
        proof_recipe = proof_recipe,
    )
}

/// Builds a workflow whose proof command and path lists vary under test.
fn workflow_with(command: &str, pull_request: &[&str], push: &[&str]) -> String {
    let entries = |paths: &[&str]| {
        paths.iter().map(|path| format!("      - {path}\n")).fold(
            String::new(),
            |mut text, entry| {
                text.push_str(&entry);
                text
            },
        )
    };
    format!(
        concat!(
            "name: Proofs\n",
            "'on':\n",
            "  pull_request:\n",
            "    paths:\n",
            "{pull_request}",
            "  push:\n",
            "    branches: [main]\n",
            "    paths:\n",
            "{push}",
            "  workflow_dispatch:\n",
            "jobs:\n",
            "  verus:\n",
            "    steps:\n",
            "      - uses: \
             leynos/shared-actions/.github/actions/install-prover-tools@\
             46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
            "      - run: ",
            "{command}\n",
        ),
        // Named rather than captured: `concat!` expands to a literal, so an
        // implicit `{command}` would not resolve.
        pull_request = entries(pull_request),
        push = entries(push),
        command = command,
    )
}

/// A reference model of the coverage rule the validator must implement.
///
/// A list covers a watched path when a positive entry names it (or its `**`
/// form) and no later `!` entry removes it or a subpath of it.
fn model_covers(filters: &[&str], wanted: &str) -> bool {
    let target = wanted.trim_matches('\'').trim_end_matches("/**");
    let positive = filters
        .iter()
        .any(|filter| filter.trim_matches('\'') == wanted.trim_matches('\''));
    let negated = filters.iter().any(|filter| {
        filter
            .trim_matches('\'')
            .strip_prefix('!')
            .is_some_and(|negative| negative.starts_with(target))
    });
    positive && !negated
}

/// A generator for whitespace that YAML accepts between words.
fn spacing() -> impl Strategy<Value = String> {
    prop::sample::select(vec![" ".to_owned(), "  ".to_owned(), "\t".to_owned()])
}

/// A generator for Make network options that do not suppress execution.
fn harmless_option() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "-j2".to_owned(),
        "--no-print-directory".to_owned(),
        "-s".to_owned(),
    ])
}

/// A generator for Make options that suppress execution.
fn suppressing_option() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "-n".to_owned(),
        "-q".to_owned(),
        "-t".to_owned(),
        "--dry-run".to_owned(),
        "--dry".to_owned(),
        "--dr".to_owned(),
        "--just-print".to_owned(),
        "--just".to_owned(),
        "--recon".to_owned(),
        "--question".to_owned(),
        "--touch".to_owned(),
        "--tou".to_owned(),
        "-sn".to_owned(),
        "-nq".to_owned(),
        "-kn".to_owned(),
    ])
}

/// A generator for shell `MAKEFLAGS` assignments that suppress execution.
fn suppressing_flags_assignment() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "MAKEFLAGS=-n".to_owned(),
        "MAKEFLAGS=--dry".to_owned(),
        "MAKEFLAGS=--touch".to_owned(),
        "MFLAGS=-t".to_owned(),
    ])
}

proptest! {
    /// A proof file reached through any whitespace or option order still counts.
    #[test]
    fn a_proof_file_survives_whitespace_and_option_order(
        gap in spacing(),
        leading in prop::option::of(harmless_option()),
    ) {
        let prefix = leading.map_or_else(String::new, |option| format!("{option} "));
        let flags = format!("{prefix}--proof-file{gap}{PROOF}");
        let makefile = makefile_with(
            "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
            &flags,
            "@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)",
        );
        let problem = wiring_problem(&Wiring::new(
            &makefile,
            workflow_with("make verus", &WATCHED, &WATCHED),
        ));
        prop_assert!(problem.is_none(), "the proof file was not read: {:?}", problem);
    }

    /// A suppressed `make verus` never counts, whatever the flag cluster.
    #[test]
    fn a_suppressed_make_never_counts(option in suppressing_option(), first in any::<bool>()) {
        let command = if first {
            format!("make {option} verus")
        } else {
            format!("make verus {option}")
        };
        let problem = wiring_problem(&Wiring::new(
            &makefile_with(
                "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
                &format!("--proof-file {PROOF}"),
                "@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)",
            ),
            workflow_with(&command, &WATCHED, &WATCHED),
        ));
        prop_assert!(problem.is_some(), "{command:?} was accepted as a proof run");
    }

    /// A shell `MAKEFLAGS` assignment that suppresses execution also stops
    /// `make verus` from counting.
    #[test]
    fn a_makeflags_assignment_suppresses_the_make(assignment in suppressing_flags_assignment()) {
        let command = format!("{assignment} make verus");
        let problem = wiring_problem(&Wiring::new(
            &makefile_with(
                "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
                &format!("--proof-file {PROOF}"),
                "@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)",
            ),
            workflow_with(&command, &WATCHED, &WATCHED),
        ));
        prop_assert!(problem.is_some(), "{command:?} was accepted as a proof run");
    }

    /// Any shell separator makes the call one command among several, so a
    /// failure that the separator masks cannot count as evidence.
    #[test]
    fn a_separated_make_never_counts(suffix in prop::sample::select(vec![
        "|| true", "&& true", "; true", "| cat", "& true",
        // The same operators with no surrounding whitespace, which a reader
        // that compared whole words would miss.
        "||true", "&&true", ";true", "|cat", "&true",
    ])) {
        let command = format!("make verus {suffix}");
        let problem = wiring_problem(&Wiring::new(
            &makefile_with(
                "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
                &format!("--proof-file {PROOF}"),
                "@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)",
            ),
            workflow_with(&command, &WATCHED, &WATCHED),
        ));
        prop_assert!(problem.is_some(), "{command:?} was accepted as a proof run");
    }

    /// A recipe that stops running `verus run` is rejected however it looks.
    #[test]
    fn a_recipe_without_verus_run_is_rejected(recipe in prop::sample::select(vec![
        "@echo verus run",
        "@echo $(VERUS_FLAGS)",
        "@true",
        "@$(PROVER_TOOLS) --help",
        "@printf 'verus run'",
    ])) {
        let problem = wiring_problem(&Wiring::new(
            &makefile_with(
                "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
                &format!("--proof-file {PROOF}"),
                recipe,
            ),
            workflow_with("make verus", &WATCHED, &WATCHED),
        ));
        prop_assert!(problem.is_some(), "recipe {recipe:?} was accepted");
    }

    /// A trigger covers the proof only when every watched path is present and
    /// unre-excluded, matching the reference model exactly.
    #[test]
    fn path_coverage_agrees_with_the_reference_model(
        extra in prop::collection::vec(
            prop::sample::select(vec![
                "'!verus/**'",
                "'!verus/smoke/**'",
                "'!Makefile'",
                "'!tools/verus/**'",
                "'src/**'",
            ]),
            0..3,
        ),
        drop in prop::option::of(0usize..WATCHED.len()),
    ) {
        let mut pull: Vec<&str> = WATCHED.to_vec();
        if let Some(index) = drop {
            pull.retain(|path| Some(*path) != WATCHED.get(index).copied());
        }
        pull.extend(extra.iter().copied());
        let push = pull.clone();
        let verdict = wiring_problem(&Wiring::new(
            &makefile_with(
                "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
                &format!("--proof-file {PROOF}"),
                "@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)",
            ),
            workflow_with("make verus", &pull, &push),
        ));
        let covered = WATCHED.iter().all(|wanted| model_covers(&pull, wanted));
        prop_assert_eq!(verdict.is_none(), covered, "filters: {:?}", pull);
    }

    /// A proof target pulled into a gate is rejected through a prerequisite or
    /// a recipe line, whichever spelling carries it.
    #[test]
    fn a_gated_proof_is_always_rejected(
        gate in prop::sample::select(vec!["all", "lint", "test"]),
        as_prerequisite in any::<bool>(),
    ) {
        let without_all = makefile_with(
            "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
            &format!("--proof-file {PROOF}"),
            "@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)",
        )
        .replace("all: check-fmt lint test\n", "");
        let gated = if as_prerequisite {
            format!("{without_all}{gate}: verus\n\tcargo clippy\n")
        } else {
            format!("{without_all}{gate}:\n\tcargo clippy\n\tmake verus\n")
        };
        let problem = gate_problem(&Makefile::new(&gated));
        prop_assert!(problem.is_some(), "gate {gate:?} accepted a proof");
    }
}
