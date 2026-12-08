# Spycatcher Harness localization style guide

This guide defines the house style for the user-facing text of Spycatcher
Harness and explains how that style carries into every translation. It is
written for translators and for reviewers of catalogue changes. It covers the
text held in the Fluent catalogues under `i18n/`: command help, the version
line, command-line parse errors, and harness error messages.

This guide owns voice, tone, and writing mechanics. Terminology, literal
tokens, and each locale's register belong to the
[localization glossary](localization-glossary.md). The locale registry,
fallback behaviour, Fluent mechanics, and contribution workflow belong to the
[translator's guide](translators-guide.md). Where this guide touches those
subjects it links to them instead of restating them.

The guide separates voice from tone. Voice is the product's constant character;
tone varies with the kind of message.[^1] Translators keep the voice fixed and
adapt the tone to what the target language expects of developer tools.

## Voice

Spycatcher Harness speaks in a voice that is clear, calm, capable, and
respectful. Its readers are developers and continuous integration operators,
often reading a failed test log, and its output is also read by scripts.

In practice:

- Messages state facts. They do not blame the reader, dramatize a failure,
  apologize, or pad.
- Error messages are short and specific. They name the condition and keep the
  value that identifies it: the cassette name, the argument, the hash.
- Messages claim only what the source claims. A translation does not add a
  remedy, a warning, or a guarantee that the source does not give.
- The product does not joke, and it does not use promotional language.

The voice does not vary by locale. A translation that reads as curt, playful,
apologetic, or ceremonial has changed the product, not only the language.

## Tone by content type

The source catalogue, `i18n/en-US/spycatcher-harness.ftl`, contains three
families of message. Identify the family before translating, and reuse the
pattern established for it.

- **Help and about text** (`cli-about`, `cli-long_about`,
  `cli-after_long_help`, `cli-record-about`, `cli-replay-about`,
  `cli-verify-about`). Informative and neutral. `cli-about` is a noun phrase
  with no closing full stop, and the first line of `cli-long_about` repeats it
  as a sentence. The subcommand descriptions are short imperative sentences in
  English; use the form the target language's command-line help conventionally
  uses, which is often an infinitive or a noun phrase. `cli-after_long_help`
  mixes prose with a literal configuration example whose line structure must
  survive; see [Literal tokens](localization-glossary.md#literal-tokens).
- **Command-line parse errors** (`clap-error-*`). Direct and specific. Each
  is a fragment that `clap` prints after its own untranslated `error:` prefix,
  so it begins in lower case and has no closing full stop. Name the argument
  and value exactly as the source does, and keep the order: condition first,
  then the values, then the list of valid choices.
- **Harness error messages** (`harness-error-*`). Factual condition
  statements, also fragments. The binary prints them after
  `Error: failed to start harness:`, and library callers may embed them in
  their own text. Several end with a value the program supplies in English; the
  [translator's guide](translators-guide.md#5-variable-usage)
  lists them.

`cli-usage` and `cli-version` contain no prose. They are copied unchanged into
every catalogue.

The catalogue has no status lines, progress text, prompts, or rendered pages.
If such a surface is added, extend this section before translating it.

## Formality and register

The base register is professional plain language at moderate formality: the
register of good technical documentation. Sentences are short. There is no
slang, idiom, or culturally specific metaphor beyond the product's own cassette
metaphor, which the [glossary](localization-glossary.md#localizability-notes)
explains.

Register does not translate word for word. Each locale expresses the same
professional distance by its own means:[^2]

- Use the register the target language's developer tools conventionally use,
  not a literal rendering of English formality.
- Where a language distinguishes formal from informal address, use the form
  recorded in that locale's glossary section, and use it throughout. The
  current messages rarely address the reader at all; impersonal constructions
  are preferred where the language's software convention favours them.
- Do not assign a gender to the reader or to a third party. Where grammar
  forces a choice, use the locale's accepted neutral or generic convention.
- For languages with honorific systems, use the standard polite register of
  technical documentation, without humble or exalted forms.

## Usage rules

Do:

- Translate prose naturally while preserving its meaning and the order of its
  information.
- Keep each message family parallel. Translate a repeated pattern, such as
  `invalid …`, `missing required …`, or `too many values for …`, the same way
  every time.
- Follow the [glossary](localization-glossary.md) for domain terms, and use
  one word per concept. The product distinguishes a cassette from an
  interaction, recording from replaying, and a request from a response.
- Keep error messages as fragments, so that they read correctly after an
  untranslated prefix.
- Raise a question when a source message is ambiguous. Inspect the call site
  named in the
  [translator's guide](translators-guide.md#4-message-identifier-conventions)
  instead of guessing.

Do not:

- Do not translate, transliterate, respell, or change the case of a literal
  token: an executable or subcommand name, an option, an environment variable,
  a configuration key, a placeable, or a message identifier. The
  [glossary](localization-glossary.md#literal-tokens) lists them.
- Do not add, remove, or rename a placeable.
- Do not turn a specific error into a vague one, or add advice the source does
  not contain.
- Do not replace a term with a near-synonym for variety.
- Do not add humour, idiom, or emphasis.
- Do not lengthen or shorten the meaning to suit the rhythm of the target
  language. Fidelity to the diagnostic content outranks elegance.

## Grammar and mechanics across locales

- **Word order and agreement.** A placeable may move wherever the target
  language's syntax needs it. Its name and braces are literal.
- **Grammar around placeables.** The value substituted for a placeable is
  unknown when the translation is written. Do not attach case endings,
  articles, or particles that assume its gender, number, or final sound; where
  the language requires an inflected form, carry the inflection on a
  descriptive noun, as the source does with `argument { … }` and
  `version { … }`.
- **Sentence shape.** Error messages put one condition in one fragment,
  with values after a colon and supplementary detail after a semicolon. Keep
  that structure, using the target language's equivalent punctuation.
- **Text length.** Translations are often longer than English.[^3] Nothing
  in the current catalogue is aligned in columns except the subcommand
  summaries, which `clap` aligns itself, but help text is read in a terminal:
  wrap the lines of multi-line messages at a width close to the source's.
- **Punctuation.** Apply the target locale's rules for quotation marks,
  spacing, and terminal punctuation in prose: for example, the space before a
  colon in French, or full-width punctuation in Chinese and Japanese. Inside
  code, literal tokens, and placeables, punctuation is frozen.
- **Numbers, dates, and units.** The catalogue contains no dates or units,
  and every number arrives already formatted by the program. Do not reformat an
  interpolated value.
- **Capitalization.** Follow the target language's rules, not English casing.
  Error fragments begin in lower case where the script has case and the
  orthography allows it; German nouns keep their capitals. Literal tokens keep
  their exact case in every locale, including locales such as Turkish whose
  casing rules would otherwise alter `i` and `I`.
- **Plurals.** The catalogue has no plural-dependent wording, and the
  [translator's guide](translators-guide.md#6-plural-forms) explains why none
  may be added yet. Phrase a message so that it is correct for any number.
- **Scripts and transliteration.** Write loan words in the script that the
  locale's technical writing conventionally uses. Never transliterate a literal
  token.

## Locale integrity

- `i18n/en-US/spycatcher-harness.ftl` is the source catalogue. The
  [translator's guide](translators-guide.md#2-the-locale-registry) is the
  authority for which locales ship.
- Keep regional and script variants distinct. `es-419` is not `es-ES`,
  `pt-BR` is not `pt-PT`, `zh-Hans` is not `zh-Hant`, and `en-GB` is not
  `en-US`. A variant exists because its vocabulary, orthography, or register
  differs; where two variants happen to agree on a message, the agreement is a
  result, not a shortcut.
- Right-to-left locales follow the directionality rules in the
  [translator's guide](translators-guide.md#8-right-to-left-locales). This
  guide adds none.

## Machine-readable output

Scripts and test suites read the harness's output, so some of it is an
interface.

- Message identifiers, placeable names, option names, subcommand names,
  environment variable names, and configuration keys never change.
- The process exit status does not depend on the locale.
- The HTTP responses the harness serves are not localized. In particular, the
  `409 Conflict` response for a mismatched request carries a JSON
  `request_mismatch` diagnostic whose field names and values come from the
  program, not from a catalogue.
- Log events written through `tracing` are not localized.

The prose of an error message translates normally under the rules above, even
though a script may capture it. A script that needs a stable signal should rely
on the exit status or the JSON diagnostic, not on message wording.

## Quality checklist

Before submitting a translation, confirm that:

1. Each message means what the source means, with nothing added or removed.
2. Terminology matches the glossary, including the locale's own section.
3. One address form and one register are used throughout.
4. Message families are parallel.
5. Error messages are fragments without a closing full stop.
6. Every literal token and placeable survives exactly.
7. Punctuation, quotation marks, spacing, and capitalization follow the
   locale, except inside literal tokens.
8. No message depends on the number, gender, or spelling of an interpolated
   value.
9. No humour, idiom, or invented content has been introduced.
10. The technical checks in the
    [translator's guide](translators-guide.md#9-quality-checklist) pass.

When a source message is ambiguous, inspect its call site and record the
question for review instead of guessing.

[^1]: The distinction is standard in content design; see, for example,
    [Mailchimp's content style guide](https://styleguide.mailchimp.com/voice-and-tone/).

[^2]: Conventions for software register in each language are documented in
    the
    [Microsoft localization style guides](https://learn.microsoft.com/en-us/globalization/reference/microsoft-style-guides),
    which this project uses as a reference corpus for locale register.

[^3]: See the World Wide Web Consortium's article on
    [text size in translation](https://www.w3.org/International/articles/article-text-size).
