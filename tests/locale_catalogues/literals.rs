//! Literal-token and configuration-example checks for shipped catalogues.
//!
//! Tokens are matched within each message's parsed text, and variable
//! placeables act as boundaries so text on either side cannot form a false
//! match. The merge-help configuration example is parsed as TOML so its table
//! scope and values are checked rather than only their text.

use spycatcher_harness::i18n::ShippedCatalogue;

use super::shape::{MessageShape, message_shapes};

/// Messages made only of literal tokens, identical in every catalogue.
pub(crate) const LITERAL_ONLY_MESSAGES: &[&str] = &["cli-usage", "cli-version"];

/// Literal tokens each named message must reproduce.
///
/// Matching by message identifier, rather than anywhere in the file, keeps a
/// token in another message or in a comment from satisfying the check.
const LITERAL_TOKENS: &[(&str, &[&str])] = &[
    ("cli-usage", &["<COMMAND>"]),
    ("cli-about", &["LLM", "API"]),
    ("cli-long_about", &["LLM", "API"]),
    (
        "cli-after_long_help",
        &[
            "CLI > env > ",
            "`cmds`",
            "SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...",
            "SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL",
        ],
    ),
    ("clap-error-no-equals", &["`=`"]),
    ("clap-error-invalid-utf8", &["UTF-8"]),
];

/// Start of the configuration example inside `cli-after_long_help`.
const CONFIG_EXAMPLE_START: &str = "[cmds.record]";

/// End of the configuration example inside `cli-after_long_help`.
const CONFIG_EXAMPLE_END: &str = "api_key_env = \"OPENROUTER_API_KEY\"";

/// Rejects a literal-only message whose pattern changed.
///
/// Comparing `text_with_boundaries` preserves variable position and
/// multiplicity, so a duplicated placeable cannot pass.
pub(crate) fn check_literal_only_text(
    source: &MessageShape,
    translated: &MessageShape,
) -> Result<(), String> {
    if LITERAL_ONLY_MESSAGES.contains(&source.id.as_str())
        && translated.text_with_boundaries != source.text_with_boundaries
    {
        return Err(format!(
            "{} is literal-only but its pattern changed to {:?}",
            source.id, translated.text_with_boundaries
        ));
    }
    Ok(())
}

/// Reports the first literal token missing from its named message.
pub(crate) fn require_literal_tokens(catalogue: &ShippedCatalogue) -> Result<(), String> {
    let shapes = message_shapes(catalogue.source())?;
    require_tokens(&shapes)
}

/// Requires every named message to carry its literals and example structure.
fn require_tokens(shapes: &[MessageShape]) -> Result<(), String> {
    for &(message_id, tokens) in LITERAL_TOKENS {
        let shape = message_shape(shapes, message_id)?;
        for &token in tokens {
            if !shape.text_with_boundaries.contains(token) {
                return Err(format!("{message_id} is missing literal {token:?}"));
            }
        }
    }
    validate_config_example(message_shape(shapes, "cli-after_long_help")?)
}

/// Finds the parsed message named `message_id`.
fn message_shape<'a>(
    shapes: &'a [MessageShape],
    message_id: &str,
) -> Result<&'a MessageShape, String> {
    shapes
        .iter()
        .find(|shape| shape.id.as_str() == message_id)
        .ok_or_else(|| format!("missing message {message_id}"))
}

/// Parses the merge-help configuration example as TOML and checks its shape.
///
/// The complete first and last lines are included, so a malformed suffix or a
/// prefix that turns a table header into a comment is rejected.
fn validate_config_example(message: &MessageShape) -> Result<(), String> {
    let text = message.text.as_str();
    let marker_start = text
        .find(CONFIG_EXAMPLE_START)
        .ok_or_else(|| "configuration example is missing its first table".to_owned())?;
    let before = text
        .get(..marker_start)
        .ok_or_else(|| "configuration example boundaries are invalid".to_owned())?;
    let start = before.rfind('\n').map_or(0, |newline| newline + 1);
    let marker_end = text
        .find(CONFIG_EXAMPLE_END)
        .ok_or_else(|| "configuration example is missing its last key".to_owned())?
        + CONFIG_EXAMPLE_END.len();
    let after = text
        .get(marker_end..)
        .ok_or_else(|| "configuration example boundaries are invalid".to_owned())?;
    let end = after
        .find('\n')
        .map_or(text.len(), |newline| marker_end + newline);
    let example = text
        .get(start..end)
        .ok_or_else(|| "configuration example boundaries are invalid".to_owned())?;
    let value: toml::Value = toml::from_str(example)
        .map_err(|error| format!("configuration example is not valid TOML: {error}"))?;
    let record = table_at(&value, &["cmds", "record"])?;
    expect_string(record, "cassette_name", "session_a")?;
    let upstream = record
        .get("upstream")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| "configuration example is missing cmds.record.upstream".to_owned())?;
    expect_string(upstream, "kind", "openrouter")?;
    expect_string(upstream, "base_url", "https://openrouter.ai/api/v1")?;
    expect_string(upstream, "api_key_env", "OPENROUTER_API_KEY")
}

/// Returns the table at a dotted key path.
fn table_at<'a>(value: &'a toml::Value, path: &[&str]) -> Result<&'a toml::Table, String> {
    let mut table = value
        .as_table()
        .ok_or_else(|| "configuration example is not a TOML table".to_owned())?;
    for key in path {
        table = table
            .get(*key)
            .and_then(toml::Value::as_table)
            .ok_or_else(|| format!("configuration example is missing {}", path.join(".")))?;
    }
    Ok(table)
}

