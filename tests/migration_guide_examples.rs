//! Tests for the tested examples in the v0.2.0 migration guide.
//!
//! The guide's shell and TOML examples are the text users copy. The support
//! loader requires every fence to carry a unique `tested-example` marker and
//! returns the published bodies; these tests then run those bodies through the
//! application's explicit-source loader, so the guide cannot drift from the
//! behaviour it documents.

use std::{collections::BTreeMap, io::Write as _, path::Path, sync::Arc};

use cap_std::{
    ambient_authority,
    fs_utf8::{Dir, camino::Utf8Path},
};
use eyre::{Result, WrapErr as _, bail, ensure};
use ortho_config::{
    MapEnv,
    NoOpLocalizer,
    SharedEnvSource,
    SharedScanEnvSource,
    SubcommandFileContext,
};
use rstest::rstest;
use spycatcher_harness::{
    HarnessConfig,
    cli::{CliConfigError, load_subcommand_config_from_iter_with_sources},
    config,
};
use url::Url;

#[path = "migration_guide/support.rs"]
mod support;

use support::{MarkedExample, apply_shell_environment, load_examples, shell_environment};

/// Guide under test, relative to the crate manifest directory.
const GUIDE: &str = "docs/v0-2-0-migration-guide.md";

/// One environment as name-value pairs.
type Environment = Vec<(String, String)>;

/// The conflicting environment and the same environment after one repair.
struct RepairedEnvironment {
    /// Environment described by the scalar-parent example.
    conflict: Environment,
    /// Environment after applying the corrective example.
    corrected: Environment,
}

/// Proves every fence is marked, unique, and in a supported language.
#[test]
fn guide_examples_are_marked_and_unique() -> Result<()> {
    let examples = load_examples(GUIDE)?;
    let identifiers: Vec<&str> = examples.keys().map(String::as_str).collect();
    ensure!(
        identifiers
            == [
                "migration-chain-before-parent",
                "migration-chain-before-root",
                "migration-chain-before-shared",
                "migration-chain-parent",
                "migration-chain-root",
                "migration-inline-object",
                "migration-nested-leaves",
                "migration-scalar-parent",
            ],
        "unexpected tested-example identifiers: {identifiers:?}"
    );
    for (identifier, marked) in &examples {
        ensure!(
            !marked.body.trim().is_empty(),
            "tested example `{identifier}` is empty"
        );
        ensure!(
            matches!(marked.language.as_str(), "sh" | "toml"),
            "tested example `{identifier}` has unexpected language `{}`",
            marked.language
        );
    }
    Ok(())
}

/// Proves the scalar-parent example fails with the documented conflict.
#[test]
fn scalar_parent_example_fails_with_a_conflict() -> Result<()> {
    let vars = shell_vars("migration-scalar-parent")?;
    ensure!(
        vars.iter().any(
            |(key, value)| key == "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM"
                && value == "not-an-object"
        ),
        "the scalar-parent example should set the scalar parent"
    );

    let result = load_record(&vars)?;
    let Err(CliConfigError::Merge {
        subcommand,
        message,
    }) = result
    else {
        bail!("the scalar-parent example should fail with a merge conflict");
    };
    ensure!(
        subcommand == "record",
        "the conflict should name the record subcommand"
    );
    ensure!(
        message.contains("upstream"),
        "the conflict should name the parent path: {message}"
    );
    Ok(())
}

/// One repaired-environment example and the key it must remove.
struct RepairedExampleCase {
    /// Identifier of the marked example to load.
    identifier: &'static str,
    /// Environment key that the repair removes.
    replaced_key: &'static str,
    /// Failure message when the key is still present.
    expectation: &'static str,
}

/// Proves each repaired example loads the documented upstream URL.
#[rstest]
#[case::nested_leaves(RepairedExampleCase {
    identifier: "migration-nested-leaves",
    replaced_key: "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM",
    expectation: "the nested-leaves example should remove the scalar parent",
})]
#[case::inline_object(RepairedExampleCase {
    identifier: "migration-inline-object",
    replaced_key: "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL",
    expectation: "the inline-object example should replace the nested leaf",
})]
fn repaired_environment_example_loads(#[case] case: RepairedExampleCase) -> Result<()> {
    let RepairedExampleCase {
        identifier,
        replaced_key,
        expectation,
    } = case;
    let repaired = repaired_vars(identifier)?;
    ensure!(
        repaired.conflict.iter().any(|(key, _)| key == replaced_key),
        "the conflicting environment should start with `{replaced_key}`"
    );
    ensure!(
        !repaired
            .corrected
            .iter()
            .any(|(key, _)| key == replaced_key),
        "{expectation}"
    );

    let loaded = load_record(&repaired.corrected)??;
    ensure!(
        loaded.mode == config::Mode::Record,
        "the example selects record"
    );
    let upstream = loaded
        .upstream
        .ok_or_else(|| eyre::eyre!("`{identifier}` should configure upstream"))?;
    ensure!(
        upstream.base_url == Url::parse("https://api.example.com")?,
        "`{identifier}` should load its documented base URL: {}",
        upstream.base_url
    );
    Ok(())
}

