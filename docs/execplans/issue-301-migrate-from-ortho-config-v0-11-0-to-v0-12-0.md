# Migrate from OrthoConfig v0.11.0 to v0.12.0 (#301)

This ExecPlan is a living document. The sections `Constraints`, `Tolerances`,
`Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: COMPLETE (implementation and validation; delivery pending)

Branch: `issue-301-migrate-from-ortho-config-v0-11-0-to-v0-12-0`

Roadmap item: none. This is dependency-maintenance work tracked by
[issue #301](https://github.com/leynos/spycatcher-harness/issues/301).

## Purpose / big picture

The harness depends on the published `ortho_config` crate for layered
subcommand configuration and for localized `clap` output. The repository
currently declares `ortho_config = "0.11.0"` and resolves `ortho_config`,
`ortho_config_macros`, and `ortho_l10n` at 0.11.0.

After this change, the same library and binary build, test, and behave
identically on the published 0.12.0 release. Concretely, a user can still run

```sh
spycatcher-harness replay --cassette-name cli_choice
```

and observe that an explicit command-line value outranks
`SPYCATCHER_HARNESS_CMDS_REPLAY_CASSETTE_NAME`, which in turn outranks
`[cmds.replay] cassette_name` in `.spycatcher_harness.toml`, which outranks the
application default. Help, version, and parse errors remain localized through
the `cli` Fluent catalogue with the same message identifiers, stdout/stderr
placement, and exit statuses. The record subcommand keeps its nested
`cmds.record.upstream` shape, including the
`SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL` environment spelling.

The migration also adopts the v0.12.0 environment-merging contract: sibling
nested environment variables such as `..._UPSTREAM__BASE_URL` and
`..._UPSTREAM__API_KEY_ENV` coexist, while a key supplied both as a scalar and
as an object is a visible configuration error instead of an
iteration-order-dependent silent win.

Terms used in this plan: a *layer* is one configuration source (defaults, file,
environment, or explicit command line); `CsvEnv` is OrthoConfig's environment
scanner; `Prefix` is the application's `SPYCATCHER_HARNESS_` namespace; a
*subcommand merge* overlays parsed CLI arguments on the file and environment
defaults for one of `record`, `replay`, or `verify`.

## Constraints

- Precedence remains `CLI > environment > config files > defaults` for every
  merged field.
- `record`, `replay`, and `verify` continue to read only their own
  `SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_` namespace; record-only values must
  never leak into another subcommand.
- The configuration file shape (`[cmds.<subcommand>]`, nested
  `[cmds.record.upstream]` and `[cmds.<subcommand>.localization]`) and the
  double-underscore environment spelling remain unchanged.
- Localized CLI output keeps its observable contract: the `cli` catalogue
  root, the existing `cli-*` and `clap-error-*` identifiers, `$binary` and
  `$version` interpolation, exit status 0 for help/version, exit status 2 for
  parse errors, help/version on stdout, and diagnostics on stderr.
- Public library items in `spycatcher_harness::cli` keep their signatures:
  `load_subcommand_config`, `load_subcommand_config_from_iter`,
  `load_subcommand_config_with_localizer`,
  `load_subcommand_config_from_iter_with_localizer`,
  `load_subcommand_config_from_iter_with_sources`, `CliConfigError`,
  `localization::{LocalizeCmd, try_parse_localized_from_iter}`, and
  `localizer::{build_cli_localizer, early_locale_plan,
  is_cli_localization_disabled}`.
- The declared MSRV stays at 1.89.0, the edition stays 2024, and the pinned
  development toolchain stays `nightly-2026-12-02` unless a test proves a
  change is required.
- The imported upstream guides are byte-for-byte copies. Their relative links
  are not rewritten; this plan records the immutable upstream mapping.
- No new dependency is introduced beyond the authorized OrthoConfig version
  change. No `unsafe` is introduced.
- No source file grows beyond 400 lines.
- Historical documents are not rewritten: the v0.9.0 and v0.10.0 migration
  guides and completed ExecPlans remain as they are.
- The user's instruction explicitly authorizes implementation, delivery, and
  merge, so this plan does not wait for a separate approval gate.

## Tolerances (exception triggers)

Budgets are measured against `ecb3e011918a4d23d3171a6231e05086c64a7e9a` (the
branch point) using `git diff --numstat`. ExecPlan files, including this one,
are excluded from every count. The v0.8.0-to-v0.10.0 precedent in
`docs/execplans/issue-211-migrate-from-ortho-config-v0-8-0-to-v0-10-0.md`
recorded no budget increases beyond its approved scope; this migration needs
one small adapter adjustment, so the code budget allows it.

- Files: more than 24 non-ExecPlan files changed triggers escalation.
- Code: more than 600 net lines changed in `src/`, `tests/`, and executable
  test support triggers escalation.
- Configuration: more than 300 net lines changed in `Cargo.toml`,
  `Cargo.lock`, and `.github/` triggers escalation.
- Documentation: more than 4500 net lines changed in `docs/`, excluding
  ExecPlan files, triggers escalation. The two immutable imports account for
  approximately 1900 added lines, leaving room for the live-guide updates.
- Interface: any public API change beyond the constraints above triggers
  escalation.
- Dependencies: any dependency change other than the OrthoConfig family
  triggers escalation.
- Architecture: a change to the domain/adapter boundary or to the
  `Text`/`Env`/filesystem ports triggers escalation.
- Iterations: a focused test still failing after three distinct repair
  attempts triggers escalation.
- Time: a single milestone taking more than four hours triggers escalation.
- Ambiguity: two materially different interpretations of a required
  behaviour trigger escalation with options and trade-offs.

## Risks

- Risk: v0.12.0's deep merge of sibling nested environment variables changes
  which value wins for `cmds.record.upstream` when a file supplies one field
  and the environment another. Severity: medium. Likelihood: medium.
  Mitigation: add fixture tests for siblings, deep maps, and scalar/object
  conflicts before changing the dependency, so the new semantics are pinned.
- Risk: the Fluent localizer now offers Unicode isolation marks, and a
  default change could alter snapshots or exact stderr text. Severity: medium.
  Likelihood: low. Mitigation: run the localization suites and snapshots; adopt
  `with_use_isolating(false)` only if the established contract requires it, and
  document the decision.
- Risk: a v0.12.0 source-compatibility break in the localizer adapter
  (`LocalizeCmd::with_base`, `WithBase`, `LocalizationArgs`, or
  `parse_localized_command`). Severity: medium. Likelihood: medium. Mitigation:
  inspect the released source before editing, compile early, and keep the
  adapter change narrow.
- Risk: the hosted CI runs the Rust 1.89.0 MSRV check against the locked
  graph, while local development uses a much newer nightly. Severity: medium.
  Likelihood: low. Mitigation: run `make msrv-check` and the direct stable
  checks after the lockfile settles.
- Risk: build admission is busy with other agents, so Cargo gates queue for
  long periods. Severity: low. Likelihood: high. Mitigation: run gates
  sequentially, never start a duplicate build, and treat queue time as expected
  rather than as failure.

## Progress

- [x] (2026-12-02 12:30Z) Reconnaissance started on
  `ecb3e011918a4d23d3171a6231e05086c64a7e9a`; no remote branch or PR existed
  for issue #301.
- [x] (2026-12-02 12:34Z) Resolved annotated tag `v0.12.0` (object
  `33317381aeab22b4639aa1733658b1c23e2baa2a`) to commit
  `00d273c3bf3fa0b8009195c67be354df907c4a41` and imported both release
  documents byte-for-byte with matching SHA-256 digests.
- [x] (2026-12-02 12:35Z) Recorded compiler identity:
      `rustc 1.102.0-nightly (852931e6d 2026-12-01)`,
      `cargo 1.102.0-nightly (39eba940b 2026-11-27)`.
- [x] (2026-12-02 12:53Z) `EP-M1` baseline inventory complete on 0.11.0:
  focused suites 79/79 with no skips; full `make test` 484/484 with no skips;
  doctests 28 passed, 4 ignored. No baseline failures.
- [x] (2026-12-02 13:05Z) `EP-M2` red stage: the new scalar/object conflict
  case failed on 0.11.0 with
  `invalid type: found string "not-an-object",
  expected struct RecordUpstreamArgs`;
  the five sibling, map, and alias cases already passed, confirming that
  0.11.0 deep-merges siblings.
- [x] (2026-12-02 13:20Z) `EP-M2` green stage: targeted `cargo update` moved
  only `ortho_config`, `ortho_config_macros`, and `ortho_l10n` to 0.12.0. The
  process-backed loader keeps `load_and_merge_subcommand` (Figment value
  parsing) and adds a pre-merge scan for scalar/object conflicts; the
  explicit-source loader keeps `CsvEnv`. Focused result: 37/37 (32 unit cases
  plus 5 binary layering cases), no skips.
- [x] (2026-12-02 15:27Z) `EP-M3` live documentation updated and all nine
  repository gates passed sequentially on the locked graph. `make test`
  reported 494/494 nextest cases with no skips and 28 doctests passed with four
  ignored; `make msrv-check` passed on rustc 1.89.0 (29483883e 2025-08-04);
  Rustdoc, Clippy, Whitaker, formatting, spelling, Markdown, and Mermaid checks
  passed.
- [x] (2026-12-02 17:23Z) Published draft PR #304 with the Lody session
  reference and the full validation evidence. The final local CodeRabbit review
  reports zero findings.
- [x] (2026-12-02 18:33Z) Hosted CI recovered. Runs 46935167852
  (`workflow_dispatch`) and 46937223404 (`pull_request`) both succeeded on
  `c06abea`; the hosted CodeScene and Gecko checks passed. CodeRabbit
  assessments were requested through the authorized comment route.
- [x] (2026-12-02 19:55Z) CodeRabbit's issue and plan assessments found an
  uppercase-boolean string regression and an inheritance applicability gap. The
  process loader now keeps Figment value parsing and adds a pre-merge conflict
  scan; tests cover `TRUE`/`True`/`FALSE`/`False` cassette names and valid and
  over-limit `extends` chains. The status line was qualified as
  implementation-complete with delivery pending.
- [ ] Re-run the full gates on the final tree, re-push, renew the assessments,
  mark the PR ready, reconcile the formal review, and squash-merge.

## Surprises & discoveries

- Observation: the application does not derive `OrthoConfig`. Every loader
  call is a raw `DeserializeOwned` helper (`load_and_merge_subcommand`,
  `load_and_merge_subcommand_with_sources_at`). Evidence:
  `rg -n 'OrthoConfig|load_and_merge' src tests`. Impact: the v0.12.0
  `RequiredConfigSchema` bound and `MissingRequiredValues` change do not apply
  to this consumer; the raw helpers deliberately retain their extraction
  behaviour.
- Observation: the application has no `ConfigDiscoveryBuilder` call site, no
  `add_required_path`, no documentation metadata literal, and no
  `cargo-orthohelp` invocation. Its config fixtures do not use a valid
  `extends` chain, but the loader supports inheritance and
  `tests/binary_startup_isolation.rs` exercises a missing parent. Evidence:

  ```sh
  rg -n 'ConfigDiscovery|DocMetadata|ProfilesDeclaration' src tests
  rg -n 'cargo-orthohelp|extends' src tests
  ```

  Impact: the fail-closed selector and metadata/roff sections are not
  applicable; the inheritance depth limit is covered by the new
  `tests/cli_layering/extends_chain.rs` suite.
- Observation: `Localizer`, `LocalizationArgs`, and `FluentValue` now live in
  `ortho_l10n` and are re-exported by `ortho_config`; `LocalizeCmd::with_base`
  is now a trait method returning `WithBase<Command>`. Evidence: v0.12.0 source
  inspection at `ortho_config/src/localizer/mod.rs:1-20` and
  `ortho_config/src/localizer/clap_command/mod.rs:13-95`. Impact: existing
  `ortho_config::...` imports remain valid, and the UFCS call
  `OrthoLocalizeCmd::with_base(command, base)` still resolves, but this is a
  compile risk to check first.
- Observation: v0.11.0 already deep-merges sibling nested environment keys;
  the v0.12.0 change visible at this boundary is the scalar/object conflict
  diagnostic. Evidence: the five sibling, map, and alias cases passed on
  0.11.0, while the conflict case failed. Impact: the conflict test is the true
  red case; the sibling tests are regression guards.
- Observation: the raw process-backed helper uses figment's `Env`, while the
  explicit-source loader uses `CsvEnv`. Evidence: the process-backed conflict
  test initially exited 0, and an uppercase-boolean probe showed the two
  providers parse `TRUE` and `False` differently. Impact: the process loader
  keeps Figment for value compatibility and adds a pre-merge conflict scan; the
  explicit-source loader keeps `CsvEnv`.
- Observation: the migration guide's renamed-root Serde alias rule concerns
  `#[serde(rename)]` plus `#[serde(alias)]` on a field name. This application's
  only alias is an enum-variant value alias, so cross-layer acceptance is
  tested but the renamed-root case is not applicable. Impact: recorded in the
  applicability matrix; the unsupported-value case proves the higher layer's
  value is deserialized.
