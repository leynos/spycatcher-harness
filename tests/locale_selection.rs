//! Selection and rendering tests for the shipped locale catalogues.
//!
//! Help text takes its catalogue from the command-line localizer and harness
//! errors take theirs from the injected language loader. These tests pin the
//! catalogue a requested locale resolves to, and prove every shipped locale
//! renders from its own catalogue on both surfaces.

use i18n_embed::{LanguageLoader, fluent::FluentLanguageLoader, unic_langid::LanguageIdentifier};
use ortho_config::LocalizationArgs;
use rstest::rstest;
use spycatcher_harness::{
    HarnessError,
    cli::localizer::build_cli_localizer,
    i18n::{
        HarnessLocalizations,
        SOURCE_LOCALE_TAG,
        ShippedCatalogue,
        localize_harness_error,
        resolve_catalogue,
        shipped_catalogues,
    },
};

/// Result type for helpers, which must not panic outside a test body.
type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

/// Cassette name interpolated into the rendered harness error.
const CASSETTE_NAME: &str = "session.json";

/// Argument interpolated into the rendered parse error.
const UNKNOWN_ARGUMENT: &str = "--not-a-flag";

/// One documented locale-resolution case.
///
/// The request and its expected catalogue travel together, so a failing table
/// row reports both values without a three-string assertion helper.
#[derive(Clone, Copy, Debug)]
struct Case {
    /// Locale tag a user could request.
    requested: &'static str,
    /// Shipped catalogue tag the request must select.
    expected: &'static str,
}

/// Command-line messages whose selected catalogue these tests inspect.
#[derive(Clone, Copy, Debug)]
enum CliMessage {
    /// Parse error for an unrecognized argument.
    UnknownArgument,
    /// `record` subcommand description rendered in help.
    RecordAbout,
}

impl CliMessage {
    /// Catalogue identifier `OrthoConfig` requests for this message.
    const fn id(self) -> &'static str {
        match self {
            Self::UnknownArgument => "clap-error-unknown-argument",
            Self::RecordAbout => "cli.record.about",
        }
    }
}

/// Parses a locale tag used as test input.
fn locale(tag: &str) -> TestResult<LanguageIdentifier> { Ok(tag.parse()?) }

/// Builds a loader the way the binary does: the requested locale's shipped
/// catalogue first, with the source catalogue as the Fluent fallback.
fn loader_for(requested: &LanguageIdentifier) -> TestResult<FluentLanguageLoader> {
    let shipped = locale(resolve_catalogue(requested).tag())?;
    let loader = FluentLanguageLoader::new("spycatcher-harness", locale(SOURCE_LOCALE_TAG)?);
    loader.load_languages(&HarnessLocalizations, &[shipped])?;
    Ok(loader)
}

/// Renders the cassette-not-found error through a loader for `tag`.
fn rendered_harness_error(tag: &LanguageIdentifier) -> TestResult<String> {
    let error = HarnessError::CassetteNotFound {
        cassette_name: CASSETTE_NAME.to_owned(),
    };
    Ok(localize_harness_error(&loader_for(tag)?, &error))
}

/// Renders one command-line message through the localizer for `tag`.
fn rendered_cli_message(
    tag: &LanguageIdentifier,
    message: CliMessage,
) -> TestResult<Option<String>> {
    let mut args = LocalizationArgs::new();
    args.insert("argument", UNKNOWN_ARGUMENT.into());
    Ok(build_cli_localizer(tag.clone()).lookup(message.id(), Some(&args)))
}

/// Returns true when the catalogue is expected to differ from the source.
fn is_translation(catalogue: &ShippedCatalogue) -> bool { !catalogue.tag().starts_with("en") }

/// Collects one finding per shipped catalogue that `check` rejects.
fn catalogue_findings(
    check: impl Fn(&ShippedCatalogue) -> TestResult<Option<String>>,
) -> TestResult<Vec<String>> {
    let mut findings = Vec::new();
    for catalogue in shipped_catalogues() {
        if let Some(finding) = check(catalogue)? {
            findings.push(format!("{}: {finding}", catalogue.tag()));
        }
    }
    Ok(findings)
}

/// Fails with every finding listed, so one run reports all affected locales.
///
/// Assertions live here because the tests return `Result` for their fallible
/// setup, and a `Result` function must not panic.
#[track_caller]
fn assert_no_findings(findings: &[String], expectation: &str) {
    assert!(
        findings.is_empty(),
        "{expectation}:\n{}",
        findings.join("\n")
    );
}

/// Reports a harness error that lost its argument or rendered source text.
fn check_harness_error(catalogue: &ShippedCatalogue) -> TestResult<Option<String>> {
    let tag = locale(catalogue.tag())?;
    let rendered = rendered_harness_error(&tag)?;
    if !rendered.contains(CASSETTE_NAME) {
        return Ok(Some(format!("argument missing from {rendered:?}")));
    }
    let source_text = rendered_harness_error(&locale(SOURCE_LOCALE_TAG)?)?;
    Ok((is_translation(catalogue) && rendered == source_text)
        .then(|| format!("rendered the source text {rendered:?}")))
}

