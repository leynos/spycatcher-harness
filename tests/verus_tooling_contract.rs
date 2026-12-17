//! Contract tests for the pinned Verus proof tooling.
//!
//! The proof workflow is only reproducible if its pins are present, well
//! formed, and checked. These tests fail early when a pin is empty, when the
//! checksum file does not cover the configured archive, or when a Make target
//! starts downloading a prover itself instead of delegating to the pinned
//! runner.

use std::{fs, path::Path};

/// Path to the Verus version pin.
const VERSION_FILE: &str = "tools/verus/VERSION";
/// Path to the Verus archive checksums.
const CHECKSUMS_FILE: &str = "tools/verus/SHA256SUMS";
/// Path to the `rust-prover-tools` revision pin.
const PROVER_TOOLS_REF: &str = "tools/rust-prover-tools/REF";
/// Make targets that must delegate through the pinned runner.
const PROVER_TARGETS: [&str; 4] = ["verus-install", "verus", "verus-selftest", "verus-mutation"];

#[test]
fn verus_version_pin_is_present_and_non_empty() {
    let version = read(VERSION_FILE);

    assert!(
        !version.trim().is_empty(),
        "{VERSION_FILE} must name a Verus release",
    );
    assert!(
        !version.trim().contains(char::is_whitespace),
        "{VERSION_FILE} must hold exactly one release name, got {version:?}",
    );
}

#[test]
fn checksum_file_covers_the_configured_archive() {
    let version = read(VERSION_FILE);
    let checksums = read(CHECKSUMS_FILE);
    let expected_name = format!("verus-{}-x86-linux.zip", version.trim());

    assert!(
        checksums.contains(&expected_name),
        "{CHECKSUMS_FILE} must carry a row for {expected_name}",
    );
    let row = checksums
        .lines()
        .find(|line| line.contains(&expected_name))
        .expect("the checksum row must exist to parse it");
    let digest = row.split_whitespace().next().unwrap_or_default();
    assert_eq!(
        digest.len(),
        64,
        "the checksum for {expected_name} must be a SHA-256 hex digest, got {digest:?}",
    );
    assert!(
        digest
            .chars()
            .all(|character| character.is_ascii_hexdigit()),
        "the checksum for {expected_name} must be hexadecimal, got {digest:?}",
    );
}

#[test]
fn prover_tools_ref_is_a_full_commit_hash() {
    let reference = read(PROVER_TOOLS_REF);

    assert_eq!(
        reference.trim().len(),
        40,
        "{PROVER_TOOLS_REF} must pin a full 40-hex commit, got {reference:?}",
    );
    assert!(
        reference
            .trim()
            .chars()
            .all(|character| character.is_ascii_hexdigit()),
        "{PROVER_TOOLS_REF} must be hexadecimal, got {reference:?}",
    );
}

#[test]
fn proof_targets_delegate_to_the_pinned_runner() {
    let makefile = read("Makefile");
    let recipes = recipes_for(&makefile);

    for target in PROVER_TARGETS {
        let recipe = recipes
            .get(target)
            .unwrap_or_else(|| panic!("Makefile must define a {target} target"));
        for forbidden in ["curl", "unzip", "sha256sum", "rustup toolchain install"] {
            assert!(
                !recipe.contains(forbidden),
                "{target} must not run {forbidden:?} itself; it delegates to $(PROVER_TOOLS)",
            );
        }
    }
    for target in ["verus", "verus-selftest"] {
        let recipe = recipes
            .get(target)
            .unwrap_or_else(|| panic!("Makefile must define a {target} target"));
        assert!(
            recipe.contains("VERUS_RUN") || recipe.contains("PROVER_TOOLS"),
            "{target} must run through the pinned Verus runner",
        );
    }
}

#[test]
fn verus_is_not_part_of_the_fast_local_gate() {
    let makefile = read("Makefile");
    let all_line = makefile
        .lines()
        .find(|line| line.starts_with("all:"))
        .expect("the Makefile must define the comprehensive `all` target");
    for target in [
        "verus",
        "verus-selftest",
        "verus-mutation",
        "test-sse-clients",
    ] {
        assert!(
            !all_line.split_once(':').is_some_and(|(_, prerequisites)| {
                prerequisites.split_whitespace().any(|name| name == target)
            }),
            "{target} must stay out of `all`; it needs a separate toolchain or network",
        );
    }
}

/// Reads a repository file, failing the test with its path when missing.
fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {relative}: {error}"))
}

/// Maps each Make target name to its recipe body (tab-indented lines).
fn recipes_for(makefile: &str) -> std::collections::BTreeMap<String, String> {
    let mut recipes: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    let mut current: Option<String> = None;
    for line in makefile.lines() {
        if let Some(body) = line.strip_prefix('\t') {
            if let Some(target) = &current {
                let entry: &mut String = recipes.entry(target.clone()).or_default();
                entry.push_str(body);
                entry.push('\n');
            }
            continue;
        }
        current = line
            .split_once(':')
            .filter(|(name, _)| !name.contains('=') && !name.is_empty())
            .map(|(name, _)| name.trim().to_owned());
    }
    recipes
}