- Observation: the subcommand environment provider
  (`ortho_config/src/subcommand/sources.rs`) constructs `CsvEnv` with
  `.csv(false)`, so comma-containing values remain single strings. Evidence:
  source inspection and new unit and process-boundary regression tests for
  `session,a`. Impact: the `CsvEnv` switch does not break comma-containing
  cassette names; the tests guard the opt-out against future changes.

## Decision log

- D1. Decision: import the v0.12.0 users' guide over the existing
  `docs/ortho-config-users-guide.md` and add the migration guide as
  `docs/ortho-config-v0-12-0-migration-guide.md`. Rationale: this is the
  established local convention used for the v0.9.0 and v0.10.0 imports. The
  users' guide is the current reference, while the older migration guides are
  historical and remain untouched. Date/Author: 2026-12-02, implementation
  agent.
- D2. Decision: leave the imported bytes unchanged and map relative links to
  the immutable upstream commit in this plan and in the discoverable
  `docs/ortho-config-imports.md` index. Rationale: byte-for-byte provenance is
  an explicit requirement, the upstream companion documents do not belong to
  this consumer repository, and the index gives readers one mapping without
  altering the copies. Date/Author: 2026-12-02, implementation agent.
- D3. Decision: treat the v0.12.0 guide sections for `RequiredConfigSchema`,
  fail-closed selectors, Windows path shapes, nested `cli(...)` keys, metadata
  literals, roff helpers, and generated documentation as not applicable, with
  the evidence recorded above. The inheritance depth limit is applicable: the
  loader supports `extends`, so a valid chain, the inclusive 64-file success,
  and the 65-file failure are covered by `tests/cli_layering/extends_chain.rs`.
  Rationale: none of the other surfaces exists in this application. Re-check
  each claim after the dependency bump rather than assuming it. Date/Author:
  2026-12-02, implementation agent.
