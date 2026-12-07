//! Property tests for locale-to-catalogue resolution.
//!
//! The example table in `tests/locale_selection.rs` pins representative
//! requests. These properties exercise arbitrary valid language identifiers:
//! every request resolves to a catalogue the harness ships, and the published
//! per-language rules hold across generated script and region subtags.

use i18n_embed::unic_langid::LanguageIdentifier;
use proptest::prelude::*;
use spycatcher_harness::i18n::{resolve_catalogue, shipped_catalogues};

/// One generated locale request before it is parsed.
#[derive(Clone, Debug)]
struct LocaleRequest {
    /// Primary language subtag.
    language: &'static str,
    /// Optional script subtag.
    script: Option<&'static str>,
    /// Optional region subtag.
    region: Option<&'static str>,
}

impl LocaleRequest {
    /// Renders the request as BCP 47 text in language-script-region order.
    fn to_tag(&self) -> String {
        let mut tag = self.language.to_owned();
        for subtag in [self.script, self.region].into_iter().flatten() {
            tag.push('-');
            tag.push_str(subtag);
        }
        tag
    }
}

/// Language subtags with a documented rule or a single shipped catalogue.
fn language() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("cy"),
        Just("de"),
        Just("en"),
        Just("es"),
        Just("fr"),
        Just("gd"),
        Just("nb"),
        Just("no"),
        Just("pt"),
        Just("tlh"),
        Just("zh"),
    ]
}

/// Script subtags, including the two the Chinese rule distinguishes.
fn script() -> impl Strategy<Value = Option<&'static str>> {
    prop_oneof![Just(None), Just(Some("Hans")), Just(Some("Hant"))]
}

/// Region subtags named by the rules, plus unnamed and other regions.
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
    ]
}

/// Builds a request from generated language, script, and region subtags.
fn locale_request() -> impl Strategy<Value = LocaleRequest> {
    (language(), script(), region()).prop_map(|(language, script, region)| LocaleRequest {
        language,
        script,
        region,
    })
}

/// Parses generated BCP 47 text, failing the property if the generator is wrong.
fn parse_request(request: &LocaleRequest) -> Result<LanguageIdentifier, TestCaseError> {
    let tag = request.to_tag();
    tag.parse()
        .map_err(|error| TestCaseError::fail(format!("{tag} must parse: {error}")))
}

/// Returns the catalogue the published rules assign to `request`.
///
/// A script subtag matters only to the Chinese rule; every other language
/// ignores it and follows its region or bare-language default.
fn expected_catalogue(request: &LocaleRequest) -> &'static str {
    match request.language {
        "cy" | "de" | "fr" | "gd" | "nb" => request.language,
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
    /// Every generated request resolves to a catalogue the harness ships.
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

    /// The published language rules hold for generated script and region subtags.
    #[test]
    fn documented_language_rules_hold(request in locale_request()) {
        let parsed = parse_request(&request)?;
        let resolved = resolve_catalogue(&parsed).tag();
        let expected = expected_catalogue(&request);

        prop_assert_eq!(resolved, expected, "for {}", request.to_tag());
    }
}
