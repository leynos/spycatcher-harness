//! Contract tests for the pinned Verus proof tooling.
//!
//! The proof workflow is only reproducible if its pins are present, well
//! formed, and checked. These tests fail early when a pin is empty, when the
//! checksum file does not cover the configured archive, or when a Make target
//! starts downloading a prover itself instead of delegating to the pinned
//! runner.

use cap_std::{ambient_authority, fs::Dir};

/// Path to the Verus version pin.
const VERSION_FILE: &str = "tools/verus/VERSION";
/// Path to the Verus archive checksums.
const CHECKSUMS_FILE: &str = "tools/verus/SHA256SUMS";
/// Path to the `rust-prover-tools` revision pin.
const PROVER_TOOLS_REF: &str = "tools/rust-prover-tools/REF";
/// Make targets that must delegate through the pinned runner.
const PROVER_TARGETS: [&str; 4] = ["verus-install", "verus", "verus-selftest", "verus-mutation"];

/// The result of a read, which the tests propagate with `?`.
type Read<T> = Result<T, Box<dyn std::error::Error>>;

/// The text of a pinned tool file, as read from disk.
struct Pin(String);

impl Pin {
    /// Returns the file's text without surrounding whitespace.
    fn trimmed(&self) -> &str { self.0.trim() }
}

/// The text of the Makefile under test.
struct Makefile(String);

#[test]
fn verus_version_pin_is_present_and_non_empty() {
    let version = Pin(read(VERSION_FILE).expect("read the Verus version pin"));
    assert_eq!(
        version_pin_problem(&version),
        None,
        "{VERSION_FILE} must name exactly one Verus release",
    );
}

/// Names what is wrong with the version pin, or `None` when it is valid.
fn version_pin_problem(version: &Pin) -> Option<String> {
    if version.trimmed().is_empty() {
        return Some(format!("{VERSION_FILE} is empty"));
    }
    if version.trimmed().contains(char::is_whitespace) {
        return Some(format!(
            "{VERSION_FILE} holds more than one name: {:?}",
            version.trimmed()
        ));
    }
    None
}

#[test]
fn checksum_file_covers_the_configured_archive() {
    let version = Pin(read(VERSION_FILE).expect("read the Verus version pin"));
    let checksums = Pin(read(CHECKSUMS_FILE).expect("read the checksum file"));
    assert_eq!(
        checksum_problem(&version, &checksums),
        None,
        "{CHECKSUMS_FILE} must carry a well-formed row for the configured archive",
    );
}

#[test]
fn checksum_row_must_name_the_archive_exactly() {
    let version = Pin("0.2026.12.13.c2ee748".to_owned());
    let digest = "a".repeat(64);
    let stale = Pin(format!(
        "{digest}  verus-0.2026.12.13.c2ee748-x86-linux.zip.old\n"
    ));

    assert_eq!(
        checksum_problem(&version, &stale),
        Some("no checksum row for verus-0.2026.12.13.c2ee748-x86-linux.zip".to_owned()),
        "a longer file name that contains the archive name must not match",
    );
}

/// Names what is wrong with the checksum file, or `None` when it is valid.
///
/// A `sha256sum` row is a digest and a file name. The name field must equal the
/// archive name exactly: a substring search would accept a row for a different
/// archive whose name merely contains this one, such as a `.zip.old` leftover,
/// and the installer would then check the wrong digest.
fn checksum_problem(version: &Pin, checksums: &Pin) -> Option<String> {
    let expected_name = format!("verus-{}-x86-linux.zip", version.trimmed());
    let Some(digest) = checksum_row(&checksums.0, &expected_name) else {
        return Some(format!("no checksum row for {expected_name}"));
    };
    if digest.len() != 64 {
        return Some(format!(
            "{expected_name} digest is not 64 characters: {digest:?}"
        ));
    }
    if !digest
        .chars()
        .all(|character| character.is_ascii_hexdigit())
    {
        return Some(format!(
            "{expected_name} digest is not hexadecimal: {digest:?}"
        ));
    }
    None
}

/// Returns the digest of the row whose file name equals `expected_name`.
///
/// `sha256sum` writes two spaces before a text-mode name and `*` before a
/// binary-mode one; both spellings name the same file, so the marker is
/// stripped before the comparison.
fn checksum_row<'a>(checksums: &'a str, expected_name: &str) -> Option<&'a str> {
    checksums.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        let digest = fields.next()?;
        let field = fields.next()?;
        let name = field.strip_prefix('*').unwrap_or(field);
        (name == expected_name).then_some(digest)
    })
}

#[test]
fn prover_tools_ref_is_a_full_commit_hash() {
    let reference = Pin(read(PROVER_TOOLS_REF).expect("read the runner pin"));
    assert_eq!(
        prover_ref_problem(&reference),
        None,
        "{PROVER_TOOLS_REF} must pin a full 40-hex commit",
    );
}