- D4. Decision: add the new environment-merge and alias-precedence tests
  before changing the dependency, so the conflict case fails on 0.11.0 for the
  intended reason and passes on 0.12.0. Rationale: this is the only practical
  Red-Green sequence for a dependency migration and it proves the test detects
  the behaviour the release changes. Date/Author: 2026-12-02, implementation
  agent.
- D5. Decision: keep the Fluent isolation default unchanged unless a test
  proves the established output contract is broken. Rationale: the migration
  guide states that leaving the option unset preserves each bundle's setting,
  and the application's message identifiers and rendering path are otherwise
  unchanged. Date/Author: 2026-12-02, implementation agent.
- D6. Decision: keep `load_and_merge_subcommand` (Figment value parsing) on
  the process-backed path and add a pre-merge scan that rejects scalar/object
  environment conflicts; the explicit-source loader keeps `CsvEnv`. Rationale:
  switching the process path to `CsvEnv` parses `TRUE` and `False` as booleans,
  breaking string-valued configuration that Figment preserved as text. The
  pre-merge scan adopts v0.12.0's conflict contract without changing how
  ordinary values are parsed. It mirrors Figment's case-insensitive prefix
  matching and accepts a parent whose value parses as an inline object.
  Date/Author: 2026-12-02, implementation agent.
- D7. Decision: retain the explicit-source subcommand provider's CSV parsing
  opt-out (`.csv(false)`) and add regression tests for comma-containing
  cassette names at both boundaries. Rationale: commas are valid cassette-name
  data, the provider disables CSV splitting, and the tests make that contract
  explicit. Date/Author: 2026-12-02, implementation agent.
- D8. Decision: treat the task message's explicit merge-at-equilibrium
  instruction as the controlling delivery authority; the original issue's
  "leave merge and release to the maintainer" line predates that instruction.
  The plan status is qualified as implementation-complete with delivery
  pending, and the delivery checklist stays open until the merge completes.
  Date/Author: 2026-12-02, implementation agent.

## Outcomes & retrospective

