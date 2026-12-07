//! Contract tests for the shipped Fluent catalogues.
//!
//! Every catalogue must carry the source catalogue's messages and variables,
//! keep the literal tokens readers type, and stay within the plain-message
//! subset the runtime can render correctly. The translator's guide documents
//! each rule; these tests are what makes the guide's checklist enforceable.

#[path = "locale_catalogues/shape.rs"]
mod shape;

use std::collections::BTreeSet;

use i18n_embed::unic_langid::LanguageIdentifier;
use shape::{MessageShape, message_shapes};
use spycatcher_harness::i18n::{
    HarnessLocalizations,
    SOURCE_LOCALE_TAG,
    ShippedCatalogue,
    shipped_catalogues,
    source_catalogue,
};

/// The shipped tags, named independently of the registry.
///
/// A test that only read the registry back could not notice a locale added or
/// dropped by accident, so this list is maintained by hand.
const EXPECTED_SHIPPED_TAGS: &[&str] = &[
    "ar", "cs", "cy", "da", "de", "el", "en-GB", "en-US", "es-419", "es-ES", "fa", "fi", "fr",
    "gd", "he", "hi", "hu", "id", "it", "ja", "ko", "nb", "nl", "pl", "pt-BR", "pt-PT", "ro", "ru",
    "sv", "th", "tr", "uk", "vi", "zh-Hans", "zh-Hant",
];

/// Catalogue file name, which the loader derives from the Fluent domain.
const CATALOGUE_FILE_NAME: &str = "spycatcher-harness.ftl";

/// Messages made only of literal tokens, identical in every catalogue.
const LITERAL_ONLY_MESSAGES: &[&str] = &["cli-usage", "cli-version"];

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

/// Configuration-example lines that must appear in order in the merge help.
///
/// The lines are matched inside the parsed `cli-after_long_help` value, so a
/// comment or another message cannot satisfy them.
const CONFIG_EXAMPLE_LINES: &[&str] = &[
    "[cmds.record]",
    "cassette_name = \"session_a\"",
    "[cmds.record.upstream]",
    "kind = \"openrouter\"",
    "base_url = \"https://openrouter.ai/api/v1\"",
    "api_key_env = \"OPENROUTER_API_KEY\"",
];

/// Bidirectional controls, which catalogues must leave to the runtime.
const BIDI_CONTROLS: &[char] = &[
    '\u{061c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}',
    '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
];

/// Collects one finding per catalogue that `check` rejects.
fn catalogue_findings(check: impl Fn(&ShippedCatalogue) -> Result<(), String>) -> Vec<String> {
    shipped_catalogues()
        .iter()
        .filter_map(|catalogue| {
            check(catalogue)
                .err()
                .map(|finding| format!("{}: {finding}", catalogue.tag()))
        })
        .collect()
}

/// Fails with every finding listed, so one run reports all affected locales.
#[track_caller]
fn assert_no_findings(findings: &[String], expectation: &str) {
    assert!(
        findings.is_empty(),
        "{expectation}:\n{}",
        findings.join("\n")
    );
}

/// Parses the source catalogue, whose shape every other catalogue must match.
fn source_shapes() -> Result<Vec<MessageShape>, String> {
    message_shapes(source_catalogue().source())
}

/// Reports the first message whose identifier or variables differ from the
/// source message in the same position.
fn compare_with_source(catalogue: &ShippedCatalogue) -> Result<(), String> {
    let expected = source_shapes()?;
    let actual = message_shapes(catalogue.source())?;
    if actual.len() != expected.len() {
        return Err(format!(
            "has {} messages; the source has {}",
            actual.len(),
            expected.len()
        ));
    }
    expected
        .iter()
        .zip(&actual)
        .try_for_each(|(source, translated)| compare_message(source, translated))
}

/// Reports a renamed, reordered, or re-parameterized message.
fn compare_message(source: &MessageShape, translated: &MessageShape) -> Result<(), String> {
    if translated.id != source.id {
        return Err(format!(
            "expected {} but found {}",
            source.id, translated.id
        ));
    }
    if translated.variables != source.variables {
        return Err(format!(
            "{} interpolates {:?}; the source interpolates {:?}",
            source.id, translated.variables, source.variables
        ));
    }
    if LITERAL_ONLY_MESSAGES.contains(&source.id.as_str()) && translated.text != source.text {
        return Err(format!(
            "{} is literal-only but its text changed to {:?}",
            source.id, translated.text
        ));
    }
    Ok(())
}

