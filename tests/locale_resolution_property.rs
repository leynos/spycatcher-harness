//! Sampled property tests for locale-to-catalogue resolution.
//!
//! The example table in `tests/locale_selection.rs` pins representative
//! requests. These properties sample a varied set of languages, scripts,
//! regions, and variants: every request resolves to a catalogue the harness
//! ships, the published per-language rules hold, and resolution is
//! repeatable. They are not exhaustive; the example table remains the
//! authoritative set of named cases.

use i18n_embed::unic_langid::LanguageIdentifier;
use proptest::{prelude::*, sample::select};
use spycatcher_harness::i18n::{resolve_catalogue, shipped_catalogues};

/// Languages that ship exactly one catalogue and need no region rule.
const SINGLE_CATALOGUE_LANGUAGES: &[&str] = &[
    "ar", "cs", "cy", "da", "de", "el", "fa", "fi", "fr", "gd", "he", "hi", "hu", "id", "it", "ja",
    "ko", "nb", "nl", "pl", "ro", "ru", "sv", "th", "tr", "uk", "vi",
];

/// Languages with a published script or region rule.
const RULE_LANGUAGES: &[&str] = &["en", "es", "no", "pt", "zh"];

/// Valid language identifiers the harness ships no catalogue for.
const UNSHIPPED_LANGUAGES: &[&str] = &["nn", "sr", "tlh"];

/// One sampled locale request before it is parsed.
#[derive(Clone, Debug)]
struct LocaleRequest {
    /// Primary language subtag.
    language: &'static str,
    /// Optional script subtag.
    script: Option<&'static str>,
    /// Optional region subtag.
    region: Option<&'static str>,
    /// Optional variant subtag, which selection must ignore.
    variant: Option<&'static str>,
}

impl LocaleRequest {
    /// Renders the request as BCP 47 text in canonical subtag order.
    fn to_tag(&self) -> String {
        let mut tag = self.language.to_owned();
        for subtag in [self.script, self.region, self.variant]
            .into_iter()
            .flatten()
        {
            tag.push('-');
            tag.push_str(subtag);
        }
        tag
    }
}

/// Samples a language from the single-catalogue, rule, or unshipped sets.
fn language() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        select(SINGLE_CATALOGUE_LANGUAGES),
        select(RULE_LANGUAGES),
        select(UNSHIPPED_LANGUAGES),
    ]
}

/// Samples script subtags, including those the Chinese rule distinguishes.
fn script() -> impl Strategy<Value = Option<&'static str>> {
    prop_oneof![
        Just(None),
        Just(Some("Hans")),
        Just(Some("Hant")),
        Just(Some("Cyrl")),
        Just(Some("Latn")),
    ]
}

/// Samples named regions, other regions, and the bare language.
fn region() -> impl Strategy<Value = Option<&'static str>> {
    prop_oneof![
        Just(None),
        Just(Some("US")),
        Just(Some("GB")),
        Just(Some("ES")),
        Just(Some("419")),
        Just(Some("BR")),
        Just(Some("PT")),
        Just(Some("CN")),
        Just(Some("SG")),
        Just(Some("MY")),
        Just(Some("TW")),
        Just(Some("HK")),
        Just(Some("MO")),
        Just(Some("MX")),
        Just(Some("AO")),
        Just(Some("DE")),
        Just(Some("FR")),
        Just(Some("CA")),
        Just(Some("JP")),
        Just(Some("IN")),
    ]
}

/// Samples variant subtags, which the resolver must ignore.
fn variant() -> impl Strategy<Value = Option<&'static str>> {
    prop_oneof![Just(None), Just(Some("valencia")), Just(Some("1996"))]
}

/// Builds a request from sampled language, script, region, and variant.
fn locale_request() -> impl Strategy<Value = LocaleRequest> {
    (language(), script(), region(), variant()).prop_map(|(language, script, region, variant)| {
        LocaleRequest {
            language,
            script,
            region,
            variant,
        }
    })
}

/// Parses sampled BCP 47 text, failing the property if the generator is wrong.
fn parse_request(request: &LocaleRequest) -> Result<LanguageIdentifier, TestCaseError> {
    let tag = request.to_tag();
    tag.parse()
        .map_err(|error| TestCaseError::fail(format!("{tag} must parse: {error}")))
}

/// Returns the catalogue the published rules assign to `request`.
///
/// Variant subtags never affect selection. A script subtag matters only to the
/// Chinese rule; every other language follows its region or bare-language
/// default.
fn expected_catalogue(request: &LocaleRequest) -> &'static str {
    if SINGLE_CATALOGUE_LANGUAGES.contains(&request.language) {
        return request.language;
    }
    match request.language {
        "no" => "nb",
        "zh" => chinese_catalogue(request),
        "en" => english_catalogue(request.region),
        "es" => spanish_catalogue(request.region),
        "pt" => portuguese_catalogue(request.region),
        _ => "en-US",
    }
}

/// Returns the catalogue for a Chinese request, where a named script wins.
fn chinese_catalogue(request: &LocaleRequest) -> &'static str {
    match request.script {
        Some("Hant") => "zh-Hant",
        Some("Hans") => "zh-Hans",
        _ if matches!(request.region, Some("TW" | "HK" | "MO")) => "zh-Hant",
        _ => "zh-Hans",
    }
}

/// Returns the catalogue for an English request.
fn english_catalogue(region: Option<&'static str>) -> &'static str {
    match region {
        Some("US") | None => "en-US",
        Some(_) => "en-GB",
    }
}

/// Returns the catalogue for a Spanish request.
fn spanish_catalogue(region: Option<&'static str>) -> &'static str {
    match region {
        Some("ES") | None => "es-ES",
        Some(_) => "es-419",
    }
}

/// Returns the catalogue for a Portuguese request.
fn portuguese_catalogue(region: Option<&'static str>) -> &'static str {
    match region {
        Some("BR") => "pt-BR",
        _ => "pt-PT",
    }
}

proptest! {
    /// Every sampled request resolves to a catalogue the harness ships.
    #[test]
    fn generated_requests_resolve_to_a_shipped_catalogue(request in locale_request()) {
        let parsed = parse_request(&request)?;
        let resolved = resolve_catalogue(&parsed).tag();

        prop_assert!(
            shipped_catalogues()
                .iter()
                .any(|catalogue| catalogue.tag() == resolved),
            "{} resolved to unregistered catalogue {resolved}",
            request.to_tag()
        );
    }

    /// The published rules hold and the same request resolves the same way.
    #[test]
    fn documented_language_rules_hold_and_repeat(request in locale_request()) {
        let parsed = parse_request(&request)?;
        let resolved = resolve_catalogue(&parsed).tag();
        let expected = expected_catalogue(&request);

        prop_assert_eq!(resolved, expected, "for {}", request.to_tag());

        let reparsed = parse_request(&request)?;
        prop_assert_eq!(
            resolve_catalogue(&reparsed).tag(),
            resolved,
            "repeated resolution for {}",
            request.to_tag()
        );
    }
}