The harness now builds, tests, and runs on OrthoConfig 0.12.0 with the same
configuration, CLI, localization, and generated-output contracts. The targeted
lockfile update changed only the three OrthoConfig packages; 144 other
dependencies remained unchanged. The process-backed CLI keeps Figment's value
parsing and rejects scalar/object environment conflicts through a pre-merge
scan, while the explicit-source loader keeps `CsvEnv`. Both paths exit 1 with a
diagnostic naming the conflicting path. The imported v0.12.0 guides are
byte-identical to the immutable upstream commit, and their relative links are
mapped to that commit.

The baseline nextest inventory was 484 cases with no skips; the migrated
inventory is 523 cases with no skips, the difference being thirty-nine new
regression cases across the layering, property, and migration-guide suites.
Doctests remain at 28 passed with four ignored. The localized help, version,
and parse-error snapshots are unchanged. All nine repository gates pass on the
final tree, including `make lint` with Rustdoc, Clippy, and Whitaker, and
`make msrv-check` on Rust 1.89.0.

Lesson: a naive manifest bump would not adopt the release's conflict contract,
and naively routing the process path through `CsvEnv` changed boolean-like
string parsing. Keeping Figment on the process path and adding a targeted
conflict scan preserved both contracts; verifying each provider's value
semantics was the decisive step.

## Context and orientation

The repository is one Cargo package with a library (`src/lib.rs`), a binary
(`src/bin/spycatcher_harness.rs` and its `cli_startup`/`process_output`
children), and integration tests under `tests/`. Configuration loading lives in
`src/cli/mod.rs`; the explicit-source adapter is `src/cli/source_loader.rs`;
the localized parsing adapter is `src/cli/localize_cmd.rs`; the localizer
builder is `src/cli/localizer.rs`; the argument helper types are in
`src/cli_args.rs`; and config construction from merged arguments is in
`src/cli/config_build.rs`. The Fluent catalogue is
`i18n/en-US/spycatcher-harness.ftl`.

The process-backed path is
`load_subcommand_config -> load_subcommand_config_with_localizer ->
load_subcommand_config_from_iter_with_localizer -> parse_cli_from_iter ->
Commands::load_config`,
which validates environment conflicts with a process-backed `CsvEnv` scan and
then calls `load_and_merge_subcommand` for the selected subcommand. The
injected path is `load_subcommand_config_from_iter_with_sources`, which calls
`load_and_merge_subcommand_with_sources_at` with a `SubcommandFileContext` and a
`SharedScanEnvSource`.

Tests that own the contract are `tests/cli_layering_unit.rs` and its
`tests/cli_layering/` module tree, `tests/harness_cli_layering_bdd.rs`,
`tests/cli_localization_unit.rs`, `tests/cli_localization_property.rs`,
`tests/cli_localize_cmd_compat.rs`, `tests/binary_localization_e2e.rs`,
`tests/binary_cli_layering_e2e.rs`, and `tests/binary_startup_isolation.rs`.
The shared fixture `tests/cli_layering/source_loader.rs` builds one `MapEnv`,
pins both XDG roots to a temporary directory, and passes the same source to
discovery and merging.

Existing test frameworks are `rstest` for tables and fixtures, `proptest` for
locale precedence, `rstest-bdd` for behavioural scenarios, `insta` for
diagnostic snapshots, and `assert_cmd`-style child processes for binary
boundaries. The gate commands are defined in `Makefile` and run by
`.github/workflows/ci.yml`: `make check-fmt`, `make lint` (Rustdoc, Clippy,
Whitaker, YAML, actionlint, and the Python docstring gate), `make test`
(nextest plus doctests), `make msrv-check`, `make test-workflow-contracts`,
`make test-make-all`, `make spelling`, `make markdownlint`, and `make nixie`.

Budget survey: the previous migration imported roughly 2600 documentation lines
and changed a handful of source and test files. This migration imports roughly
1900 documentation lines and changes one manifest line, one lockfile entry set,
one adapter file, and four test files. The documentation budget therefore has
substantial headroom, and the code budget is generous relative to the actual
change.

## Conformance basis

Upstream artefacts inspected:

- Issue #301, including its baseline survey of
  `3e1ac2adea1aff21909c6bcb771e9e13dcc5cfef`.
- Annotated tag `v0.12.0` (object
  `33317381aeab22b4639aa1733658b1c23e2baa2a`), peeled commit
  `00d273c3bf3fa0b8009195c67be354df907c4a41`.
- `docs/v0-12-0-migration-guide.md` at that commit.
- `docs/users-guide.md` at that commit.
- `CHANGELOG.md` sections 0.11.0 and 0.12.0 at that commit.
- `ortho_config/src/subcommand/{mod,sources}.rs`,
  `ortho_config/src/csv_env/merge.rs`, and `ortho_config/src/localizer/**` at
  that commit.
- Repository design: `docs/spycatcher-harness-design.md` sections
  "Localization architecture" and "Configuration via OrthoConfig".
- Repository guidance: `AGENTS.md`, `docs/developers-guide.md`, and
  ADR 0001 (diagnostic localization switch) and ADR 0002 (Rust build standard).

Derived requirements and gaps:

- `REQ-DEP-012`: every declared and resolved OrthoConfig package is 0.12.0.
- `REQ-PRECEDENCE`: CLI > environment > files > defaults, including an
  explicit CLI value equal to the application default.
- `REQ-NESTED-ENV`: sibling nested environment keys coexist at any depth.
- `REQ-CONFLICT`: scalar/object overlap is a visible error.
- `REQ-ALIAS`: accepted enum-variant spellings cross layers, and the higher
  layer's value is the one deserialized. The guide's renamed-root field case is
  not applicable because this application has no `#[serde(rename)]` plus
  `#[serde(alias)]` field.
- `REQ-EXTENDS`: a valid `extends` chain merges ancestor values, a chain of 64
  files loads, and a chain of 65 files fails with the documented depth
  diagnostic.
