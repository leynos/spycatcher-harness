//! The negative path-filter fixture table for the wiring contract.
//!
//! A trigger's `paths:` list decides whether a change re-runs the proof, so
//! these cases remove a watched path or remove it again with a later negation.
//! Each runs through the same validator the real files use.

use rstest::rstest;

use super::{
    super::{Wiring, wiring_problem},
    good::{GOOD_MAKEFILE, GOOD_WORKFLOW},
};

/// Replaces the anchored end of a trigger's filter list so a case can append a
/// negative entry to that trigger only.
fn with_negative(anchor: &str, entry: &str) -> String {
    let replacement = format!("      - '.github/workflows/proofs.yml'\n      - {entry}\n{anchor}");
    GOOD_WORKFLOW.replace(
        &format!("      - '.github/workflows/proofs.yml'\n{anchor}"),
        &replacement,
    )
}

#[rstest]
#[case::pull_request_path_filter_dropped(
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replacen("      - 'verus/**'\n", "", 1),
    "`pull_request` path filters omit 'verus/**'"
)]
#[case::bare_directory_does_not_cover_its_tree(
    // GitHub matches a bare directory name as an exact path, not a directory,
    // so it does not cover the `verus/**` tree.
    GOOD_MAKEFILE.to_owned(),
    GOOD_WORKFLOW.replacen("      - 'verus/**'\n", "      - 'verus'\n", 1),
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
#[case::escaped_pull_request_negation(
    GOOD_MAKEFILE.to_owned(),
    with_negative("  push:", r#""\x21tools/**""#),
    "`pull_request` path filters contain unsupported YAML escapes"
)]
#[case::escaped_push_negation(
    GOOD_MAKEFILE.to_owned(),
    with_negative("  workflow_dispatch:", r#""\u0021tools/**""#),
    "`push` path filters contain unsupported YAML escapes"
)]
#[case::negative_filter_excludes_the_proof(
    // Every positive entry is present, but the later exclusion overrides them.
    GOOD_MAKEFILE.to_owned(),
    with_negative("  push:", "'!verus/**'"),
    "path filters exclude 'verus/**'"
)]
#[case::negative_subpath_filter_excludes_the_proof(
    // The watched directory is still listed, but a negation removes the proof
    // file inside it, so a change to the proof does not re-run.
    GOOD_MAKEFILE.to_owned(),
    with_negative("  push:", "'!verus/smoke/**'"),
    "path filters exclude 'verus/**'"
)]
#[case::negative_ancestor_tools_filter(
    GOOD_MAKEFILE.to_owned(),
    with_negative("  push:", "'!tools/**'"),
    "path filters exclude 'tools/verus/**'"
)]
#[case::negative_ancestor_github_filter(
    GOOD_MAKEFILE.to_owned(),
    with_negative("  push:", "'!.github/**'"),
    "path filters exclude '.github/workflows/proofs.yml'"
)]
#[case::negative_everything_filter(
    GOOD_MAKEFILE.to_owned(),
    with_negative("  push:", "'!**'"),
    "path filters exclude 'verus/**'"
)]
#[case::negative_glob_segment_filter(
    GOOD_MAKEFILE.to_owned(),
    with_negative("  push:", "'!tools/verus*'"),
    "path filters exclude 'tools/verus/**'"
)]
fn the_validator_rejects_bad_path_filters(
    #[case] makefile: String,
    #[case] workflow: String,
    #[case] problem: &str,
) {
    let found = wiring_problem(&Wiring::new(&makefile, workflow))
        .expect("the validator accepted broken wiring");
    assert!(found.contains(problem), "expected {problem:?} in {found:?}");
}

/// Double quotes are valid YAML around a filter entry too, so a negated entry
/// quoted with `"` must be read exactly as one quoted with `'`.
#[rstest]
#[case::pull_request("  push:", "pull_request", r#""!tools/**""#, "tools/verus/**")]
#[case::pull_request_github(
    "  push:",
    "pull_request",
    r#""!.github/**""#,
    ".github/workflows/proofs.yml"
)]
#[case::pull_request_all("  push:", "pull_request", r#""!**""#, "verus/**")]
#[case::push("  workflow_dispatch:", "push", r#""!tools/**""#, "tools/verus/**")]
#[case::push_github(
    "  workflow_dispatch:",
    "push",
    r#""!.github/**""#,
    ".github/workflows/proofs.yml"
)]
#[case::push_all("  workflow_dispatch:", "push", r#""!**""#, "verus/**")]
fn the_validator_rejects_double_quoted_negations(
    #[case] anchor: &str,
    #[case] trigger: &str,
    #[case] entry: &str,
    #[case] watched: &str,
) {
    let workflow = with_negative(anchor, entry);
    let expected = format!("`{trigger}` path filters exclude '{watched}'");
    let problem = wiring_problem(&Wiring::new(GOOD_MAKEFILE, workflow))
        .expect("the validator accepted a double-quoted negation");
    assert!(
        problem.contains(&expected),
        "expected {expected:?} in {problem:?}"
    );
}