/// Names what is wrong with the runner pin, or `None` when it is valid.
fn prover_ref_problem(reference: &Pin) -> Option<String> {
    let trimmed = reference.trimmed();
    if trimmed.len() != 40 {
        return Some(format!(
            "{PROVER_TOOLS_REF} is not 40 characters: {trimmed:?}"
        ));
    }
    if !trimmed
        .chars()
        .all(|character| character.is_ascii_hexdigit())
    {
        return Some(format!(
            "{PROVER_TOOLS_REF} is not hexadecimal: {trimmed:?}"
        ));
    }
    None
}

#[test]
fn proof_targets_delegate_to_the_pinned_runner() {
    let makefile = Makefile(read("Makefile").expect("read the Makefile"));
    assert_eq!(
        proof_target_problem(&makefile),
        None,
        "each proof target must delegate to the pinned runner",
    );
}

/// Commands a proof target must never run itself; it delegates to the runner.
const FORBIDDEN_RECIPE_COMMANDS: [&str; 4] =
    ["curl", "unzip", "sha256sum", "rustup toolchain install"];

/// Targets that must name the pinned runner.
const DELEGATING_TARGETS: [&str; 3] = ["verus", "verus-selftest", "verus-mutation"];

/// Recipe variables that name the pinned runner.
///
/// `verus-mutation` passes `PROVER_RUN` (the runner without path flags) to its
/// gate, which appends `--repo-root` and `--proof-file` itself.
const RUNNER_VARIABLES: [&str; 3] = ["VERUS_RUN", "PROVER_RUN", "PROVER_TOOLS"];

/// Names the first proof target that runs its own download, if any.
fn proof_target_problem(makefile: &Makefile) -> Option<String> {
    let recipes = recipes_for(&makefile.0);
    let download_problem = PROVER_TARGETS
        .iter()
        .find_map(|target| forbidden_command_problem(&recipes, target));
    download_problem.or_else(|| {
        DELEGATING_TARGETS
            .iter()
            .find_map(|target| delegation_problem(&recipes, target))
    })
}

/// Names a command `target` runs itself, or a missing target.
fn forbidden_command_problem(
    recipes: &std::collections::BTreeMap<String, String>,
    target: &str,
) -> Option<String> {
    let Some(recipe) = recipes.get(target) else {
        return Some(format!("Makefile has no {target} target"));
    };
    FORBIDDEN_RECIPE_COMMANDS
        .iter()
        .find(|command| recipe.contains(**command))
        .map(|command| format!("{target} runs {command:?} itself"))
}

/// Names how `target` fails to delegate to the pinned runner, if it does.
fn delegation_problem(
    recipes: &std::collections::BTreeMap<String, String>,
    target: &str,
) -> Option<String> {
    let Some(recipe) = recipes.get(target) else {
        return Some(format!("Makefile has no {target} target"));
    };
    if RUNNER_VARIABLES
        .iter()
        .any(|variable| recipe.contains(variable))
    {
        None
    } else {
        Some(format!("{target} does not run through the pinned runner"))
    }
}

#[test]
fn verus_is_not_part_of_the_fast_local_gate() {
    let makefile = Makefile(read("Makefile").expect("read the Makefile"));
    assert_eq!(
        gate_separation_problem(&makefile),
        None,
        "the proof and client targets must stay out of `all`",
    );
}

#[test]
fn the_proof_targets_do_not_take_over_the_default_goal() {
    let makefile = Makefile(read("Makefile").expect("read the Makefile"));
    assert_eq!(
        default_goal_problem(&makefile),
        None,
        "a bare `make` must not install proof tooling",
    );
}

/// Names the target a bare `make` would run, if it is not the intended one.
///
/// The proof targets sit above the rest of the file so their install
/// instructions stay beside the pins they describe. Without an explicit
/// default, GNU Make would take the first target, so `make` with no arguments
/// would download and install the verifier.
fn default_goal_problem(makefile: &Makefile) -> Option<String> {
    const INTENDED: &str = ".DEFAULT_GOAL := test-workflow-contracts";
    if makefile.0.lines().any(|line| line.trim() == INTENDED) {
        return None;
    }
    Some(format!("Makefile does not set `{INTENDED}`"))
}

/// Names a proof or client target that `all` would run, if any.
fn gate_separation_problem(makefile: &Makefile) -> Option<String> {
    let all_line = makefile.0.lines().find(|line| line.starts_with("all:"))?;
    for target in [
        "verus",
        "verus-selftest",
        "verus-mutation",
        "test-sse-clients",
    ] {
        let is_prerequisite = all_line.split_once(':').is_some_and(|(_, prerequisites)| {
            prerequisites.split_whitespace().any(|name| name == target)
        });
        if is_prerequisite {
            return Some(format!("`all` runs {target}"));
        }
    }
    None
}

/// Reads a repository file through a capability rooted at the crate manifest
/// directory, as the repository's other contract tests do.
fn read(relative: &str) -> Read<String> {
    let root = Dir::open_ambient_dir(env!("CARGO_MANIFEST_DIR"), ambient_authority())?;
    Ok(root.read_to_string(relative)?)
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