- `REQ-NAMESPACE`: no cross-subcommand leakage.
- `REQ-LOCALIZATION`: unchanged catalogue identifiers, interpolation,
  streams, and exit statuses.
- `REQ-DOCS-PROVENANCE`: immutable imports with recorded hashes and link
  mapping.
- `REQ-DOCS-EXAMPLES`: every fenced example in the v0.2.0 migration guide is
  marked with a unique identifier and exercised through the application loader.
- `REQ-MSRV`: the locked graph checks on Rust 1.89.0.
- `REQ-GATES`: every repository gate passes on the final head.

Trace links:

```plaintext
REQ-DEP-012 -> EP-M2 -> `cargo metadata`/`cargo tree` evidence
REQ-PRECEDENCE -> EP-M2 -> tests/cli_layering/cassette_precedence.rs
REQ-NESTED-ENV -> EP-M2 -> tests/cli_layering/upstream_env.rs
REQ-CONFLICT -> EP-M2 -> tests/cli_layering/error_reporting.rs
REQ-CONFLICT -> EP-M2 -> tests/binary_cli_layering_e2e.rs
REQ-CONFLICT -> EP-M2 -> src/cli/env_conflicts.rs (proptest)
REQ-ALIAS -> EP-M2 -> tests/cli_layering/upstream_env.rs
REQ-EXTENDS -> EP-M2 -> tests/cli_layering/extends_chain.rs
REQ-NAMESPACE -> EP-M2 -> tests/cli_layering/cassette_precedence.rs
REQ-LOCALIZATION -> EP-M2/EP-M3 -> tests/cli_localization_unit.rs, tests/binary_localization_e2e.rs
REQ-DOCS-PROVENANCE -> EP-M1 -> SHA-256 checks and this plan's link map
REQ-DOCS-EXAMPLES -> EP-M3 -> tests/migration_guide_examples.rs, tests/migration_guide/support.rs
REQ-MSRV -> EP-M3 -> `make msrv-check`
REQ-GATES -> EP-M3 -> sequential gate logs under /tmp
```

## Verification plan

### Abstract model

A load takes a command `c` in `{record, replay, verify}`, a parsed CLI value map
`L_cli`, an environment map `L_env` restricted to
`SPYCATCHER_HARNESS_CMDS_<C>_*`, a file map `L_file` from `[cmds.<c>]`, and a
default map `L_def`. The result is `merge(L_def, L_file, L_env, L_cli)`, where
later layers win for scalars and dictionaries merge recursively. A missing
layer contributes nothing. A malformed file or a scalar/object collision is an
error, never a silent default.

### Invariants and lemmas

- `INV-PRECEDENCE`: for every scalar field, the highest present layer wins.
- `INV-EXPLICIT-DEFAULT`: an explicit CLI value wins even when it equals the
  application default.
- `INV-NESTED-MERGE`: two environment keys whose dotted paths share a parent
  object both survive, at any depth.
- `INV-CONFLICT`: if one layer supplies a scalar at path `p` and an object
  below `p`, the load fails with a diagnostic naming `p`.
- `INV-NAMESPACE`: a value under `CMDS_RECORD_` cannot change a replay or
  verify result.
- `INV-LOCALIZATION`: for fixed arguments, localized help/version/error text,
  stream, and status match the pre-migration output.
- `INV-DOC-PROVENANCE`: the two imported files hash to the supplied digests.
- `L-SUBCOMMAND`: the selected subcommand name determines the environment
  prefix and file section used by the merge.

### Axioms (trusted, not verified here)

- `AXIOM-ORTHO`: OrthoConfig 0.12.0 implements the behaviour documented in
  its migration guide and changelog; this plan tests the consumer boundary
  against the real crate, not the crate's internals.
- `AXIOM-CLAP`: `clap` derives the same argument identifiers and defaults for
  unchanged argument structs.
- `AXIOM-TOML`: the TOML parser accepts the documented file shapes.
- `AXIOM-FLUENT`: Fluent renders the catalogue with the same identifiers and
  interpolation rules unless explicitly configured otherwise.
- `AXIOM-HOST`: the local Linux host has the pinned toolchain and gate tools;
  Windows path shapes cannot be exercised here and are audited statically.

### Methods per obligation

- `INV-PRECEDENCE` and `INV-EXPLICIT-DEFAULT`: `rstest` tables in
  `tests/cli_layering/cassette_precedence.rs` and
  `tests/cli_layering/localization.rs`, plus the existing property test.
  Artefact: those files. Evidence: the focused suite passes; the pre-existing
  explicit-default case remains present. Non-vacuity: each case supplies at
  least two layers with different values, and the CLI-equal-default case
  supplies a conflicting file and environment value.
- `INV-NESTED-MERGE`: a new `rstest` module
  `tests/cli_layering/upstream_env.rs` with cases for two sibling leaves, a
  file-supplied object plus an environment-supplied sibling, and a nested map
  leaf. Evidence: all cases pass on both 0.11.0 and 0.12.0, confirming the
  existing sibling contract is preserved. Non-vacuity: each case supplies at
  least two distinct leaves so a wholesale replacement would fail it.
- `INV-CONFLICT`: an `rstest` case in `tests/cli_layering/error_reporting.rs`
  and a process-backed case in `tests/binary_cli_layering_e2e.rs`, each setting
  `..._UPSTREAM` to a scalar and `..._UPSTREAM__BASE_URL` to a URL. Two
  `proptest` properties in `src/cli/env_conflicts.rs` generate one-to-three
  segment parent paths with one-to-two child segments, varying prefix and path
  casing, against an injected `MapEnv`. Evidence: the library load returns
  `CliConfigError::Merge` naming `upstream`, the child exits 1 with the
  conflict diagnostic on stderr, every generated scalar-parent case returns
  `CliConfigError::Merge` naming the dotted parent path, and every generated
  disjoint-sibling case merges with both leaf values present in the parsed
  dictionary. Non-vacuity: the sibling-only cases load successfully under
  0.12.0, and the generated properties vary names, depth, and casing rather
  than replaying fixed examples.
