# Architectural decision record (ADR) 0003: Resolve locales to shipped catalogues with per-language rules

## Status

Accepted on 2026-12-06: map each requested locale to one shipped catalogue with
a deterministic resolver that carries explicit rules for the languages shipping
more than one catalogue, and use it for both localization phases.

## Date

2026-12-06

## Context and problem statement

The harness shipped a single `en-US` catalogue until translated catalogues were
added for 34 further locales. Several languages now ship two catalogues that
differ in substance: `en-GB` and `en-US`, `es-419` and `es-ES`, `pt-BR` and
`pt-PT`, and `zh-Hans` and `zh-Hant`.

Two components choose a catalogue. The command-line localizer renders help,
version, and parse-error text before configuration is merged, and it embedded
the `en-US` catalogue directly, whatever locale was requested. The startup
language loader renders harness error messages and selected its catalogues
through `i18n_embed::select`, which negotiates with the filtering strategy of
`fluent-langneg`.

That negotiation treats the catalogues of one language as interchangeable. It
removes the region from a request and takes the first catalogue of the
language, and its built-in table of likely subtags is a small stand-in for the
Unicode data. Reading the algorithm shows that `zh-TW` reaches the Simplified
Chinese catalogue, `es-MX` reaches European Spanish, and `pt-AO` reaches
Brazilian Portuguese. A loader whose fallback locale had no catalogue also
failed startup with a language-not-available error.

## Decision drivers

- A reader must never receive a different script or regional variant from the
  one requested when the right one ships.
- Help text and harness errors must agree on the catalogue for a request.
- The outcome for a request must be readable from the repository, and stable
  across dependency updates.
- The sibling project Netsuke ships the same locales, and operators use both
  tools.

## Options considered

| Option                                                  | Variant safety                                  | Consistency between phases        | Cost                                       |
| ------------------------------------------------------- | ----------------------------------------------- | --------------------------------- | ------------------------------------------ |
| Keep `fluent-langneg` filtering for both phases         | Wrong variant for several common regional tags  | Consistent                        | One direct dependency for the command line |
| Filtering negotiation with full likely-subtags data     | Correct for script, not for `es-419` or `pt-PT` | Consistent                        | A larger dependency and data set           |
| Deterministic resolver with per-language rules (chosen) | Correct for every shipped variant, by rule      | Consistent, one function for both | A rule to maintain for each split language |

_Table 1: Options for matching a requested locale to a shipped catalogue._

## Decision outcome

`spycatcher_harness::i18n::resolve_catalogue` maps a requested locale to one
shipped catalogue. It tries the exact tag, then the rule for the language, then
the language's only catalogue, then `en-US`. The rules are those Netsuke uses:

- `en`: `en-US` for the bare tag and the United States; `en-GB` for every
  other region.
- `es`: `es-ES` for the bare tag and Spain; `es-419` for every other region.
- `pt`: `pt-BR` for Brazil; `pt-PT` for the bare tag and every other region.
- `zh`: a script subtag wins; otherwise `zh-Hant` for Taiwan, Hong Kong, and
  Macau, and `zh-Hans` for everything else.
- `no`: the Bokmål catalogue, `nb`.

The command-line localizer builds its catalogue from the resolver's result. The
startup language loader resolves its requested and fallback locales through the
same function and then loads exactly those catalogues, without a second
negotiation. The registry of shipped catalogues in `src/i18n/catalogues.rs` is
the resolver's only source of tags.

The resolver is a pure function in the library. Which locales to request, and
in what order, remains an application decision, as the
[localization architecture](../spycatcher-harness-design.md#localization-architecture)
requires.

## Consequences

- A regional or script request reaches the intended variant on both surfaces,
  and `tests/locale_selection.rs` pins a case for each rule.
- A request with no matching catalogue resolves to `en-US`. A
  `fallback_locale` that names such a locale no longer fails startup; an
  identifier that does not parse still does.
- The startup plan resolves the requested and fallback locales independently.
  A requested locale with no matching catalogue therefore resolves to `en-US`
  before the configured fallback is considered: `en-US` is the primary
  catalogue, and the fallback supplies only messages the primary lacks. This
  differs from the pre-0.2.0 selector, which skipped a request with no matching
  catalogue and selected the fallback. A caller that needs a shipped fallback
  for an unmatched request should name it as the requested locale. The startup
  loader tests pin this precedence.
- The command-line localizer now renders translated help for every shipped
  locale. Before this decision it rendered `en-US` text for English and
  Japanese requests and stock `clap` text for every other language.
- A language that gains a second catalogue needs a rule, because the
  single-catalogue step stops applying to it. The
  [translator's guide](../translators-guide.md#fallback-behaviour) documents
  the rules and the steps for adding one.
- The early locale phase still considers one locale, the first valid value of
  `SPYCATCHER_HARNESS_LOCALE` and `SPYCATCHER_HARNESS_FALLBACK_LOCALE`, and
  does not read `--locale`. That limitation is unchanged.

## Known risks and limitations

- The rules encode judgements about regions, such as serving `pt-PT` to
  Portuguese-speaking regions other than Brazil. They can be revised by editing
  one table and its tests.
- Nynorsk (`nn`) does not fall back to Bokmål; it resolves to `en-US` until a
  Nynorsk catalogue ships.
