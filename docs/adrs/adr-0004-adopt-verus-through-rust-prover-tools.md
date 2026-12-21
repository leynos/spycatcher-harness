# Architectural decision record (ADR) 0004: Adopt Verus through rust-prover-tools

## Status

Accepted on 2026-12-15: obtain Verus from the estate `rust-prover-tools`
toolchain, pinned once in the `Makefile`, and run proofs in a dedicated
workflow outside the standard commit gates.

## Date

2026-12-15

## Context and problem statement

Roadmap item `2.1.3` plans a byte-faithful server-sent events (SSE) replay mode
whose frame kernel is a small, stable, pure function over arbitrarily long
input. `proptest` samples that domain and Kani explores it within a bound, but
neither establishes a property for every frame length. A deductive proof does,
and Verus is the estate tool for that rung.

The repository had no prover tooling at all, so the proof work had nothing to
run against. Two questions had to be settled before that work could start:

1. Where Verus comes from, and how its revision is pinned, so that a proof run
   in this repository matches the same run in `ddlint`, `netsuke` and
   `wireframe`.
2. Whether proof runs belong in `make all`, `make test`, and `make lint`, or
   somewhere else.

Verus is not a Cargo dependency. It is a compiler fork plus a bundled
satisfiability modulo theories (SMT) solver, distributed as a per-target
archive, and it compiles its own files rather than inserting itself into a
`cargo` invocation. Concordat's `rust-prover-tooling` rule (PT-001) requires
every repository in the estate to name one shared `rust-prover-tools` revision
and to take Verus through it.

## Decision drivers

- An unbounded property is required for the `2.1.3` kernel, which rules out
  verification approaches bounded by input size.
- PT-001 requires a single estate-wide `rust-prover-tools` revision, so a
  locally invented installer is a policy violation even if it works.
- Commit gates must stay deterministic and offline-ish: they already download
  nothing beyond the Cargo registry, and a gate that fetches a compiler fork
  and an SMT solver would make every commit depend on a third-party release
  host.
- A proof that no job runs is a comment, so the prover needs a real caller in
  continuous integration.

## Decision

- `PROVER_TOOLS_SOURCE` in the `Makefile` names `rust-prover-tools` at the
  estate revision, and it is the only such revision the repository names.
  `install-verus` and `verus` are thin targets over its `prover-tools` CLI,
  invoked through `uv tool run`, so the repository carries no installer script
  and no `prover-tools` requirement on `PATH`.
- The Verus release and its archive digest are pinned under `tools/verus/`,
  where the shared `install-prover-tools` action reads them. They move
  together, and only after the existing proofs verify under the new release.
- `make verus` stays outside `make all`, `make test`, and `make lint`. The
  `Proofs` workflow is its automated caller: it installs Verus and Z3 through
  the shared action and runs the proof on `verus/`, `tools/verus/`, the
  `Makefile`, or the workflow itself, weekly, and on demand.
- The smoke proof under `verus/smoke/` establishes only that the wiring
  works. It deliberately proves nothing about this repository's code, so a
  failure points at the toolchain — the installation, the invocation, the
  pinned release, or the solver — rather than at a repository proof. It is a
  diagnostic signal, not a conclusive localization.

## Consequences

- `make verus` targets Linux x86-64, because the pins name only the
  `x86-linux` Verus archive. Another host or architecture has no verified
  archive to install, and supporting one means adding target selection and
  matching checksums upstream in `rust-prover-tools`, not here.
- Proof runs are not part of the commit gate, so a contributor who never
  touches `verus/` neither downloads a compiler fork nor waits for an SMT
  solver. The cost is that a broken proof does not block an unrelated merge.
- The path filters in `proofs.yml` are the contract that keeps a proof honest:
  when the SSE frame kernel's proof lands, the kernel's source path must join
  each filter, or a change to the verified code will not re-run its proof.
- The pins are audited by concordat's `rust-prover-tooling` rule, and the
  repository also runs a wiring contract test, `tests/verus_wiring.rs`, through
  `make test`. That test asserts the behaviour the audit describes — that the
  proof runs and re-runs — rather than the pinned literals, so bumping a pin or
  reformatting the files still leaves it passing.
- `tools/verus/SHA256SUMS` records a digest the Verus release does not publish.
  It was computed from a fresh download and equals the digest `ddlint` and
  `netsuke` hold for the same archive; refreshing a pin means downloading the
  asset again and re-checking, never copying a digest forward.
- The deferred `verus-selftest` and `verus-mutation` targets, the
  `cfg(verus_keep_ghost)` lint declaration, and the proof of the SSE frame
  kernel itself belong to the `2.1.3` work, which carries its own plan. This
  record covers only the toolchain decision that work depends on.
- The trusted boundary is wider than Verus and its bundled Z3: it includes the
  verifier's translation step and its `vstd` library, the Rust toolchain Verus
  selects, and the `rust-prover-tools` and shared-action code that download,
  checksum, and invoke them. A proof run establishes its obligations relative
  to that boundary, and continuous integration supplies a separately installed
  Z3 through `VERUS_Z3_PATH` rather than the bundled one.
- The one-off negative control taken when the pin was imported is not a
  recurring check, so nothing currently detects a verifier that stopped
  rejecting false claims. `verus-selftest` is the intended guard, and it is
  deferred with the same `2.1.3` work.
- This record decides only how the repository obtains and invokes the prover.
  When the SSE frame kernel's proof lands, the `2.1.3` work amends this record
  rather than allocating a new number, because the open question there is
  whether a failing proof blocks a merge, which presupposes this toolchain
  decision. The plan in #260 already anticipates an ADR on that point and
  currently expects the proof to run on every pull request without a path
  filter; this import's filters are a tooling-import choice, and the kernel's
  proof must satisfy that expectation or record why it does not.
