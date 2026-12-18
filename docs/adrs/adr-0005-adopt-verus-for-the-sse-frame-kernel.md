# Architectural decision record (ADR) 0005: Adopt Verus for the SSE frame kernel

## Status

Proposed, not accepted. The decision to prove the kernel stands, but the proof
does not yet verify, so this ADR is not in force and none of its gates are
armed. Roadmap task `2.1.3` applies its own documented fallback: `EP-M4` is
deferred and the exhaustive, property, and negative-control evidence of `EP-M1`
carries the kernel on its own.

What exists today: the `#[path]` bridge compiles the production kernel under
Verus with its ghost code confined to the macro expansion, the pinned tooling
resolves, and the specification, witnesses and loop invariants are in the tree.
`make verus` reaches the verifier and reports `3 verified, 7 errors`. The
failures include the witnesses' four assertions, the kernel's `frames_ordered`
and `frames_sound` postconditions, the loop invariant at the end of the body,
the slice index bound, and arithmetic-overflow checks. No postcondition is
discharged at this head.

Scratch-only work, never committed and now lost: a throwaway sandbox once had
the bridging lemmas verifying — `eol_end` iff a terminator's own end, the CRLF
interior dispatching nothing, a non-empty line's terminator not dispatching, a
non-terminator advance creating no dispatch end, push preservation,
monotonicity, and gap freedom for an interior frame. None of it is part of the
published scaffold, and it is not evidence about it. The open obligation is the
loop invariant and the post-loop derivation of the four postconditions.
`make verus`, `make verus-selftest`, and `make verus-mutation` are developer
tools only: they are absent from `make all`, `make test`, and `make lint`, and
no CI workflow runs them, so an incomplete proof blocks no merge. Revisit when
the proof completes, at which point this ADR moves to Accepted and its gates
arm. Until then `make verus-mutation` aborts at its baseline guard, naming the
incomplete proof rather than pretending the mutants were rejected.

> This ADR is unrelated to concordat's ADR-0004. The "Amended by ADR-0004"
> banner on [ADR 0002](adr-0002-adopt-the-rust-build-standard.md) refers to
> that external document, which records the Cranelift review date.

## Date

2026-12-16

## Context and problem statement

[ADR 0004](adr-0004-select-stream-replay-mode-and-event-aligned-raw-frames.md)
introduces a pure kernel that decides where a recorded Server-Sent Events
transcript may be split for replay. Its contract is that the offsets it returns
are strictly increasing, stay within the transcript, cover every dispatch point
exactly once, and end at the transcript length.

The kernel has no preconditions: every byte sequence is admissible, including
invalid UTF-8, transcripts whose final event is incomplete, and pathological
inputs such as a megabyte of line feeds. A defect in it would not raise an
error at the point of failure; it would change every client's view of every
replayed stream, and the symptom would appear in some downstream suite rather
than here.

The repository already runs exhaustive small-scope enumeration, two independent
oracles, and property tests over the kernel. Those cover every local pattern,
because a dispatch decision depends only on the bytes around the cursor, and
they sample arbitrary long inputs. Neither can exclude a length-dependent
scanner bug: a counter that works for every short input and overflows or
desynchronizes at some larger length is invisible to both.

## Decision (proposed)

- Adopt Verus for this kernel only, and prove its four postconditions for every
  input length.
- Prove the production function itself. `verus/lib.rs` includes
  `src/sse_frames.rs` with `#[path]`, mediated by a trimmed dual-expansion
  macro in `src/sse_frames_macros.rs`. A parallel reimplementation would be
  free to drift, and a proof about a model that is not the shipped code proves
  nothing about the shipped code.
- State the postconditions in gap form (ordered, terminated, sound, gap-free),
  each as a named `spec fn`, and derive completeness and uniqueness as separate
  lemmas. Gap form is cheaper for the solver, and named predicates make a
  mutation failure attributable.
- Keep the proof free of trust: no `requires`, no `assume`, `admit`,
  `#[verifier::external_body]`, `assume_specification`, or `VERUS_FLAGS` that
  skip modules, and no `cfg(not(verus_keep_ghost))` code inside the kernel
  body. The kernel's own postcondition is the only thing proved, from no
  premises.