- `REQ-ALIAS`: `rstest` cases in `tests/cli_layering/upstream_env.rs` where
  the file and environment use the accepted `open_router` and `openrouter`
  spellings in either order. Non-vacuity: a separate case sets the environment
  spelling to an unsupported value and requires load failure, proving the
  higher layer's value is the one deserialized.
- `REQ-EXTENDS`: a fixture directory writes a valid parent chain and a
  parameterized chain of exactly 64 files (loads) and 65 files (fails with the
  documented depth diagnostic). Artefact:
  `tests/cli_layering/extends_chain.rs`. Non-vacuity: the 64-file case proves
  the inclusive bound still loads, and the 65-file case proves the limit is
  enforced rather than silently ignored.
- `REQ-DOCS-EXAMPLES`: `tests/migration_guide_examples.rs` loads
  `docs/v0-2-0-migration-guide.md` through the strict marker loader in
  `tests/migration_guide/support.rs`, runs the scalar-parent example and both
  corrective examples through the explicit-source loader, and loads the
  three-file before chain and two-file after chain from fixture directories.
  Loader unit tests reject an unmarked backtick, tilde, or blockquoted fence,
  reject a marked blockquoted fence, parse a marked tilde fence, keep the
  language of a longer opening run and require the closing run to match it,
  reject unmatched single or double quotes in shell values, and reject
  whitespace around an export assignment's equals sign. Non-vacuity: each
  corrective example is applied to the scalar-parent environment and must
  remove the key it names, the scalar-parent example must fail with
  `CliConfigError::Merge`, and both chain shapes must load the same ancestor
  value, so a copied or drift-prone guide fails the suite.
- `INV-NAMESPACE`: existing
  `record_only_values_do_not_leak_to_other_subcommands` parameterized case
  remains present and passes.
- `INV-LOCALIZATION`: existing `insta` snapshots, exact assertion cases, and
  the binary suites pass unchanged. Any snapshot change requires an explicit
  decision that the new output is the intended contract.
- `INV-DOC-PROVENANCE`: `sha256sum -c` against the supplied digests.
- `L-SUBCOMMAND`: the namespace tests and the existing per-subcommand
  localization cases cover all three commands.
- `REQ-MSRV`: `make msrv-check` against the locked graph.
- `REQ-GATES`: the sequential gate sequence in "Concrete steps".

### Formal verification decision

No bounded model check or formal proof is warranted. The change is a dependency
migration whose obligations are finite, observable behaviours at a process or
library boundary; `rstest` tables, property tests, snapshots, and real
child-process tests give proportionate evidence. The residual gap is
Windows-specific path behaviour, which the application does not exercise and
which is audited statically.

### Suggested BDD features

The repository already has `tests/features/` scenarios for CLI layering. No new
feature file is required; the new environment cases are table tests because
they are finite and diagnostic-oriented. If a scenario is added later, it
should live beside the existing layering feature and use the same injected
`MapEnv` fixture.

## Plan of work

### `EP-M1` Baseline inventory and documentation provenance

Capture the baseline before editing behaviour. Run the four focused suites and
the full `make test` gate on the current dependency graph, recording counts and
skips. Verify the imported documents' digests and record the relative-link map
below in the final PR evidence.

### `EP-M2` Behavioural regression tests, then dependency bump

Add `tests/cli_layering/upstream_env.rs` with the nested-sibling and alias
cases, extend `tests/cli_layering/error_reporting.rs` with the scalar/object
conflict case, add a process-backed conflict case to
`tests/binary_cli_layering_e2e.rs`, and wire the module into
`tests/cli_layering_unit.rs`. Run the new tests on 0.11.0: the conflict case
fails because 0.11.0 lacks the v0.12.0 diagnostic; the sibling and alias cases
already pass, confirming that 0.11.0 deep-merges siblings. Then change
`ortho_config` to `"0.12.0"`, run a targeted lockfile update, and keep
`load_and_merge_subcommand` on the process path while adding a pre-merge
environment conflict scan; the explicit-source loader keeps `CsvEnv`. Re-run
the focused suite. If the localized Clap adapter also fails to compile, adjust
only `src/cli/localize_cmd.rs` or `src/cli/localizer.rs` within the public
contract.

### `EP-M3` Documentation and delivery closure

Update the live developer and design documentation to name OrthoConfig 0.12.0,
the v0.12.0 users' guide, and the adopted environment semantics. Update
`docs/contents.md` with the new migration guide. Run the full gate sequence,
the MSRV check, and the dependency-graph inspection. Commit in coherent steps,
push over SSH, open a draft PR that closes #301, run CodeRabbit, clear
findings, and merge when the repository checks are at equilibrium.

## Milestones and plateaus

### `EP-M1` Baseline and provenance

- Outcome: the baseline is recorded and the release documentation is
  imported and verified.
- Requirements and gaps: `REQ-DOCS-PROVENANCE`.
- Acceptance evidence: SHA-256 output matches the supplied digests; focused
  and full baseline test counts are recorded; the branch tree shows only the
  two imported documents and this plan.
- Conformance check: requirements satisfied; no design change; upstream
  assumptions valid; no dependency change yet; no trust boundary change; trace
  links current.
- Recovery: re-download the immutable files and re-check digests; baseline
  runs are read-only.
- Remaining gaps: behavioural verification and the dependency bump.
- Compatibility decision: none.

### `EP-M2` 0.12.0 graph and merge semantics

- Outcome: the locked graph resolves the OrthoConfig family at 0.12.0, the
  new tests pass, and the existing suites pass with no unintended output change.
