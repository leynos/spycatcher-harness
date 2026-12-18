# Migration guide: v0.1.0 to v0.2.0

## Who should read this

Read this guide if you configure Spycatcher Harness through environment
variables or `extends` chains in configuration files. The v0.2.0 release
upgrades the configuration loader to OrthoConfig v0.12.0, which rejects two
conditions that earlier releases tolerated:

- the same subcommand key supplied both as a scalar and as a nested object;
- an `extends` chain longer than 64 files.

Both conditions now fail configuration loading with a diagnostic, so a
deployment that relied on the earlier silent resolution must change its
configuration before upgrading.

If you set `SPYCATCHER_HARNESS_LOCALE`, `--locale`, or `--fallback-locale`, read
[Localization behaviour](#3-localization-behaviour) as well.

## Impact at a glance

| Priority    | Area                    | What to do                                                                       |
| ----------- | ----------------------- | -------------------------------------------------------------------------------- |
| Required    | Environment keys        | Remove one of the scalar or nested variables for a conflicting key.              |
| Required    | Configuration files     | Shorten every `extends` chain to at most 64 files, counting the discovered file. |
| Recommended | Deployment verification | Start the harness in each environment to confirm the configuration loads.        |

_Table 1: Obligations when moving from v0.1.0 to v0.2.0._

## 1. Remove scalar and nested environment duplicates

The loader now rejects a key that is supplied both as a scalar and as a nested
object. The diagnostic names the conflicting path, such as `upstream`.

<!-- tested-example: migration-scalar-parent -->
```sh
export SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM="not-an-object"
export SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL="https://api.example.com"
```

Keep the nested leaves and remove the scalar parent:

<!-- tested-example: migration-nested-leaves -->
```sh
unset SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM
export SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL="https://api.example.com"
```

Alternatively, replace the scalar and every nested leaf with one inline object:

<!-- tested-example: migration-inline-object -->
```sh
unset SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL
export SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM='{base_url="https://api.example.com"}'
```

To find a conflict, search the deployment environment for the subcommand prefix
named by the diagnostic and remove either the scalar parent or its nested
children.

## 2. Shorten `extends` chains to 64 files

A configuration chain may now contain at most 64 files, counting the discovered
file and every file reached through `extends`. The loader stops before reading
the file that would exceed the limit. The diagnostic lists the resolved chain
in order, ending with the file that exceeded the limit; use that list to
identify intermediate files to collapse.

### Before: a redundant link

<!-- tested-example: migration-chain-before-root -->
```toml
# .spycatcher_harness.toml
extends = "team/defaults.toml"
```

<!-- tested-example: migration-chain-before-parent -->
```toml
# team/defaults.toml
extends = "shared.toml"
```

<!-- tested-example: migration-chain-before-shared -->
```toml
# team/shared.toml
[cmds.replay]
cassette_name = "from_shared_defaults"
```

### After: one fewer link

<!-- tested-example: migration-chain-root -->
```toml
# .spycatcher_harness.toml
extends = "team/defaults.toml"
```

<!-- tested-example: migration-chain-parent -->
```toml
# team/defaults.toml
[cmds.replay]
cassette_name = "from_shared_defaults"
```

The first chain loads the value through two links; the second keeps the same
value with one link, leaving room under the 64-file limit. Repeat the collapse
until every chain has at most 64 files. `extends` paths resolve relative to the
including file, so a file in `team/` names a sibling as `shared.toml`, not
`team/shared.toml`.

## 3. Localization behaviour

The release ships a translated message catalogue for each locale listed in the
[translator's guide](translators-guide.md#shipped-locales). CLI help, version,
and parse errors render from the catalogue selected by
`SPYCATCHER_HARNESS_LOCALE`, then `SPYCATCHER_HARNESS_FALLBACK_LOCALE`, then
`en-US`. Harness error messages resolve `--locale` and `--fallback-locale`
through the same deterministic resolver.

A regional or script request without an exact catalogue resolves to the related
catalogue the rules select: `fr-CA` renders `fr`, and `en-AU` renders `en-GB`.
A locale with no matching catalogue, such as `tlh`, resolves to `en-US` instead
of failing. A `fallback_locale` that names such a locale therefore loads
`en-US`; an identifier that does not parse still fails startup.

The requested locale's resolved catalogue is the primary. The configured
fallback supplies only messages the primary lacks, so a request with no
matching catalogue resolves to `en-US` before the fallback is considered. This
differs from the pre-0.2.0 selector, which skipped a request with no matching
catalogue and selected the fallback; name the desired catalogue as the
requested locale when it must render.

The library exposes `spycatcher_harness::i18n::shipped_catalogues()` and
`resolve_catalogue` for applications that offer or validate a locale choice.
Every catalogue other than `en-US` is a first-draft translation awaiting
native-speaker review; read the [translator's guide](translators-guide.md)
before relying on translated text. The
[user's guide](users-guide.md#localized-cli-help-version-and-parse-errors)
describes the operator-facing behaviour.

## 4. Replay stream mode

Replay accepts a new `stream_mode` setting, selectable from the configuration
file, the environment, and `--stream-mode`. The default remains
`parsed_events`, which re-serializes the recorded events exactly as earlier
releases did, so no action is required. Select `raw_transcript` only when a
suite must observe the recorded upstream bytes verbatim; in that mode the
cassette's `raw_transcript` field is authoritative, and replay warns at
start-up when it disagrees with `events`. The
[user's guide](users-guide.md#stream-replay-modes) documents the mode, its
precedence, and the `501` response for a recording with events but no
transcript.

## What does not need to change

Existing CLI flags, subcommand names, and cassette formats are unchanged.
Generated output is unchanged except for localized CLI help and parse-error
text, and replay's default `parsed_events` output is byte-identical;
localization is covered in [Localization behaviour](#3-localization-behaviour)
and the new stream mode in [Replay stream mode](#4-replay-stream-mode). Layer
precedence remains CLI over environment over configuration files over defaults,
and `extends` chains of 64 or fewer files still merge ancestor values. The
OrthoConfig facade's default features are unchanged.

## Migration checklist

- [ ] Search each deployment environment for scalar and nested variables that
      share a subcommand key, and remove one of them.
- [ ] Count the files in every `extends` chain, including the discovered file,
      and shorten any chain longer than 64 files.
- [ ] Start or verify each subcommand you use in each environment, because the
      conflict scan reads only the selected subcommand's namespace.
- [ ] Review locale settings: a regional or script request now renders the
      variant the rules select, and a request with no matching catalogue
      resolves to `en-US`.
- [ ] Update tests or fixtures that relied on the earlier silent resolution.

## Common errors and fixes

- **Error:** ``environment key `upstream` conflicts: found object and string``
  - **Fix:** Remove the scalar variable named by the path, or replace the
    nested leaves with one inline object value.
- **Error:** `extends chain exceeds the maximum depth of 64 files: ...`
  - **Fix:** Merge intermediate files or remove redundant `extends` links until
    the chain contains at most 64 files.
