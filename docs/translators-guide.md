# Spycatcher Harness translator's guide

This guide explains how the Spycatcher Harness message catalogues are stored,
selected, and validated, and how to add or update a translation. It owns the
locale registry, the fallback behaviour, the Fluent mechanics, and the
contribution workflow. Voice, tone, and writing mechanics live in the
[localization style guide](localization-styleguide.md); terminology and
per-locale register live in the
[localization glossary](localization-glossary.md). Read both before translating.

Statements about behaviour describe the implementation at the revision that
introduced this guide. Where a behaviour is a known limitation rather than a
decision, the text says so.

## 1. Introduction

Spycatcher Harness uses [Project Fluent](https://projectfluent.org/) for its
user-facing text. `en-US` is the source locale: its catalogue,
`i18n/en-US/spycatcher-harness.ftl`, defines the message set that every other
catalogue must match.

Two surfaces are localized, and each selects its locale separately because
command-line parsing happens before configuration has been merged:

- **Help, version, and parse errors.** The binary chooses a locale before it
  parses the command line. `early_locale_plan` in `src/cli/localizer.rs` reads
  `SPYCATCHER_HARNESS_LOCALE`; when that variable is absent or is not a valid
  language identifier it reads `SPYCATCHER_HARNESS_FALLBACK_LOCALE`; when
  neither yields a valid identifier it uses `en-US`. The `--locale` flag cannot
  influence this phase, because the flag has not been parsed yet.
- **Harness error messages.** After the command line, environment, and
  configuration files have been merged, `build_language_loader` in
  `src/bin/spycatcher_harness/startup_localization.rs` builds one language
  loader from the merged `locale` and `fallback_locale` settings. The
  precedence for those settings is the ordinary configuration precedence:
  `--locale` and `--fallback-locale`, then the
  `SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_LOCALIZATION__LOCALE` and
  `…__FALLBACK_LOCALE` environment variables, then the
  `[cmds.<subcommand>.localization]` configuration table, then the built-in
  default of no preferred locale and an `en-US` fallback.

Neither phase reads the operating system's locale. The
[user's guide](users-guide.md#localized-cli-help-version-and-parse-errors)
describes these settings from the operator's point of view.

Setting `SPYCATCHER_HARNESS_DISABLE_LOCALIZATION` to `1`, `true`, `yes`, or
`on` bypasses the catalogues for help, version, and parse errors and prints
stock `clap` text.
[ADR 0001](adrs/adr-0001-add-a-diagnostic-switch-for-cli-localization.md)
records that decision.

### Shipped locales

The registry described in the next section is the authority for this list;
Table 1 summarizes it.

| Script family | Tags                                                                                                                                                        |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Latin         | `cs`, `cy`, `da`, `de`, `en-GB`, `en-US`, `es-419`, `es-ES`, `fi`, `fr`, `gd`, `hu`, `id`, `it`, `nb`, `nl`, `pl`, `pt-BR`, `pt-PT`, `ro`, `sv`, `tr`, `vi` |
| Cyrillic      | `ru`, `uk`                                                                                                                                                  |
| Greek         | `el`                                                                                                                                                        |
| Right-to-left | `ar`, `fa`, `he`                                                                                                                                            |
| Devanagari    | `hi`                                                                                                                                                        |
| Thai          | `th`                                                                                                                                                        |
| CJK           | `ja`, `ko`, `zh-Hans`, `zh-Hant`                                                                                                                            |

_Table 1: Locales Spycatcher Harness ships, by script family._

Every catalogue other than `en-US` is a first-draft translation that has not
yet been reviewed by a native speaker. The
[glossary](localization-glossary.md#review-status) records that status and the
open questions for each locale.

## 2. The locale registry

`src/i18n/catalogues.rs` owns the list of shipped locales. Each entry embeds
its catalogue with `include_str!`, so a tag without a catalogue on disk fails
to compile. `shipped_catalogues()` exposes the list, and `source_catalogue()`
returns the `en-US` entry.

The catalogues reach the program by two routes, and a test keeps them in step:

- `HarnessLocalizations` in `src/i18n/mod.rs` embeds the whole `i18n/` directory
  for the language loader that renders harness error messages. Any directory
  under `i18n/` becomes available to that loader, registered or not.
- The command-line localizer takes its catalogue from the registry.

`tests/locale_catalogues.rs` therefore names the tags a third time, in
`EXPECTED_SHIPPED_TAGS`, as an independent oracle. One test compares the
registry with that list and another compares the embedded directories with it,
so a locale added to, or dropped from, only one route fails the suite.

Adding a locale means creating `i18n/<tag>/spycatcher-harness.ftl`, adding the
tag to the registry in `src/i18n/catalogues.rs`, and adding it to
`EXPECTED_SHIPPED_TAGS`, each in tag order.

### Fallback behaviour

Selection and per-message fallback are separate mechanisms.

**Selection.** `resolve_catalogue` in `src/i18n/resolution.rs` maps a requested
locale to one shipped catalogue, and both surfaces use it:
`build_cli_localizer` for help text, and `load_selected_catalogue` in the
binary for the requested and fallback locales of harness errors. It tries, in
order:

1. The exact tag.
2. The rule for the language, where Table 2 gives one.
3. The only catalogue for the language, so `fr-CA` uses `fr`.
4. `en-US`.

| Language | Rule                                                                                           |
| -------- | ---------------------------------------------------------------------------------------------- |
| `en`     | `en-US` for the bare tag and the United States; `en-GB` for every other region                 |
| `es`     | `es-ES` for the bare tag and Spain; `es-419` for every other region                            |
| `pt`     | `pt-BR` for Brazil; `pt-PT` for the bare tag and every other region                            |
| `zh`     | A script subtag wins; otherwise `zh-Hant` for TW, HK and MO, and `zh-Hans` for everything else |
| `no`     | `nb`, the Bokmål catalogue                                                                     |

_Table 2: Per-language selection rules._

The rules exist because these variants differ in substance. Generic language
negotiation treats every catalogue of a language as interchangeable, which
would send a request for `zh-TW` to the Simplified Chinese catalogue and one for
`es-MX` to European Spanish. A language that gains a second catalogue needs a
rule of its own, because step 3 applies only while a language ships exactly
one. The rules follow those of the sibling project Netsuke, so the two tools
resolve a locale the same way;
[ADR 0003](adrs/adr-0003-resolve-locales-to-shipped-catalogues-with-per-language-rules.md)
records the decision. `tests/locale_selection.rs` pins a case for each rule.

A request with no matching catalogue is not an error: it resolves to `en-US`.
Nynorsk (`nn`) is such a locale; it does not fall back to Bokmål.

**Per-message fallback.** The harness error loader holds the catalogue resolved
for the requested locale and the one resolved for the fallback locale, and
Fluent renders a message from the second when the first lacks it. If neither
catalogue has the message, `localize_harness_error` returns the error's
untranslated `Display` text and logs the missing message identifier at debug
level. The command-line localizer holds a single catalogue; a message it lacks
renders as stock `clap` text. Because the catalogue tests require every shipped
catalogue to carry the full message set, per-message fallback is a safety net,
not a translation strategy.

The requested locale is resolved before the fallback. A request with no
matching catalogue therefore resolves to `en-US`, and the configured fallback
is consulted only for messages `en-US` lacks. This precedence is recorded in
[ADR 0003](adrs/adr-0003-resolve-locales-to-shipped-catalogues-with-per-language-rules.md);
name the desired locale as the requested locale when it must render.

## 3. File structure

Catalogues live under `i18n/`, one directory per tag, each holding one file:

```plaintext
i18n/
├── cy/
│   └── spycatcher-harness.ftl
├── en-US/
│   └── spycatcher-harness.ftl
├── gd/
│   └── spycatcher-harness.ftl
└── …
```

The file name must be `spycatcher-harness.ftl`: the language loader derives it
from the `spycatcher-harness` Fluent domain. Translators edit only the file for
their locale. Nothing is generated from the catalogues.

### Fluent Translation List format

A Fluent Translation List (FTL) file is a sequence of messages:

```ftl
# A comment describing the message for translators.
harness-error-cassette-not-found = cassette not found: { $cassette_name }
```

The source catalogue uses plain messages only. It has no attributes, no terms,
and no select expressions, and the catalogue tests reject them in every locale;
section 6 explains why. Comments are permitted.

A message can span lines. Continuation lines are indented, and Fluent removes
the indentation the lines share:

```ftl
cli-long_about =
    Deterministic record/replay harness for LLM API testing.
    { $binary } records upstream LLM API traffic into cassettes, replays
    cassette responses for repeatable tests, and verifies cassette integrity
    before those cassettes are used in automation.
```

A continuation line that begins with `[`, `*`, or `.` would be read as Fluent
syntax rather than text. The source therefore writes the square brackets of its
configuration example as the string literals `{ "[" }` and `{ "]" }`. Copy
those lines unchanged.

## 4. Message identifier conventions

Message identifiers are lower-case words joined by hyphens, grouped by a family
prefix. Table 3 lists the families.

| Family            | Purpose                                         | Example                            | Defined by                                 |
| ----------------- | ----------------------------------------------- | ---------------------------------- | ------------------------------------------ |
| `harness-error-*` | Harness errors raised while starting or serving | `harness-error-cassette-not-found` | Constants in `src/i18n/mod.rs`             |
| `cli-*`           | Command help, usage, and version text           | `cli-record-about`                 | `LocalizeCmd` in `src/cli/localize_cmd.rs` |
| `clap-error-*`    | Command-line parse errors                       | `clap-error-unknown-argument`      | The `ortho_config` crate                   |

_Table 3: Message families and where their identifiers come from._

The `cli-*` identifiers are derived, not handwritten. `ortho_config` asks for a
dotted path such as `cli.record.about`, built from the root `cli` and the
subcommand name, and normalizes the dots to hyphens before it consults the
catalogue; an underscore inside a segment, as in `cli-long_about` and
`cli-after_long_help`, is part of the field name and stays. The `clap-error-*`
identifiers are `clap-error-` followed by the kebab-case name of the `clap`
error kind.

Never rename an identifier in a translation. The identifier is the contract
between the catalogue and the program.

## 5. Variable usage

A placeable such as `{ $cassette_name }` is replaced with a value at run time.
A translation may move a placeable to suit the target language's grammar, but
it must use exactly the variables the source message uses: the catalogue tests
compare the set of variable names in every message with the source.

Every argument reaches Fluent as a string. `harness_error_message` in
`src/i18n/mod.rs` converts numbers with `to_string`, and `ortho_config` passes
`clap` context values as text. Numbers are therefore not reformatted for the
locale: `{ $interaction_id }` renders the same digits everywhere.

| Family            | Variable             | Content                                                          |
| ----------------- | -------------------- | ---------------------------------------------------------------- |
| `harness-error-*` | `$message`           | Untranslated English detail produced by the program              |
| `harness-error-*` | `$source`            | Untranslated error text from the operating system or HTTP client |
| `harness-error-*` | `$diff_summary`      | Untranslated English description of the request differences      |
| `harness-error-*` | `$cassette_name`     | Cassette file name, as configured                                |
| `harness-error-*` | `$interaction_id`    | Position of the interaction in the cassette                      |
| `harness-error-*` | `$expected_hash`     | Digest of the recorded request                                   |
| `harness-error-*` | `$observed_hash`     | Digest of the received request                                   |
| `harness-error-*` | `$found`             | Format version number read from the cassette                     |
| `harness-error-*` | `$supported`         | Format version number this build supports                        |
| `harness-error-*` | `$mode`              | Mode name as the program spells it, such as `Verify`             |
| `cli-*`           | `$binary`            | Executable name, `spycatcher-harness`                            |
| `cli-*`           | `$version`           | Version number                                                   |
| `clap-error-*`    | `$argument`          | Option or argument as typed, such as `--not-a-flag`              |
| `clap-error-*`    | `$value`             | Value as typed                                                   |
| `clap-error-*`    | `$valid_values`      | List of accepted values, joined by `clap`                        |
| `clap-error-*`    | `$subcommand`        | Subcommand as typed                                              |
| `clap-error-*`    | `$valid_subcommands` | Comma-separated subcommand names                                 |
| `clap-error-*`    | `$expected`, `$min`  | Required number of values                                        |
| `clap-error-*`    | `$actual`            | Number of values supplied                                        |

_Table 4: Variables by message family._

`$message`, `$source`, and `$diff_summary` carry English text the catalogues
cannot translate. Keep them at the end of the message, after the source's colon
or semicolon, and do not build grammar that depends on their content.

Fluent wraps each interpolated value in U+2068 FIRST STRONG ISOLATE and U+2069
POP DIRECTIONAL ISOLATE when the message also contains literal text. The
program supplies those characters; catalogues must not contain them.

## 6. Plural forms

No message in the source catalogue selects on a number, and no shipped
catalogue may introduce a select expression. This is a limitation of the
current argument types, not a judgement about any language: because every
argument is a string, a numeric selector such as `[one]` would never match and
Fluent would always render the default variant. The plural engine in the
dependency tree is `intl_pluralrules` 7.0.2, reached through `fluent-bundle`
0.16.0, but no shipped message exercises it.

Write messages so that they are correct for any number. The source does this by
placing the number after a label, as in
`unsupported cassette format version { $found }`, and translations should keep
that shape instead of making a noun agree with the value.

When a future message needs plural agreement, the argument must first be passed
as a number, and the catalogue tests must be extended to require each
language's plural categories. Raise that as a code change; do not work around
it in a catalogue.

## 7. Adding or updating a locale

The examples add Icelandic (`is`). A tag may also be a regional or script
variant of a language already shipped.

1. Read the [style guide](localization-styleguide.md) and the
   [glossary](localization-glossary.md).
2. Copy the source catalogue as a scaffold:

   ```sh
   mkdir -p i18n/is
   cp i18n/en-US/spycatcher-harness.ftl i18n/is/spycatcher-harness.ftl
   ```

   The copy is a starting point, not a translation. A test rejects a
   non-English catalogue whose prose is identical to the source.
3. Translate each message value. Keep every identifier, every variable, and
   the literal tokens listed in the
   [glossary](localization-glossary.md#literal-tokens).
4. Add a section for the locale to the
   [glossary](localization-glossary.md#locale-terminology), with its register
   notes and its term table.
5. Register the tag, in tag order, in `src/i18n/catalogues.rs` and in
   `EXPECTED_SHIPPED_TAGS` in `tests/locale_catalogues.rs`. If the language
   already ships a catalogue, add or extend its rule in `LANGUAGE_RULES` in
   `src/i18n/resolution.rs`, document it in Table 2, and add the requests that
   should reach each variant to the cases in `tests/locale_selection.rs`.
6. Add the tag to Table 1 in this guide.
7. Run the gates from the repository root:

   ```sh
   make check-fmt
   make lint
   make test
   make markdownlint
   ```

8. Render the result:

   ```sh
   SPYCATCHER_HARNESS_LOCALE=is cargo run -- --help
   SPYCATCHER_HARNESS_LOCALE=is cargo run -- replay --not-a-flag
   ```

   The first command should print the translated description and the translated
   subcommand summaries. The second should print the translated parse error
   after `clap`'s untranslated `error:` prefix.

To update an existing locale after the source catalogue changes, edit that
locale's file so that its identifiers and variables match the source again, and
revise its glossary section if a term changes. No registration step is needed.

## 8. Right-to-left locales

Arabic, Hebrew, and Persian ship right-to-left catalogues. Three separate
mechanisms affect how their text is displayed.

- **Interpolated values.** Fluent isolates each interpolated value, as section
  5 describes, so a left-to-right file name or option inside right-to-left
  prose keeps its own order. Translators do nothing for this.
- **Paragraph direction.** A terminal that implements the Unicode
  bidirectional algorithm takes a line's direction from its first strong
  character. Help text lines begin with the translation, so they take the
  translation's direction. Error messages do not: `clap` prints its untranslated
  `error:` prefix first, and the binary prints
  `Error: failed to start harness:` first, so a right-to-left error message is
  displayed inside a left-to-right line. This is a known limitation of the
  untranslated prefixes, not something a catalogue can correct.
- **Direction marks.** Catalogues must not contain bidirectional control
  characters: U+061C, U+200E, U+200F, U+202A to U+202E, and U+2066 to U+2069. A
  catalogue test rejects them in every locale. A leading U+200F RIGHT-TO-LEFT
  MARK could not change the direction of an error line that already begins with
  a Latin prefix, and an invisible character in a catalogue is hard to review.

The lines of the configuration example in `cli-after_long_help`, and the
`cli-usage` and `cli-version` messages, consist of Latin tokens only and are
displayed left to right in every locale.

The precedence line in `cli-after_long_help` needs particular care. It mixes
the Latin tokens `CLI` and `env` and the `>` separators with translated words,
and `>` is a mirrored character, so a terminal that applies the bidirectional
algorithm may display the chain in an order that is hard to read. The
right-to-left catalogues keep the source's logical order. How the line renders
is an open review question for each of those locales, to be settled by a native
reviewer looking at real terminal output, not by adding control characters.

Whether a terminal applies the bidirectional algorithm at all varies between
terminal emulators, so check right-to-left help output in the terminal the
translation is intended for.

## 9. Quality checklist

Technical checks, which the test suite enforces:

- [ ] Every message identifier from the source catalogue is present, in the
      same order, with no extra identifiers.
- [ ] Every message uses exactly the source message's variables.
- [ ] No attributes, terms, or select expressions.
- [ ] No bidirectional control characters.
- [ ] The literal tokens survive within each named message, and the
      configuration example keeps the expected TOML structure inside
      `cli-after_long_help`.
- [ ] A non-English catalogue is not a copy of the source.

The test extracts the example, including its first and last lines, from the
parsed `cli-after_long_help` value, parses it as TOML, and checks the
`cmds.record` and `cmds.record.upstream` values. The indentation and the
translated prose outside the example are not fixed.

Linguistic checks, which only a reviewer can make:

- [ ] Terminology follows the locale's glossary section.
- [ ] One address form and one register are used throughout.
- [ ] Error messages remain fragments that read correctly after an
      untranslated prefix.
- [ ] Message families stay parallel.
- [ ] The help text renders legibly, with line lengths that suit a terminal.
- [ ] The [style guide checklist](localization-styleguide.md#quality-checklist)
      passes.

Passing the technical checks does not show that a translation reads well, and a
fluent translation does not show that the program preserves its variables. Both
reviews are required.

## 10. Validation during the build and in continuous integration

Validation has two levels.

- **Compile time.** The registry embeds each catalogue with `include_str!`, so
  a registered tag whose file is missing fails the build. Nothing else is
  checked at compile time: a malformed or incomplete catalogue still compiles.
- **Test time.** `make test` runs the catalogue and selection tests described
  in section 11. Continuous integration runs `make all`, which includes
  `make test`, so an incomplete catalogue fails the pull request.

`make spelling` checks the repository's English prose. It is not a spelling
check for translated catalogues.

## 11. Testing translations

- **Catalogue contract** (`tests/locale_catalogues.rs`): the registry and the
  embedded directories both match the independent tag list; every catalogue
  parses; identifiers and variables match the source; no catalogue uses
  attributes, terms, select expressions, or bidirectional controls; the literal
  tokens survive; and no non-English catalogue copies the source.
- **Selection and rendering** (`tests/locale_selection.rs`): representative
  requests resolve to the catalogue the rules in Table 2 state, and every
  shipped locale renders a harness error, a parse error, and a subcommand
  description from its own catalogue with the arguments interpolated.
- **Binary** (`tests/binary_localization_e2e.rs`): the compiled binary prints
  translated help and parse errors when `SPYCATCHER_HARNESS_LOCALE` names a
  shipped locale or a region of one, renders a translated harness error for a
  non-English `--locale`, falls back to `en-US` help for a locale with no
  matching catalogue or an unset locale, and keeps help on the
  environment-driven early locale even when `--locale` names another catalogue.
  The unit tests in `src/bin/spycatcher_harness.rs` cover the same resolution
  for the startup language loader.
- **Library rendering** (`src/i18n/tests.rs`): each harness error renders from
  the `en-US` catalogue with Fluent's isolation marks intact, and an unloaded
  loader falls back to the untranslated text.

Run them with:

```sh
make test
```

These tests do not judge translation quality, and no test renders right-to-left
output in a terminal.

## 12. Resources

- [Localization style guide](localization-styleguide.md) and
  [localization glossary](localization-glossary.md).
- [Localizable Rust libraries with Fluent](localizable-rust-libraries-with-fluent.md),
  the architecture this project follows.
- [Fluent syntax guide](https://projectfluent.org/fluent/guide/).
- [Unicode isolation in Fluent](https://github.com/projectfluent/fluent.js/wiki/Unicode-Isolation).
- [CLDR plural rules](https://cldr.unicode.org/index/cldr-spec/plural-rules),
  for when numeric arguments are introduced.
- [Microsoft localization style guides](https://learn.microsoft.com/en-us/globalization/reference/microsoft-style-guides),
  a reference corpus for locale register.
- [Netsuke's translator guide](https://github.com/leynos/netsuke/blob/main/docs/translators-guide.md),
  the sibling project whose document structure this guide follows.