/// Requires `key` in `table` to hold exactly `expected`.
fn expect_string(table: &toml::Table, key: &str, expected: &str) -> Result<(), String> {
    let actual = table.get(key).and_then(toml::Value::as_str);
    if actual == Some(expected) {
        return Ok(());
    }
    Err(format!(
        "configuration example {key} is {actual:?}, expected {expected:?}"
    ))
}

#[cfg(test)]
mod tests {
    //! Regression tests for placeable boundaries and example structure.

    use std::collections::BTreeSet;

    use super::{check_literal_only_text, require_tokens, validate_config_example};
    use crate::shape::{MessageShape, message_shapes};

    /// Builds a message shape with no variables.
    fn shape(id: &str, text: &str) -> MessageShape {
        MessageShape {
            id: id.to_owned(),
            variables: BTreeSet::new(),
            text: text.to_owned(),
            text_with_boundaries: text.to_owned(),
        }
    }

    /// A valid merge-help example used by several regression cases.
    const EXAMPLE: &str = "  [cmds.record]\n  cassette_name = \"session_a\"\n  [cmds.record.upstream]\n  kind = \"openrouter\"\n  base_url = \"https://openrouter.ai/api/v1\"\n  api_key_env = \"OPENROUTER_API_KEY\"";

    /// Rejects malformed suffixes, misplaced headers, and extra headers.
    #[test]
    fn configuration_example_requires_toml_structure() {
        assert!(
            validate_config_example(&shape("cli-after_long_help", EXAMPLE)).is_ok(),
            "the valid example must pass"
        );

        let with_prose = format!("Example:\n{EXAMPLE}\nEnvironment prefix: ...");
        assert!(
            validate_config_example(&shape("cli-after_long_help", &with_prose)).is_ok(),
            "translated prose outside the example must be allowed"
        );

        let suffixed = EXAMPLE.replace(
            "cassette_name = \"session_a\"",
            "cassette_name = \"session_a\"extra",
        );
        assert!(
            validate_config_example(&shape("cli-after_long_help", &suffixed)).is_err(),
            "a malformed line suffix must fail"
        );

        let final_suffix = EXAMPLE.replace(
            "api_key_env = \"OPENROUTER_API_KEY\"",
            "api_key_env = \"OPENROUTER_API_KEY\"extra",
        );
        assert!(
            validate_config_example(&shape("cli-after_long_help", &final_suffix)).is_err(),
            "a malformed final-line suffix must fail"
        );

        let commented = EXAMPLE.replace("[cmds.record]", "# [cmds.record]");
        assert!(
            validate_config_example(&shape("cli-after_long_help", &commented)).is_err(),
            "a comment prefix on the first line must fail"
        );

        let misplaced = "  [cmds.record]\n  [cmds.record.upstream]\n  kind = \"openrouter\"\n  base_url = \"https://openrouter.ai/api/v1\"\n  api_key_env = \"OPENROUTER_API_KEY\"\n  cassette_name = \"session_a\"";
        assert!(
            validate_config_example(&shape("cli-after_long_help", misplaced)).is_err(),
            "a misplaced table header must fail"
        );

        let extra = EXAMPLE.replace(
            "  kind = \"openrouter\"",
            "  [cmds.record.other]\n  kind = \"openrouter\"",
        );
        assert!(
            validate_config_example(&shape("cli-after_long_help", &extra)).is_err(),
            "an extra table header must fail"
        );
    }

    /// Text separated by a variable placeable cannot form a token.
    #[test]
    fn token_split_by_placeable_does_not_match() {
        let shapes = message_shapes("cli-long_about = A{ $binary }PI")
            .expect("the synthetic message must parse");
        let message = shapes
            .first()
            .expect("the synthetic catalogue has one message");

        assert!(
            !message.text_with_boundaries.contains("API"),
            "a token split by a placeable must not match"
        );
    }

    /// A duplicated variable changes a literal-only message's pattern.
    #[test]
    fn duplicated_literal_only_variable_is_rejected() {
        let source = message_shapes("cli-usage = { $binary } <COMMAND>")
            .expect("the source message must parse");
        let duplicated = message_shapes("cli-usage = { $binary }{ $binary } <COMMAND>")
            .expect("the duplicated message must parse");
        let source_message = source
            .first()
            .expect("the source catalogue has one message");
        let duplicated_message = duplicated
            .first()
            .expect("the duplicated catalogue has one message");

        assert!(
            check_literal_only_text(source_message, duplicated_message).is_err(),
            "a duplicated variable must fail the literal-only check"
        );
    }

    /// A token in another message cannot satisfy the named message's check.
    #[test]
    fn token_in_another_message_does_not_satisfy() {
        let shapes = vec![
            shape("cli-usage", "<COMMAND>"),
            shape("cli-about", "LLM only"),
            shape("cli-long_about", "LLM API"),
            shape(
                "cli-after_long_help",
                &format!(
                    "CLI > env > `cmds` SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_... \
                     SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL\n{EXAMPLE}"
                ),
            ),
            shape("clap-error-no-equals", "`=`"),
            shape("clap-error-invalid-utf8", "UTF-8"),
        ];

        assert!(
            require_tokens(&shapes).is_err(),
            "API present only in cli-long_about must not satisfy cli-about"
        );
    }
}
