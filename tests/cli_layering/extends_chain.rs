//! Inheritance-chain layering tests.
//!
//! These cases pin the v0.12.0 `extends` contract at the application
//! boundary: a valid chain merges ancestor values, and a chain deeper than the
//! documented 64-file limit fails with the depth diagnostic.

use std::io::Write as _;

use cap_std::{
    ambient_authority,
    fs_utf8::{Dir, camino::Utf8Path},
};
use eyre::{Result, WrapErr as _, ensure};
use rstest::rstest;
use spycatcher_harness::config;

use super::support::load_from_base;

/// Opens the fixture directory as a capability.
fn open_fixture_dir(base: &std::path::Path) -> Result<Dir> {
    let path = Utf8Path::from_path(base).ok_or_else(|| eyre::eyre!("fixture path is not UTF-8"))?;
    Dir::open_ambient_dir(path, ambient_authority()).wrap_err("open fixture directory")
}

/// Writes one fixture file into the capability directory.
fn write_fixture(directory: &Dir, name: &str, contents: &str) -> Result<()> {
    let mut file = directory.create(name).wrap_err("create fixture file")?;
    file.write_all(contents.as_bytes())
        .wrap_err("write fixture file")
}

/// Writes a chain of exactly `files` configuration files.
///
/// The discovered file starts the chain, each `chain-N.toml` extends the next,
/// and the final file has no `extends` key.
fn write_chain(directory: &Dir, files: usize) -> Result<()> {
    ensure!(files >= 1, "a chain must contain at least one file");
    if files == 1 {
        return write_fixture(directory, ".spycatcher_harness.toml", "");
    }

    write_fixture(
        directory,
        ".spycatcher_harness.toml",
        "extends = \"chain-0.toml\"\n",
    )?;
    for index in 0..files - 1 {
        let contents = if index + 1 == files - 1 {
            String::new()
        } else {
            format!("extends = \"chain-{}.toml\"\n", index + 1)
        };
        write_fixture(directory, &format!("chain-{index}.toml"), &contents)?;
    }
    Ok(())
}

/// Proves a valid `extends` chain supplies ancestor values.
#[rstest]
fn valid_extends_chain_merges_ancestor_values() -> Result<()> {
    let temp_dir = tempfile::tempdir().wrap_err("create fixture directory")?;
    let directory = open_fixture_dir(temp_dir.path())?;
    write_fixture(
        &directory,
        ".spycatcher_harness.toml",
        "extends = \"parent.toml\"\n",
    )?;
    write_fixture(
        &directory,
        "parent.toml",
        "[cmds.replay]\ncassette_name = \"from_parent\"\n",
    )?;

    let loaded = load_from_base(&["spycatcher-harness", "replay"], temp_dir.path(), &[])?;

    ensure!(
        loaded.cassette_name == "from_parent",
        "the parent chain should supply the cassette name, got {:?}",
        loaded.cassette_name
    );
    ensure!(
        loaded.mode == config::Mode::Replay,
        "the selected command should remain replay"
    );
    Ok(())
}

/// Proves the 64-file inheritance limit is inclusive.
#[rstest]
#[case(64, true)]
#[case(65, false)]
fn extends_chain_respects_the_depth_limit(
    #[case] files: usize,
    #[case] should_load: bool,
) -> Result<()> {
    let temp_dir = tempfile::tempdir().wrap_err("create fixture directory")?;
    let directory = open_fixture_dir(temp_dir.path())?;
    write_chain(&directory, files)?;

    let result = load_from_base(&["spycatcher-harness", "replay"], temp_dir.path(), &[]);
    if should_load {
        result.wrap_err("a chain at the limit should load")?;
    } else {
        let Err(error) = result else {
            eyre::bail!("a chain beyond the limit should fail");
        };
        ensure!(
            error
                .to_string()
                .contains("extends chain exceeds the maximum depth"),
            "error should report the depth limit: {error}"
        );
    }
    Ok(())
}
