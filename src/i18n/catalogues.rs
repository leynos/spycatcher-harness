//! Registry of the Fluent catalogues shipped with the harness.
//!
//! [`HarnessLocalizations`](super::HarnessLocalizations) embeds the whole
//! `i18n/` tree for loader-injected rendering, but an embedded directory
//! cannot say which locales the project deliberately ships. This module names
//! them, so a tag without a catalogue on disk fails to compile and callers
//! that need a `'static` catalogue, such as the command-line localizer, do
//! not re-read the embedded assets. Locale negotiation and fallback policy
//! stay with the application; this registry only states what exists.

/// The locale whose catalogue defines the message set every other catalogue
/// must match.
pub const SOURCE_LOCALE_TAG: &str = "en-US";

/// One shipped Fluent catalogue and the locale tag it is registered under.
///
/// # Examples
///
/// ```rust
/// use spycatcher_harness::i18n::source_catalogue;
///
/// let source = source_catalogue();
/// assert_eq!(source.tag(), "en-US");
/// assert!(source.source().contains("cli-about"));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShippedCatalogue {
    /// BCP 47 tag, matching the catalogue's directory name under `i18n/`.
    tag: &'static str,
    /// Fluent Translation List source text of the catalogue.
    source: &'static str,
}

impl ShippedCatalogue {
    /// Returns the BCP 47 tag the catalogue is registered under.
    #[must_use]
    pub const fn tag(&self) -> &'static str { self.tag }

    /// Returns the catalogue's Fluent Translation List source text.
    #[must_use]
    pub const fn source(&self) -> &'static str { self.source }
}

/// Embeds the catalogue for one tag from its `i18n/<tag>/` directory.
macro_rules! catalogue {
    ($tag:literal) => {
        ShippedCatalogue {
            tag: $tag,
            source: include_str!(concat!("../../i18n/", $tag, "/spycatcher-harness.ftl")),
        }
    };
}

/// Catalogue for [`SOURCE_LOCALE_TAG`], kept apart so the fallback of last
/// resort needs no fallible registry search.
const SOURCE_CATALOGUE: ShippedCatalogue = catalogue!("en-US");

/// Every shipped catalogue, in tag order.
const SHIPPED_CATALOGUES: &[ShippedCatalogue] = &[
    catalogue!("ar"),
    catalogue!("cs"),
    catalogue!("cy"),
    catalogue!("da"),
    catalogue!("de"),
    catalogue!("el"),
    catalogue!("en-GB"),
    SOURCE_CATALOGUE,
    catalogue!("es-419"),
    catalogue!("es-ES"),
    catalogue!("fa"),
    catalogue!("fi"),
    catalogue!("fr"),
    catalogue!("gd"),
    catalogue!("he"),
    catalogue!("hi"),
    catalogue!("hu"),
    catalogue!("id"),
    catalogue!("it"),
    catalogue!("ja"),
    catalogue!("ko"),
    catalogue!("nb"),
    catalogue!("nl"),
    catalogue!("pl"),
    catalogue!("pt-BR"),
    catalogue!("pt-PT"),
    catalogue!("ro"),
    catalogue!("ru"),
    catalogue!("sv"),
    catalogue!("th"),
    catalogue!("tr"),
    catalogue!("uk"),
    catalogue!("vi"),
    catalogue!("zh-Hans"),
    catalogue!("zh-Hant"),
];

/// Returns every catalogue the harness ships, in tag order.
///
/// # Examples
///
/// ```rust
/// use spycatcher_harness::i18n::shipped_catalogues;
///
/// let tags: Vec<&str> = shipped_catalogues()
///     .iter()
///     .map(|catalogue| catalogue.tag())
///     .collect();
/// assert!(tags.contains(&"cy"));
/// assert!(tags.contains(&"zh-Hant"));
/// ```
#[must_use]
pub const fn shipped_catalogues() -> &'static [ShippedCatalogue] { SHIPPED_CATALOGUES }

/// Returns the source catalogue, which renders when no better match exists.
///
/// # Examples
///
/// ```rust
/// use spycatcher_harness::i18n::{SOURCE_LOCALE_TAG, source_catalogue};
///
/// assert_eq!(source_catalogue().tag(), SOURCE_LOCALE_TAG);
/// ```
#[must_use]
pub const fn source_catalogue() -> &'static ShippedCatalogue { &SOURCE_CATALOGUE }
