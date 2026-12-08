//! Deterministic mapping from a requested locale to a shipped catalogue.
//!
//! Generic language negotiation treats every catalogue of a language as
//! interchangeable, which sends a Taiwanese request to the Simplified Chinese
//! catalogue and a Mexican one to European Spanish. The rules here keep the
//! variants the harness ships apart: an exact tag wins, a language with
//! several catalogues follows its own rule, a language with one catalogue
//! uses it for every region, and anything else uses the source catalogue.
//!
//! The mapping is a pure function. Deciding which locale to request, and in
//! what order, remains the application's responsibility.

use i18n_embed::unic_langid::LanguageIdentifier;

use super::catalogues::{ShippedCatalogue, shipped_catalogues, source_catalogue};

/// Routing rule for a language that ships more than one catalogue, or whose
/// requests belong to a catalogue registered under a different language.
struct LanguageRule {
    /// Language subtag the rule applies to.
    language: &'static str,
    /// Script or region subtags and the catalogue each selects.
    subtags: &'static [(&'static str, &'static str)],
    /// Catalogue for a region the rule does not name.
    other_region: &'static str,
    /// Catalogue for the language with no script or region.
    bare: &'static str,
}

/// Rules for the languages whose variants differ in substance.
///
/// A request for one variant must never render another: `es-419` is not
/// `es-ES`, `pt-BR` is not `pt-PT`, and `zh-Hans` is not `zh-Hant`. The `no`
/// rule routes the Norwegian macrolanguage to the Bokmål catalogue.
const LANGUAGE_RULES: &[LanguageRule] = &[
    LanguageRule {
        language: "en",
        subtags: &[("US", "en-US"), ("GB", "en-GB")],
        other_region: "en-GB",
        bare: "en-US",
    },
    LanguageRule {
        language: "es",
        subtags: &[("ES", "es-ES"), ("419", "es-419")],
        other_region: "es-419",
        bare: "es-ES",
    },
    LanguageRule {
        language: "pt",
        subtags: &[("BR", "pt-BR"), ("PT", "pt-PT")],
        other_region: "pt-PT",
        bare: "pt-PT",
    },
    LanguageRule {
        language: "zh",
        subtags: &[
            ("Hans", "zh-Hans"),
            ("Hant", "zh-Hant"),
            ("CN", "zh-Hans"),
            ("SG", "zh-Hans"),
            ("MY", "zh-Hans"),
            ("TW", "zh-Hant"),
            ("HK", "zh-Hant"),
            ("MO", "zh-Hant"),
        ],
        other_region: "zh-Hans",
        bare: "zh-Hans",
    },
    LanguageRule {
        language: "no",
        subtags: &[],
        other_region: "nb",
        bare: "nb",
    },
];

/// Returns the shipped catalogue that should render for `requested`.
///
/// # Examples
///
/// ```rust
/// use i18n_embed::unic_langid::langid;
/// use spycatcher_harness::i18n::resolve_catalogue;
///
/// assert_eq!(resolve_catalogue(&langid!("cy")).tag(), "cy");
/// assert_eq!(resolve_catalogue(&langid!("fr-CA")).tag(), "fr");
/// assert_eq!(resolve_catalogue(&langid!("zh-TW")).tag(), "zh-Hant");
/// assert_eq!(resolve_catalogue(&langid!("es-MX")).tag(), "es-419");
/// assert_eq!(resolve_catalogue(&langid!("tlh")).tag(), "en-US");
/// ```
#[must_use]
pub fn resolve_catalogue(requested: &LanguageIdentifier) -> &'static ShippedCatalogue {
    let language = requested.language.as_str();
    catalogue_for_tag(&requested.to_string())
        .or_else(|| rule_for(language).map(|rule| resolve_with_rule(rule, requested)))
        .or_else(|| only_catalogue_for_language(language))
        .unwrap_or_else(source_catalogue)
}

/// Finds the catalogue registered under exactly `tag`.
fn catalogue_for_tag(tag: &str) -> Option<&'static ShippedCatalogue> {
    shipped_catalogues()
        .iter()
        .find(|catalogue| catalogue.tag() == tag)
}

/// Finds the routing rule for `language`, if it has one.
fn rule_for(language: &str) -> Option<&'static LanguageRule> {
    LANGUAGE_RULES.iter().find(|rule| rule.language == language)
}

/// Applies `rule`: a named script wins over a named region, and an unnamed
/// region or a bare language takes the rule's stated default.
fn resolve_with_rule(
    rule: &LanguageRule,
    requested: &LanguageIdentifier,
) -> &'static ShippedCatalogue {
    let script = requested.script.map(|script| script.to_string());
    let region = requested.region.map(|region| region.to_string());
    let default_tag = if region.is_some() {
        rule.other_region
    } else {
        rule.bare
    };
    catalogue_for_subtag(rule, script.as_deref())
        .or_else(|| catalogue_for_subtag(rule, region.as_deref()))
        .or_else(|| catalogue_for_tag(default_tag))
        .unwrap_or_else(source_catalogue)
}

/// Finds the catalogue `rule` assigns to one script or region subtag.
fn catalogue_for_subtag(
    rule: &LanguageRule,
    subtag: Option<&str>,
) -> Option<&'static ShippedCatalogue> {
    let requested = subtag?;
    rule.subtags
        .iter()
        .find(|(key, _)| *key == requested)
        .and_then(|(_, tag)| catalogue_for_tag(tag))
}

/// Returns the language's catalogue when it ships exactly one.
fn only_catalogue_for_language(language: &str) -> Option<&'static ShippedCatalogue> {
    let mut matches = shipped_catalogues()
        .iter()
        .filter(|catalogue| tag_language(catalogue.tag()) == language);
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

/// Returns the language subtag of a registered tag, such as `pt` for `pt-BR`.
fn tag_language(tag: &str) -> &str { tag.split_once('-').map_or(tag, |(language, _)| language) }