/// Proves the before and after chains load the same ancestor value.
#[test]
fn chain_examples_preserve_values_before_and_after_collapse() -> Result<()> {
    let examples = load_examples(GUIDE)?;
    let before = load_chain(
        &examples,
        &[
            ("migration-chain-before-root", ".spycatcher_harness.toml"),
            ("migration-chain-before-parent", "team/defaults.toml"),
            ("migration-chain-before-shared", "team/shared.toml"),
        ],
    )?;
    let after = load_chain(
        &examples,
        &[
            ("migration-chain-root", ".spycatcher_harness.toml"),
            ("migration-chain-parent", "team/defaults.toml"),
        ],
    )?;

    for (label, loaded) in [("before", &before), ("after", &after)] {
        ensure!(
            loaded.mode == config::Mode::Replay,
            "the {label} chain selects replay"
        );
        ensure!(
            loaded.cassette_name == "from_shared_defaults",
            "the {label} chain should supply the cassette name, got {:?}",
            loaded.cassette_name
        );
    }
    Ok(())
}

/// Writes one marked chain into a fixture directory and loads it.
fn load_chain(
    examples: &BTreeMap<String, MarkedExample>,
    files: &[(&str, &str)],
) -> Result<HarnessConfig> {
    let temp_dir = tempfile::tempdir().wrap_err("create fixture directory")?;
    let utf8_path = Utf8Path::from_path(temp_dir.path())
        .ok_or_else(|| eyre::eyre!("fixture path is not UTF-8"))?;
    let root =
        Dir::open_ambient_dir(utf8_path, ambient_authority()).wrap_err("open fixture directory")?;
    root.create_dir("team").wrap_err("create team directory")?;
    for (identifier, name) in files {
        write_example(&root, name, example(examples, identifier)?)?;
    }
    Ok(load_with_base(
        &["spycatcher-harness", "replay"],
        temp_dir.path(),
        &[],
    )?)
}

/// Returns the environment described by one marked shell example.
fn shell_vars(identifier: &str) -> Result<Environment> {
    let examples = load_examples(GUIDE)?;
    let marked = example(&examples, identifier)?;
    shell_environment(marked)
}

/// Applies one corrective example to the conflicting environment.
fn repaired_vars(identifier: &str) -> Result<RepairedEnvironment> {
    let examples = load_examples(GUIDE)?;
    let conflict = shell_environment(example(&examples, "migration-scalar-parent")?)?;
    let correction = example(&examples, identifier)?;
    let mut environment: BTreeMap<String, String> = conflict.iter().cloned().collect();
    apply_shell_environment(correction, &mut environment)?;
    Ok(RepairedEnvironment {
        conflict,
        corrected: environment.into_iter().collect(),
    })
}

/// Runs the marked example's environment through the record loader.
///
/// The inner result keeps the typed configuration error so the conflict test
/// can assert the `CliConfigError::Merge` variant.
fn load_record(vars: &[(String, String)]) -> Result<Result<HarnessConfig, CliConfigError>> {
    let temp_dir = tempfile::tempdir().wrap_err("create fixture directory")?;
    Ok(load_with_base(
        &["spycatcher-harness", "record"],
        temp_dir.path(),
        vars,
    ))
}

/// Returns one marked example by identifier.
fn example<'a>(
    examples: &'a BTreeMap<String, MarkedExample>,
    identifier: &str,
) -> Result<&'a MarkedExample> {
    examples
        .get(identifier)
        .ok_or_else(|| eyre::eyre!("missing tested example `{identifier}`"))
}

/// Writes one marked example into the fixture directory.
fn write_example(directory: &Dir, name: &str, example: &MarkedExample) -> Result<()> {
    let mut file = directory
        .create(name)
        .wrap_err_with(|| format!("create {name}"))?;
    file.write_all(example.body.as_bytes())
        .wrap_err_with(|| format!("write {name}"))
}

/// Runs the application loader with a closed environment over `base`.
fn load_with_base(
    argv: &[&str],
    base: &Path,
    vars: &[(String, String)],
) -> Result<HarnessConfig, CliConfigError> {
    let xdg_base = base.to_string_lossy().to_string();
    let source = Arc::new(
        vars.iter().fold(
            MapEnv::new()
                .with_var("XDG_CONFIG_HOME", xdg_base.clone())
                .with_var("XDG_CONFIG_DIRS", xdg_base),
            |environment, (key, value)| environment.with_var(key.as_str(), value.as_str()),
        ),
    );
    let discovery: SharedEnvSource = source.clone();
    let merge: SharedScanEnvSource = source;
    let files = SubcommandFileContext::new(base, discovery.as_ref());
    let localizer = NoOpLocalizer::new();
    load_subcommand_config_from_iter_with_sources(argv, &localizer, files, merge)
}