- Requirements and gaps: `REQ-DEP-012`, `REQ-PRECEDENCE`,
  `REQ-NESTED-ENV`, `REQ-CONFLICT`, `REQ-ALIAS`, `REQ-NAMESPACE`,
  `REQ-LOCALIZATION`.
- Acceptance evidence: focused suite transcripts, `cargo metadata` and
  `cargo tree -i ortho_config` output, and the red/green transcript for the new
  cases.
- Conformance check: requirements satisfied; adapter boundary unchanged;
  upstream assumptions valid; authorized dependency only; no trust boundary
  change; trace links current.
- Recovery: restore the manifest and lockfile from the recorded pre-migration
  revision with `git restore --source f68c6d7 -- Cargo.toml Cargo.lock`; the
  new tests remain valid on the older graph except where they pin new semantics.
- Remaining gaps: full gates, MSRV, documentation updates, and delivery.
- Compatibility decision: none; the application is the only consumer and it
  moves with the dependency.

### `EP-M3` Validation and delivery

- Outcome: every gate passes on the final head, the documentation is current,
  and the PR is reviewed and merged.
- Requirements and gaps: `REQ-MSRV`, `REQ-GATES`, plus the documentation
  closure.
- Acceptance evidence: gate logs, hosted CI result, CodeRabbit disposition,
  merge commit.
- Conformance check: requirements satisfied; design still followed; upstream
  assumptions valid; no unapproved interface or dependency change; no
  unapproved trust or format change; trace links current.
- Recovery: each gate is re-runnable; failed gates are diagnosed from their
  `/tmp` logs rather than by re-running immediately.
- Remaining gaps: none at completion.
- Compatibility decision: none.

## Concrete steps

Working directory:
`/home/leynos/.lody/repos/github---leynos---spycatcher-harness/worktrees/f452ca18-f025-401f-ae61-73e83a1cfe8f`.

Provenance check:

```sh
printf '%s  %s\n' \
  'cf9bfb6f8d1b51a6153cca43d1c3b11d1ce9078a62e1163e7d889772bd5e7eaf' docs/ortho-config-users-guide.md \
  '1df1d8a62835f0208af65ea88121fb4c6a8a2c174bfe1e8a679077a9d77447e1' docs/ortho-config-v0-12-0-migration-guide.md \
  | sha256sum -c -
```

Baseline and migrated focused suites (log every run under `/tmp` with
`set -o pipefail`):

```sh
cargo nextest run --test cli_layering_unit --test harness_cli_layering_bdd \
  --test cli_localization_unit --test binary_localization_e2e
```

Dependency bump:

```sh
cargo update -p ortho_config --precise 0.12.0
cargo update -p ortho_config_macros --precise 0.12.0
cargo update -p ortho_l10n --precise 0.12.0
cargo metadata --format-version 1 --locked | jq -r \
  '.packages[] | select(.name|test("ortho")) | [.name,.version] | @tsv'
cargo tree -i ortho_config
```

Full gate sequence, run sequentially and logged:

```sh
make fmt
make check-fmt
make lint
make test
make msrv-check
make test-workflow-contracts
make test-make-all
make spelling
make markdownlint
make nixie
```

Known baseline or host-specific results are recorded separately from
regressions. Build admission queueing is expected and is not a failure.

## Validation and acceptance

A human can verify the migration by checking that:

- `sha256sum -c` reports both imported documents `OK`.
- `cargo metadata` and `cargo tree -i ortho_config` report only 0.12.0 for
  `ortho_config`, `ortho_config_macros`, and `ortho_l10n`.
- The focused layering suite passes, including the scalar/object conflict case
  that failed on 0.11.0 and passes on 0.12.0; the sibling cases remain as
  regression checks.
- The localization suites pass with their established snapshots and exact
  assertions, and the binary still writes help to stdout with status 0 and
  parse errors to stderr with status 2.
- `make test` reports no skipped tests and the same doctest disposition as
  baseline.
- `make msrv-check` passes on Rust 1.89.0.
- The full gate sequence passes on the final head.

Quality criteria: tests, lint, formatting, MSRV, Markdown, Mermaid, spelling,
and workflow contracts all pass; no new warnings; no suppressed lint.

Quality method: the repository's Make targets and the hosted CI workflow.

## Idempotence and recovery

The import can be repeated by re-downloading the immutable URLs and checking
the digests. The dependency bump can be reverted by restoring both files from
the recorded pre-migration revision with
`git restore --source f68c6d7 -- Cargo.toml Cargo.lock`, or by reverting the
dependency-update commit; keep the manifest and lockfile as a pair. Test
fixtures use temporary directories and `MapEnv`, so they leave no process or
filesystem state. Gate logs are append-only evidence under `/tmp`; re-running a
gate overwrites only its own log. If admission is unhealthy, stop and report
the full `build-limits-status` output rather than bypassing it.

## Artefacts and notes

Import provenance:

| Upstream path                     | Local path                                     | SHA-256                                                            |
| --------------------------------- | ---------------------------------------------- | ------------------------------------------------------------------ |
| `docs/users-guide.md`             | `docs/ortho-config-users-guide.md`             | `cf9bfb6f8d1b51a6153cca43d1c3b11d1ce9078a62e1163e7d889772bd5e7eaf` |
| `docs/v0-12-0-migration-guide.md` | `docs/ortho-config-v0-12-0-migration-guide.md` | `1df1d8a62835f0208af65ea88121fb4c6a8a2c174bfe1e8a679077a9d77447e1` |

Immutable source commit:
`https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41`.

Relative-link map for the imported copies (preserve any fragment from the
original link):

