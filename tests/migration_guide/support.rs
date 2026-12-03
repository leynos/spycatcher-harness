//! Loader and parsers for tested examples in documentation guides.
//!
//! The documentation style guide requires every fenced example in a
//! user-facing document to carry a stable `tested-example` identifier and to be
//! exercised by the test suite. [`load_examples`] reads the published Markdown
//! and fails on an unmarked fence, a missing or duplicate identifier, or an
//! unterminated fence. [`shell_environment`] turns a marked shell example into
//! the environment it describes, so tests can run the shipped text through the
//! application loader instead of a copied fixture.

use std::collections::BTreeMap;

use cap_std::{ambient_authority, fs::Dir};
use eyre::{Result, WrapErr as _, bail, ensure};

/// One fenced example with its language and published body.
pub struct MarkedExample {
    /// Fence language, such as `sh` or `toml`.
    pub language: String,
    /// Lines between the fences, each terminated by a newline.
    pub body: String,
}

/// Loads every tested example under `path`, keyed by identifier.
///
/// `path` is relative to the crate manifest directory. For example,
/// `load_examples("docs/v0-2-0-migration-guide.md")` returns the guide's eight
/// examples or an error naming the offending line.
pub fn load_examples(path: &str) -> Result<BTreeMap<String, MarkedExample>> {
    let root = Dir::open_ambient_dir(env!("CARGO_MANIFEST_DIR"), ambient_authority())
        .wrap_err("open crate manifest directory")?;
    let text = root
        .read_to_string(path)
        .wrap_err_with(|| format!("read tested examples from {path}"))?;
    parse_examples(&text).wrap_err_with(|| format!("parse tested examples from {path}"))
}

/// Parses marked fenced examples out of `text`.
fn parse_examples(text: &str) -> Result<BTreeMap<String, MarkedExample>> {
    let mut examples = BTreeMap::new();
    let mut lines = text.lines().enumerate();
    while let Some((number, line)) = lines.next() {
        let trimmed = line.trim();
        let Some(identifier) = marker_identifier(trimmed)? else {
            ensure!(
                !trimmed.starts_with("```"),
                "unmarked fenced example at line {}",
                number + 1
            );
            continue;
        };
        let (fence_number, fence) = lines
            .next()
            .ok_or_else(|| eyre::eyre!("tested example `{identifier}` has no fence"))?;
        let language = fence_language(fence.trim()).ok_or_else(|| {
            eyre::eyre!(
                "tested example `{identifier}` must be followed immediately by a fence at line {}",
                fence_number + 1
            )
        })?;
        let mut body = String::new();
        let mut is_closed = false;
        for (_, body_line) in lines.by_ref() {
            if body_line.trim() == "```" {
                is_closed = true;
                break;
            }
            body.push_str(body_line);
            body.push('\n');
        }
        ensure!(is_closed, "tested example `{identifier}` is unterminated");
        ensure!(
            !examples.contains_key(identifier),
            "duplicate tested-example identifier `{identifier}`"
        );
        examples.insert(identifier.to_owned(), MarkedExample { language, body });
    }
    Ok(examples)
}

/// Returns the identifier from one `tested-example` marker line.
fn marker_identifier(line: &str) -> Result<Option<&str>> {
    let Some(rest) = line.strip_prefix("<!-- tested-example:") else {
        return Ok(None);
    };
    let identifier = rest
        .strip_suffix("-->")
        .ok_or_else(|| eyre::eyre!("malformed tested-example marker: {line}"))?
        .trim();
    ensure!(
        !identifier.is_empty(),
        "tested-example marker has an empty identifier"
    );
    ensure!(
        identifier
            .chars()
            .all(|character| character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-'),
        "tested-example identifier `{identifier}` must be lower-case ASCII with dashes"
    );
    Ok(Some(identifier))
}

/// Returns the language of a fence opener, or `None` when `line` is not one.
fn fence_language(line: &str) -> Option<String> {
    let language = line.strip_prefix("```")?.trim();
    if language.is_empty() {
        None
    } else {
        Some(language.to_owned())
    }
}

/// Parses a marked shell example into the environment it describes.
///
/// Supports the two statements the guide uses: `unset NAME` and
/// `export NAME=VALUE` with a single-quoted, double-quoted, or bare value.
/// For example, an example containing
/// `export APP_PORT="8080"` yields `[("APP_PORT", "8080")]`.
pub fn shell_environment(example: &MarkedExample) -> Result<Vec<(String, String)>> {
    let mut environment = BTreeMap::new();
    apply_shell_environment(example, &mut environment)?;
    Ok(environment.into_iter().collect())
}

/// Applies a marked shell example to an existing environment.
///
/// Applying a corrective example to the conflicting environment proves its
/// `unset` statements remove the variable they name; parsing it alone would
/// still pass if the removal step were deleted. For example, applying
/// `unset APP_HOST` to `{APP_HOST: "old"}` leaves an empty environment.
pub fn apply_shell_environment(
    example: &MarkedExample,
    environment: &mut BTreeMap<String, String>,
) -> Result<()> {
    ensure!(
        example.language == "sh",
        "expected a sh example, found `{}`",
        example.language
    );
    for line in example.body.lines() {
        let statement = line.trim();
        if statement.is_empty() || statement.starts_with('#') {
            continue;
        }
        if let Some(name) = statement.strip_prefix("unset ") {
            environment.remove(name.trim());
        } else if let Some(assignment) = statement.strip_prefix("export ") {
            let (name, value) = assignment
                .split_once('=')
                .ok_or_else(|| eyre::eyre!("unsupported export statement: {statement}"))?;
            environment.insert(name.trim().to_owned(), unquote(value.trim())?);
        } else {
            bail!("unsupported shell statement: {statement}");
        }
    }
    Ok(())
}

/// Removes the quoting from one shell value.
fn unquote(value: &str) -> Result<String> {
    if let Some(inner) = value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        Ok(inner.to_owned())
    } else if let Some(inner) = value
        .strip_prefix('\'')
        .and_then(|rest| rest.strip_suffix('\''))
    {
        Ok(inner.to_owned())
    } else {
        ensure!(
            !value.is_empty() && !value.chars().any(char::is_whitespace),
            "unsupported unquoted shell value: {value}"
        );
        Ok(value.to_owned())
    }
}
