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
    let examples =
        parse_examples("<!-- tested-example: demo -->\n~~~sh\nexport APP_PORT=\"8080\"\n~~~\n")?;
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

/// Proves a longer opening run keeps its language and closes on a match.
#[test]
fn long_fence_run_preserves_language() -> Result<()> {
    let examples =
        parse_examples("<!-- tested-example: demo -->\n````sh\nexport APP_PORT=\"8080\"\n````\n")?;
    let demo = examples
        .get("demo")
        .ok_or_else(|| eyre::eyre!("missing demo example"))?;
    ensure!(
        demo.language == "sh",
        "the entire opening run should be removed, got {:?}",
        demo.language
    );
    ensure!(
        demo.body == "export APP_PORT=\"8080\"\n",
        "the body should preserve the statement, got {:?}",
        demo.body
    );
    Ok(())
}

/// Proves a shorter run inside a longer fence does not close the block.
#[test]
fn closing_fence_must_match_the_opening_run() -> Result<()> {
    let examples = parse_examples(
        "<!-- tested-example: demo -->\n~~~~sh\nexport APP_PORT=\"8080\"\n~~~\n~~~~\n",
    )?;
    let demo = examples
        .get("demo")
        .ok_or_else(|| eyre::eyre!("missing demo example"))?;
    ensure!(
        demo.body == "export APP_PORT=\"8080\"\n~~~\n",
        "a shorter run should stay in the body, got {:?}",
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
#[case::space_before_equals(RejectedExampleCase {
    source: "<!-- tested-example: demo -->\n```sh\nexport APP_PORT =\"8080\"\n```\n",
    expected: "unsupported export statement",
    stage: RejectionStage::Environment,
})]
#[case::space_after_equals(RejectedExampleCase {
    source: "<!-- tested-example: demo -->\n```sh\nexport APP_PORT= \"8080\"\n```\n",
    expected: "unsupported export statement",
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