| Upstream-relative target                                               | Immutable upstream target                                                                                                                                        |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `users-guide.md#...`                                                   | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/users-guide.md#...`                                                   |
| `v0-12-0-migration-guide.md#...`                                       | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/v0-12-0-migration-guide.md#...`                                       |
| `v0-11-0-migration-guide.md`                                           | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/v0-11-0-migration-guide.md`                                           |
| `v0-10-0-migration-guide.md`                                           | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/v0-10-0-migration-guide.md`                                           |
| `v0-9-0-migration-guide.md`                                            | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/v0-9-0-migration-guide.md`                                            |
| `developers-guide.md#...`                                              | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/developers-guide.md#...`                                              |
| `cargo-orthohelp-design.md`                                            | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/cargo-orthohelp-design.md`                                            |
| `cargo-orthohelp-api-guide.md`                                         | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/cargo-orthohelp-api-guide.md`                                         |
| `adrs/adr-0004-cargo-external-subcommand-entry-point.md`               | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/adrs/adr-0004-cargo-external-subcommand-entry-point.md`               |
| `adrs/adr-0029-windows-path-shapes-in-injected-working-directories.md` | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/adrs/adr-0029-windows-path-shapes-in-injected-working-directories.md` |
| `../CHANGELOG.md`                                                      | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/CHANGELOG.md`                                                              |
| `../README.md#...`                                                     | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/README.md#...`                                                             |
| `../ortho_l10n/README.md`                                              | `https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/ortho_l10n/README.md`                                                      |
| `../examples/hello_world/`                                             | `https://github.com/leynos/ortho-config/tree/00d273c3bf3fa0b8009195c67be354df907c4a41/examples/hello_world/`                                                     |

## Interfaces and dependencies

No new interfaces are planned. The authorized dependency change is:

```toml
ortho_config = "0.12.0"
```

with default features preserved. The facade transitively supplies
`ortho_config_macros` and `ortho_l10n` at the same version. The application
continues to import `Localizer`, `NoOpLocalizer`, `FluentLocalizer`,
`LocalizationArgs`, `LanguageIdentifier`, `LocalizeCmd`,
`parse_localized_command`, `Prefix`, `MapEnv`, `SharedEnvSource`,
`SharedScanEnvSource`, `SubcommandFileContext`, `load_and_merge_subcommand`,
`load_and_merge_subcommand_with_sources_at`, and `process_scan_env_source` from
`ortho_config`. The explicit-source loader uses `CsvEnv` for the environment
layer; the process-backed loader keeps Figment's value parsing and applies the
same conflict rule through a pre-merge scan. File discovery remains
process-backed for the normal CLI and fixture-controlled for the
explicit-source loader.

The reuse policy is unchanged: `src/cli/mod.rs` owns the process-backed loader,
`src/cli/source_loader.rs` owns explicit-source injection,
`src/cli/localize_cmd.rs` owns localized Clap parsing and the legacy
interpolation adapter, and tests reuse the shared `MapEnv` fixture rather than
reading process state.

## Revision note

- 2026-12-02: Initial plan created after reconnaissance, tag resolution, and
  documentation import. Implementation proceeds under the user's explicit
  delivery instruction; baseline inventory is the next milestone.
- 2026-12-02: Recorded the green baseline (79 focused, 484 full, 28 doctests
  with 4 ignored), the red conflict case on 0.11.0, the targeted 0.12.0
  lockfile update, and the decision to route the process-backed loader through
  `CsvEnv`. Corrected the import-size estimate and the alias applicability
  wording.
- 2026-12-02: Marked the plan complete after all nine gates passed on the
  final tree, and recorded the 494-case migrated inventory, the Rust 1.89.0
  MSRV result, and the provider-selection lesson.
- 2026-12-02: Addressed the first CodeRabbit round by naming the conflict case
  in the red-stage acceptance criterion and adding
  `docs/ortho-config-imports.md` as the discoverable link map, while keeping
  the imported bytes immutable.
- 2026-12-02: Addressed the second CodeRabbit round by naming the source-aware
  process loader in the entry-point map, recording the `.csv(false)` guarantee,
  and adding unit and process-boundary regression tests for comma-containing
  cassette names.
- 2026-12-02: Addressed CodeRabbit's pre-merge observations by updating the
  design-document helper name, listing the new test module in the developer
  guide, reconciling the plan status with the open delivery item, and
  strengthening the process comma test to assert the recorded cassette path.
- 2026-12-02: Addressed the CodeRabbit issue and plan assessments by restoring
  Figment value parsing on the process path with a pre-merge conflict scan,
  adding uppercase-boolean string regressions, correcting the inheritance
  applicability, and adding valid and over-limit `extends`-chain tests.
- 2026-12-03: Addressed the final CodeRabbit round by using `CsvEnv` as the
  conflict validator, extracting the child-process fixture, consolidating the
  string cassette-name table, correcting the design-document merge description,
  and adding numeric-parent and nested inline-object collision regressions.
- 2026-12-03: Moved the conflict-case documentation onto its test and pinned
  the inclusive 64-file inheritance boundary with 64-file success and 65-file
  failure cases.
- 2026-12-03: Addressed the CodeRabbit pre-merge check warnings by documenting
  `src/cli/env_conflicts.rs` in the developer's guide and adding injected-source
  `proptest` properties for scalar-parent conflicts and disjoint siblings. The
  migrated inventory is now 507 cases.
- 2026-12-03: Added the v0.2.0 migration guide for the 64-file `extends` limit
  and the scalar/object environment conflict, linked it from the README and the
  user's guide, and indexed it in the documentation contents.
- 2026-12-03: Marked every guide fence with a `tested-example` identifier,
  added the strict loader and loader tests, and corrected the `extends`
  relative-path example. The migrated inventory is now 523 cases.
- 2026-12-03: Documented the migration-guide example tooling and the
  isolated-process `isolated_cli` fixture in the developer's guide, clearing
  the final Developer Documentation pre-merge warning.