- Once the proof verifies, gate on three things, each run on every pull request
  without a path filter: `make verus` proves the kernel; `make verus-selftest`
  requires Verus to reject a deliberately false proof, so a broken verifier
  cannot pass; and `make verus-mutation` requires three textual mutants — drop
  the CRLF look-ahead, dispatch only after line feeds, and drop the final push
  — each to fail with its own predicate named. A gate that only checked for "no
  errors" would accept a compile failure.
- Pin the Verus release in `tools/verus/VERSION` with its archive digest in
  `tools/verus/SHA256SUMS`, and the runner in `tools/rust-prover-tools/REF`.
  Install through the pinned `rust-prover-tools`, never by ad-hoc download.
  `tests/verus_tooling_contract.rs` holds the pins well formed.
- Once the proof verifies, a failing proof blocks merge. The workflow runs on
  every pull request with a fifteen-minute timeout, caches `.verus` by the pin,
  and cancels superseded pull-request runs.
- Keep `make verus` out of `make all`, `make test`, and `make lint`. The proof
  needs a separate toolchain and solver; once it verifies it becomes mandatory
  for merge, but it stays outside the fast local loop.

## What is and is not proved

Intended, in `verus/lib.rs` with `verus/sse_frames_spec.rs`: `frames_ordered`,
`frames_terminated`, `frames_sound`, `frames_gap_free` for every input; and, as
lemmas, that every dispatch point is a frame end (completeness) and that the
four postconditions determine the frame ends uniquely (uniqueness). None of
these is discharged at this head. `verus/sse_frames_witnesses.rs` is intended
to show the specification is not vacuous once the proof completes.

Also not proved, and tested instead:

- The adapter's slicing of `Bytes` by the returned offsets.
- The mapping from configuration layers to the mode, and every other replay
  behaviour: mode selection, header handling, the `501` rule, the start-up
  consistency check, and the Axum body. These are finite control flow or
  third-party plumbing, where named tests give complete coverage and a proof
  would only restate the code.
- The refinement to `SseParser`: that feeding each frame to a fresh parser
  yields the same events as feeding the whole transcript. It stays a property
  test because `SseParser` uses `String`, `serde_json`, and `Result` plumbing
  outside the Verus subset; modelling it would create a second parser to keep
  in step.

## Deviation from the on-ramp advice

The `verus` skill's on-ramp places a prover last, after cheaper tools have
found the specification. This repository had no prover, and this is its first
proof; the cheapest evidence was written first and runs in `make test` on every
change. The deviation is that the proof is adopted at the same time as the
kernel rather than after a period of testing alone, because the kernel is
small, pure, and stable, and because the gate must exist before task `3.1.1`
edits the kernel by adding timing between frames. Running the workflow on every
pull request also serves as the check that the `#[path]` include still resolves.

## Consequences

- The kernel's shape is constrained by what Verus accepts. It indexes the slice
  directly, which requires the item-scoped
  `#[expect(clippy::indexing_slicing, reason = "…")]` the macro carries through
  both expansions.
- A change to the kernel must keep the proof passing, which means a contributor
  needs the pinned Verus locally (`make verus-install`) or must wait for CI.
- The proof is the last implementation milestone in the plan that introduced
  it, and delivery of the roadmap criteria does not depend on it: if the bridge
  had proved infeasible, the exhaustive and property evidence would stand on
  its own. That ordering is a fallback, not an expectation; the milestone is
  retained.

## References

- [ADR 0004](adr-0004-select-stream-replay-mode-and-event-aligned-raw-frames.md)
  introduces the kernel this ADR proves.
- `verus/lib.rs`, `verus/sse_frames_spec.rs`, `verus/sse_frames_witnesses.rs`,
  and `verus/smoke.rs`.
- `scripts/verus_frame_mutation.py` and `tests/verus_tooling_contract.rs`.
- A CI workflow for the proof, once it verifies.