/// Reports a CLI message that is missing, lost a required argument, or
/// rendered source text.
fn check_cli_message(
    catalogue: &ShippedCatalogue,
    message: CliMessage,
    required_argument: Option<&str>,
) -> TestResult<Option<String>> {
    let tag = locale(catalogue.tag())?;
    let Some(rendered) = rendered_cli_message(&tag, message)? else {
        return Ok(Some(format!("{} did not render", message.id())));
    };
    if required_argument.is_some_and(|argument| !rendered.contains(argument)) {
        return Ok(Some(format!("argument missing from {rendered:?}")));
    }
    let source_text = rendered_cli_message(&locale(SOURCE_LOCALE_TAG)?, message)?;
    let is_source_text = Some(rendered.clone()) == source_text;
    Ok((is_translation(catalogue) && is_source_text)
        .then(|| format!("rendered the source text {rendered:?}")))
}

/// Reports a parse error that is missing, lost its argument, or rendered
/// source text.
fn check_parse_error(catalogue: &ShippedCatalogue) -> TestResult<Option<String>> {
    check_cli_message(
        catalogue,
        CliMessage::UnknownArgument,
        Some(UNKNOWN_ARGUMENT),
    )
}

/// Reports a subcommand description that is missing or rendered source text.
///
/// The dotted identifier is the form `OrthoConfig` requests, so this also
/// covers identifier normalization for catalogues built without its embedded
/// defaults.
fn check_subcommand_help(catalogue: &ShippedCatalogue) -> TestResult<Option<String>> {
    check_cli_message(catalogue, CliMessage::RecordAbout, None)
}

/// Pins the catalogue each representative request resolves to.
///
/// The translator's guide publishes this table. A case that changes here
/// changes what users see, so update the guide with it.
#[rstest]
#[case::exact_language(Case { requested: "cy", expected: "cy" })]
#[case::exact_region(Case { requested: "pt-BR", expected: "pt-BR" })]
#[case::exact_script(Case { requested: "zh-Hant", expected: "zh-Hant" })]
#[case::region_of_single_catalogue(Case { requested: "fr-CA", expected: "fr" })]
#[case::unshipped_language_with_script(Case { requested: "sr-Cyrl-RS", expected: "en-US" })]
#[case::region_of_german(Case { requested: "de-AT", expected: "de" })]
#[case::bare_english(Case { requested: "en", expected: "en-US" })]
#[case::english_other_region(Case { requested: "en-AU", expected: "en-GB" })]
#[case::bare_spanish(Case { requested: "es", expected: "es-ES" })]
#[case::spanish_other_region(Case { requested: "es-MX", expected: "es-419" })]
#[case::bare_portuguese(Case { requested: "pt", expected: "pt-PT" })]
#[case::portuguese_other_region(Case { requested: "pt-AO", expected: "pt-PT" })]
#[case::bare_chinese(Case { requested: "zh", expected: "zh-Hans" })]
#[case::chinese_mainland(Case { requested: "zh-CN", expected: "zh-Hans" })]
#[case::chinese_singapore(Case { requested: "zh-SG", expected: "zh-Hans" })]
#[case::chinese_taiwan(Case { requested: "zh-TW", expected: "zh-Hant" })]
#[case::chinese_hong_kong(Case { requested: "zh-HK", expected: "zh-Hant" })]
#[case::chinese_script_with_region(Case { requested: "zh-Hant-HK", expected: "zh-Hant" })]
#[case::chinese_script_wins_over_region(Case { requested: "zh-Hans-TW", expected: "zh-Hans" })]
#[case::norwegian_macrolanguage(Case { requested: "no", expected: "nb" })]
#[case::bokmal_with_region(Case { requested: "nb-NO", expected: "nb" })]
#[case::nynorsk_is_not_bokmal(Case { requested: "nn", expected: "en-US" })]
#[case::unshipped_language(Case { requested: "tlh", expected: "en-US" })]
fn requests_resolve_to_the_documented_catalogue(#[case] case: Case) {
    let requested =
        locale(case.requested).expect("each resolution case must hold a valid locale tag");
    let resolved = resolve_catalogue(&requested).tag();

    assert_eq!(
        resolved, case.expected,
        "{} should resolve to the {} catalogue",
        case.requested, case.expected
    );
}

/// Proves every shipped locale resolves to its own catalogue.
#[test]
fn shipped_tags_resolve_to_their_own_catalogue() -> TestResult<()> {
    let findings = catalogue_findings(|catalogue| {
        let resolved = resolve_catalogue(&locale(catalogue.tag())?).tag();
        Ok((resolved != catalogue.tag()).then(|| format!("resolved to {resolved}")))
    })?;

    assert_no_findings(
        &findings,
        "each shipped tag must resolve to its own catalogue",
    );
    Ok(())
}

/// Proves harness errors render from each locale's catalogue with their
/// arguments interpolated.
#[test]
fn harness_errors_render_in_every_shipped_locale() -> TestResult<()> {
    let findings = catalogue_findings(check_harness_error)?;

    assert_no_findings(
        &findings,
        "harness errors must render from each locale's catalogue",
    );
    Ok(())
}

/// Proves parse errors render from each locale's catalogue, including the
/// locales for which `OrthoConfig` embeds no default copy.
#[test]
fn parse_errors_render_in_every_shipped_locale() -> TestResult<()> {
    let findings = catalogue_findings(check_parse_error)?;

    assert_no_findings(
        &findings,
        "parse errors must render from each locale's catalogue",
    );
    Ok(())
}

/// Proves subcommand help renders from each locale's catalogue.
#[test]
fn subcommand_help_renders_in_every_shipped_locale() -> TestResult<()> {
    let findings = catalogue_findings(check_subcommand_help)?;

    assert_no_findings(
        &findings,
        "subcommand help must render from each locale's catalogue",
    );
    Ok(())
}