/// Reports the first literal token missing from its named message.
fn require_literal_tokens(catalogue: &ShippedCatalogue) -> Result<(), String> {
    let shapes = message_shapes(catalogue.source())?;
    for &(message_id, tokens) in LITERAL_TOKENS {
        let shape = message_shape(&shapes, message_id)?;
        for &token in tokens {
            if !shape.text.contains(token) {
                return Err(format!("{message_id} is missing literal {token:?}"));
            }
        }
    }
    require_ordered_lines(&shapes, "cli-after_long_help", CONFIG_EXAMPLE_LINES)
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

/// Requires `lines` to appear in `message_id` in the given order.
fn require_ordered_lines(
    shapes: &[MessageShape],
    message_id: &str,
    lines: &[&str],
) -> Result<(), String> {
    let shape = message_shape(shapes, message_id)?;
    let mut position = 0;
    for &line in lines {
        let tail = shape
            .text
            .get(position..)
            .ok_or_else(|| format!("{message_id} has an invalid text boundary"))?;
        let Some(found) = tail.find(line) else {
            return Err(format!("{message_id} is missing ordered line {line:?}"));
        };
        position += found + line.len();
    }
    Ok(())
}

/// Reports the first bidirectional control character in the catalogue.
fn reject_bidi_controls(catalogue: &ShippedCatalogue) -> Result<(), String> {
    catalogue
        .source()
        .chars()
        .find(|character| BIDI_CONTROLS.contains(character))
        .map_or(Ok(()), |character| {
            Err(format!("contains U+{:04X}", u32::from(character)))
        })
}

/// Returns true for the English catalogues, whose prose may match the source.
fn is_english(catalogue: &ShippedCatalogue) -> bool {
    catalogue
        .tag()
        .parse::<LanguageIdentifier>()
        .is_ok_and(|locale| locale.language.as_str() == "en")
}

/// Reports the first prose message a translation left identical to the source.
fn reject_source_copies(catalogue: &ShippedCatalogue) -> Result<(), String> {
    if is_english(catalogue) {
        return Ok(());
    }
    let expected = source_shapes()?;
    let actual = message_shapes(catalogue.source())?;
    expected
        .iter()
        .zip(&actual)
        .filter(|(source, _)| !LITERAL_ONLY_MESSAGES.contains(&source.id.as_str()))
        .find(|(source, translated)| source.text == translated.text)
        .map_or(Ok(()), |(source, _)| {
            Err(format!("{} is untranslated", source.id))
        })
}

/// Proves the registry ships exactly the independently listed tags, in order.
#[test]
fn registry_matches_the_independent_tag_list() {
    let registered: Vec<&str> = shipped_catalogues()
        .iter()
        .map(ShippedCatalogue::tag)
        .collect();

    assert_eq!(
        registered, EXPECTED_SHIPPED_TAGS,
        "the catalogue registry must list exactly the expected shipped tags"
    );
}

/// Proves the embedded `i18n/` tree and the registry cannot drift apart.
///
/// The language loader reads the embedded tree while the command-line
/// localizer reads the registry, so a directory known to only one of them
/// would localize one surface and not the other.
#[test]
fn embedded_directories_match_the_independent_tag_list() {
    let embedded: BTreeSet<String> = HarnessLocalizations::iter()
        .map(std::borrow::Cow::into_owned)
        .collect();
    let expected: BTreeSet<String> = EXPECTED_SHIPPED_TAGS
        .iter()
        .map(|tag| format!("{tag}/{CATALOGUE_FILE_NAME}"))
        .collect();

    assert_eq!(
        embedded, expected,
        "the embedded i18n tree must hold one catalogue per expected tag"
    );
}

/// Proves every registered tag is a well-formed language identifier.
#[test]
fn registered_tags_are_language_identifiers() {
    let findings = catalogue_findings(|catalogue| {
        catalogue
            .tag()
            .parse::<LanguageIdentifier>()
            .map(|_| ())
            .map_err(|error| error.to_string())
    });

    assert_no_findings(
        &findings,
        "registered tags must parse as BCP 47 identifiers",
    );
}

/// Proves the source catalogue is registered under the source tag and is
/// itself within the plain-message subset.
#[test]
fn source_catalogue_is_plain_and_registered() {
    assert_eq!(
        source_catalogue().tag(),
        SOURCE_LOCALE_TAG,
        "the source catalogue must be registered under the source tag"
    );
    let shapes = source_shapes().expect("the source catalogue should hold plain messages only");
    assert!(
        !shapes.is_empty(),
        "the source catalogue must define at least one message"
    );
}

/// Proves no catalogue drops, adds, renames, or re-parameterizes a message,
/// and none uses attributes, terms, or select expressions.
#[test]
fn catalogues_match_the_source_messages_and_variables() {
    let findings = catalogue_findings(compare_with_source);

    assert_no_findings(
        &findings,
        "catalogues must match the source identifiers and variables",
    );
}

/// Proves the tokens a reader types survive translation unchanged.
#[test]
fn catalogues_preserve_literal_tokens() {
    let findings = catalogue_findings(require_literal_tokens);

    assert_no_findings(&findings, "catalogues must preserve literal tokens");
}

/// Proves catalogues leave directionality to the runtime's isolation marks.
#[test]
fn catalogues_contain_no_bidirectional_controls() {
    let findings = catalogue_findings(reject_bidi_controls);

    assert_no_findings(
        &findings,
        "catalogues must not contain bidirectional control characters",
    );
}

/// Proves a scaffold copied from the source cannot ship as a translation.
#[test]
fn translated_catalogues_are_not_copies_of_the_source() {
    let findings = catalogue_findings(reject_source_copies);

    assert_no_findings(
        &findings,
        "non-English catalogues must translate every prose message",
    );
}
