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

/// One Markdown line with its surrounding whitespace removed.
#[derive(Clone, Copy)]
struct MarkdownLine<'a>(&'a str);

impl<'a> MarkdownLine<'a> {
    /// Trims one source line.
    fn new(line: &'a str) -> Self { Self(line.trim()) }

    /// Returns the trimmed text.
    fn as_str(self) -> &'a str { self.0 }

    /// Returns the text after `prefix`, when present.
    fn strip_prefix(self, prefix: &str) -> Option<&'a str> { self.0.strip_prefix(prefix) }
}

/// Parses marked fenced examples out of `text`.
fn parse_examples(text: &str) -> Result<BTreeMap<String, MarkedExample>> {
    let mut examples = BTreeMap::new();
    let mut lines = text.lines().enumerate();
    while let Some((number, line)) = lines.next() {
        let trimmed = MarkdownLine::new(line);
        let Some(identifier) = marker_identifier(trimmed)? else {
            ensure!(
                !is_fence(trimmed),
                "unmarked fenced example at line {}",
                number + 1
            );
            continue;
        };
        let (fence_number, fence) = lines
            .next()
            .ok_or_else(|| eyre::eyre!("tested example `{identifier}` has no fence"))?;
        let fence_line = MarkdownLine::new(fence);
        ensure!(
            !(is_fence(fence_line) && fence_content(fence_line) != fence_line.as_str()),
            "tested example `{identifier}` must not use a blockquoted fence at line {}",
            fence_number + 1
        );
        let (marker, language) = fence_language(fence_line).ok_or_else(|| {
            eyre::eyre!(
                "tested example `{identifier}` must be followed immediately by a fence at line {}",
                fence_number + 1
            )
        })?;
        let mut body = String::new();
        let mut is_closed = false;
        for (_, body_line) in lines.by_ref() {
            if is_closing_fence(MarkdownLine::new(body_line), marker) {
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
fn marker_identifier(line: MarkdownLine<'_>) -> Result<Option<&str>> {
    let Some(rest) = line.strip_prefix("<!-- tested-example:") else {
        return Ok(None);
    };
    let identifier = rest
        .strip_suffix("-->")
        .ok_or_else(|| eyre::eyre!("malformed tested-example marker: {}", line.as_str()))?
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

/// Reports whether `line` opens or closes a backtick or tilde fence.
///
/// Blockquote markers are stripped first, so `> ~~~sh` is recognized as a
/// fence and cannot bypass the unmarked-fence check.
fn is_fence(line: MarkdownLine<'_>) -> bool {
    let content = fence_content(line);
    content.starts_with("```") || content.starts_with("~~~")
}

/// Returns the line content after any blockquote markers.
fn fence_content(line: MarkdownLine<'_>) -> &str {
    let mut rest = line.as_str();
    while let Some(after) = rest.strip_prefix('>') {
        rest = after.trim_start();
    }
    rest
}

/// Returns the fence marker and language of an opener, or `None`.
///
/// Both CommonMark fence characters are recognized, so an unmarked tilde fence
/// fails the same way as an unmarked backtick fence.
fn fence_language(line: MarkdownLine<'_>) -> Option<(char, String)> {
    let text = line.as_str();
    let (marker, rest) = if let Some(rest) = text.strip_prefix("```") {
        ('`', rest)
    } else {
        let rest = text.strip_prefix("~~~")?;
        ('~', rest)
    };
    let language = rest.trim();
    if language.is_empty() {
        None
    } else {
        Some((marker, language.to_owned()))
    }
}

/// Reports whether `line` closes the fence opened with `marker`.
fn is_closing_fence(line: MarkdownLine<'_>, marker: char) -> bool {
    let text = line.as_str();
    text.len() >= 3 && text.chars().all(|character| character == marker)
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
///
/// A value that opens with a quote must close with the same character; the
/// bare-value fallback rejects any remaining quote so an unterminated shell
/// quote cannot pass the documentation checks.
fn unquote(value: &str) -> Result<String> {
    if let Some(inner) = value.strip_prefix('"') {
        return inner
            .strip_suffix('"')
            .map(str::to_owned)
            .ok_or_else(|| eyre::eyre!("unterminated double-quoted shell value: {value}"));
    }
    if let Some(inner) = value.strip_prefix('\'') {
        return inner
            .strip_suffix('\'')
            .map(str::to_owned)
            .ok_or_else(|| eyre::eyre!("unterminated single-quoted shell value: {value}"));
    }
    ensure!(
        !value.is_empty()
            && !value.chars().any(char::is_whitespace)
            && !value.contains('"')
            && !value.contains('\''),
        "unsupported unquoted shell value: {value}"
    );
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    //! Negative cases for the tested-example loader.
    //!
    //! The guide currently uses backtick fences, but the loader must reject an
    //! unmarked fence of either CommonMark character, blockquoted fences, and
    //! unterminated shell quotes, and accept a marked tilde fence, so a future
    //! guide cannot bypass the tested-example contract.

    use eyre::{Result, bail, ensure};
    use rstest::rstest;

    use super::{parse_examples, shell_environment};

    /// The stage that must reject an invalid example.
    #[derive(Clone, Copy)]
    enum RejectionStage {
        /// `parse_examples` rejects the Markdown source.
        Parse,
        /// Parsing the example's shell environment rejects it.
        Environment,
    }

    /// One invalid example and the diagnostic substring it must produce.
    struct RejectedExampleCase {
        /// Markdown source containing the invalid example.
        source: &'static str,
        /// Diagnostic substring the rejection must contain.
        expected: &'static str,
        /// Stage that must reject the example.
        stage: RejectionStage,
    }

    /// Proves a marked tilde fence is parsed with its language and body.
    #[test]
    fn marked_tilde_fence_parses() -> Result<()> {
        let examples = parse_examples(
            "<!-- tested-example: demo -->\n~~~sh\nexport APP_PORT=\"8080\"\n~~~\n",
        )?;
        let demo = examples
            .get("demo")
            .ok_or_else(|| eyre::eyre!("missing demo example"))?;
        ensure!(demo.language == "sh", "the fence language should be sh");
        ensure!(
            demo.body == "export APP_PORT=\"8080\"\n",
            "the body should preserve the statement, got {:?}",
            demo.body
        );
        Ok(())
    }

    /// Proves every invalid example is rejected at its documented stage.
    #[rstest]
    #[case::unmarked_backtick(RejectedExampleCase {
        source: "```sh\nexport APP_PORT=\"8080\"\n```\n",
        expected: "unmarked fenced example",
        stage: RejectionStage::Parse,
    })]
    #[case::unmarked_tilde(RejectedExampleCase {
        source: "~~~sh\nexport APP_PORT=\"8080\"\n~~~\n",
        expected: "unmarked fenced example",
        stage: RejectionStage::Parse,
    })]
    #[case::unmarked_blockquoted(RejectedExampleCase {
        source: "> ~~~sh\n> echo untested\n> ~~~\n",
        expected: "unmarked fenced example",
        stage: RejectionStage::Parse,
    })]
    #[case::marked_blockquoted(RejectedExampleCase {
        source: "<!-- tested-example: demo -->\n> ~~~sh\n> echo untested\n> ~~~\n",
        expected: "blockquoted fence",
        stage: RejectionStage::Parse,
    })]
    #[case::unmatched_double_quote(RejectedExampleCase {
        source: "<!-- tested-example: demo -->\n```sh\nexport APP_PORT=\"8080\n```\n",
        expected: "unterminated double-quoted",
        stage: RejectionStage::Environment,
    })]
    #[case::unmatched_single_quote(RejectedExampleCase {
        source: "<!-- tested-example: demo -->\n```sh\nexport APP_PORT='8080\n```\n",
        expected: "unterminated single-quoted",
        stage: RejectionStage::Environment,
    })]
    fn invalid_examples_are_rejected(#[case] case: RejectedExampleCase) -> Result<()> {
        match case.stage {
            RejectionStage::Parse => {
                let Err(error) = parse_examples(case.source) else {
                    bail!("the example should be rejected while parsing");
                };
                ensure!(
                    error.to_string().contains(case.expected),
                    "the parse error should contain {:?}: {error}",
                    case.expected
                );
            }
            RejectionStage::Environment => {
                let examples = parse_examples(case.source)?;
                let demo = examples
                    .get("demo")
                    .ok_or_else(|| eyre::eyre!("missing demo example"))?;
                let Err(error) = shell_environment(demo) else {
                    bail!("the example should be rejected while parsing its environment");
                };
                ensure!(
                    error.to_string().contains(case.expected),
                    "the environment error should contain {:?}: {error}",
                    case.expected
                );
            }
        }
        Ok(())
    }
}
