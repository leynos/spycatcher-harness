# Spycatcher Harness localization glossary

<!-- markdownlint-disable-file MD060 -->

<!-- MD060 (table-column-style) is suppressed for this file only. Table padding
is owned by the repository formatter (`mdtablefix`, run by `make fmt`), whose
column widths disagree with MD060's display-width model for the Arabic,
Persian, Devanagari, and Thai text in the per-locale tables below. The rule
stays enabled everywhere else. -->

This document is the source of truth for Spycatcher Harness terminology in
every locale. It records the preferred, allowed, and forbidden forms of each
source term, lists the literal tokens that never change, explains which terms
resist translation and why, and gives each shipped locale's register notes and
term mappings. It complements the
[localization style guide](localization-styleguide.md), which owns voice, tone,
and writing mechanics, and the [translator's guide](translators-guide.md),
which owns the locale registry, fallback behaviour, and Fluent mechanics.

## Schema

Each row of a terminology table is one term record, in four columns:

- `title`: the canonical source term or concept. Locale tables use the same
  title as the source record, so that a mapping can be traced back to it.
- `preferred`: the form translators must use in the stated context.
- `allowed`: acceptable alternatives, separated by semicolons.
- `forbidden`: forms that must not be used, separated by semicolons, each
  with its reason.

An em dash (—) means the set is empty: there are no alternatives, or nothing is
forbidden. It never means that a decision is pending. Open questions are
recorded in the prose beside a table, not in its cells.

Forbidden values are kept conservative. A form is forbidden only when it is a
false friend, collides with another Spycatcher Harness concept, or would break
a literal interface.

## Review status

`en-US` is the reviewed source. The `en-GB` section records British spelling
policy and needs no translation review.

Every other locale section, and the catalogue it describes, is a first draft
prepared when the catalogues were first added. The drafts reuse the reviewed
register decisions and shared vocabulary of the sibling project
[Netsuke](https://github.com/leynos/netsuke/blob/main/docs/localization-glossary.md)
where the two products overlap. The terms specific to Spycatcher Harness —
harness, cassette, interaction, record, replay, verify, upstream, request
mismatch, hash, and diff summary — have no such precedent, and their
translations have not yet been reviewed by a native speaker. Each locale
section states its provenance and lists its open questions.

The tables below are therefore the working lexicon the shipped catalogues
follow, so that each catalogue is at least consistent with itself. A reviewer
who changes a term should follow [Maintenance](#maintenance).

## Source terminology (en-US)

The source catalogue is `i18n/en-US/spycatcher-harness.ftl`. Its terms are
authoritative for message content. The catalogue is labelled `en-US`, but its
present wording contains no word that British and American spelling treat
differently.

### Product and ecosystem names

These names are invariant in every locale. They are never translated,
transliterated, or respelt, although the surrounding text follows the target
language's grammar. Prefer a phrasing that does not require an inflectional
ending on the name.

| title              | preferred            | allowed                                                                                | forbidden                                                                           |
| ------------------ | -------------------- | -------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| Spycatcher Harness | `Spycatcher Harness` | `Spycatcher harness` (running prose); `spycatcher-harness` (executable and crate name) | `SpyCatcher`; `Spy Catcher`; `spycatcher_harness` (except as the Rust library path) |
| OpenRouter         | `OpenRouter`         | `openrouter` (the `kind` configuration value)                                          | `Open Router`                                                                       |
| OpenAI             | `OpenAI`             | —                                                                                      | `Open AI`                                                                           |
| LLM                | `LLM`                | `large language model` (expansion in prose)                                            | —                                                                                   |
| API                | `API`                | —                                                                                      | —                                                                                   |
| CLI                | `CLI`                | `command line` (prose)                                                                 | —                                                                                   |
| UTF-8              | `UTF-8`              | —                                                                                      | `UTF8`; `utf-8` (in prose)                                                          |
| Fluent             | `Fluent`             | `Project Fluent`; `Fluent Translation List`; `FTL`                                     | —                                                                                   |
| clap               | `clap`               | —                                                                                      | `Clap` (in prose about the crate)                                                   |
| OrthoConfig        | `OrthoConfig`        | `ortho_config` (crate name)                                                            | —                                                                                   |
| TOML               | `TOML`               | —                                                                                      | —                                                                                   |

_Table 1: Product and ecosystem names._

The source catalogue never spells out the product name: it interpolates the
executable name through `{ $binary }`. The record exists for translators'
comments, documentation, and future messages.

### Record and replay model

These terms carry distinct meanings in the product. Substituting a near-synonym
in any language blurs a distinction the harness depends on.

| title                   | preferred                 | allowed                                     | forbidden                                                     |
| ----------------------- | ------------------------- | ------------------------------------------- | ------------------------------------------------------------- |
| harness                 | `harness`                 | `test harness`; `record/replay harness`     | `framework`; `server` (for the product as a whole)            |
| cassette                | `cassette`                | `cassette file`                             | `tape`; `recording` (for the file); `cache`                   |
| interaction             | `interaction`             | `recorded interaction`                      | `session`; `transaction`                                      |
| record                  | `record` (verb, mode)     | `record mode`                               | `capture`; `save` (for the mode)                              |
| replay                  | `replay` (verb, mode)     | `replay mode`                               | `playback`; `rerun`                                           |
| verify                  | `verify` (verb, mode)     | `verify mode`                               | `validate` (for the subcommand)                               |
| mode                    | `mode`                    | `record mode`; `replay mode`; `verify mode` | —                                                             |
| upstream                | `upstream`                | `upstream API`; `upstream provider`         | `backend`; `origin` (for the provider)                        |
| proxy                   | `proxy` (verb)            | `proxy to upstream`                         | `redirect`                                                    |
| request                 | `request`                 | `upstream request`                          | `query` (for an HTTP request)                                 |
| response                | `response`                | `cassette response`; `recorded response`    | `reply`; `answer`                                             |
| request mismatch        | `request mismatch`        | `mismatch`                                  | `conflict` (for the error; `409 Conflict` is the HTTP status) |
| hash                    | `hash`                    | `expected hash`; `observed hash`            | `checksum`; `signature`                                       |
| diff summary            | `diff summary`            | —                                           | —                                                             |
| cassette format version | `cassette format version` | `format version`                            | `schema version` (in messages)                                |
| integrity               | `integrity`               | `cassette integrity`                        | —                                                             |
| deterministic           | `deterministic`           | —                                           | `repeatable` (as a synonym; the source uses it for tests)     |

_Table 2: Record and replay terms._

### Configuration and command-line vocabulary

| title                | preferred              | allowed                                 | forbidden                          |
| -------------------- | ---------------------- | --------------------------------------- | ---------------------------------- |
| configuration        | `configuration`        | `config` (in the precedence line)       | `settings`                         |
| configuration file   | `config file`          | `configuration file`                    | —                                  |
| defaults             | `defaults`             | `default values`; `subcommand defaults` | —                                  |
| precedence           | `precedence`           | `configuration precedence`              | `priority`                         |
| subcommand           | `subcommand`           | —                                       | `sub-command`; `command` (for one) |
| argument             | `argument`             | `required argument`                     | `parameter`                        |
| value                | `value`                | `valid values`                          | —                                  |
| environment variable | `environment variable` | `env` (in the precedence line)          | —                                  |
| environment prefix   | `environment prefix`   | —                                       | —                                  |
| namespace            | `namespace`            | `` `cmds` namespace ``                  | —                                  |
| nested key           | `nested key`           | —                                       | —                                  |
| double underscore    | `double underscore`    | —                                       | `dunder`                           |
| I/O failure          | `I/O failure`          | `io failure` (as the source spells it)  | —                                  |

_Table 3: Configuration and command-line terms._

The source spells the same concept `io failure` in `harness-error-io` and
`I/O failure` in `clap-error-io`. Translations use one form for both.

### Localization concepts

| title              | preferred            | allowed                                 | forbidden                |
| ------------------ | -------------------- | --------------------------------------- | ------------------------ |
| locale             | `locale`             | `locale tag`; `language identifier`     | `language` (for the tag) |
| fallback locale    | `fallback locale`    | —                                       | `default language`       |
| catalogue          | `catalogue`          | `message catalogue`; `source catalogue` | `dictionary`             |
| message identifier | `message identifier` | `message ID`                            | —                        |
| placeable          | `placeable`          | `variable` (for the `{ $name }` form)   | `placeholder text`       |

_Table 4: Localization terms._

## Literal tokens

The tokens in Table 5 are interfaces, not prose. They appear in every catalogue
exactly as in the source: same spelling, same case, same punctuation, in the
Latin script.

| Token                                                               | Where it appears                         | Why it is literal                                       |
| ------------------------------------------------------------------- | ---------------------------------------- | ------------------------------------------------------- |
| `{ $binary }`, `{ $argument }`, and every other placeable           | All families                             | The program matches variables by name                   |
| `{ "[" }` and `{ "]" }`                                             | `cli-after_long_help`                    | Fluent string literals that print square brackets       |
| `<COMMAND>`                                                         | `cli-usage`                              | Matches `clap`'s untranslated `Commands:` heading       |
| `cmds`, `cmds.record`, `cmds.record.upstream`                       | `cli-after_long_help`                    | Configuration table names                               |
| `cassette_name`, `kind`, `base_url`, `api_key_env` and their values | `cli-after_long_help`                    | Configuration keys and example values the reader copies |
| `SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...`                          | `cli-after_long_help`                    | Environment variable pattern                            |
| `SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL`                 | `cli-after_long_help`                    | Environment variable name                               |
| `CLI`, `env`, and the `>` separators                                | Precedence line of `cli-after_long_help` | Fixed abbreviations in an ordered chain                 |
| `` `=` ``                                                           | `clap-error-no-equals`                   | The character the reader must type                      |
| `LLM`, `API`, `UTF-8`                                               | Several messages                         | Invariant abbreviations from Table 1                    |

_Table 5: Literal tokens in the source catalogue._

The subcommand names `record`, `replay`, and `verify` are literal when they
name a command the reader types. `clap` prints them itself in the command list,
so no catalogue message contains them as commands; the subcommand descriptions
use the corresponding verbs as ordinary prose, and those translate.

`cli-usage` and `cli-version` consist of literal tokens only and are identical
in every catalogue.

## Localizability notes

The terms below are the ones most likely to go wrong in translation. Each
locale section applies these notes.

- **`cassette`.** The term is a metaphor borrowed from record-and-replay test
  tooling: a cassette is the file that holds recorded interactions, as a tape
  cassette holds a recording. Most languages have a cognate for an audio or
  video cassette, and it is the natural choice where technical writing in that
  language accepts the metaphor. Do not replace the metaphor with a plain
  description such as "recording file" in one message and keep it in another.
  Do not use a word for a cache or an archive: sequential replay consumes a
  cassette's interactions in recorded order, while keyed replay matches them by
  request hash. The cassette is a recording, not a lookup table or an archive.
- **`record` and `replay`.** These are a verb pair, and they are also mode
  names and subcommand names. Choose one verb for each and keep the pair
  recognizably related to the cassette metaphor. Several languages use one
  everyday verb for both "record" and "register"; that is acceptable only if it
  is the verb used for recording audio. `replay` means serving the recorded
  responses again, not running the tests again.
- **`verify`.** Checking that a cassette and its configuration are intact.
  It is distinct from validating user input, which the `clap-error-*` family
  describes with `invalid`.
- **`upstream`.** The real provider API to which the harness forwards
  requests. The directional metaphor does not exist in many languages, and a
  literal rendering can suggest physical height or a river. Locales either keep
  the loan word, where developers use it, or name the thing: the upstream
  server or service. It does not mean the upstream source repository of a
  software project.
- **`harness`.** A test harness is tooling that drives tests. The everyday
  word means horse tack or a safety harness, and its literal translation is
  wrong in every language. Use the locale's term for test tooling, or keep the
  loan word where that is the convention.
- **`interaction`.** One recorded exchange of a request and its response,
  identified by its position in the cassette. It is not a user-interface
  interaction and not a session.
- **`request mismatch`.** The received request does not match the recorded
  one. Languages without a compact noun for "mismatch" may use a clause,
  provided the message remains a fragment.
- **`hash` and `diff summary`.** `hash` is widely borrowed; use the locale's
  established form. `diff` is a loan word from the Unix tool in most languages,
  but the phrase means only "summary of the differences" and may be translated
  plainly.
- **`mode`.** The interpolated `{ $mode }` value is the program's own
  spelling, such as `Verify`, and stays in English whatever word the locale
  uses for "mode".
- **`precedence`.** Which configuration source wins. The precedence line of
  `cli-after_long_help` is an ordered chain whose `>` separators mean "takes
  precedence over"; the order must not change, including in right-to-left
  locales.
- **Fragments after a prefix.** Error messages are printed after an
  untranslated English prefix. They must read as fragments: no closing full
  stop, and no construction that only makes sense as a complete sentence.
- **Untranslated trailing values.** `{ $message }`, `{ $source }`, and
  `{ $diff_summary }` are English text supplied by the program. They stay at
  the end of the message, and no grammar may depend on them.

## Locale terminology

Each section below gives one shipped locale's register notes, its provenance,
and its mapping of the difficult subset of the source terminology. `en-US` is
the source and has no section. The invariant names in Table 1 and the literal
tokens in Table 5 are not repeated for each locale.

### Arabic (`ar`)

Spycatcher Harness follows the Arabic convention recorded for Netsuke: Modern
Standard Arabic in a formal register, with no regional dialect. Diagnostics are
status reports, so they state the condition with a verbal noun or a nominal
sentence (`ملف الكاسيت غير موجود`, `فشل الطلب إلى الخادم الأصلي`) and never
address the reader. Subcommand descriptions also use the verbal noun
(`إعادة عرض التفاعلات من ملف كاسيت`), the Netsuke pattern for command help. No
second-person form appears in the catalogue, so reader gender never has to be
marked.

Arabic has no letter case, so the lower-case rule for error fragments does not
apply; fragments simply omit the terminal full stop. Prose uses the Arabic comma
`،` and semicolon `؛`, while the colon, the ` > ` separators of the precedence
chain, and all code lines stay exactly as in the source. Latin tokens (`LLM`,
`API`, `UTF-8`, `CLI`, `env`, `cmds`, environment-variable names, and every
placeable) remain in Latin script and are never transliterated; a preposition
attaches to a following Latin token with a tatweel and a space (`بـ LLM`).
Light vowel marking is used only where it prevents misreading, as in `مُعامل`.
Directionality mechanics are owned by the
[translator's guide](translators-guide.md#8-right-to-left-locales).

Cassette is rendered `ملف الكاسيت` ("the cassette file"), following Netsuke's
`ملف البيان` pattern of qualifying a loan with `ملف`. The loan `كاسيت` keeps
the VCR-testing metaphor, the head noun makes clear that a file is meant, and
the plural `ملفات الكاسيت` avoids an awkward loan plural. `شريط` would name the
tape. Record is `تسجيل`, which also means registration or sign-in in other
contexts; the object `التفاعلات` resolves it. Replay is `إعادة العرض`, the
media-player sense, because the obvious alternative `إعادة التشغيل` is the
standard Arabic term for "restart" and would suggest restarting the service.
Upstream is rendered natively as `الخادم الأصلي` ("the origin server"), which
states that the real provider is contacted and avoids a bare Latin word inside
the sentence; `المصدر` is excluded because it already translates "source". A
test harness is `أداة اختبار`, since no Arabic word for a physical harness
carries the tooling sense. Configuration is the plural `إعدادات`, as in
Netsuke, so its adjectives take feminine singular agreement
(`إعدادات غير صالحة`).

Provenance: the register, the verbal-noun help style, and the terms `أمر فرعي`,
`مُعامل`, `قيمة`, `متغير بيئة`, `ملف إعدادات`, `الإعدادات الإقليمية`, `استجابة`,
`خطأ إدخال/إخراج`, and the root `تلبيد` for hashing follow the reviewed Netsuke
glossary and catalogue for Arabic, which cite the
[Microsoft Arabic localization style guide](https://aka.ms/arabic-styleguide)
and the
[WordPress.com Arabic translation style guide](https://translate.wordpress.com/glossaries-and-style-guides/arabic-style-guide/).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `الخادم الأصلي`
or a Latin-script `upstream` is preferred by Arabic-speaking developers; whether
`إعادة العرض` or `إعادة التشغيل` reads more naturally for replay despite the
"restart" collision; whether `ملف الكاسيت` should be shortened to `كاسيت`;
whether hash should follow Netsuke's `تلبيد` or the more widespread `تجزئة`;
and whether `أداة اختبار` is specific enough for "harness".

| title                   | preferred                     | allowed                                                      | forbidden                                                                            |
| ----------------------- | ----------------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------------------------ |
| harness                 | `أداة اختبار`                 | `أداة`                                                       | —                                                                                    |
| cassette                | `ملف الكاسيت`                 | `كاسيت` (in compounds, e.g. `إصدار تنسيق الكاسيت`)           | `شريط` (the tape, not the file); `ذاكرة التخزين المؤقت` (cache, a different concept) |
| interaction             | `تفاعل`                       | —                                                            | `جلسة` (a session, not one exchange)                                                 |
| record (verb)           | `تسجيل`                       | `سجّل` (finite verb)                                          | —                                                                                    |
| replay (verb)           | `إعادة العرض`                 | `أعاد عرض` (finite verb)                                     | `إعادة التشغيل` (means restart); `إعادة المحاولة` (means retry)                      |
| verify (verb)           | `التحقق`                      | `تحقّق من` (finite verb)                                      | —                                                                                    |
| mode                    | `وضع`                         | —                                                            | —                                                                                    |
| upstream                | `الخادم الأصلي`                | `upstream` (Latin script, when naming the configuration key) | `المصدر` (already means source)                                                      |
| proxy (verb)            | `تمرير عبر وكيل`              | `تمرير`                                                      | —                                                                                    |
| request                 | `طلب`                         | —                                                            | —                                                                                    |
| response                | `استجابة`                     | —                                                            | —                                                                                    |
| request mismatch        | `عدم تطابق الطلب`             | —                                                            | —                                                                                    |
| hash                    | `قيمة التلبيد`                | `تجزئة`; `hash`                                              | —                                                                                    |
| diff summary            | `ملخّص الفروق`                 | `ملخّص الاختلافات`                                              | —                                                                                    |
| cassette format version | `إصدار تنسيق الكاسيت`         | —                                                            | —                                                                                    |
| integrity               | `سلامة`                        | —                                                            | —                                                                                    |
| configuration           | `إعدادات`                     | —                                                            | —                                                                                    |
| configuration file      | `ملف إعدادات`                 | —                                                            | —                                                                                    |
| defaults                | `القيم الافتراضية`             | `افتراضيات`                                                  | —                                                                                    |
| precedence              | `أولوية`                      | —                                                            | —                                                                                    |
| subcommand              | `أمر فرعي`                    | —                                                            | —                                                                                    |
| argument                | `مُعامل`                       | —                                                            | —                                                                                    |
| value                   | `قيمة`                        | —                                                            | —                                                                                    |
| environment variable    | `متغير بيئة`                  | —                                                            | —                                                                                    |
| namespace               | `مساحة الاسم`                  | `نطاق الأسماء`                                                | —                                                                                    |
| nested key              | `مفتاح متداخل`                | —                                                            | —                                                                                    |
| I/O failure             | `خطأ إدخال/إخراج`             | `خطأ I/O`                                                    | —                                                                                    |
| locale                  | `الإعدادات الإقليمية`           | `وسم اللغة` (the tag itself)                                 | —                                                                                    |
| fallback locale         | `الإعدادات الإقليمية الاحتياطية` | —                                                            | —                                                                                    |

_Table 6: Arabic terminology._

### Czech (`cs`)

Spycatcher Harness follows the Czech convention recorded for Netsuke: any
direct address uses formal vykání, and first-person or personified phrasing is
avoided. The catalogue needs no address at all. Error fragments state the
condition impersonally with a verbal adjective or a short clause
(`kazeta nenalezena`, `chybí povinný argument`), and subcommand descriptions
use the infinitive (`Ověřit integritu kazety a konfigurace.`), the Czech
interface convention for actions. Impersonal neuter participles (`očekáváno`,
`obdrženo`) avoid any gendered agreement with the reader.

Czech declines nouns, so placeables and invariant tokens are kept in positions
where no case ending is needed: a value follows a colon, or a preposition that
leaves a quoted token unchanged (`pro { $argument }`,
`u interakce { $interaction_id }`). `LLM API` and `UTF-8` are treated as
indeclinable; `neplatné kódování UTF-8` supplies a Czech head noun so that the
gender of `UTF-8` never has to be decided. The abbreviation `např.` replaces
"e.g.", and the preposition's vowel-final form is required in
`ze jmenného prostoru`.

`kazeta` is the ordinary Czech word for an audio or video cassette and carries
the VCR-testing metaphor without explanation; `páska` would name the tape. For
the record and replay pair the catalogue uses `zaznamenávat` and `přehrávat`.
The everyday pairing for a tape would be `nahrávat`, but in Czech software
`nahrát` overwhelmingly means "upload", which would mislead in a tool that
sends HTTP requests, so it is excluded. The imperfective forms are the citation
forms because record and replay modes describe a continuing service; `ověřit`
is perfective because verification is a single check. `upstream` is kept as a
loan that declines as a masculine inanimate noun (`na upstream`), as in Czech
proxy documentation, and `harness` is kept as a loan because `postroj` names
horse tack. `otisk` is an accepted native alternative for hash.

Provenance: the address form, the infinitive help style, and the terms
`podpříkaz`, `argument`, `hodnota`, `proměnná prostředí`, `konfigurační soubor`,
`národní prostředí`, `odpověď`, `výchozí`, and `vstupně-výstupní chyba` follow
the reviewed Netsuke glossary and catalogue for Czech, which cite the
[Mozilla Czech style guide](https://mozilla-l10n.github.io/styleguides/cs/general.html)
and the
[L10N.cz translators' dictionary](https://www.l10n.cz/wiki/Slovn%C3%ADky/P%C5%99ekladatelsk%C3%BD_slovn%C3%ADk/).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether the bare loan
`harness` or `testovací harness` is the better default; whether
`neshoda požadavku` is the most natural noun phrase for a request mismatch; and
whether `priorita` or `přednost` is preferred for configuration precedence.

| title                   | preferred                   | allowed                                     | forbidden                                                                   |
| ----------------------- | --------------------------- | ------------------------------------------- | --------------------------------------------------------------------------- |
| harness                 | `harness`                   | `testovací harness`                         | `postroj` (horse tack)                                                      |
| cassette                | `kazeta`                    | —                                           | `nahrávka` (the recording, not the file); `mezipaměť` (a different concept) |
| interaction             | `interakce`                 | —                                           | `relace` (a session, not one exchange)                                      |
| record (verb)           | `zaznamenávat`              | `zaznamenat` (perfective); `záznam` (noun)  | `nahrát` (means upload in Czech software)                                   |
| replay (verb)           | `přehrávat`                 | `přehrát` (perfective); `přehrávání` (noun) | `opakovat` (reads as retry)                                                 |
| verify (verb)           | `ověřit`                    | `ověřovat` (imperfective)                   | —                                                                           |
| mode                    | `režim`                     | —                                           | —                                                                           |
| upstream                | `upstream`                  | `upstream služba`; `upstream API`           | `proti proudu` (literal direction)                                          |
| proxy (verb)            | `přeposílat přes proxy`     | `přeposílat` (when the proxy role is clear) | —                                                                           |
| request                 | `požadavek`                 | —                                           | —                                                                           |
| response                | `odpověď`                   | —                                           | —                                                                           |
| request mismatch        | `neshoda požadavku`         | `neodpovídající požadavek`                  | —                                                                           |
| hash                    | `hash`                      | `otisk`                                     | —                                                                           |
| diff summary            | `souhrn rozdílů`            | —                                           | —                                                                           |
| cassette format version | `verze formátu kazety`      | —                                           | —                                                                           |
| integrity               | `integrita`                 | —                                           | —                                                                           |
| configuration           | `konfigurace`               | —                                           | —                                                                           |
| configuration file      | `konfigurační soubor`       | —                                           | —                                                                           |
| defaults                | `výchozí hodnoty`           | —                                           | —                                                                           |
| precedence              | `priorita`                  | `přednost`; `pořadí priority`               | —                                                                           |
| subcommand              | `podpříkaz`                 | —                                           | —                                                                           |
| argument                | `argument`                  | —                                           | —                                                                           |
| value                   | `hodnota`                   | —                                           | —                                                                           |
| environment variable    | `proměnná prostředí`        | —                                           | —                                                                           |
| namespace               | `jmenný prostor`            | —                                           | —                                                                           |
| nested key              | `vnořený klíč`              | —                                           | —                                                                           |
| I/O failure             | `vstupně-výstupní chyba`    | `chyba I/O`                                 | —                                                                           |
| locale                  | `národní prostředí`         | `jazyková značka` (the tag itself)          | —                                                                           |
| fallback locale         | `záložní národní prostředí` | —                                           | —                                                                           |

_Table 7: Czech terminology._

### Welsh (`cy`)

Spycatcher Harness follows the Welsh convention recorded for Netsuke: any
direct address uses `chi`, never `ti`, and system messages prefer the
impersonal. The catalogue needs no address. Error fragments use the impersonal
past (`ni chanfuwyd y casét`, `disgwyliwyd …, cafwyd …`) or a bare noun phrase
(`casét annilys`), and subcommand descriptions use the verbnoun
(`Gwirio cyfanrwydd y casét a'r ffurfweddiad.`), matching Netsuke's help text.
The impersonal forms carry no gender, so inclusive rewriting does not arise.

Initial-consonant mutation is ordinary Welsh grammar and applies to the native
and adopted terms in the table: `casét` appears as `o gasét` and `i gasetiau`,
`gwerthoedd` as `o werthoedd`, and `dirprwy` as `drwy ddirprwy`. The table
gives the unmutated radical form. Invariant tokens are never mutated:
`upstream`, `LLM`, `API`, `UTF-8`, the product name, and every placeable keep
their spelling, and sentences are arranged so that a placeable does not need a
mutation or a contracted preposition. Welsh places the modifier after its head,
so "LLM API" is written `API LLM` with both abbreviations unchanged.

`casét` is the dictionary Welsh word for an audio or video cassette and carries
the VCR-testing metaphor; `tâp` would name the tape and `storfa` is already
Netsuke's word for cache. The verb pair is `recordio` and `ailchwarae`, the
everyday pair for media. `gwirio` renders verify, leaving `dilysu`, which
Netsuke uses for input validation, as a separate concept. `upstream` is kept as
an unmutated loan because the literal `i fyny'r afon` would read as geography.
`harnais` is the dictionary word for a harness and is used in the same
metaphorical sense as English; `harnais profi` makes the testing sense explicit
where needed. `dirprwy` is the established word for a proxy, but the verb
`dirprwyo` means "to delegate", so the proxy verb is expressed as
`anfon ymlaen drwy ddirprwy`. `ffurfweddiad` names a configuration, while the
verbnoun `ffurfweddu` is used attributively (`ffeil ffurfweddu`,
`blaenoriaeth ffurfweddu`).

Provenance: the address form, the verbnoun help style, the rule against
mutating invariant names, and the terms `is-orchymyn`, `ymresymiad`, `gwerth`,
`newidyn amgylchedd`, `ffeil ffurfweddu`, `rhagosodiadau`, `ymateb`, `locale`,
`gwall mewnbwn/allbwn`, and `stwnsh` (from Netsuke's `stwnsio`) follow the
reviewed Netsuke glossary and catalogue for Welsh, which cite the
[Microsoft Welsh Localization Style Guide](https://learn.microsoft.com/en-us/globalization/reference/microsoft-style-guides)
and the
[Bwrdd yr Iaith Gymraeg standards](https://orca.cardiff.ac.uk/44056/1/3962.pdf).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `harnais` is
understood in the test-tooling sense or the loan `harness` is safer; whether
`penderfyniadol` is the accepted computing term for "deterministic"; whether
`diffyg cyfatebiaeth cais` is the most natural phrase for a request mismatch;
whether `gofod enwau` and `allwedd nythog` match current terminology-portal
usage; and whether a loan verb such as `procsïo` would be preferred to the
descriptive `anfon ymlaen drwy ddirprwy`.

| title                   | preferred                    | allowed                               | forbidden                                                           |
| ----------------------- | ---------------------------- | ------------------------------------- | ------------------------------------------------------------------- |
| harness                 | `harnais`                    | `harnais profi`                       | —                                                                   |
| cassette                | `casét`                      | —                                     | `tâp` (the tape, not the file); `storfa` (Netsuke's word for cache) |
| interaction             | `rhyngweithiad`              | —                                     | `sesiwn` (a session, not one exchange)                              |
| record (verb)           | `recordio`                   | `recordiad` (noun)                    | `cofnodi` (means logging or registering)                            |
| replay (verb)           | `ailchwarae`                 | —                                     | `ailgeisio` (means retry)                                           |
| verify (verb)           | `gwirio`                     | —                                     | `dilysu` (Netsuke's word for input validation)                      |
| mode                    | `modd`                       | —                                     | —                                                                   |
| upstream                | `upstream`                   | `gwasanaeth upstream`; `API upstream` | `i fyny'r afon` (literal direction)                                 |
| proxy (verb)            | `anfon ymlaen drwy ddirprwy` | `procsïo`                             | `dirprwyo` (means to delegate)                                      |
| request                 | `cais`                       | —                                     | —                                                                   |
| response                | `ymateb`                     | —                                     | —                                                                   |
| request mismatch        | `diffyg cyfatebiaeth cais`   | `cais nad yw'n cyfateb`               | —                                                                   |
| hash                    | `stwnsh`                     | `hash`                                | —                                                                   |
| diff summary            | `crynodeb o'r gwahaniaethau` | `crynodeb diff`                       | —                                                                   |
| cassette format version | `fersiwn fformat casét`      | —                                     | —                                                                   |
| integrity               | `cyfanrwydd`                 | —                                     | —                                                                   |
| configuration           | `ffurfweddiad`               | `ffurfweddu` (attributive verbnoun)   | —                                                                   |
| configuration file      | `ffeil ffurfweddu`           | —                                     | —                                                                   |
| defaults                | `rhagosodiadau`              | `gwerthoedd rhagosodedig`             | —                                                                   |
| precedence              | `blaenoriaeth`               | —                                     | —                                                                   |
| subcommand              | `is-orchymyn`                | —                                     | —                                                                   |
| argument                | `ymresymiad`                 | —                                     | —                                                                   |
| value                   | `gwerth`                     | —                                     | —                                                                   |
| environment variable    | `newidyn amgylchedd`         | —                                     | —                                                                   |
| namespace               | `gofod enwau`                | `namespace`                           | —                                                                   |
| nested key              | `allwedd nythog`             | `allwedd wedi'i nythu`                | —                                                                   |
| I/O failure             | `gwall mewnbwn/allbwn`       | `gwall I/O`                           | —                                                                   |
| locale                  | `locale`                     | `tag iaith` (the tag itself)          | —                                                                   |
| fallback locale         | `locale wrth gefn`           | —                                     | —                                                                   |

_Table 8: Welsh terminology._

### Danish (`da`)

Spycatcher Harness follows the Danish convention recorded for Netsuke: any
direct address is the informal `du`, and the obsolete `De` never appears. In
practice the catalogue needs no pronoun. Error fragments state the condition
impersonally (`kassette ikke fundet`), and subcommand descriptions use the bare
imperative (`Afspil interaktioner fra en kassette.`), which is the Netsuke
pattern for Danish help text. Imperatives ending in a stressed `-er` take the
optional accent (`Verificér`), matching Netsuke's `Generér`. No gendered
personal nouns occur, so inclusive rewriting is not an issue.

Danish writes compounds solid and joins a loan, abbreviation, or code token to
a Danish word with a hyphen: `kassetteformatversion`, `konfigurationsfil`,
`upstream-anmodning`, `LLM-API-test`, `I/O-fejl`. An open two-word calque of an
English compound is an error. The catalogue attaches `LLM-API` only through
hyphenated compounds so that the abbreviation is never inflected. A comma
separates two coordinated imperative clauses (`…, og optag interaktioner`), and
`f.eks.` is written without internal spaces.

`kassette` is the everyday Danish word for an audio or video cassette and
carries the VCR-testing metaphor directly; `bånd` would name the tape and
`optagelse` the act of recording. The verb pair is `optage` and `afspille`, the
pair used on Danish media players; `gentage` is avoided for replay because it
reads as "repeat" or "retry". `upstream` stays an uninflected English loan, as
in Danish proxy and packaging discussion, and `opstrøms` is not used. `harness`
is also kept as a loan, because `sele` names a safety or horse harness.
`tilstand` renders operating mode; it can also mean "state", which context
resolves here. `verificere` was chosen over `kontrollere` to keep the
subcommand name recognizable.

Provenance: the address form, the imperative help style, the compounding rule,
and the terms `underkommando`, `argument`, `værdi`, `miljøvariabel`,
`konfigurationsfil`, `landestandard`, `svar`, and `I/O-fejl` follow the
reviewed Netsuke glossary and catalogue for Danish, which cite the
[Microsoft Danish style guide](https://chatscontrol.com/learn/style-guides/microsoft-da)
and the
[dansk-gruppen/KLID English–Danish computing glossary](http://www.klid.dk/dansk/ordlister/ordliste.php3).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: the grammatical gender
of the loan `harness` (the catalogue assumes common gender, `en harness`) and
whether `testharness` should be the default; whether
`uoverensstemmelse i anmodning` reads better than a verbal phrasing such as
`anmodningen stemmer ikke overens`; and whether `prioritet` or `forrang` is the
better heading for configuration precedence.

| title                   | preferred                       | allowed                                      | forbidden                                                                             |
| ----------------------- | ------------------------------- | -------------------------------------------- | ------------------------------------------------------------------------------------- |
| harness                 | `harness`                       | `testharness`                                | `sele` (safety or horse harness)                                                      |
| cassette                | `kassette`                      | —                                            | `optagelse` (names the act of recording, not the file); `cache` (a different concept) |
| interaction             | `interaktion`                   | —                                            | `session` (a session, not one exchange)                                               |
| record (verb)           | `optage`                        | `optagelse` (noun)                           | `logge` (means logging)                                                               |
| replay (verb)           | `afspille`                      | `afspilning` (noun)                          | `gentage` (reads as retry)                                                            |
| verify (verb)           | `verificere`                    | `kontrollere`                                | —                                                                                     |
| mode                    | `tilstand`                      | `driftstilstand`                             | —                                                                                     |
| upstream                | `upstream`                      | `upstream-tjeneste`; `upstream-API`          | `opstrøms` (literal direction)                                                        |
| proxy (verb)            | `videresende via proxy`         | `videresende` (when the proxy role is clear) | —                                                                                     |
| request                 | `anmodning`                     | `forespørgsel`                               | —                                                                                     |
| response                | `svar`                          | —                                            | —                                                                                     |
| request mismatch        | `uoverensstemmelse i anmodning` | `afvigende anmodning`                        | —                                                                                     |
| hash                    | `hash`                          | `hashværdi`                                  | —                                                                                     |
| diff summary            | `diff-resumé`                   | `oversigt over forskelle`                    | —                                                                                     |
| cassette format version | `kassetteformatversion`         | `version af kassetteformatet`                | —                                                                                     |
| integrity               | `integritet`                    | —                                            | —                                                                                     |
| configuration           | `konfiguration`                 | —                                            | —                                                                                     |
| configuration file      | `konfigurationsfil`             | —                                            | —                                                                                     |
| defaults                | `standardværdier`               | —                                            | —                                                                                     |
| precedence              | `prioritet`                     | `forrang`; `rangfølge`                       | —                                                                                     |
| subcommand              | `underkommando`                 | —                                            | —                                                                                     |
| argument                | `argument`                      | —                                            | —                                                                                     |
| value                   | `værdi`                         | —                                            | —                                                                                     |
| environment variable    | `miljøvariabel`                 | —                                            | —                                                                                     |
| namespace               | `navnerum`                      | `namespace`                                  | —                                                                                     |
| nested key              | `indlejret nøgle`               | —                                            | —                                                                                     |
| I/O failure             | `I/O-fejl`                      | `ind-/uddatafejl`                            | —                                                                                     |
| locale                  | `landestandard`                 | `sprogmærke` (the tag itself)                | —                                                                                     |
| fallback locale         | `fallback-landestandard`        | `reservelandestandard`                       | —                                                                                     |

_Table 9: Danish terminology._

### German (`de`)

Spycatcher Harness follows the German developer-tool convention recorded for
Netsuke: the formal `Sie` is the only permitted address form, but diagnostics
and help text avoid address altogether. Error fragments state the condition as
a nominal or participial phrase (`Kassette nicht gefunden`), and subcommand
descriptions use the infinitive
(`Interaktionen aus einer Kassette wiedergeben.`). No gendered personal nouns
occur in the catalogue, so no gender-neutral rewriting is needed.

Error fragments follow an untranslated Latin prefix and therefore start in
lower case when the first word is an adjective or participle
(`ungültige Konfiguration`), while nouns keep their obligatory capital
(`Kassette`, `Modus`, `E/A-Fehler`). Compounds built on an English loan or an
abbreviation are hyphenated (`Upstream-Anfrage`, `Wiedergabe-Harness`,
`LLM-API-Tests`, `Diff-Zusammenfassung`); purely German compounds are written
solid (`Kassettenformatversion`, `Anfrageabweichung`). The abbreviation `z. B.`
takes a space, and German text expansion means help lines run longer than the
source.

`Kassette` is the ordinary German word for an audio or video cassette and
carries the VCR-testing metaphor without explanation; `Band` would name the
tape and `Aufzeichnung` the act of recording, not the file. The verb pair is
`aufzeichnen` and `wiedergeben`, the pair used on German media players;
`wiederholen` is avoided for replay because it reads as "retry". `Harness` is
kept as a capitalized neuter loan (`das Harness`), since `Geschirr` and `Gurt`
name horse tack and safety equipment. `Upstream` is likewise kept as a loan noun
(`der Upstream`), the established usage in German proxy and
package-maintenance writing; the literal `stromaufwärts` is not used. `verify`
is rendered `überprüfen` so that it stays distinct from the lighter `prüfen`
that Netsuke uses for its `check` subcommand. Input/output uses the established
native abbreviation `E/A`.

Provenance: the address form, the infinitive and passive message style, the
mixed-language hyphenation rule, and the terms `Unterbefehl`, `Argument`,
`Wert`, `Umgebungsvariable`, `Konfigurationsdatei`, `Gebietsschema`, `Hash`,
`Antwort`, and `E/A-Fehler` follow the reviewed Netsuke glossary and catalogue
for German, which cite the GNOME German translation guidelines
([GNOME de/UebersetzungsRichtlinien](https://wiki.gnome.org/de(2f)UebersetzungsRichtlinien.html)).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `Harness`
should be neuter or masculine and whether `Test-Harness` would read better as
the default; whether `Anfrage` or Microsoft's `Anforderung` is preferred for an
HTTP request; and whether `Rangfolge` or `Vorrang` is the better heading for
configuration precedence.

| title                   | preferred                   | allowed                                       | forbidden                                                                                |
| ----------------------- | --------------------------- | --------------------------------------------- | ---------------------------------------------------------------------------------------- |
| harness                 | `Harness`                   | `Test-Harness`                                | `Geschirr` (horse tack); `Gurt` (safety harness)                                         |
| cassette                | `Kassette`                  | —                                             | `Aufzeichnung` (names the act of recording, not the file); `Cache` (a different concept) |
| interaction             | `Interaktion`               | —                                             | `Sitzung` (a session, not one exchange)                                                  |
| record (verb)           | `aufzeichnen`               | `Aufzeichnung` (noun)                         | `protokollieren` (means logging)                                                         |
| replay (verb)           | `wiedergeben`               | `Wiedergabe` (noun)                           | `wiederholen` (reads as retry)                                                           |
| verify (verb)           | `überprüfen`                | `prüfen`                                      | —                                                                                        |
| mode                    | `Modus`                     | `Betriebsmodus`                               | —                                                                                        |
| upstream                | `Upstream`                  | `Upstream-Dienst`; `Upstream-API`             | `stromaufwärts` (literal direction)                                                      |
| proxy (verb)            | `per Proxy weiterleiten`    | `weiterleiten` (when the proxy role is clear) | —                                                                                        |
| request                 | `Anfrage`                   | `Anforderung`                                 | —                                                                                        |
| response                | `Antwort`                   | —                                             | —                                                                                        |
| request mismatch        | `Anfrageabweichung`         | `abweichende Anfrage`                         | —                                                                                        |
| hash                    | `Hash`                      | `Hashwert`                                    | —                                                                                        |
| diff summary            | `Diff-Zusammenfassung`      | `Zusammenfassung der Unterschiede`            | —                                                                                        |
| cassette format version | `Kassettenformatversion`    | `Version des Kassettenformats`                | —                                                                                        |
| integrity               | `Integrität`                | —                                             | —                                                                                        |
| configuration           | `Konfiguration`             | —                                             | —                                                                                        |
| configuration file      | `Konfigurationsdatei`       | —                                             | —                                                                                        |
| defaults                | `Standardwerte`             | `Voreinstellungen`                            | —                                                                                        |
| precedence              | `Rangfolge`                 | `Vorrang`                                     | —                                                                                        |
| subcommand              | `Unterbefehl`               | —                                             | —                                                                                        |
| argument                | `Argument`                  | —                                             | —                                                                                        |
| value                   | `Wert`                      | —                                             | —                                                                                        |
| environment variable    | `Umgebungsvariable`         | —                                             | —                                                                                        |
| namespace               | `Namensraum`                | `Namespace`                                   | —                                                                                        |
| nested key              | `verschachtelter Schlüssel` | —                                             | —                                                                                        |
| I/O failure             | `E/A-Fehler`                | `I/O-Fehler`                                  | —                                                                                        |
| locale                  | `Gebietsschema`             | `Sprachkennung` (the tag itself)              | —                                                                                        |
| fallback locale         | `Fallback-Gebietsschema`    | `Ersatzgebietsschema`                         | —                                                                                        |

_Table 10: German terminology._

### Greek (`el`)

Greek developer-facing text addresses the reader with the polite second-person
plural («εσείς»), as the reviewed Netsuke catalogue does. The Spycatcher
Harness messages rarely need an address form at all: error fragments are
impersonal statements («η κασέτα δεν βρέθηκε», «αναμενόταν … παρατηρήθηκε …»),
and the subcommand descriptions use verbal nouns («Καταγραφή», «Αναπαραγωγή»,
«Επαλήθευση») in the style of Netsuke's subcommand help. Error fragments follow
an untranslated Latin prefix, so they start in lower case and carry no terminal
full stop. Where the source uses a semicolon, Greek uses the ano teleia (`·`,
U+00B7); the ASCII semicolon is the Greek question mark and must not be used as
a clause separator.

Most of the domain vocabulary has a natural Greek word. A cassette is «κασέτα»,
the everyday word for an audio or video cassette, which keeps the VCR metaphor
intact. The record and replay pair is «καταγράφω» and «αναπαράγω»: «καταγραφή»
is the usual word for capturing network traffic, whereas «εγγραφή» already
means "write to a file" in Netsuke's Greek catalogue and also reads as
"registration", so it is excluded. Verify is «επαληθεύω», kept apart from the
weaker «ελέγχω» ("check"). `upstream` stays as an English loan in Latin script
(«το upstream», «υπηρεσία upstream»), because Greek developers use the loan and
the literal «ανάντη» belongs to hydrology and supply-chain prose. The verb
proxy is rendered with «διαμεσολαβώ», matching the established «διακομιστής
μεσολάβησης» for a proxy server.

Several table terms end in final sigma («χώρος», «διακομιστής») and must use
the final-sigma glyph. Literal tokens (`cmds`, `CLI`, `env`, `UTF-8`, `LLM`,
`API`) stay in Latin script and are never inflected; the neuter article («το
upstream», «το { $argument }») carries the case instead. I/O is spelled out as
«εισόδου/εξόδου», following Netsuke's Greek catalogue.

Provenance: the address form, «ρυθμίσεις» and «αρχείο ρυθμίσεων» for
configuration, «υποεντολή», «όρισμα», «τιμή», «μη έγκυρος», «μεταβλητή
περιβάλλοντος», «τοπικές ρυθμίσεις» and «εισόδου/εξόδου» follow the reviewed
Netsuke glossary and catalogue for this locale, whose register guidance cites
the
[Microsoft Greek style guide, summarized](https://chatscontrol.com/learn/style-guides/microsoft-el).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether «πλαίσιο
δοκιμών» is distinct enough from "test framework" for harness; whether the bare
loan `upstream` or «υπηρεσία upstream» reads better in the error fragment; and
whether «τιμή κατακερματισμού» or the loan `hash` is preferred by Greek
developers.

| title                   | preferred                     | allowed                                       | forbidden                                                   |
| ----------------------- | ----------------------------- | --------------------------------------------- | ----------------------------------------------------------- |
| harness                 | `πλαίσιο δοκιμών`             | —                                             | —                                                           |
| cassette                | `κασέτα`                      | —                                             | —                                                           |
| interaction             | `αλληλεπίδραση`               | —                                             | `συνεδρία` (means session, not one exchange)                |
| record (verb)           | `καταγράφω`                   | —                                             | `εγγράφω` (reads as "write to a file" or "register")        |
| replay (verb)           | `αναπαράγω`                   | —                                             | —                                                           |
| verify (verb)           | `επαληθεύω`                   | —                                             | —                                                           |
| mode                    | `λειτουργία`                  | `κατάσταση λειτουργίας`                       | —                                                           |
| upstream                | `upstream`                    | `υπηρεσία upstream`                           | `ανάντη` (literal "upriver"; not used for network services) |
| proxy (verb)            | `διαμεσολαβώ`                 | `προωθώ μέσω διακομιστή μεσολάβησης`          | —                                                           |
| request                 | `αίτημα`                      | —                                             | —                                                           |
| response                | `απόκριση`                    | `απάντηση`                                    | —                                                           |
| request mismatch        | `ασυμφωνία αιτήματος`         | —                                             | —                                                           |
| hash                    | `τιμή κατακερματισμού`        | `hash`                                        | —                                                           |
| diff summary            | `σύνοψη διαφορών`             | —                                             | —                                                           |
| cassette format version | `έκδοση μορφής κασέτας`       | —                                             | —                                                           |
| integrity               | `ακεραιότητα`                 | —                                             | —                                                           |
| configuration           | `ρυθμίσεις`                   | `διαμόρφωση`                                  | —                                                           |
| configuration file      | `αρχείο ρυθμίσεων`            | —                                             | —                                                           |
| defaults                | `προεπιλογές`                 | `προεπιλεγμένες τιμές`                        | —                                                           |
| precedence              | `προτεραιότητα`               | —                                             | —                                                           |
| subcommand              | `υποεντολή`                   | —                                             | —                                                           |
| argument                | `όρισμα`                      | —                                             | —                                                           |
| value                   | `τιμή`                        | —                                             | —                                                           |
| environment variable    | `μεταβλητή περιβάλλοντος`     | —                                             | —                                                           |
| namespace               | `χώρος ονομάτων`              | —                                             | —                                                           |
| nested key              | `ένθετο κλειδί`               | —                                             | —                                                           |
| I/O failure             | `αποτυχία εισόδου/εξόδου`     | `σφάλμα εισόδου/εξόδου`                       | —                                                           |
| locale                  | `τοπικές ρυθμίσεις`           | `ετικέτα γλώσσας` (for the BCP 47 tag itself) | —                                                           |
| fallback locale         | `εφεδρικές τοπικές ρυθμίσεις` | —                                             | —                                                           |

_Table 11: Greek terminology._

### English, United Kingdom (`en-GB`)

`en-GB` is a dialect variant of the `en-US` source, not a translation, so the
register is unchanged: the same impersonal error fragments, the same help
prose, and no added formality. The Spycatcher Harness policy for this locale is
British English with Oxford spelling: `-ize` and `-yse` verb endings
(`localize`, `analyse`), `-our` (`behaviour`, `colour`), and `catalogue`. This
is a deliberate difference from Netsuke's `en-GB` catalogue, which uses `-ise`
forms; an editor aligning the two projects must not convert Spycatcher text to
`-ise`.

No word in the current source catalogue has a distinct British Oxford form, so
the `en-GB` catalogue is byte-for-byte identical to `en-US`, and that is the
correct result, not an omission. The `preferred` column below therefore repeats
each source term. The catalogue still exists as a separate file, so that a
future source change which introduces a divergent spelling (for example
`normalize` stays, but `color` becomes `colour` and `catalog` becomes
`catalogue`) has a place to land.

The hazard specific to this locale is over-correction. Message identifiers,
placeable names, configuration keys such as `cassette_name` and `base_url`,
subcommand names, and environment-variable names are machine-read and keep
their source spelling whatever the surrounding prose says. Loan words and
initialisms (`LLM`, `API`, `CLI`, `UTF-8`, `I/O`) are unaffected by the dialect
split.

Provenance: treating `en-GB` as a light edit of the source, with voice and
directness unchanged and identifiers invariant, follows the reviewed Netsuke
glossary for this locale, which cites the
[Microsoft English (UK) style guide](https://aka.ms/english-uk-styleguide); the
`-ize` policy follows
[Oxford spelling](https://en.wikipedia.org/wiki/Oxford_spelling) and departs
from Netsuke's `-ise` catalogue as described above. The Spycatcher-specific
terms (cassette, interaction, record, replay, verify, upstream, request
mismatch, hash, diff summary, harness) are first drafts that have not yet had
native-speaker review, although each is identical to the source term. Open
question: the source message `harness-error-io` reads `io failure` in lower
case, while `clap-error-io` reads `I/O failure`; the `en-GB` catalogue copies
both unchanged, and normalizing the former to `I/O failure` is a source-level
decision that should be made in `en-US` first.

| title                   | preferred                 | allowed                                                                  | forbidden |
| ----------------------- | ------------------------- | ------------------------------------------------------------------------ | --------- |
| harness                 | `harness`                 | `test harness`                                                           | —         |
| cassette                | `cassette`                | —                                                                        | —         |
| interaction             | `interaction`             | —                                                                        | —         |
| record (verb)           | `record`                  | —                                                                        | —         |
| replay (verb)           | `replay`                  | —                                                                        | —         |
| verify (verb)           | `verify`                  | —                                                                        | —         |
| mode                    | `mode`                    | —                                                                        | —         |
| upstream                | `upstream`                | —                                                                        | —         |
| proxy (verb)            | `proxy`                   | —                                                                        | —         |
| request                 | `request`                 | —                                                                        | —         |
| response                | `response`                | —                                                                        | —         |
| request mismatch        | `request mismatch`        | —                                                                        | —         |
| hash                    | `hash`                    | —                                                                        | —         |
| diff summary            | `diff summary`            | —                                                                        | —         |
| cassette format version | `cassette format version` | —                                                                        | —         |
| integrity               | `integrity`               | —                                                                        | —         |
| configuration           | `configuration`           | —                                                                        | —         |
| configuration file      | `configuration file`      | `config file` (as in the source precedence chain)                        | —         |
| defaults                | `defaults`                | —                                                                        | —         |
| precedence              | `precedence`              | —                                                                        | —         |
| subcommand              | `subcommand`              | —                                                                        | —         |
| argument                | `argument`                | —                                                                        | —         |
| value                   | `value`                   | —                                                                        | —         |
| environment variable    | `environment variable`    | —                                                                        | —         |
| namespace               | `namespace`               | —                                                                        | —         |
| nested key              | `nested key`              | —                                                                        | —         |
| I/O failure             | `I/O failure`             | `io failure` (only as copied from the source `harness-error-io` message) | —         |
| locale                  | `locale`                  | —                                                                        | —         |
| fallback locale         | `fallback locale`         | —                                                                        | —         |

_Table 12: English, United Kingdom terminology._

### Spanish, Latin America (`es-419`)

Latin American Spanish follows the neutral-Spanish convention used in the
reviewed Netsuke catalogue: diagnostics are impersonal statements of fact («no
se encontró el casete», «se esperaba … se observó …») and the reader is not
addressed directly. Subcommand descriptions use the infinitive («Grabar»,
«Reproducir», «Verificar»), as Netsuke's `es-419` subcommand help does. Error
fragments follow an untranslated Latin prefix, so they begin in lower case and
have no terminal full stop.

The domain vocabulary is mostly native. A cassette is `casete`, the adapted
spelling of the audio-cassette word, which keeps the VCR metaphor; it is
treated as masculine («el casete») in this variant. The record and replay pair
is `grabar` and `reproducir`, the verbs used for audio and video, and verify is
`verificar`. `upstream` is kept as an English loan («el upstream», «la API de
LLM upstream»), because the literal «río arriba» is not technical usage and
«ascendente» is rarely understood as a network role. The verb proxy is rendered
periphrastically as «actuar como proxy», since Spanish has no accepted verb
derived from the loan. `hash` stays as a loan; «resumen» is avoided for it
because it collides with «resumen de diferencias» (diff summary). Harness is
«arnés de pruebas», the calque used in Spanish software-testing terminology,
always with its qualifier so that the bare word is not read as tack or safety
equipment.

This variant differs from `es-ES` where regional usage does. A request is
`solicitud` (Spain: `petición`); a failure is `falla` (Spain: `fallo`);
completed events use the simple past («no se encontró», «falló») where Spain
uses the present perfect; unsupported is «no compatible» (Spain: «no admitida»);
`casete` is masculine (Spain: feminine); and the fallback locale is «de
respaldo» (Spain: «de reserva»). `Archivo`, not `fichero`, is the word for a
file. Input/output is abbreviated `E/S`, the established Spanish form.

Provenance: the impersonal register, «no válido» for invalid, «falta un
argumento obligatorio», `subcomando`, `argumento`, `valor`, «archivo de
configuración», «variable de entorno», «configuración regional» and `E/S`
follow the reviewed Netsuke glossary and catalogue for this locale, whose
register guidance cites the
[Microsoft Spanish (Neutral) style guide](https://aka.ms/spanish-neutral-styleguide).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether «arnés de
pruebas» or «banco de pruebas» is the better common noun for harness; whether
readers prefer the adapted `casete` or the unadapted loan `cassette`, and
whether the masculine gender is right across the region; and whether «falla de
E/S» should give way to the more neutral «error de E/S» used by Netsuke.

| title                   | preferred                            | allowed                                          | forbidden                                   |
| ----------------------- | ------------------------------------ | ------------------------------------------------ | ------------------------------------------- |
| harness                 | `arnés de pruebas`                   | `banco de pruebas`                               | —                                           |
| cassette                | `casete`                             | `cassette` (unadapted loan)                      | `cinta` (means tape, not the cassette file) |
| interaction             | `interacción`                        | —                                                | —                                           |
| record (verb)           | `grabar`                             | —                                                | `registrar` (reads as "log" or "register")  |
| replay (verb)           | `reproducir`                         | —                                                | —                                           |
| verify (verb)           | `verificar`                          | `comprobar`                                      | —                                           |
| mode                    | `modo`                               | —                                                | —                                           |
| upstream                | `upstream`                           | `servicio upstream`                              | `río arriba` (literal; not technical usage) |
| proxy (verb)            | `actuar como proxy`                  | `redirigir mediante proxy`                       | —                                           |
| request                 | `solicitud`                          | —                                                | —                                           |
| response                | `respuesta`                          | —                                                | —                                           |
| request mismatch        | `discrepancia de solicitud`          | —                                                | —                                           |
| hash                    | `hash`                               | `valor hash`                                     | `resumen` (collides with diff summary)      |
| diff summary            | `resumen de diferencias`             | —                                                | —                                           |
| cassette format version | `versión del formato de casete`      | —                                                | —                                           |
| integrity               | `integridad`                         | —                                                | —                                           |
| configuration           | `configuración`                      | —                                                | —                                           |
| configuration file      | `archivo de configuración`           | —                                                | —                                           |
| defaults                | `valores predeterminados`            | `valores por defecto`                            | —                                           |
| precedence              | `precedencia`                        | `prioridad`                                      | —                                           |
| subcommand              | `subcomando`                         | —                                                | —                                           |
| argument                | `argumento`                          | —                                                | —                                           |
| value                   | `valor`                              | —                                                | —                                           |
| environment variable    | `variable de entorno`                | —                                                | —                                           |
| namespace               | `espacio de nombres`                 | —                                                | —                                           |
| nested key              | `clave anidada`                      | —                                                | —                                           |
| I/O failure             | `falla de E/S`                       | `error de E/S`                                   | —                                           |
| locale                  | `configuración regional`             | `etiqueta de idioma` (for the BCP 47 tag itself) | —                                           |
| fallback locale         | `configuración regional de respaldo` | —                                                | —                                           |

_Table 13: Spanish, Latin America terminology._

### Spanish, Spain (`es-ES`)

Spanish for Spain uses the formal, impersonal register of the reviewed Netsuke
catalogue: third-person and passive-reflexive constructions («no se ha
encontrado la casete», «se esperaba … se ha observado …») with no visible «tú»
or «usted». Subcommand descriptions use the third-person present («Graba»,
«Reproduce», «Verifica»), as Netsuke's `es-ES` subcommand help does. Error
fragments follow an untranslated Latin prefix, so they begin in lower case and
have no terminal full stop.

The domain vocabulary is mostly native. A cassette is `casete`, the adapted
spelling of the audio-cassette word, which keeps the VCR metaphor; it is
treated as feminine («la casete») in this variant. The record and replay pair is
`grabar` and `reproducir`, the verbs used for audio and video, and verify is
`verificar`. `upstream` is kept as an English loan («el upstream», «la API de
LLM upstream»), because the literal «río arriba» is not technical usage and
«ascendente» is rarely understood as a network role. The verb proxy is rendered
periphrastically as «actuar como proxy». `hash` stays as a loan; «resumen» is
avoided for it because it collides with «resumen de diferencias» (diff
summary). Harness is «arnés de pruebas», the calque used in Spanish
software-testing terminology, always with its qualifier so that the bare word
is not read as tack or safety equipment.

This variant differs from `es-419` where Peninsular usage does. A request is
`petición` (Latin America: `solicitud`); a failure is `fallo` (Latin America:
`falla`); completed events use the present perfect («no se ha encontrado», «ha
fallado») where Latin America uses the simple past; unsupported is «no
admitida» (Latin America: «no compatible»); `casete` is feminine (Latin
America: masculine); and the fallback locale is «de reserva» (Latin America:
«de respaldo»). `Archivo` is kept for a file, as in Netsuke, with `fichero`
tolerated as the older Peninsular alternative. Input/output is abbreviated
`E/S`.

Provenance: the impersonal register, «no válido» for invalid, «falta el
argumento requerido», `subcomando`, `argumento`, `valor`, «archivo de
configuración», «variable de entorno», «configuración regional» and `E/S`
follow the reviewed Netsuke glossary and catalogue for this locale, whose
register guidance cites the
[KDE Spanish general rules](https://l10n.kde.org/teams/es/normas_generales.php)
and the [KDE glossary](https://l10n.kde.org/teams/es/glosario.php). The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether «arnés de
pruebas» or «banco de pruebas» is the better common noun for harness; whether
the feminine «la casete» or the masculine «el casete» is preferred by
developers in Spain; and whether `petición` should also replace `solicitud` in
any shared Spanish documentation.

| title                   | preferred                           | allowed                                          | forbidden                                   |
| ----------------------- | ----------------------------------- | ------------------------------------------------ | ------------------------------------------- |
| harness                 | `arnés de pruebas`                  | `banco de pruebas`                               | —                                           |
| cassette                | `casete`                            | `cassette` (unadapted loan)                      | `cinta` (means tape, not the cassette file) |
| interaction             | `interacción`                       | —                                                | —                                           |
| record (verb)           | `grabar`                            | —                                                | `registrar` (reads as "log" or "register")  |
| replay (verb)           | `reproducir`                        | —                                                | —                                           |
| verify (verb)           | `verificar`                         | `comprobar`                                      | —                                           |
| mode                    | `modo`                              | —                                                | —                                           |
| upstream                | `upstream`                          | `servicio upstream`                              | `río arriba` (literal; not technical usage) |
| proxy (verb)            | `actuar como proxy`                 | `hacer de proxy`                                 | —                                           |
| request                 | `petición`                          | —                                                | —                                           |
| response                | `respuesta`                         | —                                                | —                                           |
| request mismatch        | `discrepancia de petición`          | —                                                | —                                           |
| hash                    | `hash`                              | `valor hash`                                     | `resumen` (collides with diff summary)      |
| diff summary            | `resumen de diferencias`            | —                                                | —                                           |
| cassette format version | `versión del formato de casete`     | —                                                | —                                           |
| integrity               | `integridad`                        | —                                                | —                                           |
| configuration           | `configuración`                     | —                                                | —                                           |
| configuration file      | `archivo de configuración`          | `fichero de configuración`                       | —                                           |
| defaults                | `valores predeterminados`           | `valores por defecto`                            | —                                           |
| precedence              | `precedencia`                       | `prioridad`                                      | —                                           |
| subcommand              | `subcomando`                        | —                                                | —                                           |
| argument                | `argumento`                         | —                                                | —                                           |
| value                   | `valor`                             | —                                                | —                                           |
| environment variable    | `variable de entorno`               | —                                                | —                                           |
| namespace               | `espacio de nombres`                | —                                                | —                                           |
| nested key              | `clave anidada`                     | —                                                | —                                           |
| I/O failure             | `fallo de E/S`                      | `error de E/S`                                   | —                                           |
| locale                  | `configuración regional`            | `etiqueta de idioma` (for the BCP 47 tag itself) | —                                           |
| fallback locale         | `configuración regional de reserva` | —                                                | —                                           |

_Table 14: Spanish, Spain terminology._

### Persian (`fa`)

Persian software text addresses the reader with «شما» and plural verb
agreement, as the reviewed Netsuke catalogue does, but the Spycatcher Harness
messages need no address form: error fragments are impersonal statements («کاست
پیدا نشد»، «پشتیبانی نمی‌شود») and the subcommand descriptions use verbal nouns
(«ضبط»، «بازپخش»، «راستی‌آزمایی») in the style of Netsuke's subcommand help.
Error fragments follow an untranslated Latin prefix and carry no terminal full
stop. Prose uses the Persian comma (`،`) and semicolon (`؛`); the colon is
unchanged. Compounds are joined with the zero-width non-joiner (U+200C), as in
«پیش‌فرض‌ها» and «می‌کند», and the ezafe on a word ending in silent he is written
with the hamze-above form («نسخهٔ قالب کاست»). Tooling must preserve both.
Directionality mechanics are owned by the
[translator's guide](translators-guide.md#8-right-to-left-locales).

The vocabulary mixes native terms and settled loans. A cassette is «کاست», the
everyday loan for an audio cassette, which keeps the VCR metaphor; «نوار»
("tape") is not used. The record and replay pair is «ضبط کردن» and «بازپخش
کردن», the verbs used for audio and video; «ثبت کردن» is avoided because it
means to register or log. Verify is «راستی‌آزمایی کردن», the established word
for verification, kept apart from the weaker «بررسی» ("check"). `upstream` is
rendered with the native adjective «بالادستی» («سرویس بالادستی»), which Persian
network writing already uses for upstream servers. The verb proxy uses the loan
in a light-verb construction, «پراکسی کردن». Hash is the loan «هش». Integrity
is «یکپارچگی», the term used for data integrity. Harness is «بستر آزمون», a
descriptive rendering, since Persian has no settled equivalent and the literal
words for a harness are unrelated to software.

Latin-script tokens (`CLI`, `env`, `cmds`, `UTF-8`, `LLM`, `API`) are never
transliterated; a Persian plural suffix attaches directly, as in «APIهای».
Where a sentence would otherwise open with a Latin token or a placeable, it is
rephrased to open with a Persian word (for example «ابزار { $binary }» and
«کدگذاری UTF-8 نامعتبر»), so that the paragraph direction is set by Persian
text. I/O is spelled out as «ورودی/خروجی», following Netsuke's catalogue.

Provenance: «پیکربندی» and «پروندهٔ پیکربندی», «زیرفرمان», «آرگومان», «مقدار»,
«نامعتبر», «آرگومان الزامی ارائه نشده است», «متغیر محیطی», «ورودی/خروجی» and
the locale term follow the reviewed Netsuke glossary and catalogue for this
locale, whose register guidance cites the
[Microsoft Persian localization style guide](https://aka.ms/persian-styleguide).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether «بستر آزمون» or
a loan such as «هارنس آزمون» is clearer for harness; whether «بالادستی» or the
loan «آپ‌استریم» is more readily understood by developers; whether «تقدم» or the
more common «اولویت» is better for precedence; and whether «یکپارچگی» or «صحت»
is the better word for integrity.

| title                   | preferred                    | allowed                                  | forbidden                                  |
| ----------------------- | ---------------------------- | ---------------------------------------- | ------------------------------------------ |
| harness                 | `بستر آزمون`                 | `هارنس آزمون`                            | —                                          |
| cassette                | `کاست`                       | —                                        | `نوار` (means tape, not the cassette file) |
| interaction             | `تعامل`                      | —                                        | `نشست` (means session, not one exchange)   |
| record (verb)           | `ضبط کردن`                   | —                                        | `ثبت کردن` (reads as "register" or "log")  |
| replay (verb)           | `بازپخش کردن`                | —                                        | —                                          |
| verify (verb)           | `راستی‌آزمایی کردن`           | `صحت‌سنجی کردن`                           | —                                          |
| mode                    | `حالت`                       | —                                        | —                                          |
| upstream                | `بالادستی`                    | `سرویس بالادستی`; `آپ‌استریم`              | —                                          |
| proxy (verb)            | `پراکسی کردن`                | —                                        | —                                          |
| request                 | `درخواست`                    | —                                        | —                                          |
| response                | `پاسخ`                       | —                                        | —                                          |
| request mismatch        | `ناهمخوانی درخواست`          | `عدم تطابق درخواست`                      | —                                          |
| hash                    | `هش`                         | —                                        | —                                          |
| diff summary            | `خلاصهٔ تفاوت‌ها`               | —                                        | —                                          |
| cassette format version | `نسخهٔ قالب کاست`             | —                                        | —                                          |
| integrity               | `یکپارچگی`                   | `صحت`                                    | —                                          |
| configuration           | `پیکربندی`                   | —                                        | —                                          |
| configuration file      | `پروندهٔ پیکربندی`            | `فایل پیکربندی`                          | —                                          |
| defaults                | `پیش‌فرض‌ها`                   | `مقادیر پیش‌فرض`                          | —                                          |
| precedence              | `تقدم`                       | `اولویت`                                 | —                                          |
| subcommand              | `زیرفرمان`                   | —                                        | —                                          |
| argument                | `آرگومان`                    | —                                        | —                                          |
| value                   | `مقدار`                      | —                                        | —                                          |
| environment variable    | `متغیر محیطی`                | —                                        | —                                          |
| namespace               | `فضای نام`                   | —                                        | —                                          |
| nested key              | `کلید تودرتو`                | —                                        | —                                          |
| I/O failure             | `خطای ورودی/خروجی`           | —                                        | —                                          |
| locale                  | `شناسهٔ زبان و منطقه`         | `برچسب زبان` (for the BCP 47 tag itself) | `لوکال` (collides with "local")            |
| fallback locale         | `شناسهٔ زبان و منطقهٔ جایگزین` | —                                        | —                                          |

_Table 15: Persian terminology._

### Finnish (`fi`)

Spycatcher Harness's Finnish text does not address the reader in its
diagnostics. Error fragments are impersonal statements of fact in the third
person or the negative passive that Finnish uses for results
(`kasettia ei löytynyt`, `versiota ei tueta`), start in lower case, and carry
no terminal full stop because they follow a Latin prefix. The three subcommand
descriptions use the informal second-person singular imperative (`Välitä`,
`Tallenna`, `Toista`, `Tarkista`), which is the form the reviewed Netsuke
catalogue uses for its own subcommand help. The polite plural is not used.
Finnish has no grammatical gender, so no inclusive-language device is needed.

Finnish technical writing prefers short native words that inflect cleanly over
English loans, and the Spycatcher terms follow that practice. `kasetti` is the
everyday word for an audio or video cassette and carries the VCR metaphor
without explanation. The record/replay pair is `tallentaa` and `toistaa`;
`tallentaa` also means "to save", which suits a tool that saves traffic to a
file, whereas `nauhoittaa` ("to tape") is kept as an allowed colloquial
alternative only. `upstream` is rendered with the native spatial noun
`ylävirta`, used in its local cases (`ylävirtaan`, `ylävirran`), because an
unadapted `upstream` cannot take Finnish case endings gracefully.
`testivaljaat` is a plural-only noun, so its modifiers and verbs agree in the
plural; bare `valjaat` is avoided where the context does not already establish
testing.

Three points need care. `tila` alone means both "mode" and "state", so the
operating mode is `toimintatila`. A request mismatch is expressed as the clause
`pyyntö ei täsmää` and not as a coined abstract noun, because Finnish
diagnostics read more naturally as a statement. Invariant tokens are never
inflected with a colon suffix: the catalogue restructures the sentence
(`virheellinen UTF-8 argumentissa …`, `LLM API -testaukseen`) so that `UTF-8`,
`LLM`, `API`, and placeables stay in the nominative, and the head noun before a
placeable (`argumentille { $argument }`, `versiota { $found }`) carries the
case instead. Compounds whose first part is a multi-word Latin token take a
space before the hyphen (`LLM API -liikenne`).

Provenance: the impersonal register, the informal imperative for subcommand
help, and the shared vocabulary `alikomento`, `argumentti`, `arvo`,
`virheellinen`, `puuttuu`, `tuntematon`, `asetustiedosto`, `ympäristömuuttuja`,
`vastaus`, `tiiviste`, `siirräntävirhe`, and `lokaali` follow the reviewed
Netsuke Finnish glossary and catalogue, which in turn rely on the
[Sailfish OS Finnish style guide](https://docs.sailfishos.org/Develop/L10n/Style_Guides/Finnish/)
and the [lokalisointi.fi sanakirja](https://lokalisointi.fi/sanakirja/).
Unlike Netsuke's catalogue, error fragments start in lower case here because
they follow an untranslated prefix. The Spycatcher-specific terms (cassette,
interaction, record, replay, verify, upstream, request mismatch, hash, diff
summary, harness) are first drafts that have not yet had native-speaker review.
Open questions: whether `vuorovaikutus` reads naturally for one recorded
request/response exchange or whether a reviewer prefers `tapahtuma`; whether
`ylävirta` is preferred over keeping `upstream` as a loan; and whether
`testivaljaat` or a descriptive `testityökalu` is the better common noun.

| title                   | preferred              | allowed                                          | forbidden |
| ----------------------- | ---------------------- | ------------------------------------------------ | --------- |
| harness                 | `testivaljaat`         | —                                                | —         |
| cassette                | `kasetti`              | —                                                | —         |
| interaction             | `vuorovaikutus`        | —                                                | —         |
| record (verb)           | `tallentaa`            | `nauhoittaa` (colloquial, tape metaphor)         | —         |
| replay (verb)           | `toistaa`              | —                                                | —         |
| verify (verb)           | `tarkistaa`            | `varmentaa`                                      | —         |
| mode                    | `toimintatila`         | `tila` (only where the context excludes "state") | —         |
| upstream                | `ylävirta`             | `ylävirran palvelu`                              | —         |
| proxy (verb)            | `välittää`             | `toimia välityspalvelimena`                      | —         |
| request                 | `pyyntö`               | —                                                | —         |
| response                | `vastaus`              | —                                                | —         |
| request mismatch        | `pyyntö ei täsmää`     | `pyyntöjen ristiriita`                           | —         |
| hash                    | `tiiviste`             | `hajautusarvo`                                   | —         |
| diff summary            | `erojen yhteenveto`    | `eroyhteenveto`                                  | —         |
| cassette format version | `kasettimuodon versio` | —                                                | —         |
| integrity               | `eheys`                | —                                                | —         |
| configuration           | `asetukset`            | `määritys`                                       | —         |
| configuration file      | `asetustiedosto`       | `määritystiedosto`                               | —         |
| defaults                | `oletusarvot`          | `oletusasetukset`                                | —         |
| precedence              | `etusijajärjestys`     | `etusija`                                        | —         |
| subcommand              | `alikomento`           | —                                                | —         |
| argument                | `argumentti`           | —                                                | —         |
| value                   | `arvo`                 | —                                                | —         |
| environment variable    | `ympäristömuuttuja`    | —                                                | —         |
| namespace               | `nimiavaruus`          | —                                                | —         |
| nested key              | `sisäkkäinen avain`    | —                                                | —         |
| I/O failure             | `siirräntävirhe`       | `I/O-virhe`                                      | —         |
| locale                  | `lokaali`              | `kielitunnus` (for the BCP 47 tag itself)        | —         |
| fallback locale         | `varalokaali`          | `varakieli`                                      | —         |

_Table 16: Finnish terminology._

### French (`fr`)

Spycatcher Harness's French text is impersonal throughout. Error fragments are
nominal phrases without an article or a finite verb (`cassette introuvable`,
`échec de la requête en amont`), start in lower case, and carry no terminal
full stop because they follow a Latin prefix. Subcommand descriptions use the
infinitive (`Relayer`, `Rejouer`, `Vérifier`), as the reviewed Netsuke
catalogue does, so no message needs `vous` or `tu`; where direct address ever
becomes necessary, the formal `vous` applies. Nominal and infinitive
constructions also avoid gendered agreement with the reader, so no
inclusive-writing device is required. Past participles that summarize a
comparison stay invariable (`attendu …, observé …`, `attendu …, reçu …`)
because their referent is a placeable.

French typography places a no-break space before a colon and a semicolon. The
catalogue uses U+00A0 before both marks in prose, and never inside code lines,
placeables, or the literal precedence chain `CLI > env > … > …`. `non valide`
is used for "invalid" in every message, following Netsuke, in preference to the
anglicism `invalide`. `I/O` uses the established French abbreviation `E/S`.

The domain terms are mostly cognates. `cassette` is the ordinary French word
and keeps the VCR metaphor. The record/replay pair is `enregistrer` and
`rejouer`, with the nouns `enregistrement` and `rejeu`; `rejouer` is the verb
French developers use for replaying requests, whereas `relire` suggests reading
a file again. `upstream` is rendered with `amont`, used adverbially (`en amont`,
`vers l'amont`), the standard French directional metaphor for the service a
proxy forwards to. The verb "to proxy" is `relayer`, because French has no verb
derived from `proxy`. A hash value is an `empreinte`; `hachage` names the
algorithm or the operation, as in Netsuke, and the culinary `hachis` is a known
mistranslation. `harnais` translates the common noun on its own when the
sentence already mentions tests, and expands to `harnais de test` otherwise.

Provenance: the impersonal register with infinitive subcommand help, the
spacing rule, and the shared vocabulary `sous-commande`, `argument`, `valeur`,
`non valide`, `manquant`, `inconnu`, `fichier de configuration`,
`variable d'environnement`, `valeurs par défaut`, `espace de noms`, `clé`,
`erreur d'E/S`, and `locale` follow the reviewed Netsuke French glossary and
catalogue, which cite the
[Microsoft French style guide](https://learn.microsoft.com/fr-fr/globalization/reference/microsoft-style-guides)
and the
[OQLF spacing table](https://vitrinelinguistique.oqlf.gouv.qc.ca/22039/la-typographie/espacement/espacement-avant-et-apres-les-signes-de-ponctuation-et-les-symboles).
Unlike Netsuke's catalogue, error fragments start in lower case here because
they follow an untranslated prefix, and the semicolon takes U+00A0 where
Netsuke's glossary allows the narrow U+202F. The Spycatcher-specific terms
(cassette, interaction, record, replay, verify, upstream, request mismatch,
hash, diff summary, harness) are first drafts that have not yet had
native-speaker review. Open questions: whether `empreinte` or the loan `hash`
is preferred for the digest value; whether `relayer` is clear enough for "to
proxy"; and whether `requête non concordante` or `discordance de requête` is
the better name for a request mismatch.

| title                   | preferred                               | allowed                                                                   | forbidden                 |
| ----------------------- | --------------------------------------- | ------------------------------------------------------------------------- | ------------------------- |
| harness                 | `harnais`                               | `harnais de test` (where the context does not mention tests)              | —                         |
| cassette                | `cassette`                              | —                                                                         | —                         |
| interaction             | `interaction`                           | `échange`                                                                 | —                         |
| record (verb)           | `enregistrer`                           | —                                                                         | —                         |
| replay (verb)           | `rejouer`                               | —                                                                         | —                         |
| verify (verb)           | `vérifier`                              | —                                                                         | —                         |
| mode                    | `mode`                                  | —                                                                         | —                         |
| upstream                | `amont` (as `en amont`, `vers l'amont`) | `service amont`                                                           | —                         |
| proxy (verb)            | `relayer`                               | `faire office de proxy`                                                   | —                         |
| request                 | `requête`                               | —                                                                         | —                         |
| response                | `réponse`                               | —                                                                         | —                         |
| request mismatch        | `requête non concordante`               | `discordance de requête`                                                  | —                         |
| hash                    | `empreinte`                             | `hash`; `hachage` (the algorithm or operation)                            | `hachis` (culinary sense) |
| diff summary            | `résumé des différences`                | —                                                                         | —                         |
| cassette format version | `version du format de cassette`         | —                                                                         | —                         |
| integrity               | `intégrité`                             | —                                                                         | —                         |
| configuration           | `configuration`                         | —                                                                         | —                         |
| configuration file      | `fichier de configuration`              | —                                                                         | —                         |
| defaults                | `valeurs par défaut`                    | —                                                                         | —                         |
| precedence              | `priorité`                              | `ordre de priorité`                                                       | —                         |
| subcommand              | `sous-commande`                         | —                                                                         | —                         |
| argument                | `argument`                              | —                                                                         | —                         |
| value                   | `valeur`                                | —                                                                         | —                         |
| environment variable    | `variable d'environnement`              | —                                                                         | —                         |
| namespace               | `espace de noms`                        | —                                                                         | —                         |
| nested key              | `clé imbriquée`                         | —                                                                         | —                         |
| I/O failure             | `erreur d'E/S`                          | `échec d'E/S`                                                             | —                         |
| locale                  | `locale`                                | `étiquette de langue` (for the BCP 47 tag itself); `paramètres régionaux` | —                         |
| fallback locale         | `locale de repli`                       | —                                                                         | —                         |

_Table 17: French terminology._

### Scottish Gaelic (`gd`)

Spycatcher Harness's Scottish Gaelic text addresses the reader only in the
three subcommand descriptions, which use the informal singular imperative
(`Obraich`, `Clàraich`, `Ath-chluich`, `Dearbh`) that goes with _thu_; _sibh_
forms are not used. Error fragments are impersonal: a noun phrase
(`cèiseag mhì-dhligheach`), a statement with `tha … a dhìth`, or the impersonal
past (`cha deach … a lorg`, `fhuaireadh`, `chunnacas`). They start in lower
case and carry no terminal full stop because they follow a Latin prefix. Longer
help prose uses the habitual `Bidh … a' …` pattern of the reviewed Netsuke
catalogue. Gaelic verbs and imperatives do not mark the reader's gender, so no
inclusive-language device is needed.

Native or nativized words are used wherever one is attested or transparent.
`cèiseag` is the Gaelic word for an audio or video cassette and keeps the VCR
metaphor; it is feminine, so it lenites after the article and lenites its
adjective (`a' chèiseag`, `cèiseag mhì-dhligheach`, genitive `na cèiseige`).
The record/replay pair is `clàraich` and `ath-chluich`, with the verbal nouns
`clàradh` and `ath-chluich`. `acfhainn` means both "harness" and "apparatus,
equipment", so it carries the test-harness sense without the horse-tack reading
being the only one; it expands to `acfhainn-deuchainn` where the sentence does
not already mention testing. `upstream` has no attested Gaelic computing
equivalent and stays an unadapted, uninflected English loan placed after its
noun (`iarrtas upstream`, `an t-seirbheis upstream`); a literal river metaphor
would not be understood. `progsaidh` is the nativized noun for a proxy, and the
verb is expressed as `obraich mar phrogsaidh`.

Three hazards apply. A request mismatch is phrased with the loan verb
`maidseadh` and not with `co-fhreagairt`, because `freagairt` is the term for a
response and the compound would blur the two concepts in the same message.
Integrity is `iomlanachd` (wholeness); `treibhdhireas` means moral integrity
and is wrong for data. Lenition and genitive inflection apply to ordinary
vocabulary only: placeables, `LLM`, `API`, `UTF-8`, `CLI`, `cmds`, and
`upstream` are never lenited or inflected, and the catalogue places them where
no mutation is expected. `I/O` is written out as `ion-chuir/às-chuir`, as in
Netsuke, because Gaelic technical writing has no established abbreviation.

Provenance: the _thu_ register, the `Bidh … a' …` help pattern, and the shared
vocabulary `fo-àithne`, `argamaid`, `luach`, `mì-dhligheach`, `dligheach`,
`a dhìth`, `neo-aithnichte`, `rèiteachadh`, `faidhle rèiteachaidh`,
`bun-roghainn`, `caochladair àrainneachd`, `iuchair`, `neadaichte`, `freagairt`,
`hais`, `tionndadh`, `fòrmat`, `loidhne-àithne`,
`mearachd ion-chuir/às-chuir`, and `sgeama ionadail` follow the reviewed
Netsuke Scottish Gaelic glossary and catalogue, which rely on the
[Microsoft Scottish Gaelic Style Guide](https://download.microsoft.com/download/0/6/A/06A8E943-9546-4230-AD42-D1F592B9276E/gla-gbr-StyleGuide.pdf)
and [Am Faclair Beag](https://www.faclair.com/). Unlike Netsuke's catalogue,
error fragments start in lower case here because they follow an untranslated
prefix. The Spycatcher-specific terms (cassette, interaction, record, replay,
verify, upstream, request mismatch, hash, diff summary, harness) are first
drafts that have not yet had native-speaker review, and none of them was
checked against a dictionary while drafting. Open questions: whether `cèiseag`
is the form a reviewer expects for a cassette; whether `acfhainn` is acceptable
for a test harness; whether `upstream` should stay a loan; whether
`cinntitheach`, used for "deterministic" in the help text, is an acceptable
coinage; whether `ainm-spàs` is the preferred word for a namespace; whether
`fo-loidhne` is understood as the underscore character; and whether
`prìomhachas` conveys configuration precedence.

| title                   | preferred                                  | allowed                                                           | forbidden                                                      |
| ----------------------- | ------------------------------------------ | ----------------------------------------------------------------- | -------------------------------------------------------------- |
| harness                 | `acfhainn`                                 | `acfhainn-deuchainn` (where the context does not mention testing) | —                                                              |
| cassette                | `cèiseag`                                  | —                                                                 | —                                                              |
| interaction             | `eadar-ghnìomh`                            | —                                                                 | —                                                              |
| record (verb)           | `clàraich`                                 | —                                                                 | —                                                              |
| replay (verb)           | `ath-chluich`                              | —                                                                 | —                                                              |
| verify (verb)           | `dearbh`                                   | —                                                                 | —                                                              |
| mode                    | `modh`                                     | —                                                                 | —                                                              |
| upstream                | `upstream` (unadapted loan)                | `seirbheis upstream`                                              | —                                                              |
| proxy (verb)            | `obraich mar phrogsaidh`                   | —                                                                 | —                                                              |
| request                 | `iarrtas`                                  | —                                                                 | —                                                              |
| response                | `freagairt`                                | —                                                                 | —                                                              |
| request mismatch        | `iarrtas nach eil a' maidseadh`            | —                                                                 | `co-fhreagairt` (collides with `freagairt`, the response term) |
| hash                    | `hais`                                     | —                                                                 | —                                                              |
| diff summary            | `geàrr-chunntas nan eadar-dhealachaidhean` | —                                                                 | —                                                              |
| cassette format version | `tionndadh fòrmat na cèiseige`             | —                                                                 | —                                                              |
| integrity               | `iomlanachd`                               | —                                                                 | `treibhdhireas` (moral integrity)                              |
| configuration           | `rèiteachadh`                              | —                                                                 | —                                                              |
| configuration file      | `faidhle rèiteachaidh`                     | —                                                                 | —                                                              |
| defaults                | `bun-roghainnean`                          | `luachan bunaiteach`                                              | —                                                              |
| precedence              | `prìomhachas`                              | `òrdugh prìomhachais`                                             | —                                                              |
| subcommand              | `fo-àithne`                                | —                                                                 | —                                                              |
| argument                | `argamaid`                                 | —                                                                 | —                                                              |
| value                   | `luach`                                    | —                                                                 | —                                                              |
| environment variable    | `caochladair àrainneachd`                  | —                                                                 | —                                                              |
| namespace               | `ainm-spàs`                                | —                                                                 | —                                                              |
| nested key              | `iuchair neadaichte`                       | —                                                                 | —                                                              |
| I/O failure             | `mearachd ion-chuir/às-chuir`              | `mearachd I/O`                                                    | —                                                              |
| locale                  | `sgeama ionadail`                          | `taga cànain` (for the BCP 47 tag itself)                         | —                                                              |
| fallback locale         | `sgeama ionadail cùl-taice`                | —                                                                 | —                                                              |

_Table 18: Scottish Gaelic terminology._

### Hebrew (`he`)

Spycatcher Harness's Hebrew text never addresses the reader, which removes the
gender problem that Hebrew imperatives and second-person forms raise.
Subcommand descriptions use the gerund (`תיווך`, `הקלטה`, `ניגון חוזר`,
`אימות`), and error fragments are nominal phrases or third-person statements
about the tool's state (`הקלטת לא נמצאה`, `חסר ארגומנט נדרש`). Fragments carry
no terminal full stop because they follow a Latin prefix; Hebrew has no letter
case. Comparison words that refer to a placeable stay in the unmarked masculine
singular (`צפוי`, `נצפה`, `התקבל`).

Hebrew developer writing mixes native terms with loans. `קלטת` is the everyday
word for an audio or video cassette and keeps the VCR metaphor; `הקלטה`
(recording) shares its root, so the record verb `להקליט` and the cassette
reinforce each other. The replay verb is `לנגן מחדש`, with the gerund
`ניגון חוזר`, which continues the cassette metaphor; `הפעלה מחדש` is avoided
because it means "restart". `upstream` stays in Latin script
(`שירות ה-upstream`), since Hebrew has no settled equivalent and a literal
river metaphor is not used for services. `אינטראקציה`, `פורמט`, and
`דטרמיניסטי` are established transliterated loans; `פורמט` is preferred over
`תבנית` for a file format because `תבנית` also means "template". The verb "to
proxy" is `לתווך`. `I/O` uses the established Hebrew form `קלט/פלט`.

Several hazards apply. Integrity is `שלמות`; `יושרה` means moral integrity.
`גיבוב` (hash) differs from `גיבוי` (backup) by one letter, so the fallback
locale is `לוקאל חלופי` and never a phrase built on `גיבוי`. `מצב` means both
"mode" and "state"; the catalogue uses it only for the operating mode. A Hebrew
clitic before a Latin token is joined with a hyphen (`ה-upstream`, `ה-API`),
and the catalogue never attaches a clitic directly to a placeable: it inserts a
head noun (`בארגומנט { $argument }`, `הכלי { $binary }`) so that the sentence
also begins with Hebrew text. Directionality mechanics are owned by the
[translator's guide](translators-guide.md#8-right-to-left-locales).

Provenance: the impersonal gerund register, the hyphen after a clitic, and the
shared vocabulary `פקודת משנה`, `ארגומנט`, `ערך`, `לא תקין`, `תקפים`, `חסר`,
`לא מוכר`, `תצורה`, `קובץ תצורה`, `ברירת מחדל`, `משתנה סביבה`, `מקונן`, `תגובה`,
`גיבוב`, `שגיאת קלט/פלט`, `שורת פקודה`, and `לוקאל` follow the reviewed
Netsuke Hebrew glossary and catalogue, which rely on the
[Microsoft Hebrew localization style guide](https://aka.ms/hebrew-styleguide)
and
[Unbabel's Hebrew language guidelines](https://help.unbabel.com/hc/en-us/articles/4413927494167-Language-Guidelines-Hebrew).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `ניגון חוזר` or
`שידור חוזר` is the better word for replaying recorded traffic; whether `רתמה`
reads naturally for a test harness or a reviewer prefers the loan `הרנס`;
whether `upstream` should stay in Latin script; and whether `לתווך` is clear
for "to proxy".

| title                   | preferred                 | allowed                                                  | forbidden                       |
| ----------------------- | ------------------------- | -------------------------------------------------------- | ------------------------------- |
| harness                 | `רתמה`                    | `רתמת בדיקות` (where the context does not mention tests) | —                               |
| cassette                | `קלטת`                    | —                                                        | —                               |
| interaction             | `אינטראקציה`              | —                                                        | —                               |
| record (verb)           | `להקליט`                  | —                                                        | —                               |
| replay (verb)           | `לנגן מחדש`               | `לשדר מחדש`                                              | `להפעיל מחדש` (means "restart") |
| verify (verb)           | `לאמת`                    | —                                                        | —                               |
| mode                    | `מצב`                     | `מצב פעולה`                                              | —                               |
| upstream                | `upstream` (Latin script) | `שירות ה-upstream`                                       | —                               |
| proxy (verb)            | `לתווך`                   | `להעביר דרך פרוקסי`                                      | —                               |
| request                 | `בקשה`                    | —                                                        | —                               |
| response                | `תגובה`                   | —                                                        | —                               |
| request mismatch        | `אי-התאמה בבקשה`          | —                                                        | —                               |
| hash                    | `גיבוב`                   | `ערך גיבוב`                                              | `גיבוי` (means "backup")        |
| diff summary            | `סיכום ההבדלים`           | —                                                        | —                               |
| cassette format version | `גרסת פורמט הקלטת`        | —                                                        | —                               |
| integrity               | `שלמות`                   | —                                                        | `יושרה` (moral integrity)       |
| configuration           | `תצורה`                   | —                                                        | —                               |
| configuration file      | `קובץ תצורה`              | —                                                        | —                               |
| defaults                | `ברירות מחדל`             | —                                                        | —                               |
| precedence              | `קדימות`                  | `סדר עדיפות`                                             | —                               |
| subcommand              | `פקודת משנה`              | —                                                        | —                               |
| argument                | `ארגומנט`                 | —                                                        | —                               |
| value                   | `ערך`                     | —                                                        | —                               |
| environment variable    | `משתנה סביבה`             | —                                                        | —                               |
| namespace               | `מרחב שמות`               | —                                                        | —                               |
| nested key              | `מפתח מקונן`              | —                                                        | —                               |
| I/O failure             | `שגיאת קלט/פלט`           | `כשל קלט/פלט`                                            | —                               |
| locale                  | `לוקאל`                   | `תג שפה` (for the BCP 47 tag itself)                     | —                               |
| fallback locale         | `לוקאל חלופי`             | —                                                        | —                               |

_Table 19: Hebrew terminology._

### Hindi (`hi`)

Spycatcher Harness's Hindi text uses the formal आप register. The three
subcommand descriptions use the polite imperative (`प्रॉक्सी करें`, `रिकॉर्ड करें`,
`रीप्ले करें`, `सत्यापित करें`); familiar forms in -ओ are not used. Error fragments
are impersonal noun phrases or short statements (`अमान्य कैसेट`, `कैसेट नहीं मिला`,
`अपस्ट्रीम अनुरोध विफल रहा`) and carry no terminal danda because they follow a
Latin prefix; help prose ends with the danda (`।`). The tool is the grammatical
subject of the long description and takes masculine singular agreement
(`रिकॉर्ड करता है`), as Netsuke does, so no message marks the reader's gender.

Hindi technical writing keeps English loans in Devanagari for concepts without
a settled native term, and joins them to the light verb `करना`. The
record/replay pair is therefore `रिकॉर्ड करना` and `रीप्ले करना`, and `कैसेट`,
`हार्नेस`, `अपस्ट्रीम`, `प्रॉक्सी`, `मोड`, `हैश`, `नेमस्पेस`, and `नेस्टेड` are
transliterated loans. `कैसेट` is the everyday word for an audio or video cassette
and keeps the VCR metaphor. Native terms are used where Netsuke or wider Hindi
computing usage has fixed them: `अनुरोध` (request), `अनुक्रिया` (response),
`विन्यास` (configuration), `तर्क` (argument), `उपआदेश` (subcommand), `मान` (value),
`सत्यापित करना` (verify), `अखंडता` (integrity). Nukta forms are written
consistently (`फ़ाइल`, `डिफ़ॉल्ट`, `ट्रैफ़िक`). `LLM`, `API`, `UTF-8`, `CLI`, and
placeables stay in Latin script, and Hindi postpositions follow them as
separate words, so no token is inflected.

Three hazards apply. The interaction term is the loan `इंटरैक्शन` and not the
native `अंतःक्रिया`, because `अंतःक्रिया` looks and sounds too close to `अनुक्रिया`,
the response term used in the same messages. Integrity is `अखंडता`; `सत्यनिष्ठा`
and `ईमानदारी` mean moral integrity. `environment variable` is `परिवेश चर`, the
form the reviewed Netsuke catalogue uses; Netsuke's glossary table lists
`पर्यावरण चर`, which is kept as an allowed alternative. `I/O` is written out as
`इनपुट/आउटपुट`, as in Netsuke's catalogue.

Provenance: the आप register with polite imperatives, the nukta spelling, and
the shared vocabulary for subcommand, argument, value, invalid, valid, missing,
unknown, configuration file, defaults, environment variable, key, prefix,
request, response, hash, format, verification, I/O error, command line, and
locale follow the reviewed Netsuke Hindi glossary and catalogue, which rely on
the
[Mozilla Hindi (hi-IN) localizer style guide](https://mozilla-l10n.github.io/styleguides/hi-IN/)
and the [Microsoft Hindi style guide](https://aka.ms/hindi-styleguide). The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `अनुरोध बेमेल` or
`अनुरोध असंगति` is the better name for a request mismatch; whether `प्रेक्षित` is
too formal for "observed"; whether `विन्यास` or the loan `कॉन्फ़िगरेशन` should be
standard, since Netsuke's catalogue contains both; and which of `परिवेश चर` and
`पर्यावरण चर` a reviewer prefers.

| title                   | preferred         | allowed                               | forbidden                                              |
| ----------------------- | ----------------- | ------------------------------------- | ------------------------------------------------------ |
| harness                 | `हार्नेस`           | `टेस्ट हार्नेस`                           | —                                                      |
| cassette                | `कैसेट`             | —                                     | —                                                      |
| interaction             | `इंटरैक्शन`          | —                                     | `अंतःक्रिया` (too close to `अनुक्रिया`, the response term) |
| record (verb)           | `रिकॉर्ड करना`     | —                                     | —                                                      |
| replay (verb)           | `रीप्ले करना`       | `दोबारा चलाना`                        | —                                                      |
| verify (verb)           | `सत्यापित करना`    | —                                     | —                                                      |
| mode                    | `मोड`             | —                                     | —                                                      |
| upstream                | `अपस्ट्रीम`         | `अपस्ट्रीम सेवा`                         | —                                                      |
| proxy (verb)            | `प्रॉक्सी करना`     | —                                     | —                                                      |
| request                 | `अनुरोध`           | —                                     | —                                                      |
| response                | `अनुक्रिया`         | `प्रतिक्रिया`                           | —                                                      |
| request mismatch        | `अनुरोध बेमेल`       | `अनुरोध असंगति`                         | —                                                      |
| hash                    | `हैश`              | —                                     | —                                                      |
| diff summary            | `अंतर सारांश`       | —                                     | —                                                      |
| cassette format version | `कैसेट प्रारूप संस्करण` | —                                     | —                                                      |
| integrity               | `अखंडता`           | —                                     | `सत्यनिष्ठा` (moral integrity)                           |
| configuration           | `विन्यास`          | `कॉन्फ़िगरेशन`                           | —                                                      |
| configuration file      | `विन्यास फ़ाइल`     | `कॉन्फ़िगरेशन फ़ाइल`                      | —                                                      |
| defaults                | `डिफ़ॉल्ट मान`      | —                                     | —                                                      |
| precedence              | `वरीयता`          | `वरीयता क्रम`                          | —                                                      |
| subcommand              | `उपआदेश`           | —                                     | —                                                      |
| argument                | `तर्क`             | —                                     | —                                                      |
| value                   | `मान`             | —                                     | —                                                      |
| environment variable    | `परिवेश चर`        | `पर्यावरण चर`                          | —                                                      |
| namespace               | `नेमस्पेस`           | —                                     | —                                                      |
| nested key              | `नेस्टेड कुंजी`        | —                                     | —                                                      |
| I/O failure             | `इनपुट/आउटपुट त्रुटि` | `I/O त्रुटि`                            | —                                                      |
| locale                  | `लोकेल`            | `भाषा टैग` (for the BCP 47 tag itself) | —                                                      |
| fallback locale         | `फ़ॉलबैक लोकेल`      | —                                     | —                                                      |

_Table 20: Hindi terminology._

### Hungarian (`hu`)

Hungarian developer-tool text is impersonal. The catalogue never addresses the
reader: diagnostics state the condition as a lower-case fragment ("érvénytelen
konfiguráció: …"), and the help text describes each subcommand with a verbal
noun phrase ("Az interakciók visszajátszása egy kazettából."), the form the
reviewed Netsuke catalogue uses for its subcommand descriptions. Neither the
informal "tegezés" nor the formal "önözés" is needed, and no gendered form
arises. Where a placeable opens a noun phrase, the article is written `a(z)`,
because the initial sound of the substituted value is unknown.

Literal tokens take Hungarian suffixes after a hyphen without changing their
spelling ("LLM API-k", "I/O-hiba"). Suffixes are never attached directly to a
placeable; a following Hungarian noun carries the case ending instead ("a(z)
`{ $interaction_id }` azonosítójú interakciónál", "ehhez: `{ $argument }`").
Long compounds follow the syllable-count rule and take a hyphen
("kazettaformátum-verzió"). Punctuation in the fragments keeps the source's
colon and semicolon structure, which is natural in Hungarian.

"Cassette" is `kazetta`, the everyday word for an audio or video cassette, so
the VCR metaphor survives intact. Record and replay are the native pair
`rögzít` and `visszajátszik`, the same verbs used of tape; `felvesz` is avoided
for "record" because it also means "pick up" or "accept". "Upstream" stays an
English loan used attributively ("upstream kérés", "az upstream felé"), since
Hungarian has no settled native term for the directional sense and a calque
such as "felsőbb szintű" reads as "higher-level". "Harness" is the native
compound `tesztkeret`; the literal `hám` names horse tack only. "Hash" is
`kivonat`, matching Netsuke's "kivonatoló algoritmus", with the loan `hash`
allowed because developers use it freely.

Provenance: the impersonal register, the `a(z)` article before placeables, and
the wording for argument (`argumentum`), subcommand (`alparancs`), value
(`érték`), invalid (`érvénytelen`), missing (`hiányzó`), unknown
(`ismeretlen`), configuration file (`beállításfájl`), defaults
(`alapértelmezések`), namespace (`névtér`), environment variable
(`környezeti változó`) and locale (`területi beállítások`) follow the reviewed
Netsuke glossary and catalogue for Hungarian, which rest on the
[Microsoft Hungarian style guide](https://aka.ms/hungarian-styleguide), the
[FSF.hu Fordítás HOGYAN](http://forditas.fsf.hu/) and the
[OpenScope dictionary](https://bkil.gitlab.io/openscope-dict-eng-hun/). The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `tesztkeret` or
the loan `harness` reads better to Hungarian developers; whether `upstream`
should gain a head noun ("upstream szolgáltatás"); and whether pairing
`konfiguráció` with Netsuke's `beállításfájl` should be unified on one root
("konfigurációs fájl").

| title                   | preferred                       | allowed                                              | forbidden                                  |
| ----------------------- | ------------------------------- | ---------------------------------------------------- | ------------------------------------------ |
| harness                 | `tesztkeret`                    | `tesztkeretrendszer`; `harness` (loan)               | `hám` (horse tack)                         |
| cassette                | `kazetta`                       | —                                                    | `gyorsítótár` (means cache)                |
| interaction             | `interakció`                    | —                                                    | `munkamenet` (means session)               |
| record (verb)           | `rögzít`                        | —                                                    | `felvesz` (also "pick up", "accept")       |
| replay (verb)           | `visszajátszik`                 | `újrajátszik`                                        | —                                          |
| verify (verb)           | `ellenőriz`                     | —                                                    | —                                          |
| mode                    | `üzemmód`                       | `mód`                                                | —                                          |
| upstream                | `upstream`                      | `upstream szolgáltatás` (when a head noun is needed) | `felsőbb szintű` (reads as "higher-level") |
| proxy (verb)            | `proxyként továbbít`            | `proxyz` (informal)                                  | —                                          |
| request                 | `kérés`                         | —                                                    | —                                          |
| response                | `válasz`                        | —                                                    | —                                          |
| request mismatch        | `kéréseltérés`                  | `a kérés nem egyezik` (full sentence)                | —                                          |
| hash                    | `kivonat`                       | `hash` (loan); `hasítóérték`                         | —                                          |
| diff summary            | `eltérések összefoglalása`      | `diff-összefoglaló`                                  | —                                          |
| cassette format version | `kazettaformátum-verzió`        | `a kazettaformátum verziója`                         | —                                          |
| integrity               | `integritás`                    | `sértetlenség`                                       | —                                          |
| configuration           | `konfiguráció`                  | `beállítások`                                        | —                                          |
| configuration file      | `beállításfájl`                 | `konfigurációs fájl`                                 | —                                          |
| defaults                | `alapértelmezések`              | `alapértelmezett értékek`                            | —                                          |
| precedence              | `elsőbbségi sorrend`            | `elsőbbség`; `prioritás`                             | —                                          |
| subcommand              | `alparancs`                     | —                                                    | —                                          |
| argument                | `argumentum`                    | —                                                    | —                                          |
| value                   | `érték`                         | —                                                    | —                                          |
| environment variable    | `környezeti változó`            | —                                                    | —                                          |
| namespace               | `névtér`                        | —                                                    | —                                          |
| nested key              | `beágyazott kulcs`              | —                                                    | —                                          |
| I/O failure             | `I/O-hiba`                      | `B/K hiba`; `be- és kimeneti hiba`                   | —                                          |
| locale                  | `területi beállítások`          | `nyelvi címke` (for the locale tag itself)           | —                                          |
| fallback locale         | `tartalék területi beállítások` | —                                                    | —                                          |

_Table 21: Hungarian terminology._

### Indonesian (`id`)

Indonesian software text addresses the reader as "Anda" when it must address
anyone, but none of these messages needs to. Diagnostics are agentless,
lower-case fragments ("kaset tidak ditemukan: …"), and the three subcommand
descriptions use the bare verb stem ("Putar ulang interaksi dari kaset."), the
form the reviewed Netsuke catalogue uses for its subcommand descriptions.
Running prose about the program uses the full `me-` verb forms ("merekam",
"memutar ulang", "memverifikasi"). Indonesian has no grammatical gender and no
politeness inflection, so no inclusive-language choice arises.

Indonesian developer writing mixes Indonesianized loans with raw English ones,
and this section follows practitioner usage over purism, as Netsuke does.
`harness`, `upstream`, `hash`, `mode` and `namespace` stay as unmodified loans;
`kaset`, `interaksi`, `konfigurasi`, `integritas`, `respons` and `proksi` use
their standard Indonesianized spellings. Loans are written in plain Latin
script without italics, because terminal output cannot carry them. Punctuation
follows the source: colons and semicolons are used as in English, with no space
before them.

"Cassette" is `kaset`, the ordinary word for an audio or video cassette, which
keeps the VCR metaphor; `pita` ("tape") names the medium, not the file. Record
and replay are `merekam` and `memutar ulang`, the pair used of tape; plain
`mengulang` is avoided because it means "repeat" and would read as a retry.
"Upstream" is kept as a loan because the native `hulu` is understood but is
rare for network services outside a few translated manuals. "Invalid" is
`tidak sah` and "missing" is `tidak ada` throughout, matching Netsuke. "Proxy"
as a verb is `memproksikan`, built regularly on `proksi`.

Provenance: the impersonal diagnostic register, the bare-stem subcommand
descriptions, and the wording for argument (`argumen`), subcommand
(`subperintah`), value (`nilai`), invalid (`tidak sah`), missing (`tidak ada`),
unknown (`tidak dikenal`), configuration file (`berkas konfigurasi`), defaults
(`nilai bawaan`), environment variable (`variabel lingkungan`) and locale
(`lokal`) follow the reviewed Netsuke glossary and catalogue for Indonesian,
which rest on the
[Microsoft Indonesian localization style guide](https://aka.ms/indonesian-styleguide).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `harness` needs
the gloss `harness pengujian` on first use; whether `memproksikan` is accepted
or `meneruskan melalui proksi` is preferred; and whether `lokal` or the raw loan
`locale` should be the fixed form, which Netsuke's own entry leaves open.

| title                   | preferred                   | allowed                                                   | forbidden                              |
| ----------------------- | --------------------------- | --------------------------------------------------------- | -------------------------------------- |
| harness                 | `harness`                   | `harness pengujian` (first-use gloss)                     | `abah-abah` (horse tack)               |
| cassette                | `kaset`                     | —                                                         | `pita` (the tape medium, not the file) |
| interaction             | `interaksi`                 | —                                                         | `sesi` (means session)                 |
| record (verb)           | `merekam`                   | —                                                         | `mencatat` (means log or note down)    |
| replay (verb)           | `memutar ulang`             | —                                                         | `mengulang` (reads as retry)           |
| verify (verb)           | `memverifikasi`             | `memeriksa`                                               | —                                      |
| mode                    | `mode`                      | —                                                         | —                                      |
| upstream                | `upstream`                  | `hulu`; `layanan upstream` (when a head noun is needed)   | —                                      |
| proxy (verb)            | `memproksikan`              | `meneruskan melalui proksi`                               | —                                      |
| request                 | `permintaan`                | —                                                         | —                                      |
| response                | `respons`                   | `tanggapan`                                               | —                                      |
| request mismatch        | `ketidakcocokan permintaan` | `permintaan tidak cocok` (full sentence)                  | —                                      |
| hash                    | `hash`                      | `nilai hash`                                              | —                                      |
| diff summary            | `ringkasan perbedaan`       | `ringkasan diff`                                          | —                                      |
| cassette format version | `versi format kaset`        | —                                                         | —                                      |
| integrity               | `integritas`                | `keutuhan`                                                | —                                      |
| configuration           | `konfigurasi`               | —                                                         | —                                      |
| configuration file      | `berkas konfigurasi`        | `file konfigurasi`                                        | —                                      |
| defaults                | `nilai bawaan`              | `bawaan`                                                  | —                                      |
| precedence              | `prioritas`                 | `urutan prioritas`                                        | —                                      |
| subcommand              | `subperintah`               | —                                                         | —                                      |
| argument                | `argumen`                   | —                                                         | —                                      |
| value                   | `nilai`                     | —                                                         | —                                      |
| environment variable    | `variabel lingkungan`       | —                                                         | —                                      |
| namespace               | `namespace`                 | `ruang nama`                                              | —                                      |
| nested key              | `kunci bersarang`           | —                                                         | —                                      |
| I/O failure             | `kegagalan I/O`             | `galat I/O`                                               | —                                      |
| locale                  | `lokal`                     | `locale` (loan); `tag bahasa` (for the locale tag itself) | —                                      |
| fallback locale         | `lokal cadangan`            | `locale cadangan`                                         | —                                      |

_Table 22: Indonesian terminology._

### Italian (`it`)

Italian technical writing avoids addressing the reader, and the catalogue
follows that rule without exception. Diagnostics are lower-case nominal
fragments ("cassetta non trovata: …") with no "tu" or "Lei" form. The program
and its subcommands are described in the third-person indicative
("`{ $binary }` registra…", "Riproduce le interazioni da una cassetta."), which
keeps the help text impersonal and parallel across the three subcommands.
Participles in the fragments agree with the Italian head noun, never with a
substituted value ("valori … previsti … ricevuti").

English loans stay in Latin script, are invariant in the plural, and take a
gender by established usage: `harness`, `upstream`, `hash`, `namespace` and
`proxy` are masculine ("l'upstream", "il namespace"). Native words are used
wherever Italian developer writing has them: `cassetta`, `interazione`,
`modalità`, `richiesta`, `risposta`, `integrità`, `precedenza`. Punctuation
follows the source's colon and semicolon structure with no space before either
mark, and elision uses the plain apostrophe ("l'integrità", "d'ambiente").

"Cassette" is `cassetta`, the everyday word for an audio or video cassette, so
the VCR metaphor carries over; `nastro` ("tape") names the medium, not the
file. "Record" is `registrare`, the verb used of tape and of logging alike;
`ricordare` is a false friend that means "remember". "Replay" is `riprodurre`,
the playback verb, not `ripetere`, which would read as a retry. "Upstream" is
kept as a loan because the literal "a monte" belongs to prose about pipelines
and rivers and is not used of provider APIs. "Request mismatch" is the nominal
`mancata corrispondenza della richiesta`, which lets the interaction number
follow without any agreement.

Provenance: the impersonal register and the wording for argument (`argomento`),
subcommand (`sottocomando`), value (`valore`), invalid (`non valido`), missing
(`mancante`), unknown (`sconosciuto`), defaults (`predefinito`, here
`valori predefiniti`), I/O error (`errore di I/O`) and locale (`locale`) follow
the reviewed Netsuke glossary and catalogue for Italian, which rest on the
[tp.linux.it "Regole per la buona traduzione"](https://tp.linux.it/buona_traduzione.html)
and the
[Microsoft Italian localization style guide](https://aka.ms/italian-styleguide).
Netsuke's glossary lists `variabile di ambiente` while its catalogue writes
`variabile d'ambiente`; this section follows the catalogue. The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `harness`
should be glossed as `harness di test`; whether the subcommand descriptions
should use the third-person indicative chosen here or the imperative seen in
parts of the Netsuke catalogue; and whether `fare da proxy` or
`inoltrare tramite proxy` reads better.

| title                   | preferred                                | allowed                                          | forbidden                                |
| ----------------------- | ---------------------------------------- | ------------------------------------------------ | ---------------------------------------- |
| harness                 | `harness`                                | `harness di test` (first-use gloss)              | `imbracatura` (safety harness)           |
| cassette                | `cassetta`                               | —                                                | `nastro` (the tape medium, not the file) |
| interaction             | `interazione`                            | —                                                | `sessione` (means session)               |
| record (verb)           | `registrare`                             | —                                                | `ricordare` (false friend, "remember")   |
| replay (verb)           | `riprodurre`                             | —                                                | `ripetere` (reads as retry)              |
| verify (verb)           | `verificare`                             | `controllare`                                    | —                                        |
| mode                    | `modalità`                               | —                                                | —                                        |
| upstream                | `upstream`                               | `servizio upstream` (when a head noun is needed) | `a monte` (not used of provider APIs)    |
| proxy (verb)            | `fare da proxy`                          | `inoltrare tramite proxy`                        | —                                        |
| request                 | `richiesta`                              | —                                                | —                                        |
| response                | `risposta`                               | —                                                | —                                        |
| request mismatch        | `mancata corrispondenza della richiesta` | `richiesta non corrispondente`                   | —                                        |
| hash                    | `hash`                                   | —                                                | —                                        |
| diff summary            | `riepilogo delle differenze`             | `riepilogo del diff`                             | —                                        |
| cassette format version | `versione del formato della cassetta`    | —                                                | —                                        |
| integrity               | `integrità`                              | —                                                | —                                        |
| configuration           | `configurazione`                         | —                                                | —                                        |
| configuration file      | `file di configurazione`                 | —                                                | —                                        |
| defaults                | `valori predefiniti`                     | `impostazioni predefinite`                       | —                                        |
| precedence              | `precedenza`                             | `priorità`                                       | —                                        |
| subcommand              | `sottocomando`                           | —                                                | —                                        |
| argument                | `argomento`                              | —                                                | —                                        |
| value                   | `valore`                                 | —                                                | —                                        |
| environment variable    | `variabile d'ambiente`                   | `variabile di ambiente`                          | —                                        |
| namespace               | `namespace`                              | `spazio dei nomi`                                | —                                        |
| nested key              | `chiave annidata`                        | —                                                | —                                        |
| I/O failure             | `errore di I/O`                          | —                                                | —                                        |
| locale                  | `locale`                                 | `tag di lingua` (for the locale tag itself)      | —                                        |
| fallback locale         | `locale di fallback`                     | `locale di riserva`                              | —                                        |

_Table 23: Italian terminology._

### Japanese (`ja`)

The catalogue uses teineigo in the Desu-masu style (です・ます調) for every
message that contains a predicate, and noun-ending 体言止め for the one-line
description in `cli-about`. The reader is never addressed with a pronoun, and
no honorific or humble forms are used; plain polite statements of the condition
("カセットが見つかりません") match the register of the reviewed Netsuke
catalogue. Japanese has no letter case and no grammatical gender, so neither
the lower-case rule for fragments nor any inclusive-language choice applies.

Error fragments keep the polite predicate but carry no terminal 「。」, because
they are printed after a Latin prefix and may be followed by further program
text. Following the Netsuke catalogue, a half-width colon and space (`:`)
introduce the trailing value, and a half-width space separates Japanese text
from placeables and Latin tokens. Japanese prose does not use the semicolon, so
a source semicolon between two Japanese clauses becomes a sentence break with
「。」, while the half-width `;` is kept only before `{ $diff_summary }`, whose
content is untranslated English. Lists inside a sentence use 「、」, and help
prose ends with 「。」. Katakana loans keep the long-vowel mark.

Katakana loans are the settled developer vocabulary for most of the domain
terms: カセット, インタラクション, アップストリーム, プロキシ, リクエスト,
レスポンス, ハッシュ, ハーネス, モード. Record and replay are the native pair
記録する and 再生する, the verbs used of tape; レコード is avoided for the verb
because in Japanese technical writing it means a database record, and 録音する
covers audio only. "Verify" is 検証する. "Integrity" is 整合性, because the
meaning here is internal consistency of the cassette; 完全性 is the
information-security term and is allowed where that sense is intended.
インタラクション can suggest user-interface interaction, so it is always
anchored by its number or by カセット in the same message. "Upstream" as
アップストリーム is preferred to 上流, which is understood but reads as a
description of data flow, not as the name of the provider side.

Provenance: the Desu-masu register, the unterminated colon-led error fragments,
the spacing around placeables, and the wording for argument (引数), subcommand
(サブコマンド), value (値), invalid (無効), missing (ありません), unknown
(不明な), configuration file (設定ファイル), defaults (既定値), environment
variable (環境変数), namespace (名前空間), hash (ハッシュ) and locale
(ロケール) follow the reviewed Netsuke glossary and catalogue for Japanese,
which rest on the
[Microsoft Japanese style guide](https://aka.ms/japanese-styleguide) and the
[JTF Japanese Standard Style Guide](https://www.jtf.jp/tips/styleguide). The
Netsuke glossary cites the JTF rule against a space between half-width and
full-width characters, but the reviewed Netsuke catalogue does insert that
space; this section follows the catalogue. The Spycatcher-specific terms
(cassette, interaction, record, replay, verify, upstream, request mismatch,
hash, diff summary, harness) are first drafts that have not yet had
native-speaker review. Open questions: whether リクエスト and レスポンス or the
Microsoft-style 要求 and 応答 should be the fixed pair; whether 整合性 or
完全性 is the better fit for "integrity"; and whether プロキシする is
acceptable as a verb or 中継する should replace it.

| title                   | preferred                  | allowed                            | forbidden                            |
| ----------------------- | -------------------------- | ---------------------------------- | ------------------------------------ |
| harness                 | `ハーネス`                 | `テストハーネス` (first-use gloss) | `馬具` (horse tack)                  |
| cassette                | `カセット`                 | —                                  | `キャッシュ` (means cache)           |
| interaction             | `インタラクション`         | `やり取り` (explanatory prose)     | `セッション` (means session)         |
| record (verb)           | `記録する`                 | —                                  | `レコード` (means a database record) |
| replay (verb)           | `再生する`                 | `リプレイする`                     | —                                    |
| verify (verb)           | `検証する`                 | —                                  | —                                    |
| mode                    | `モード`                   | —                                  | —                                    |
| upstream                | `アップストリーム`         | `上流` (explanatory prose)         | —                                    |
| proxy (verb)            | `プロキシする`             | `中継する`                         | —                                    |
| request                 | `リクエスト`               | `要求`                             | —                                    |
| response                | `レスポンス`               | `応答`                             | —                                    |
| request mismatch        | `リクエストの不一致`       | —                                  | —                                    |
| hash                    | `ハッシュ`                 | `ハッシュ値`                       | —                                    |
| diff summary            | `差分の概要`               | `差分の要約`                       | —                                    |
| cassette format version | `カセット形式のバージョン` | `カセットフォーマットのバージョン` | —                                    |
| integrity               | `整合性`                   | `完全性` (security sense)          | —                                    |
| configuration           | `設定`                     | `構成`                             | —                                    |
| configuration file      | `設定ファイル`             | —                                  | —                                    |
| defaults                | `既定値`                   | `デフォルト値`                     | —                                    |
| precedence              | `優先順位`                 | —                                  | —                                    |
| subcommand              | `サブコマンド`             | —                                  | —                                    |
| argument                | `引数`                     | —                                  | —                                    |
| value                   | `値`                       | —                                  | —                                    |
| environment variable    | `環境変数`                 | —                                  | —                                    |
| namespace               | `名前空間`                 | —                                  | —                                    |
| nested key              | `ネストされたキー`         | `入れ子のキー`                     | —                                    |
| I/O failure             | `I/O エラー`               | `入出力エラー`                     | —                                    |
| locale                  | `ロケール`                 | —                                  | —                                    |
| fallback locale         | `フォールバックロケール`   | `代替ロケール`                     | —                                    |

_Table 24: Japanese terminology._

### Korean (`ko`)

The catalogue uses the formal polite register 합니다체 throughout: statements
end in `-습니다` or `-ㅂ니다`, and the one-line description in `cli-about` is a
bare noun phrase. The reader is never addressed with a pronoun and no
instruction is given, so the `-십시오` form does not occur. Korean has no
letter case and no grammatical gender, so neither the lower-case rule for
fragments nor any inclusive-language choice applies.

Error fragments keep the polite predicate but carry no terminal full stop,
because they are printed after a Latin prefix; a colon and space introduce the
trailing value, as in the reviewed Netsuke catalogue. Korean prose rarely uses
the semicolon, so a source semicolon between two Korean clauses becomes a
sentence break, while `;` is kept only before `{ $diff_summary }`, whose
content is untranslated English. Particles after a substituted value use the
paired forms `은(는)`, `이(가)`, `을(를)` and `와(과)`, attached without a
space; invariant particles such as `의`, `에` and `에서` attach directly.
Compound nouns keep their word spacing (`환경 변수`, `설정 파일`, `하위 명령`).

Most domain terms are established Hangul loans: 카세트, 업스트림, 프록시, 해시,
하네스, 모드, 네임스페이스. "Interaction" is the native 상호작용, with the loan
인터랙션 allowed, because 상호작용 is the form Korean documentation uses for a
recorded exchange and is not tied to user-interface vocabulary. Record and
replay are the pair 기록하다 and 재생하다; 녹화하다 and 녹음하다 are limited to
video and audio, and 레코드 means a database record. "Verify" is 검증하다 and
"integrity" is 무결성, the standard data-integrity term. "Request" and
"response" are 요청 and 응답, which are universal in Korean API documentation.
"Invalid" is rendered with 잘못되다 throughout, matching Netsuke, with 유효한
for "valid".

Provenance: the 합니다체 register, the unterminated colon-led error fragments,
the paired particles, and the wording for argument (인자), subcommand (하위
명령), value (값), invalid (잘못된), missing (없습니다), unknown (알 수 없는),
configuration file (설정 파일), defaults (기본값), environment variable (환경
변수), namespace (네임스페이스), hash (해시) and locale (로캘) follow the
reviewed Netsuke glossary and catalogue for Korean, which rest on the
[Microsoft Localization Style Guide family](https://learn.microsoft.com/en-us/globalization/reference/microsoft-style-guides).
Netsuke's glossary prefers 로캘 while its catalogue writes 로케일; this
section follows the glossary and allows the catalogue form. The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether 상호작용 or
인터랙션 is preferred by Korean developers for a recorded exchange; whether
하네스 needs the gloss 테스트 하네스; whether 결정적 or 결정론적 is the better
rendering of "deterministic" in the product description; and whether 로캘 or
로케일 should be fixed across both projects.

| title                   | preferred          | allowed                                       | forbidden                          |
| ----------------------- | ------------------ | --------------------------------------------- | ---------------------------------- |
| harness                 | `하네스`           | `테스트 하네스` (first-use gloss)             | `마구` (horse tack)                |
| cassette                | `카세트`           | —                                             | `캐시` (means cache)               |
| interaction             | `상호작용`         | `인터랙션`                                    | `세션` (means session)             |
| record (verb)           | `기록하다`         | —                                             | `레코드` (means a database record) |
| replay (verb)           | `재생하다`         | `리플레이하다`                                | —                                  |
| verify (verb)           | `검증하다`         | `확인하다`                                    | —                                  |
| mode                    | `모드`             | —                                             | —                                  |
| upstream                | `업스트림`         | `업스트림 서버` (when a head noun is needed)  | —                                  |
| proxy (verb)            | `프록시하다`       | `중계하다`                                    | —                                  |
| request                 | `요청`             | —                                             | —                                  |
| response                | `응답`             | —                                             | —                                  |
| request mismatch        | `요청 불일치`      | —                                             | —                                  |
| hash                    | `해시`             | `해시값`                                      | —                                  |
| diff summary            | `차이 요약`        | `diff 요약`                                   | —                                  |
| cassette format version | `카세트 형식 버전` | —                                             | —                                  |
| integrity               | `무결성`           | —                                             | —                                  |
| configuration           | `설정`             | `구성`                                        | —                                  |
| configuration file      | `설정 파일`        | —                                             | —                                  |
| defaults                | `기본값`           | —                                             | —                                  |
| precedence              | `우선순위`         | —                                             | —                                  |
| subcommand              | `하위 명령`        | `서브커맨드`                                  | —                                  |
| argument                | `인자`             | `인수`                                        | —                                  |
| value                   | `값`               | —                                             | —                                  |
| environment variable    | `환경 변수`        | —                                             | —                                  |
| namespace               | `네임스페이스`     | `이름 공간`                                   | —                                  |
| nested key              | `중첩 키`          | `중첩된 키`                                   | —                                  |
| I/O failure             | `I/O 오류`         | `입출력 오류`                                 | —                                  |
| locale                  | `로캘`             | `로케일` (form used in the Netsuke catalogue) | —                                  |
| fallback locale         | `대체 로캘`        | `폴백 로캘`                                   | —                                  |

_Table 25: Korean terminology._

### Norwegian Bokmål (`nb`)

Bokmål developer tooling addresses the reader with the informal `du`, but the
Spycatcher Harness catalogue rarely needs a pronoun at all. Error fragments are
impersonal noun phrases or subjectless verb phrases in lower case
(`ugyldig konfigurasjon`, `mangler påkrevd argument`), and the three subcommand
descriptions use the bare imperative (`Spill av`, `Verifiser`), which is the
form the reviewed Netsuke catalogue uses for subcommand help. No politeness
marking is added, and nouns carry no gender-inclusive variants.

Most terms translate rather than borrow. The record and replay pair is rendered
with the everyday audio verbs `ta opp` and `spille av` (nouns `opptak` and
`avspilling`), which keeps the tape metaphor intact beside `kassett`, the
ordinary Norwegian word for an audio or video cassette. `hash` and `proxy` stay
as loans. `upstream` is rendered with the native directional word `oppstrøms`,
used as an adverb before a noun phrase (`oppstrøms LLM-API-er`) or as the first
element of a solid compound (`oppstrømstjeneste`, `oppstrømsforespørsel`); it
is never translated as `kilde`, which would suggest source code. Input/output
is abbreviated `I/U` (`inndata/utdata`), the established Norwegian abbreviation
already used in the Netsuke catalogue.

The main hazard is særskriving: compounds must be written solid
(`kassettformatversjon`, `forespørselsavvik`, `diffsammendrag`,
`konfigurasjonsfil`), and a compound built on an invariant abbreviation takes a
hyphen (`LLM-API-er`, `I/U-feil`) so that the abbreviation itself is not
altered. `testrigg` is chosen for the common noun "harness" because `sele` and
`seletøy` name only a physical harness. `opptak` must not be replaced by
`innspilling` in some messages and not others, and `kassett` must not drift
towards `bånd` or `hurtigbuffer`, both of which name different things.

Provenance: the address form, the imperative subcommand descriptions, and the
wording for `argument`, `underkommando`, `verdi`, `ugyldig`, `mangler påkrevd`,
`konfigurasjonsfil`, `miljøvariabel`, `standardverdier`, `nøkkel`, and `I/U`
follow the reviewed Netsuke glossary and catalogue for this locale, which draw
on the
[Microsoft Norwegian (Bokmål) style guide](https://aka.ms/Norwegian-bokmal-styleguide)
and the
[Skolelinux/l10n.no common data-term glossary](https://l10n.no/nb/Fellesordl.eng-no.html).
`lokale` follows the Netsuke glossary, while the Netsuke catalogue itself says
`språkmerke` for the tag. The Spycatcher-specific terms (cassette, interaction,
record, replay, verify, upstream, request mismatch, hash, diff summary,
harness) are first drafts that have not yet had native-speaker review. Open
questions: whether `testrigg` or the loan `testharness` reads more naturally to
Norwegian test engineers; whether `forespørselsavvik` is preferable to a verbal
phrasing such as `forespørselen samsvarer ikke`; and whether `reservelokale` is
acceptable for "fallback locale".

| title                   | preferred              | allowed                                                                       | forbidden                                                                |
| ----------------------- | ---------------------- | ----------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| harness                 | `testrigg`             | `testharness` (loan, informal developer usage)                                | `sele` (physical harness)                                                |
| cassette                | `kassett`              | —                                                                             | `bånd` (tape, not the file); `hurtigbuffer` (cache, a different concept) |
| interaction             | `interaksjon`          | —                                                                             | `økt` (session, not one exchange)                                        |
| record (verb)           | `ta opp`               | `opptak` (noun)                                                               | `registrere` (register or log, loses the replay pairing)                 |
| replay (verb)           | `spille av`            | `avspilling` (noun)                                                           | —                                                                        |
| verify (verb)           | `verifisere`           | `kontrollere`                                                                 | —                                                                        |
| mode                    | `modus`                | —                                                                             | —                                                                        |
| upstream                | `oppstrøms`            | `oppstrømstjeneste` (the upstream service); `oppstrømsforespørsel` (compound) | `kilde` (suggests source code)                                           |
| proxy (verb)            | `videresende`          | `opptre som proxy`                                                            | —                                                                        |
| request                 | `forespørsel`          | —                                                                             | —                                                                        |
| response                | `svar`                 | —                                                                             | —                                                                        |
| request mismatch        | `forespørselsavvik`    | `forespørselen samsvarer ikke` (verbal phrasing)                              | —                                                                        |
| hash                    | `hash`                 | `hashverdi`                                                                   | —                                                                        |
| diff summary            | `diffsammendrag`       | `sammendrag av forskjeller`                                                   | —                                                                        |
| cassette format version | `kassettformatversjon` | `versjon av kassettformatet`                                                  | —                                                                        |
| integrity               | `integritet`           | —                                                                             | —                                                                        |
| configuration           | `konfigurasjon`        | —                                                                             | —                                                                        |
| configuration file      | `konfigurasjonsfil`    | —                                                                             | —                                                                        |
| defaults                | `standardverdier`      | —                                                                             | —                                                                        |
| precedence              | `prioritet`            | `konfigurasjonsprioritet` (compound); `rangfølge`                             | —                                                                        |
| subcommand              | `underkommando`        | —                                                                             | —                                                                        |
| argument                | `argument`             | —                                                                             | —                                                                        |
| value                   | `verdi`                | —                                                                             | —                                                                        |
| environment variable    | `miljøvariabel`        | —                                                                             | —                                                                        |
| namespace               | `navnerom`             | —                                                                             | —                                                                        |
| nested key              | `nestet nøkkel`        | —                                                                             | —                                                                        |
| I/O failure             | `I/U-feil`             | `inn/ut-feil`                                                                 | —                                                                        |
| locale                  | `lokale`               | `språkmerke` (the BCP 47 tag, as in the Netsuke catalogue)                    | —                                                                        |
| fallback locale         | `reservelokale`        | `reservespråk`                                                                | —                                                                        |

_Table 26: Norwegian Bokmål terminology._

### Dutch (`nl`)

Dutch technical writing for developers uses the formal `u` where a pronoun is
needed, but the Spycatcher Harness catalogue is written so that none is
required. Error fragments are impersonal, lower-case noun phrases or participle
constructions (`ongeldige configuratie`, `verplicht argument ontbreekt`,
`cassette niet gevonden`), and the three subcommand descriptions use the bare
imperative (`Speel … af`, `Verifieer`), matching the subcommand help in the
reviewed Netsuke catalogue. The imperative is identical for `u` and `je`, so it
commits the catalogue to neither.

Dutch developer prose keeps several English loans, and this section follows
that practice for `upstream`, `hash`, `diff`, and `proxy`. `upstream` is
written as a noun with the article (`de upstream`) or as the first element of a
compound (`upstreamverzoek`, `upstream-LLM-API's`); `stroomopwaarts` exists but
reads as a literal river term in this context. The record and replay pair is
native: `opnemen` and `afspelen` are the ordinary verbs for tape recording and
playback, so they sit naturally beside `cassette`, which is the everyday Dutch
word for an audio or video cassette. Both are separable verbs, and the particle
moves to the end of the clause (`neemt … op`, `speelt … af`).

The main hazard is "de Engelse ziekte": compounds must stay solid
(`cassetteformaatversie`, `configuratiebestand`, `diffsamenvatting`,
`testharnas`), with a hyphen only where an abbreviation or a clash of vowels
requires one (`I/O-fout`, `LLM-API's`, `niet-overeenkomend`). The plural of
`API` takes the Dutch apostrophe plural, which leaves the abbreviation intact.
`verzoek` is preferred to `aanvraag` for an HTTP request because `aanvraag`
suggests a formal application; `opdracht` must never be used for a request,
since it already means "command" in `subopdracht` and `opdrachtregel`.
`testharnas` is the form used in Dutch testing terminology; a bare `harnas`
reads as armour.

Provenance: the address form, the imperative subcommand descriptions, and the
wording for `argument`, `subopdracht`, `waarde`, `ongeldig`, `ontbreekt`,
`configuratiebestand`, `omgevingsvariabele`, `standaardwaarden`, `naamruimte`,
`sleutel`, `locale`, and `I/O-fout` follow the reviewed Netsuke glossary and
catalogue for this locale, which draw on the
[Microsoft Dutch style guide](https://aka.ms/dutch-styleguide). The Netsuke
catalogue says `taalmarkering` for the tag itself. The Spycatcher-specific
terms (cassette, interaction, record, replay, verify, upstream, request
mismatch, hash, diff summary, harness) are first drafts that have not yet had
native-speaker review. Open questions: whether `testharnas` or the unadapted
loan `test harness` is more natural to Dutch developers; whether a bare
`de upstream` is acceptable or should always be `de upstreamdienst`; and whether
`terugvallocale` is an acceptable coinage for "fallback locale".

| title                   | preferred                    | allowed                                                               | forbidden                                                  |
| ----------------------- | ---------------------------- | --------------------------------------------------------------------- | ---------------------------------------------------------- |
| harness                 | `testharnas`                 | `test harness` (unadapted loan)                                       | `harnas` (alone reads as armour)                           |
| cassette                | `cassette`                   | —                                                                     | `cache` (a different concept); `band` (tape, not the file) |
| interaction             | `interactie`                 | —                                                                     | `sessie` (session, not one exchange)                       |
| record (verb)           | `opnemen`                    | `opname` (noun)                                                       | `registreren` (register, loses the replay pairing)         |
| replay (verb)           | `afspelen`                   | —                                                                     | —                                                          |
| verify (verb)           | `verifiëren`                 | `controleren`                                                         | —                                                          |
| mode                    | `modus`                      | —                                                                     | —                                                          |
| upstream                | `upstream`                   | `upstreamdienst` (the upstream service); `upstreamverzoek` (compound) | `stroomopwaarts` (literal river sense)                     |
| proxy (verb)            | `doorsturen`                 | `als proxy doorsturen`                                                | —                                                          |
| request                 | `verzoek`                    | `aanvraag` (Microsoft usage)                                          | `opdracht` (means command, as in `subopdracht`)            |
| response                | `antwoord`                   | —                                                                     | —                                                          |
| request mismatch        | `niet-overeenkomend verzoek` | `verzoek komt niet overeen` (verbal phrasing)                         | —                                                          |
| hash                    | `hash`                       | `hashwaarde`                                                          | —                                                          |
| diff summary            | `diffsamenvatting`           | `samenvatting van verschillen`                                        | —                                                          |
| cassette format version | `cassetteformaatversie`      | `versie van het cassetteformaat`                                      | —                                                          |
| integrity               | `integriteit`                | —                                                                     | —                                                          |
| configuration           | `configuratie`               | —                                                                     | —                                                          |
| configuration file      | `configuratiebestand`        | —                                                                     | —                                                          |
| defaults                | `standaardwaarden`           | —                                                                     | —                                                          |
| precedence              | `voorrang`                   | `configuratievoorrang` (compound)                                     | —                                                          |
| subcommand              | `subopdracht`                | —                                                                     | —                                                          |
| argument                | `argument`                   | —                                                                     | —                                                          |
| value                   | `waarde`                     | —                                                                     | —                                                          |
| environment variable    | `omgevingsvariabele`         | —                                                                     | —                                                          |
| namespace               | `naamruimte`                 | —                                                                     | —                                                          |
| nested key              | `geneste sleutel`            | —                                                                     | —                                                          |
| I/O failure             | `I/O-fout`                   | —                                                                     | —                                                          |
| locale                  | `locale`                     | `taalmarkering` (the BCP 47 tag, as in the Netsuke catalogue)         | —                                                          |
| fallback locale         | `terugvallocale`             | `reservelocale`                                                       | —                                                          |

_Table 27: Dutch terminology._

### Polish (`pl`)

Polish diagnostics and command-line help avoid direct address. Error fragments
in the Spycatcher Harness catalogue are impersonal, lower-case, and
subjectless: noun phrases (`nieprawidłowa konfiguracja`,
`brak wymaganego argumentu`) or the impersonal past form (`nie znaleziono`,
`oczekiwano`, `otrzymano`). The three subcommand descriptions use the informal
singular imperative, as the reviewed Netsuke catalogue does for subcommand
help; the long-running record and replay commands take the imperfective aspect
(`Przekazuj`, `nagrywaj`, `Odtwarzaj`) and the one-shot verify command takes
the perfective (`Zweryfikuj`). No gendered forms of address occur.

Polish technical writing translates most of this vocabulary. The record and
replay pair is `nagrywać` and `odtwarzać`, the ordinary verbs for tape
recording and playback, which keeps the metaphor of `kaseta`, the everyday word
for an audio or video cassette. `upstream` is rendered with the adjective
`nadrzędny` in `usługa nadrzędna` ("upstream service") and `nadrzędne API`,
following the established rendering of "upstream server" as `serwer nadrzędny`;
a literal `w górę strumienia` is not used. Invariant tokens are never
inflected: where Polish grammar needs a case, a Polish head noun carries it
(`argumentu { $argument }`, `API modeli LLM`, `przestrzeni nazw` followed by
the literal `cmds`), which is why several messages name the argument explicitly
before its placeable.

Three choices carry risk. `jarzmo testowe` is the standard Polish testing term
for "test harness", but it is far less common in everyday developer speech than
the loan `harness`, and a bare `jarzmo` means a yoke. `skrót` is the formal
term for a hash and also means "abbreviation" or "shortcut", so it should
appear with context (`skrót żądania`); the loan `hash` is an accepted
alternative. `żądanie` is the established word for an HTTP request, and
`zapytanie` must not replace it because it means a query. The abbreviation
`np.` follows Polish convention; code lines are untouched.

Provenance: the impersonal register, the imperative subcommand descriptions,
the practice of carrying case on a Polish head noun, and the wording for
`argument`, `podpolecenie`, `wartość`, `nieprawidłowy`, `brak`, `nieznany`,
`plik konfiguracyjny`, `zmienna środowiskowa`, `wiersz poleceń`, `klucz`,
`ustawienia regionalne`, and `błąd wejścia/wyjścia` follow the reviewed Netsuke
glossary and catalogue for this locale, which draw on the
[Microsoft Polish Localization Style Guide](https://aka.ms/polish-styleguide).
The Netsuke catalogue says `znacznik języka` for the tag itself. The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether
`jarzmo testowe` or the loan `harness` should be preferred; whether
`usługa nadrzędna` is clear enough or the loan `upstream` is expected by Polish
developers; and whether `zapasowe ustawienia regionalne` is the best rendering
of "fallback locale".

| title                   | preferred                        | allowed                                                          | forbidden                                                                     |
| ----------------------- | -------------------------------- | ---------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| harness                 | `jarzmo testowe`                 | `harness` (loan, informal developer usage)                       | `uprząż` (horse tack or safety harness)                                       |
| cassette                | `kaseta`                         | —                                                                | `taśma` (tape, not the file); `pamięć podręczna` (cache, a different concept) |
| interaction             | `interakcja`                     | —                                                                | `sesja` (session, not one exchange)                                           |
| record (verb)           | `nagrywać`                       | `nagrywanie` (noun)                                              | `rejestrować` (register or log, loses the replay pairing)                     |
| replay (verb)           | `odtwarzać`                      | `odtwarzanie` (noun)                                             | —                                                                             |
| verify (verb)           | `weryfikować`                    | `zweryfikować` (perfective); `sprawdzać`                         | —                                                                             |
| mode                    | `tryb`                           | —                                                                | —                                                                             |
| upstream                | `usługa nadrzędna`               | `nadrzędny` (adjective, e.g. `nadrzędne API`); `upstream` (loan) | `źródło` (suggests source code)                                               |
| proxy (verb)            | `przekazywać`                    | `pośredniczyć`                                                   | —                                                                             |
| request                 | `żądanie`                        | —                                                                | `zapytanie` (query, a different concept)                                      |
| response                | `odpowiedź`                      | —                                                                | —                                                                             |
| request mismatch        | `niezgodność żądania`            | —                                                                | —                                                                             |
| hash                    | `skrót`                          | `hash`; `wartość skrótu`                                         | —                                                                             |
| diff summary            | `podsumowanie różnic`            | —                                                                | —                                                                             |
| cassette format version | `wersja formatu kasety`          | —                                                                | —                                                                             |
| integrity               | `integralność`                   | —                                                                | —                                                                             |
| configuration           | `konfiguracja`                   | —                                                                | —                                                                             |
| configuration file      | `plik konfiguracyjny`            | `plik konfiguracji`                                              | —                                                                             |
| defaults                | `wartości domyślne`              | `ustawienia domyślne`                                            | —                                                                             |
| precedence              | `pierwszeństwo`                  | `priorytet`                                                      | —                                                                             |
| subcommand              | `podpolecenie`                   | —                                                                | —                                                                             |
| argument                | `argument`                       | —                                                                | —                                                                             |
| value                   | `wartość`                        | —                                                                | —                                                                             |
| environment variable    | `zmienna środowiskowa`           | —                                                                | —                                                                             |
| namespace               | `przestrzeń nazw`                | —                                                                | —                                                                             |
| nested key              | `klucz zagnieżdżony`             | —                                                                | —                                                                             |
| I/O failure             | `błąd wejścia/wyjścia`           | `błąd we/wy`                                                     | —                                                                             |
| locale                  | `ustawienia regionalne`          | `znacznik języka` (the BCP 47 tag, as in the Netsuke catalogue)  | `lokalizacja` (means the localization process or a location)                  |
| fallback locale         | `zapasowe ustawienia regionalne` | `rezerwowe ustawienia regionalne`                                | —                                                                             |

_Table 28: Polish terminology._

### Portuguese, Brazil (`pt-BR`)

Brazilian technical writing addresses the reader as "você", usually left
implicit in the verb. The Spycatcher Harness catalogue needs no pronoun: error
fragments are impersonal, lower-case noun phrases (`configuração inválida`,
`cassete não encontrado`) or impersonal verb forms (`falta`, `esperava-se`),
and the three subcommand descriptions use the infinitive (`Encaminhar`,
`Reproduzir`, `Verificar`), which is the form the reviewed Netsuke catalogue
uses for subcommand help. Participles after a colon stay in the unmarked
masculine singular (`esperado`, `observado`, `recebido`) because they qualify
an unnamed value.

Brazilian developer prose keeps English loans freely, and this section does so
for `harness`, `upstream`, `hash`, `diff`, `proxy`, and `namespace`. The record
and replay pair is native: `gravar` and `reproduzir` are the ordinary verbs for
tape recording and playback and sit naturally beside `cassete`. Invariant
abbreviations are not pluralized in the catalogue (`testes de API de LLM`), so
the tokens `API` and `LLM` are never altered. Input/output is abbreviated
`E/S`, the established Portuguese abbreviation already used in the Netsuke
catalogue.

This variant differs from `pt-PT` in vocabulary, gender, and grammar. Brazil
says `arquivo` (Portugal `ficheiro`), `requisição` for an HTTP request (Portugal
`pedido`), `valores padrão` (Portugal `predefinições`), `namespace` (Portugal
`espaço de nomes`), `mesclar` (Portugal `combinar`), `linha de comando`
(Portugal `linha de comandos`), and `localidade` (Portugal
`definições regionais`). `cassete` is treated as masculine here (`o cassete`),
following Brazilian dictionary usage, whereas Portugal uses the feminine; the
agreement in `cassete não encontrado` and `cassete inválido` depends on that
choice. Brazilian syntax also allows the gerund (`envolvendo`) where European
Portuguese prefers a relative clause. The hazards are `fita` and `gravação` for
cassette, which name the tape and the act of recording rather than the file, and
`pedido`, which in Brazil reads as a purchase order.

Provenance: the infinitive subcommand descriptions and the wording for
`argumento`, `subcomando`, `valor`, `inválido`, `falta`, `desconhecido`,
`arquivo de configuração`, `variável de ambiente`, `padrão`, `chave`,
`localidade`, and `E/S` follow the reviewed Netsuke glossary and catalogue for
this locale, which draw on the
[Microsoft Portuguese (Brazil) style guide](https://aka.ms/portuguese-brazil-styleguide).
The Netsuke catalogue says `tag de idioma` for the tag itself. The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `cassete`
should be masculine or feminine in Brazilian developer usage; whether the bare
loan `harness` needs the qualifier `de teste` in the short description; and
whether `localidade de fallback` or `localidade reserva` is preferred for
"fallback locale".

| title                   | preferred                      | allowed                                                       | forbidden                                                  |
| ----------------------- | ------------------------------ | ------------------------------------------------------------- | ---------------------------------------------------------- |
| harness                 | `harness`                      | `harness de teste` (where context is needed)                  | `arnês` (physical harness)                                 |
| cassette                | `cassete`                      | —                                                             | `fita` (tape, not the file); `cache` (a different concept) |
| interaction             | `interação`                    | —                                                             | `sessão` (session, not one exchange)                       |
| record (verb)           | `gravar`                       | `gravação` (noun, the act only)                               | `registrar` (register or log, loses the replay pairing)    |
| replay (verb)           | `reproduzir`                   | `reprodução` (noun)                                           | —                                                          |
| verify (verb)           | `verificar`                    | —                                                             | —                                                          |
| mode                    | `modo`                         | —                                                             | —                                                          |
| upstream                | `upstream`                     | `serviço upstream`                                            | `a montante` (not used in Brazilian technical prose)       |
| proxy (verb)            | `encaminhar`                   | `atuar como proxy`                                            | —                                                          |
| request                 | `requisição`                   | `solicitação` (Microsoft usage)                               | `pedido` (reads as a purchase order in Brazil)             |
| response                | `resposta`                     | —                                                             | —                                                          |
| request mismatch        | `divergência de requisição`    | `requisição divergente`                                       | —                                                          |
| hash                    | `hash`                         | `valor de hash`                                               | —                                                          |
| diff summary            | `resumo do diff`               | `resumo das diferenças`                                       | —                                                          |
| cassette format version | `versão do formato do cassete` | —                                                             | —                                                          |
| integrity               | `integridade`                  | —                                                             | —                                                          |
| configuration           | `configuração`                 | —                                                             | —                                                          |
| configuration file      | `arquivo de configuração`      | —                                                             | `ficheiro de configuração` (European Portuguese)           |
| defaults                | `valores padrão`               | `padrões`                                                     | `predefinições` (European Portuguese)                      |
| precedence              | `precedência`                  | —                                                             | —                                                          |
| subcommand              | `subcomando`                   | —                                                             | —                                                          |
| argument                | `argumento`                    | —                                                             | —                                                          |
| value                   | `valor`                        | —                                                             | —                                                          |
| environment variable    | `variável de ambiente`         | —                                                             | —                                                          |
| namespace               | `namespace`                    | `espaço de nomes`                                             | —                                                          |
| nested key              | `chave aninhada`               | —                                                             | —                                                          |
| I/O failure             | `falha de E/S`                 | `erro de E/S`                                                 | —                                                          |
| locale                  | `localidade`                   | `tag de idioma` (the BCP 47 tag, as in the Netsuke catalogue) | —                                                          |
| fallback locale         | `localidade de fallback`       | `localidade reserva`                                          | —                                                          |

_Table 29: Portuguese, Brazil terminology._

### Portuguese, Portugal (`pt-PT`)

European Portuguese technical writing avoids "você" and addresses the reader
only through impersonal constructions. The Spycatcher Harness catalogue follows
that practice: error fragments are impersonal, lower-case noun phrases
(`configuração inválida`, `cassete não encontrada`) or impersonal verb forms
(`falta`, `esperava-se`), and the three subcommand descriptions use the
infinitive (`Encaminhar`, `Reproduzir`, `Verificar`), as the reviewed Netsuke
catalogue does for subcommand help. Participles after a colon stay in the
unmarked masculine singular (`esperado`, `observado`, `recebido`) because they
qualify an unnamed value. Spelling follows the Acordo Ortográfico de 1990
(`carateres`, `automatização`).

European Portuguese translates more of this vocabulary than Brazilian
Portuguese does, but `harness`, `upstream`, `hash`, and `proxy` remain loans in
current developer prose. The record and replay pair is native: `gravar` and
`reproduzir` are the ordinary verbs for tape recording and playback and sit
naturally beside `cassete`, which is feminine in Portugal (`a cassete`).
Invariant abbreviations are not pluralized in the catalogue
(`testes de API de LLM`), so the tokens `API` and `LLM` are never altered.
Input/output is abbreviated `E/S`, the established Portuguese abbreviation
already used in the Netsuke catalogue.

This variant differs from `pt-BR` in vocabulary, gender, and grammar. Portugal
says `ficheiro` (Brazil `arquivo`), `pedido` for an HTTP request (Brazil
`requisição`), `predefinições` (Brazil `valores padrão`), `espaço de nomes`
(Brazil `namespace`), `combinar` (Brazil `mesclar`), `linha de comandos` (Brazil
`linha de comando`), `resumo das diferenças` (Brazil `resumo do diff`), and
`definições regionais` (Brazil `localidade`). The feminine agreement in
`cassete não encontrada` and `cassete inválida` contrasts with the Brazilian
masculine. European syntax prefers a relative clause (`que envolve`) and the
personal infinitive (`antes de estas serem utilizadas`) where Brazilian
Portuguese uses a gerund or a subjunctive clause. The hazards are `fita` and
`gravação` for cassette, which name the tape and the act of recording rather
than the file, and Brazilian forms such as `arquivo`, which in Portugal means
an archive.

Provenance: the impersonal register, the infinitive subcommand descriptions,
and the wording for `argumento`, `subcomando`, `valor`, `inválido`, `falta`,
`desconhecido`, `ficheiro de configuração`, `variável de ambiente`,
`predefinições`, `chave`, `definições regionais`, and `E/S` follow the reviewed
Netsuke glossary and catalogue for this locale, which draw on the
[Microsoft Portuguese (Portugal) style guide](https://aka.ms/portuguese-portugal-styleguide).
The Netsuke catalogue says `etiqueta de idioma` for the tag itself. The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether the loan
`upstream` or the native `a montante` is preferred by Portuguese developers;
whether the bare loan `harness` needs the qualifier `de testes` in the short
description; and whether `definições regionais de contingência` or `de recurso`
is the better rendering of "fallback locale".

| title                   | preferred                              | allowed                                                            | forbidden                                                                     |
| ----------------------- | -------------------------------------- | ------------------------------------------------------------------ | ----------------------------------------------------------------------------- |
| harness                 | `harness`                              | `harness de testes` (where context is needed)                      | `arnês` (physical harness)                                                    |
| cassette                | `cassete`                              | —                                                                  | `fita` (tape, not the file); `cache` (a different concept)                    |
| interaction             | `interação`                            | —                                                                  | `sessão` (session, not one exchange)                                          |
| record (verb)           | `gravar`                               | `gravação` (noun, the act only)                                    | `registar` (register or log, loses the replay pairing)                        |
| replay (verb)           | `reproduzir`                           | `reprodução` (noun)                                                | —                                                                             |
| verify (verb)           | `verificar`                            | —                                                                  | —                                                                             |
| mode                    | `modo`                                 | —                                                                  | —                                                                             |
| upstream                | `upstream`                             | `serviço a montante`                                               | —                                                                             |
| proxy (verb)            | `encaminhar`                           | `atuar como proxy`                                                 | —                                                                             |
| request                 | `pedido`                               | —                                                                  | `requisição` (Brazilian usage; in Portugal an official requisition)           |
| response                | `resposta`                             | —                                                                  | —                                                                             |
| request mismatch        | `divergência de pedido`                | `pedido divergente`                                                | —                                                                             |
| hash                    | `hash`                                 | `valor de hash`                                                    | —                                                                             |
| diff summary            | `resumo das diferenças`                | —                                                                  | —                                                                             |
| cassette format version | `versão do formato da cassete`         | —                                                                  | —                                                                             |
| integrity               | `integridade`                          | —                                                                  | —                                                                             |
| configuration           | `configuração`                         | —                                                                  | —                                                                             |
| configuration file      | `ficheiro de configuração`             | —                                                                  | `arquivo de configuração` (Brazilian; `arquivo` means an archive in Portugal) |
| defaults                | `predefinições`                        | `valores predefinidos`                                             | `padrões` (Brazilian usage; reads as patterns)                                |
| precedence              | `precedência`                          | —                                                                  | —                                                                             |
| subcommand              | `subcomando`                           | —                                                                  | —                                                                             |
| argument                | `argumento`                            | —                                                                  | —                                                                             |
| value                   | `valor`                                | —                                                                  | —                                                                             |
| environment variable    | `variável de ambiente`                 | —                                                                  | —                                                                             |
| namespace               | `espaço de nomes`                      | `namespace` (loan)                                                 | —                                                                             |
| nested key              | `chave aninhada`                       | —                                                                  | —                                                                             |
| I/O failure             | `falha de E/S`                         | `erro de E/S`                                                      | —                                                                             |
| locale                  | `definições regionais`                 | `etiqueta de idioma` (the BCP 47 tag, as in the Netsuke catalogue) | —                                                                             |
| fallback locale         | `definições regionais de contingência` | `definições regionais de recurso`                                  | —                                                                             |

_Table 30: Portuguese, Portugal terminology._

### Romanian (`ro`)

Romanian help prose in this catalogue follows the reviewed Netsuke convention:
the tool is described impersonally in the third person singular
(`înregistrează`, `redă`, `verifică`), and diagnostics state a condition
without addressing the reader. Where an instruction to the reader is
unavoidable, the formal second-person plural (**dumneavoastră**, with plural
verb forms) is the only acceptable address form; the informal **tu** is not
used. No Spycatcher message currently needs direct address, so the catalogue is
entirely impersonal. Romanian has grammatical gender but none of these messages
refers to a person, so no gender-neutral device is required.

Error fragments follow an untranslated Latin prefix, so they begin in lower
case and carry no terminal full stop. Adjectives agree with the noun they
report on (`configurație nevalidă`, `casetă nevalidă`, `valoare nevalidă`), and
`nevalid` is used throughout the invalid-value family, matching Netsuke;
`invalid` is avoided because in everyday Romanian it primarily describes a
person with a disability. Counted values are reported with the label-and-colon
pattern (`așteptate: …, primite: …`) so that no verb has to agree with a number
supplied at run time. All diacritics use the comma-below letters **ș** and
**ț**, never the cedilla forms.

`casetă` is the ordinary Romanian word for an audio or video cassette and
carries the VCR-testing metaphor without strain; `bandă` (tape) and
`înregistrare` (a recording) would blur the distinction between the file and
the act of recording. The verb pair is `a înregistra` and `a reda`, the pair
printed on Romanian tape and media players, which keeps record and replay
visibly related. `upstream` stays as an invariable Latin-script loan
(`către upstream`, `din upstream`), as Romanian developer writing does; a
calque such as `în amonte` reads as river geography. `harness` is likewise kept
as a loan noun, because `cadru de testare` denotes a test framework, which is a
different thing. English abbreviations take Romanian endings after a hyphen
(`API-urilor`), which leaves the abbreviation itself intact. `configurație`
names the settings and `fișier de configurare` the file, as in Netsuke.

Provenance: the address form, the impersonal diagnostic style, the comma-below
rule, and the wording for subcommand, argument, value, invalid, missing,
configuration file, environment variable, defaults, and input/output errors
follow the reviewed Netsuke glossary and catalogue for Romanian, which rest on
the
[Microsoft Romanian localization style guide](https://aka.ms/romanian-styleguide)
and the
[GNOME Romanian translation team's style notes](https://gnomero.sourceforge.net/sugestii.txt).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `harness`
should remain a bare loan or be glossed as `harness de testare` on first use;
whether `upstream` needs a head noun (`serviciul upstream`) in help prose; and
whether `hash` should give way to the `dispersie` wording that Netsuke uses for
hash algorithms.

| title                   | preferred                           | allowed                                          | forbidden                                                     |
| ----------------------- | ----------------------------------- | ------------------------------------------------ | ------------------------------------------------------------- |
| harness                 | `harness`                           | `harness de testare` (first use in longer prose) | `ham` (horse tack); `cadru de testare` (means test framework) |
| cassette                | `casetă`                            | —                                                | `cache` (a different concept)                                 |
| interaction             | `interacțiune`                      | —                                                | `sesiune` (a session is not one exchange)                     |
| record (verb)           | `a înregistra`                      | —                                                | —                                                             |
| replay (verb)           | `a reda`                            | —                                                | `a relua` (means to resume or retry)                          |
| verify (verb)           | `a verifica`                        | —                                                | —                                                             |
| mode                    | `mod`                               | `mod de funcționare`                             | —                                                             |
| upstream                | `upstream`                          | `serviciul upstream`                             | —                                                             |
| proxy (verb)            | `a transmite prin proxy`            | —                                                | —                                                             |
| request                 | `cerere`                            | `solicitare`                                     | —                                                             |
| response                | `răspuns`                           | —                                                | —                                                             |
| request mismatch        | `nepotrivire a cererii`             | —                                                | —                                                             |
| hash                    | `hash`                              | `valoare de dispersie`                           | —                                                             |
| diff summary            | `rezumat al diferențelor`           | —                                                | —                                                             |
| cassette format version | `versiunea formatului casetei`      | —                                                | —                                                             |
| integrity               | `integritate`                       | —                                                | —                                                             |
| configuration           | `configurație`                      | —                                                | —                                                             |
| configuration file      | `fișier de configurare`             | —                                                | —                                                             |
| defaults                | `valori implicite`                  | —                                                | —                                                             |
| precedence              | `prioritate`                        | `ordine de prioritate`                           | —                                                             |
| subcommand              | `subcomandă`                        | —                                                | —                                                             |
| argument                | `argument`                          | —                                                | —                                                             |
| value                   | `valoare`                           | —                                                | —                                                             |
| environment variable    | `variabilă de mediu`                | —                                                | —                                                             |
| namespace               | `spațiu de nume`                    | —                                                | —                                                             |
| nested key              | `cheie imbricată`                   | —                                                | —                                                             |
| I/O failure             | `eroare de intrare/ieșire`          | `eroare I/O`                                     | —                                                             |
| locale                  | `configurație regională`            | `etichetă de limbă` (the BCP 47 tag itself)      | —                                                             |
| fallback locale         | `configurație regională de rezervă` | —                                                | —                                                             |

_Table 31: Romanian terminology._

### Russian (`ru`)

Russian diagnostics in this catalogue are impersonal: they name a condition
with a noun phrase or a short passive (`кассета не найдена`,
`ожидалось …, получено …`) and never address the reader. Subcommand
descriptions use the infinitive (`Проксировать …`, `Проверить …`), which is the
reviewed Netsuke convention for command summaries and avoids choosing between
**вы** and **ты** altogether. Should direct address ever be needed, lower-case
**вы** is the only acceptable form. No message refers to a person, so no
gender-neutral device is required; the neuter impersonal forms `ожидалось` and
`получено` are used so that nothing has to agree with a value supplied at run
time.

Error fragments follow an untranslated Latin prefix, so they begin in lower
case and carry no terminal full stop. The letter **ё** is written wherever it
is pronounced (`ещё`, `имён`, `подчёркивание`), as in the Netsuke catalogue.
English abbreviations stay in Latin script and are not declined; Russian word
order places them after the head noun (`тестирование API LLM`). The
invalid-value family uses `недопустимый` throughout, and the missing family uses
`отсутствует обязательный …`, both matching Netsuke.

`кассета` is the ordinary word for an audio or video cassette and is already
familiar to Russian developers from VCR-style testing libraries; `лента` (tape)
and `запись` (a recording, which is also the noun for the act) would lose the
distinction between the file and the action. The verb pair is `записывать` and
`воспроизводить`, the pair used on media players. `upstream` is rendered as
`вышестоящий сервер`, a phrase used in Russian HTTP documentation for the
server a proxy forwards to; the stream calque `восходящий поток` describes data
direction, not a server, and the slang loan `апстрим` is too informal for help
text. `harness` is `оснастка`, short for `тестовая оснастка`, the established
rendering of test harness; `упряжь` is horse tack. `хеш` follows the
orthographic dictionary spelling, with `хэш` tolerated in the same way that
Netsuke tolerates the `кэш`/`кеш` split. The catalogue writes
`переменная окружения`, the form the Netsuke catalogue uses, although the
Netsuke glossary table prefers Microsoft's `переменная среды`.

Provenance: the impersonal diagnostic style, the infinitive command summaries,
and the wording for subcommand, argument, value, invalid, missing,
configuration file, environment variable, locale, and input/output errors
follow the reviewed Netsuke glossary and catalogue for Russian, whose register
guidance draws on the
[Microsoft-derived Russian style guide](https://chatscontrol.com/learn/style-guides/microsoft-ru).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `оснастка` or
`тестовая обвязка` is the more natural name for the harness among Russian test
engineers; whether `вышестоящий сервер` is preferable to keeping `upstream` in
Latin script; and whether the catalogue and glossary should settle on
`переменная окружения` or `переменная среды`.

| title                   | preferred                | allowed                                                    | forbidden                                          |
| ----------------------- | ------------------------ | ---------------------------------------------------------- | -------------------------------------------------- |
| harness                 | `оснастка`               | `тестовая оснастка`; `тестовая обвязка`                    | `упряжь` (horse tack)                              |
| cassette                | `кассета`                | —                                                          | `кэш` (a different concept)                        |
| interaction             | `взаимодействие`         | —                                                          | `сеанс` (a session is not one exchange)            |
| record (verb)           | `записывать`             | `записать` (perfective)                                    | —                                                  |
| replay (verb)           | `воспроизводить`         | `воспроизвести` (perfective)                               | —                                                  |
| verify (verb)           | `проверять`              | `проверить` (perfective)                                   | —                                                  |
| mode                    | `режим`                  | —                                                          | —                                                  |
| upstream                | `вышестоящий сервер`     | `upstream` (Latin script, when quoting configuration keys) | `восходящий поток` (means a data stream direction) |
| proxy (verb)            | `проксировать`           | —                                                          | —                                                  |
| request                 | `запрос`                 | —                                                          | —                                                  |
| response                | `ответ`                  | —                                                          | —                                                  |
| request mismatch        | `несовпадение запроса`   | —                                                          | —                                                  |
| hash                    | `хеш`                    | `хэш`                                                      | —                                                  |
| diff summary            | `сводка различий`        | —                                                          | —                                                  |
| cassette format version | `версия формата кассеты` | —                                                          | —                                                  |
| integrity               | `целостность`            | —                                                          | —                                                  |
| configuration           | `конфигурация`           | —                                                          | —                                                  |
| configuration file      | `файл конфигурации`      | `конфигурационный файл`                                    | —                                                  |
| defaults                | `значения по умолчанию`  | —                                                          | —                                                  |
| precedence              | `приоритет`              | —                                                          | —                                                  |
| subcommand              | `подкоманда`             | —                                                          | —                                                  |
| argument                | `аргумент`               | —                                                          | —                                                  |
| value                   | `значение`               | —                                                          | —                                                  |
| environment variable    | `переменная окружения`   | `переменная среды`                                         | —                                                  |
| namespace               | `пространство имён`      | —                                                          | —                                                  |
| nested key              | `вложенный ключ`         | —                                                          | —                                                  |
| I/O failure             | `ошибка ввода-вывода`    | —                                                          | —                                                  |
| locale                  | `локаль`                 | `языковой тег` (the BCP 47 tag itself)                     | —                                                  |
| fallback locale         | `резервная локаль`       | —                                                          | —                                                  |

_Table 32: Russian terminology._

### Swedish (`sv`)

Swedish diagnostics in this catalogue are impersonal statements of fact
(`kassetten hittades inte`, `… stöds inte`), following the reviewed Netsuke
pattern of not personifying the program and not addressing the reader.
Subcommand descriptions use the bare imperative (`Spela upp …`, `Verifiera …`),
which is the Netsuke convention for command summaries. Where direct address is
needed, **du** is the only form; no Spycatcher message currently needs it.
Swedish common and neuter gender affect only adjective agreement
(`ogiltig kassett`, `ogiltigt värde`), and no message refers to a person.

Error fragments follow an untranslated Latin prefix, so they begin in lower
case and carry no terminal full stop. Compounds are written solid
(`konfigurationsfil`, `miljövariabel`, `kassettformatversion`,
`uppströmstjänst`, `kommandoradsformat`); splitting them is an error. A
compound whose first element is an abbreviation takes a hyphen (`LLM-API`,
`I/O-fel`), and the plural of an abbreviation is formed with a colon
(`API:er`), which leaves the abbreviation itself intact. The abbreviation
`t.ex.` is used for "e.g.".

`kassett` is the ordinary word for an audio or video cassette and carries the
VCR-testing metaphor directly; `band` (tape) and `inspelning` (a recording,
also the act) would blur the file with the action. The verb pair is the
particle-verb pair `spela in` and `spela upp`, which is what Swedish media
players print and which keeps record and replay visibly related; the nouns are
`inspelning` and `uppspelning`. `upstream` is rendered with the native
directional prefix as `uppströmstjänst` (upstream service), since bare
`uppströms` is an adverb and cannot stand as a noun. `harness` is `testrigg`,
the Swedish engineering word for a rig that drives tests; `sele` is a physical
harness and `testramverk` means a test framework. `begäran` (plural
`begäranden`) is Microsoft's term for an HTTP request and is preferred over
`förfrågan`. Request mismatch is expressed as a clause, `begäran matchar inte`,
because Swedish has no settled noun for mismatch. `lokal` follows the Netsuke
glossary for locale although the Netsuke catalogue speaks of the `språktagg`
when it means the tag itself.

Provenance: the impersonal diagnostic style, the imperative command summaries,
the solid-compound rule, and the wording for subcommand, argument, value,
invalid, missing, configuration file, environment variable, defaults, locale,
and `I/O-fel` follow the reviewed Netsuke glossary and catalogue for Swedish,
which rest on the
[Microsoft Swedish style guide](https://aka.ms/swedish-styleguide) and the
[W3C/GNOME glossary](http://www.w3c.se/resources/office/translations/translators/dictionaries/unified.html).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `testrigg` or
the loan `testharness` is the more natural name for the harness; whether
`uppströmstjänst` reads better than keeping `upstream` as a loan; whether
`verifiera` or `kontrollera` suits the verify subcommand better; and whether
`namnrymd` or `namnområde` is preferred for a configuration namespace.

| title                   | preferred                      | allowed                                                                               | forbidden                                                         |
| ----------------------- | ------------------------------ | ------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| harness                 | `testrigg`                     | `testharness`                                                                         | `sele` (a physical harness); `testramverk` (means test framework) |
| cassette                | `kassett`                      | —                                                                                     | `cache` (a different concept)                                     |
| interaction             | `interaktion`                  | —                                                                                     | `session` (a session is not one exchange)                         |
| record (verb)           | `spela in`                     | —                                                                                     | —                                                                 |
| replay (verb)           | `spela upp`                    | `spela upp igen`                                                                      | —                                                                 |
| verify (verb)           | `verifiera`                    | `kontrollera`                                                                         | —                                                                 |
| mode                    | `läge`                         | —                                                                                     | —                                                                 |
| upstream                | `uppströmstjänst`              | `uppströms` (adverb or compound prefix); `upstream` (when quoting configuration keys) | —                                                                 |
| proxy (verb)            | `vidarebefordra via proxy`     | —                                                                                     | —                                                                 |
| request                 | `begäran`                      | `förfrågan`                                                                           | —                                                                 |
| response                | `svar`                         | —                                                                                     | —                                                                 |
| request mismatch        | `begäran matchar inte`         | `avvikande begäran`                                                                   | —                                                                 |
| hash                    | `hash`                         | `hashvärde`                                                                           | —                                                                 |
| diff summary            | `sammanfattning av skillnader` | —                                                                                     | —                                                                 |
| cassette format version | `kassettformatversion`         | —                                                                                     | —                                                                 |
| integrity               | `integritet`                   | —                                                                                     | —                                                                 |
| configuration           | `konfiguration`                | —                                                                                     | —                                                                 |
| configuration file      | `konfigurationsfil`            | —                                                                                     | `konfigurations fil` (split compound)                             |
| defaults                | `standardvärden`               | —                                                                                     | —                                                                 |
| precedence              | `prioritetsordning`            | `prioritet`                                                                           | —                                                                 |
| subcommand              | `underkommando`                | —                                                                                     | —                                                                 |
| argument                | `argument`                     | —                                                                                     | —                                                                 |
| value                   | `värde`                        | —                                                                                     | —                                                                 |
| environment variable    | `miljövariabel`                | —                                                                                     | `miljö variabel` (split compound)                                 |
| namespace               | `namnrymd`                     | `namnområde`                                                                          | —                                                                 |
| nested key              | `nästlad nyckel`               | —                                                                                     | —                                                                 |
| I/O failure             | `I/O-fel`                      | —                                                                                     | —                                                                 |
| locale                  | `lokal`                        | `språktagg` (the BCP 47 tag itself)                                                   | —                                                                 |
| fallback locale         | `reservlokal`                  | —                                                                                     | —                                                                 |

_Table 33: Swedish terminology._

### Thai (`th`)

Thai messages in this catalogue state conditions and describe behaviour with no
stated subject and no addressee, which is the normal form for written technical
Thai and the reviewed Netsuke convention. The spoken politeness particles `ครับ`
and `ค่ะ` are never used, because they encode the speaker's gender; `คุณ` is the
only acceptable second-person pronoun and is used only where an instruction
needs an explicit addressee, which no Spycatcher message currently does. `โปรด`
is not added to diagnostics, since none of them is a request.

Thai has no letter case, so the lower-case rule for error fragments does not
apply, and written Thai does not end sentences with a full stop: help prose
separates sentences with a space or a line break, and the catalogue therefore
carries no terminal full stop even where the source has one. The Latin colon
and semicolon are kept in error fragments so that the condition-then-values
structure of the source survives. Every Latin-script token, placeable, and code
span is set off with a space on each side, because Thai words are otherwise
written without spaces and an identifier would fuse with its neighbours. Latin
abbreviations keep English order and spelling (`LLM API`, `UTF-8`).

Thai developer writing borrows most of this vocabulary by transliteration, and
the catalogue follows attested practice: `คาสเซ็ต` (cassette, as in the everyday
`เทปคาสเซ็ต`), `อัปสตรีม` (upstream), `พร็อกซี` (proxy), `แฮช` (hash), `โหมด` (mode),
`เนมสเปซ` (namespace), `คีย์` (key), and `อาร์กิวเมนต์` (argument). Bare `เทป`
(tape) is avoided for cassette, and `แคช` (cache) names a different concept.
The verb pair is `บันทึก` and `เล่นซ้ำ`; `บันทึก` also means to save, which is
harmless here because recording a cassette is saving it. `harness` is
transliterated as `ฮาร์เนส`, since the native candidate `ชุดทดสอบ` already means
a test suite. `interaction` is the native `การโต้ตอบ` and `integrity` is
`ความสมบูรณ์`, the usual word for data integrity. Input/output failure is
`ข้อผิดพลาดรับส่งข้อมูล`, the wording the Netsuke catalogue already uses, with `I/O`
in Latin script as the tolerated alternative.

Provenance: the subjectless style, the omission of politeness particles and
full stops, the spacing rule for Latin tokens, and the wording for subcommand,
argument, value, invalid, missing, configuration file, environment variable,
defaults, locale, and input/output errors follow the reviewed Netsuke glossary
and catalogue for Thai, which rest on Microsoft's Thai localization style guide
([aka.ms/thai-styleguide](https://aka.ms/thai-styleguide)). The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `ฮาร์เนส` is
understood by Thai developers or whether `harness` should stay in Latin script;
which spelling of cassette (`คาสเซ็ต`, `คาสเซ็ตต์`, or `คาสเซ็ท`) the reviewer
prefers; whether `การโต้ตอบ` or the loan `อินเทอร์แอ็กชัน` is clearer for a recorded
exchange; and whether the semicolons kept in error fragments should become
spaces.

| title                   | preferred           | allowed                                                            | forbidden                               |
| ----------------------- | ------------------- | ------------------------------------------------------------------ | --------------------------------------- |
| harness                 | `ฮาร์เนส`            | `ฮาร์เนสทดสอบ`; `test harness` (Latin script, in explanatory prose) | `ชุดทดสอบ` (means test suite)            |
| cassette                | `คาสเซ็ต`            | `cassette` (Latin script, in explanatory prose)                    | `แคช` (a different concept)             |
| interaction             | `การโต้ตอบ`          | `อินเทอร์แอ็กชัน`                                                      | `เซสชัน` (a session is not one exchange) |
| record (verb)           | `บันทึก`              | —                                                                  | —                                       |
| replay (verb)           | `เล่นซ้ำ`             | —                                                                  | —                                       |
| verify (verb)           | `ตรวจสอบ`           | —                                                                  | —                                       |
| mode                    | `โหมด`              | —                                                                  | —                                       |
| upstream                | `อัปสตรีม`            | `upstream` (Latin script, when quoting configuration keys)         | —                                       |
| proxy (verb)            | `ส่งต่อผ่านพร็อกซี`      | —                                                                  | —                                       |
| request                 | `คำขอ`              | —                                                                  | —                                       |
| response                | `การตอบกลับ`         | `การตอบสนอง`                                                       | —                                       |
| request mismatch        | `คำขอไม่ตรงกัน`       | —                                                                  | —                                       |
| hash                    | `แฮช`               | `ค่าแฮช`                                                            | —                                       |
| diff summary            | `สรุปความแตกต่าง`     | —                                                                  | —                                       |
| cassette format version | `เวอร์ชันรูปแบบคาสเซ็ต` | —                                                                  | —                                       |
| integrity               | `ความสมบูรณ์`         | `ความถูกต้องสมบูรณ์`                                                   | —                                       |
| configuration           | `การตั้งค่า`           | —                                                                  | —                                       |
| configuration file      | `ไฟล์ตั้งค่า`           | —                                                                  | —                                       |
| defaults                | `ค่าเริ่มต้น`           | —                                                                  | —                                       |
| precedence              | `ลำดับความสำคัญ`      | —                                                                  | —                                       |
| subcommand              | `คำสั่งย่อย`           | —                                                                  | —                                       |
| argument                | `อาร์กิวเมนต์`         | —                                                                  | —                                       |
| value                   | `ค่า`                | —                                                                  | —                                       |
| environment variable    | `ตัวแปรสภาพแวดล้อม`   | —                                                                  | —                                       |
| namespace               | `เนมสเปซ`           | —                                                                  | —                                       |
| nested key              | `คีย์ที่ซ้อนกัน`          | —                                                                  | —                                       |
| I/O failure             | `ข้อผิดพลาดรับส่งข้อมูล`  | `ข้อผิดพลาด I/O`                                                     | —                                       |
| locale                  | `โลแคล`             | `แท็กภาษา` (the BCP 47 tag itself)                                  | —                                       |
| fallback locale         | `โลแคลสำรอง`        | —                                                                  | —                                       |

_Table 34: Thai terminology._

### Turkish (`tr`)

Turkish messages in this catalogue are impersonal. Diagnostics are noun phrases
or passives (`kaset bulunamadı`, `… bekleniyordu`), and help prose describes
the tool in the third-person aorist (`kaydeder`, `yeniden oynatır`,
`doğrular`), so no message addresses the reader. Where an instruction is
unavoidable, the formal `siz` imperative in `-in`/`-yin` is the only acceptable
form; **sen** forms and the bureaucratic `-iniz` ending are not used. Turkish
has no grammatical gender, so no gender-neutral device is needed.

Error fragments follow an untranslated Latin prefix, so they begin in lower
case and carry no terminal full stop. Turkish is verb-final and postpositional,
so placeables often move to the front of a fragment (`{ $argument } için …`,
`{ $argument } okunurken …`); the program-supplied English values still come
last, after the colon or semicolon. No case suffix is attached directly to a
placeable, because the correct suffix depends on vowel harmony with a value
unknown until run time; postpositions (`için`, `ile`, `içinde`, `yakınında`)
carry the relation instead. Lower-casing must respect the dotted and dotless
**i**: `İç içe` is correct at the start of a sentence, and no Latin identifier
or abbreviation may be re-cased with Turkish rules.

`kaset` is the ordinary word for an audio or video cassette and carries the
VCR-testing metaphor directly; `bant` (tape) and `kayıt` (a recording, also a
log record) would blur the file with the action. The verb pair is `kaydetmek`
and `yeniden oynatmak`; `tekrarlamak` (to repeat) is avoided because it
suggests retrying a request. `upstream` is `yukarı akış`, a calque of the
English term that has no cited source and is listed as an open question, used
attributively (`yukarı akış isteği`). `harness` is `düzenek`, short for
`test düzeneği`, the established term for a test rig; `koşum` is horse tack.
`hash` is `karma`; the word `özet`, which Netsuke uses for hash algorithms, is
deliberately not used here because `fark özeti` (diff summary) already uses
`özet` in its everyday sense of summary, and one message reports both. `proxy`
stays a loan, as Turkish developer writing commonly keeps it, and input/output
is abbreviated `G/Ç` (giriş/çıkış), the established native abbreviation that
Netsuke also uses.

Provenance: the impersonal diagnostic style and the wording for subcommand,
argument (`bağımsız değişken`), value, invalid, missing, configuration file,
environment variable, defaults, namespace, locale, and `G/Ç hatası` follow the
reviewed Netsuke glossary and catalogue for Turkish, which rest on the
[Microsoft Turkish style guide](https://aka.ms/turkish-styleguide). The
Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether Turkish
developers would find the loan `upstream` clearer than `yukarı akış`; whether
`karma` or the loan `hash` is preferred for a request digest; whether `düzenek`
is recognized without the qualifier `test`; and whether `henüz uygulanmadı` or
`henüz desteklenmiyor` is the more natural wording for a mode that is not yet
implemented.

| title                   | preferred                 | allowed                                                    | forbidden                                     |
| ----------------------- | ------------------------- | ---------------------------------------------------------- | --------------------------------------------- |
| harness                 | `düzenek`                 | `test düzeneği`                                            | `koşum` (horse tack)                          |
| cassette                | `kaset`                   | —                                                          | `önbellek` (means cache, a different concept) |
| interaction             | `etkileşim`               | —                                                          | `oturum` (a session is not one exchange)      |
| record (verb)           | `kaydetmek`               | —                                                          | —                                             |
| replay (verb)           | `yeniden oynatmak`        | —                                                          | `tekrarlamak` (suggests retrying a request)   |
| verify (verb)           | `doğrulamak`              | —                                                          | —                                             |
| mode                    | `mod`                     | `çalışma modu`                                             | —                                             |
| upstream                | `yukarı akış`             | `upstream` (Latin script, when quoting configuration keys) | —                                             |
| proxy (verb)            | `proxy üzerinden iletmek` | —                                                          | —                                             |
| request                 | `istek`                   | —                                                          | —                                             |
| response                | `yanıt`                   | —                                                          | —                                             |
| request mismatch        | `istek uyuşmazlığı`       | —                                                          | —                                             |
| hash                    | `karma`                   | `hash`                                                     | `özet` (collides with diff summary)           |
| diff summary            | `fark özeti`              | —                                                          | —                                             |
| cassette format version | `kaset biçimi sürümü`     | —                                                          | —                                             |
| integrity               | `bütünlük`                | —                                                          | —                                             |
| configuration           | `yapılandırma`            | —                                                          | —                                             |
| configuration file      | `yapılandırma dosyası`    | —                                                          | —                                             |
| defaults                | `varsayılanlar`           | `varsayılan değerler`                                      | —                                             |
| precedence              | `öncelik`                 | —                                                          | —                                             |
| subcommand              | `alt komut`               | —                                                          | —                                             |
| argument                | `bağımsız değişken`       | `argüman`                                                  | —                                             |
| value                   | `değer`                   | —                                                          | —                                             |
| environment variable    | `ortam değişkeni`         | —                                                          | —                                             |
| namespace               | `ad alanı`                | —                                                          | —                                             |
| nested key              | `iç içe anahtar`          | —                                                          | —                                             |
| I/O failure             | `G/Ç hatası`              | —                                                          | —                                             |
| locale                  | `yerel ayar`              | `dil etiketi` (the BCP 47 tag itself)                      | —                                             |
| fallback locale         | `yedek yerel ayar`        | —                                                          | —                                             |

_Table 35: Turkish terminology._

### Ukrainian (`uk`)

Spycatcher Harness follows the Ukrainian register established for Netsuke:
impersonal constructions for diagnostics, and the formal lower-case "ви" only
where direct address is unavoidable. The catalogue needs no direct address at
all. Error fragments use participial and impersonal forms ("не знайдено", "не
вдалося", "очікувалося … отримано"), and subcommand descriptions use the bare
infinitive, as Netsuke's do. Fragments begin in lower case and carry no
terminal full stop because they follow a Latin `error:` prefix. The apostrophe
is the typographic U+2019 ("обов’язковий", "об’єднуються"), matching the
Netsuke catalogue.

Loan words are written in Cyrillic only where Ukrainian has no settled native
term: `хеш`, `проксіювати`, `конфігурація`, and `локаль`. `LLM`, `API`, `CLI`,
and `UTF-8` stay in Latin script and are never declined; the head noun goes
first so that no case ending has to attach to the abbreviation ("API LLM",
"трафік висхідного API LLM"). Placeables are likewise never declined, so the
fragments are built so that each placeable sits in a position where the
nominative reads naturally ("для { $argument }", "за участю { $argument }").
I/O is spelled out as "введення-виведення", the customary Ukrainian form; the
Latin abbreviation is not conventional in running Ukrainian text.

Hazards: `касета` is the everyday word for an audio or video cassette and
carries the VCR-testing metaphor without explanation, whereas `стрічка` (tape)
and `запис` (a recording, and also the noun for the act of recording) would
blur the file with the action. `записувати` and `відтворювати` are the ordinary
pair on any Ukrainian media player, which keeps record and replay visibly
paired. "Upstream" is rendered with the adjective `висхідний` plus a head noun,
because a bare directional word does not stand alone as a noun in Ukrainian;
`вищий` and `верхній` read as "higher" or "upper" and are avoided. `оснастка`
(tooling, rigging) is the engineering word chosen for the common noun "harness";
`упряж` (horse tack) is the literal false friend. The 2019 orthography also
admits `геш`, but `хеш` remains the dominant form and is the one Netsuke uses.

Provenance: the address form, the impersonal diagnostic style, and the shared
vocabulary (`аргумент`, `підкоманда`, `значення`, `неприпустимий`,
`відсутній обов’язковий`, `невідомий`, `файл конфігурації`, `змінна середовища`,
`типові значення`, `простір імен`, `режим`, `локаль`) follow the reviewed
Netsuke glossary and catalogue for this locale, which rest on the
[Microsoft Ukrainian style guide](https://aka.ms/ukrainian-styleguide) and the
[Microsoft Ukrainian localization of environment variables](https://learn.microsoft.com/uk-ua/power-apps/maker/data-platform/environmentvariables).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether `оснастка`
reads as a test harness without the qualifier `тестова` (Microsoft Ukrainian
products also use the word for a management-console snap-in); whether
`висхідний сервіс` is preferable to keeping the Latin loan `upstream`; and
whether `проксіювати` or `проксувати` is the more accepted verb.

| title                   | preferred                    | allowed                                                          | forbidden                                                   |
| ----------------------- | ---------------------------- | ---------------------------------------------------------------- | ----------------------------------------------------------- |
| harness                 | `оснастка`                   | `тестова оснастка` (full form on first mention in documentation) | `упряж` (horse tack)                                        |
| cassette                | `касета`                     | —                                                                | `стрічка` (tape, not the file); `кеш` (a different concept) |
| interaction             | `взаємодія`                  | —                                                                | `сеанс` (a session, not one exchange)                       |
| record (verb)           | `записувати`                 | `записати` (perfective); `запис` (verbal noun)                   | —                                                           |
| replay (verb)           | `відтворювати`               | `відтворити` (perfective); `відтворення` (verbal noun)           | —                                                           |
| verify (verb)           | `перевіряти`                 | `перевірити` (perfective); `перевірка` (verbal noun)             | —                                                           |
| mode                    | `режим`                      | —                                                                | —                                                           |
| upstream                | `висхідний сервіс`           | `висхідний API` (when the provider API is named)                 | `вищий` (reads as "higher", not directional)                |
| proxy (verb)            | `проксіювати`                | `проксувати`                                                     | —                                                           |
| request                 | `запит`                      | —                                                                | —                                                           |
| response                | `відповідь`                  | —                                                                | —                                                           |
| request mismatch        | `невідповідність запиту`     | —                                                                | —                                                           |
| hash                    | `хеш`                        | `геш` (2019 orthography variant)                                 | —                                                           |
| diff summary            | `зведення відмінностей`      | —                                                                | —                                                           |
| cassette format version | `версія формату касети`      | —                                                                | —                                                           |
| integrity               | `цілісність`                 | —                                                                | —                                                           |
| configuration           | `конфігурація`               | —                                                                | —                                                           |
| configuration file      | `файл конфігурації`          | `конфігураційний файл`                                           | —                                                           |
| defaults                | `типові значення`            | —                                                                | —                                                           |
| precedence              | `пріоритет`                  | —                                                                | —                                                           |
| subcommand              | `підкоманда`                 | —                                                                | —                                                           |
| argument                | `аргумент`                   | —                                                                | —                                                           |
| value                   | `значення`                   | —                                                                | —                                                           |
| environment variable    | `змінна середовища`          | —                                                                | `змінна оточення` (Netsuke rejects this calque)             |
| namespace               | `простір імен`               | —                                                                | —                                                           |
| nested key              | `вкладений ключ`             | —                                                                | —                                                           |
| I/O failure             | `помилка введення-виведення` | —                                                                | —                                                           |
| locale                  | `локаль`                     | `мовна мітка` (the BCP 47 tag itself, as in Netsuke)             | —                                                           |
| fallback locale         | `резервна локаль`            | —                                                                | —                                                           |

_Table 36: Ukrainian terminology._

### Vietnamese (`vi`)

Spycatcher Harness follows the Vietnamese register established for Netsuke:
impersonal, declarative statements for diagnostics and help, with "bạn"
reserved for any sentence that must address the reader. The catalogue needs no
direct address. Subcommand descriptions begin with a bare verb ("Phát lại …",
"Xác minh …"), which is the neutral instruction form in Vietnamese software.
Error fragments begin in lower case and carry no terminal full stop because
they follow a Latin `error:` prefix. Vietnamese has no inflection, so
placeables and invariant tokens sit in the sentence unchanged.

Loan words stay in Latin script without added diacritics. `cassette` is kept as
a loan: the everyday Vietnamese forms ("băng cassette", "băng cát-xét") are
built on "băng", which means tape, and the transliterated "cát-xét" reads as
colloquial in technical prose. `upstream` and `proxy` are also kept, as
Vietnamese developer writing does ("máy chủ upstream", "làm proxy"); `upstream`
follows a native head noun ("dịch vụ upstream", "API LLM upstream"), since the
literal "thượng nguồn" belongs to rivers and supply chains. Abbreviations
follow their head noun in Vietnamese order ("API LLM"). Tone marks on "oa"
syllables use the modern placement ("khóa", "tự động hóa"). I/O is written
"vào/ra", as in the Netsuke catalogue.

Hazards: "ghi" (record) also means simply "write", so the catalogue always
gives it an object or pairs it with "phát lại" (replay) to keep the media
metaphor visible. "Yêu cầu" is both the noun "request" and the verb "require";
fragments place it so that the noun reading is the only one available ("yêu cầu
không khớp", "yêu cầu tới dịch vụ upstream"). An interaction takes the
classifier "lượt" (one turn of an exchange), which makes it countable and keeps
it apart from a user-interface interaction or a session ("phiên"). "Xác minh"
(verify) is preferred to "kiểm tra" (check) so that the `verify` mode stays
distinct from generic checking and from "kiểm thử" (testing).

Provenance: the address form, the impersonal style, and the shared vocabulary
(`đối số`, `lệnh con`, `giá trị`, `không hợp lệ`, `thiếu … bắt buộc`,
`không xác định`, `tệp cấu hình`, `biến môi trường`, `giá trị mặc định`,
`không gian tên`, `lỗi vào/ra`, `mã băm` after Netsuke's "thuật toán băm")
follow the reviewed Netsuke glossary and catalogue for this locale, which rest
on the
[Microsoft localization style guides](https://learn.microsoft.com/en-us/globalization/reference/microsoft-style-guides)
directory. The Spycatcher-specific terms (cassette, interaction, record,
replay, verify, upstream, request mismatch, hash, diff summary, harness) are
first drafts that have not yet had native-speaker review. Open questions:
whether `bộ khung` is understood as a test harness or should give way to the
untranslated "test harness"; whether `tất định` (deterministic) is familiar
enough to developers compared with "xác định"; and whether `upstream` should be
glossed on first use. Netsuke's glossary prefers `miền địa phương` for "locale"
while its catalogue says "thẻ ngôn ngữ" for the locale tag; this table keeps
both in their respective senses.

| title                   | preferred                      | allowed                                                           | forbidden                                                      |
| ----------------------- | ------------------------------ | ----------------------------------------------------------------- | -------------------------------------------------------------- |
| harness                 | `bộ khung`                     | `bộ khung kiểm thử` (full form on first mention in documentation) | `dây đai` (a safety harness)                                   |
| cassette                | `cassette`                     | `tệp cassette` (when the file nature must be explicit)            | `băng` (tape alone); `bộ nhớ đệm` (cache, a different concept) |
| interaction             | `lượt tương tác`               | `tương tác` (uncounted, generic)                                  | `phiên` (a session, not one exchange)                          |
| record (verb)           | `ghi`                          | `ghi lại`                                                         | —                                                              |
| replay (verb)           | `phát lại`                     | —                                                                 | —                                                              |
| verify (verb)           | `xác minh`                     | —                                                                 | `kiểm thử` (means "test")                                      |
| mode                    | `chế độ`                       | —                                                                 | —                                                              |
| upstream                | `dịch vụ upstream`             | `API LLM upstream` (when the provider API is named)               | `thượng nguồn` (river or supply-chain sense)                   |
| proxy (verb)            | `làm proxy`                    | `chuyển tiếp` (when describing the forwarding itself)             | —                                                              |
| request                 | `yêu cầu`                      | —                                                                 | —                                                              |
| response                | `phản hồi`                     | —                                                                 | —                                                              |
| request mismatch        | `yêu cầu không khớp`           | —                                                                 | —                                                              |
| hash                    | `mã băm`                       | `giá trị băm`                                                     | —                                                              |
| diff summary            | `tóm tắt khác biệt`            | —                                                                 | —                                                              |
| cassette format version | `phiên bản định dạng cassette` | —                                                                 | —                                                              |
| integrity               | `tính toàn vẹn`                | —                                                                 | —                                                              |
| configuration           | `cấu hình`                     | —                                                                 | —                                                              |
| configuration file      | `tệp cấu hình`                 | —                                                                 | —                                                              |
| defaults                | `giá trị mặc định`             | —                                                                 | —                                                              |
| precedence              | `thứ tự ưu tiên`               | —                                                                 | —                                                              |
| subcommand              | `lệnh con`                     | —                                                                 | —                                                              |
| argument                | `đối số`                       | —                                                                 | —                                                              |
| value                   | `giá trị`                      | —                                                                 | —                                                              |
| environment variable    | `biến môi trường`              | —                                                                 | —                                                              |
| namespace               | `không gian tên`               | —                                                                 | —                                                              |
| nested key              | `khóa lồng nhau`               | —                                                                 | —                                                              |
| I/O failure             | `lỗi vào/ra`                   | —                                                                 | —                                                              |
| locale                  | `miền địa phương`              | `thẻ ngôn ngữ` (the BCP 47 tag itself, as in Netsuke)             | —                                                              |
| fallback locale         | `miền địa phương dự phòng`     | —                                                                 | —                                                              |

_Table 37: Vietnamese terminology._

### Chinese, Simplified (`zh-Hans`)

Spycatcher Harness follows the mainland developer-tool register established for
Netsuke: the pronoun is omitted wherever the meaning stays clear, and 你, not
您, is used if a sentence must address the reader. The catalogue needs no
pronoun. Help text uses plain declarative or verb-initial sentences ending in a
full-width full stop; error fragments follow a Latin `error:` prefix and carry
no terminal 。. Sentence punctuation is full-width (，；：。), a half-width
space separates Chinese text from Latin runs and placeables as in the Netsuke
catalogue, and the slash in 录制/回放 and the ` > ` separators of the
precedence chain stay half-width. Literal tokens and code lines are never
re-punctuated.

Technical nouns are native words, not loans: 配置, 请求, 响应, 哈希, 上游, 代理.
`LLM`, `API`, `CLI`, `UTF-8`, and `I/O` stay in Latin script; `I/O 错误` is
the normal mainland form and needs no native abbreviation. "Invalid" is always
the predicate 无效 after its subject (配置无效, 卡带无效, … 的值 … 无效),
"missing required" is always 缺少必需的, and expected/observed pairs are always
预期 …，实际 …, so the error family reads in parallel. Chinese has no plural,
and no message counts with a measure word, because the numeric placeables would
otherwise need one.

Hazards: "cassette" is rendered 卡带, the word for a cassette or cartridge,
because 磁带 means the tape itself and 录制文件 would describe a recording
rather than name the object; the bare loan `cassette` is the alternative if
reviewers find 卡带 too informal. 录制 and 回放 are the pair found on mainland
media players and in traffic-replay tooling (录制回放). 校验 is chosen for
"verify" because 完整性校验 is the set phrase for an integrity check; 验证 is
reserved for validation of a single value. 交互 denotes one recorded exchange
and must not drift to 会话 (session). This variant differs from zh-Hant in
script and in vocabulary: 配置/配置文件 against 設定/設定檔, 交互 against 互動,
回放 against 重播, 校验 against 驗證, 哈希 against 雜湊, 参数 against 引數,
默认值 against 預設值, 优先级 against 優先順序, 嵌套 against 巢狀, 不匹配
against 不相符, and 实现 against 實作. Neither catalogue may be produced from
the other by character conversion.

Provenance: the address form, punctuation and spacing practice, and the shared
vocabulary (参数, 子命令, 值, 无效, 缺少必需的, 未知, 配置文件, 环境变量,
默认值, 命名空间, 嵌套, 区域设置) follow the reviewed Netsuke glossary and
catalogue for this locale, which rest on the
[Microsoft Chinese (Simplified) style guide](https://learn.microsoft.com/en-us/globalization/reference/microsoft-style-guides).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether 卡带 or the
untranslated `cassette` is the better name for the file; whether 测试工具 is
specific enough for "harness" or 测试框架 would be clearer; and whether 哈希 or
散列 is preferred by the reviewing team.

| title                   | preferred      | allowed                                           | forbidden                                                               |
| ----------------------- | -------------- | ------------------------------------------------- | ----------------------------------------------------------------------- |
| harness                 | `测试工具`     | `测试框架` (looser, in running documentation)     | `线束` (a wiring harness); `夹具` (a test fixture, a different concept) |
| cassette                | `卡带`         | `cassette` (untranslated loan)                    | `磁带` (tape, not the file); `缓存` (cache, a different concept)        |
| interaction             | `交互`         | —                                                 | `会话` (a session, not one exchange)                                    |
| record (verb)           | `录制`         | —                                                 | —                                                                       |
| replay (verb)           | `回放`         | `重放`                                            | —                                                                       |
| verify (verb)           | `校验`         | `验证` (when no integrity check is implied)       | —                                                                       |
| mode                    | `模式`         | —                                                 | —                                                                       |
| upstream                | `上游`         | `上游服务` (when a head noun is needed)           | `上级` (hierarchical, not directional)                                  |
| proxy (verb)            | `代理`         | `转发` (when describing the forwarding itself)    | —                                                                       |
| request                 | `请求`         | —                                                 | —                                                                       |
| response                | `响应`         | —                                                 | —                                                                       |
| request mismatch        | `请求不匹配`   | —                                                 | —                                                                       |
| hash                    | `哈希`         | `哈希值`; `散列`                                  | —                                                                       |
| diff summary            | `差异摘要`     | —                                                 | —                                                                       |
| cassette format version | `卡带格式版本` | —                                                 | —                                                                       |
| integrity               | `完整性`       | —                                                 | —                                                                       |
| configuration           | `配置`         | —                                                 | —                                                                       |
| configuration file      | `配置文件`     | —                                                 | —                                                                       |
| defaults                | `默认值`       | —                                                 | —                                                                       |
| precedence              | `优先级`       | —                                                 | —                                                                       |
| subcommand              | `子命令`       | —                                                 | —                                                                       |
| argument                | `参数`         | —                                                 | —                                                                       |
| value                   | `值`           | `取值`                                            | —                                                                       |
| environment variable    | `环境变量`     | —                                                 | —                                                                       |
| namespace               | `命名空间`     | —                                                 | —                                                                       |
| nested key              | `嵌套键`       | —                                                 | —                                                                       |
| I/O failure             | `I/O 错误`     | —                                                 | —                                                                       |
| locale                  | `区域设置`     | `区域标记` (the BCP 47 tag itself, as in Netsuke) | —                                                                       |
| fallback locale         | `回退区域设置` | `后备区域设置`                                    | —                                                                       |

_Table 38: Chinese, Simplified terminology._

### Chinese, Traditional (`zh-Hant`)

Spycatcher Harness targets the Taiwan software register established for
Netsuke. The pronoun is omitted wherever the meaning stays clear, and the
polite 您 is used if a sentence must address the reader; the catalogue needs no
pronoun. Help text uses plain declarative or verb-initial sentences ending in a
full-width full stop, with the auxiliary 會 marking habitual behaviour as
Taiwan documentation does; error fragments follow a Latin `error:` prefix and
carry no terminal 。. Sentence punctuation is full-width (，；：。), a
half-width space separates Chinese text from Latin runs and placeables as in
the Netsuke catalogue, and the slash in 錄製/重播 and the ` > ` separators of
the precedence chain stay half-width. Literal tokens and code lines are never
re-punctuated.

Technical nouns are Taiwan calques, not loans: 設定, 請求, 回應, 雜湊, 上游,
代理. `LLM`, `API`, `CLI`, `UTF-8`, and `I/O` stay in Latin script. "Invalid"
is always the predicate 無效 after its subject, "missing required" is always
缺少必要的, and expected/observed pairs are always 預期 …，實際 …, so the error
family reads in parallel. No message counts with a measure word, because the
numeric placeables would otherwise need one.

Hazards: 卡帶 is the everyday Taiwan word for a cassette and carries the
VCR-testing metaphor directly; 磁帶 means the tape itself. 錄製 and 重播 are
the Taiwan media pair; the mainland 回放 is understood but marks the text as
converted. 請求 is the form Taiwan web developers use for an HTTP request,
while Microsoft-aligned text uses 要求 (Netsuke uses 要求 only for "requested"
targets, never for an HTTP request); the catalogue fixes on 請求 because 要求
also reads as "requirement". 文件 means "document" in Taiwan, so "configuration
file" must be 設定檔 and never 配置文件. This variant differs from zh-Hans in
script and in vocabulary: 設定/設定檔 against 配置/配置文件, 互動 against 交互,
重播 against 回放, 驗證 against 校验, 雜湊 against 哈希, 引數 against 参数,
預設值 against 默认值, 優先順序 against 优先级, 巢狀 against 嵌套, 不相符
against 不匹配, 前置詞 against 前缀, and 實作 against 实现. Neither catalogue
may be produced from the other by character conversion.

Provenance: the address form, punctuation and spacing practice, and the shared
vocabulary (引數, 子命令, 值, 無效, 缺少必要的, 未知的, 設定檔, 環境變數,
預設值, 命名空間, 巢狀, 地區設定) follow the reviewed Netsuke glossary and
catalogue for this locale, which rest on the
[Microsoft Traditional Chinese style guide](https://aka.ms/chinese-traditional-styleguide)
and the bilingual
[Taiwan/mainland computing terminology table](https://hackmd.io/@SeanPeng/B1psY1s6K).
The Spycatcher-specific terms (cassette, interaction, record, replay, verify,
upstream, request mismatch, hash, diff summary, harness) are first drafts that
have not yet had native-speaker review. Open questions: whether 請求 or the
Microsoft-style 要求 should be the house form for "request"; whether 測試工具
is specific enough for "harness"; and which of 地區設定 (the Netsuke catalogue)
and 區域設定 (the Netsuke glossary table) is the settled word for "locale",
since the two Netsuke sources disagree.

| title                   | preferred      | allowed                                        | forbidden                                                        |
| ----------------------- | -------------- | ---------------------------------------------- | ---------------------------------------------------------------- |
| harness                 | `測試工具`     | `測試框架` (looser, in running documentation)  | `線束` (a wiring harness)                                        |
| cassette                | `卡帶`         | `cassette` (untranslated loan)                 | `磁帶` (tape, not the file); `快取` (cache, a different concept) |
| interaction             | `互動`         | —                                              | `工作階段` (a session, not one exchange)                         |
| record (verb)           | `錄製`         | —                                              | —                                                                |
| replay (verb)           | `重播`         | `重新播放`                                     | —                                                                |
| verify (verb)           | `驗證`         | —                                              | —                                                                |
| mode                    | `模式`         | —                                              | —                                                                |
| upstream                | `上游`         | `上游服務` (when a head noun is needed)        | `上層` (hierarchical, not directional)                           |
| proxy (verb)            | `代理`         | `轉送` (when describing the forwarding itself) | —                                                                |
| request                 | `請求`         | `要求` (Microsoft-aligned usage)               | —                                                                |
| response                | `回應`         | —                                              | —                                                                |
| request mismatch        | `請求不相符`   | —                                              | —                                                                |
| hash                    | `雜湊`         | `雜湊值`                                       | —                                                                |
| diff summary            | `差異摘要`     | —                                              | —                                                                |
| cassette format version | `卡帶格式版本` | —                                              | —                                                                |
| integrity               | `完整性`       | —                                              | —                                                                |
| configuration           | `設定`         | `組態` (older Microsoft usage)                 | —                                                                |
| configuration file      | `設定檔`       | —                                              | `配置文件` (mainland usage; 文件 means "document" in Taiwan)     |
| defaults                | `預設值`       | —                                              | —                                                                |
| precedence              | `優先順序`     | —                                              | —                                                                |
| subcommand              | `子命令`       | —                                              | —                                                                |
| argument                | `引數`         | —                                              | `參數` (means "parameter" in Taiwan usage)                       |
| value                   | `值`           | —                                              | —                                                                |
| environment variable    | `環境變數`     | —                                              | —                                                                |
| namespace               | `命名空間`     | —                                              | —                                                                |
| nested key              | `巢狀鍵`       | `巢狀索引鍵` (Microsoft-aligned usage)         | —                                                                |
| I/O failure             | `I/O 錯誤`     | —                                              | —                                                                |
| locale                  | `地區設定`     | `區域設定` (the Netsuke glossary form)         | —                                                                |
| fallback locale         | `後援地區設定` | `備用地區設定`                                 | —                                                                |

_Table 39: Chinese, Traditional terminology._

## Maintenance

A terminology change starts in this glossary. To change a term:

1. Propose the change to the affected table, with the reason and, where one
   exists, a reference: an existing reviewed translation, a published style
   guide for the locale, or a named reviewer's decision.
2. Update the locale's provenance paragraph, and remove any open question the
   change settles.
3. Revise every message in that locale's catalogue that uses the term, in the
   same pull request, so that the catalogue and its table never disagree.
4. If the change alters a source term or a literal token, update the source
   catalogue, every locale section, and the companion documents together, and
   treat it as a change to the product's interface.

A native-speaker review of a locale should end by replacing that locale's
"first draft" provenance statement with the reviewer's name or role and the
date of the review.
