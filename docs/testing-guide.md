# Testing guide

This guide records test dependency rationale and test layout conventions for
the Spycatcher harness.

## Dev-dependencies

- `insta` pins human-readable diagnostics and cassette JSON snapshots. Review
  snapshot updates with `cargo insta review`.
- `tracing-test` captures tracing events in unit tests, including checks that
  request logs use paths rather than full URIs containing query secrets.
- `proptest` covers invariants in modules such as `cassette::diff`, including
  deterministic output, empty self-diffs, and key-order independence.
- `fluent-syntax` parses the shipped Fluent catalogues in
  `tests/locale_catalogues/shape.rs`, keeping the catalogue contract checks
  independent of the localization loaders under test.
- `rstest` provides parameterized test cases and fixtures.
- `rstest-bdd` connects Gherkin feature files to Rust step definitions.
- `uuid` creates unique cassette names for parallel integration tests.
- `tempfile` provides self-cleaning cassette directories for tests that still
  exercise filesystem-backed record services.
- `googletest` supplies matchers (`elements_are!`, `contains_substring`,
  `matches_pattern!`) where they say more than an equality assertion; matching
  on `ReplayBody` variants with `matches_pattern!` keeps a wrong variant's
  payload out of the failure message.
- `pretty_assertions` diffs escaped transcript strings, so a line-ending
  regression shows `\r\n` against `\n` instead of two opaque byte slices.
- `eventsource-stream` 0.2.3 is the SSE decoder behind `async-openai` and
  `reqwest-eventsource`, so it stands in for the Rust client stack in the
  representative-client compatibility suite. It is a dev-dependency only.
- `rustix` (with the `process` feature) puts the OpenAI Python SDK child in
  its own process group and signals that group at the deadline in
  `tests/sse_python_client/child_process.rs`. `unsafe` is forbidden, so the
  safe wrapper is used rather than `libc`; the crate is already in the lockfile
  through `cap-std`. It is a dev-dependency only.
- `trybuild` pins the compile-time grammar of `verified_kernel_function!`
  through `tests/sse_frames_macro_ui.rs` and its compile-pass and compile-fail
  fixtures. The fixtures include the real macro source through `#[path]`, so
  the crate-private macro is tested without widening the public API; the Verus
  arm remains covered by the pinned Verus driver. It is a dev-dependency only.

Do not replace temporary cassette fixtures with fixed paths. A future in-memory
cassette store can remove the temporary filesystem dependency once
`RecordService` accepts cassette reader/appender traits generically.

## Test structure

Unit tests live beside production code under `#[cfg(test)]` modules. Use an
inline `mod tests` block for small suites and sibling `*_tests.rs` files when a
module needs richer helpers. Large suites may split into directories such as
`src/cassette/matching_tests/`.

Integration tests live in `tests/` and follow rstest-bdd conventions:

```plaintext
tests/
  features/                      Gherkin .feature files
  replay_matching_modes/         Step definitions and world
  replay_matching_modes_bdd.rs   Entrypoint wiring features to steps
  support/                       Shared BDD fixtures and utilities
```

Each BDD suite has a `.feature` file in `tests/features/`, a `*_bdd.rs`
entrypoint, and optional suite-local step, world, fixture, and helper modules.

### Frame kernel evidence

`src/sse_frames.rs` carries the strongest evidence in the repository, in layers:

- `src/sse_frames_tests.rs` — named `rstest` cases pin each line-ending class
  and malformed shape, and an exhaustive loop enumerates every string of length
  0 to 10 over `{CR, LF, 'a'}` (88,573 inputs) and requires the kernel, the
  definitional oracle, and the sequential oracle to agree exactly. A dispatch
  decision depends only on the bytes around the cursor, so this covers every
  local pattern.
- `src/sse_frames_oracles.rs` — `local_oracle` transcribes the model's
  definitions; `sequential_oracle` transcribes the WHATWG line-by-line
  procedure without consulting `eol_start`. Sharing no code with each other or
  the kernel means a specification error must fool all three. `frame_violation`
  names the first broken postcondition, and the mutant kernels in the tests
  must make it return the expected name, so the oracle comparison is known to
  reject a wrong implementation.
- `src/sse_frames_properties.rs` — properties over arbitrary bytes (frames
  concatenate to the input, postconditions hold, oracles agree, byte-class
  invariance, frame count bounded by terminator count) and a refinement
  property over structured transcripts: every frame parses on its own, the
  per-frame events concatenate to the whole transcript's events, and one parser
  fed frame by frame releases each event on the frame that produced it, or
  exactly one feed later for a frame ending in a lone CR. The CR style
  generates a lone-CR blank line at every non-final event end, so that deferred
  dispatch occurs by construction rather than by chance.
- `src/sse_frames_transcript.rs` — the structured-transcript generator the
  refinement property consumes: one terminator style (LF, CRLF, CR, or mixed),
  at least two events, and the rules that keep every generated transcript
  parseable, so a failure names a transcript shape rather than a random blob.
- `tests/sse_frames_macro_ui.rs` — `trybuild` compile-pass and compile-fail
  fixtures for `verified_kernel_function!`. They load the macro source by
  `#[path]` so the plain Cargo arm's accepted grammar and rejected attribute
  and loop shapes are pinned without exporting the macro. The ghost arm is
  covered by `make verus`.
- `verus/lib.rs` — the intended deductive proof for all lengths, plus
  `verus/sse_frames_witnesses.rs`. The scaffold compiles under Verus and
  `make verus` reports `3 verified, 7 errors`; the failures are the witnesses'
  assertions and the kernel's postconditions, loop invariant, index bound and
  arithmetic checks. So `make verus` is a developer tool and not a gate.
  `make verus-mutation` refuses to run its mutants while that baseline fails.
  The Verus targets use `uv` and `rust-prover-tools`, which requires Python
  3.14; the mutation gate and its script suite run under Python 3.13 with
  `cyclopts` and `plumbum`, invoked as
  `python -m unittest discover -s scripts/tests`.

### Representative streaming clients

`tests/fixtures/sse_transcripts/*.sse` are byte-exact transcripts, marked
`-text` in `.gitattributes` so Git never normalizes a carriage return. The
`README.md` beside them says what each pins. `tests/sse_client_compat.rs` runs
each fixture through a record-then-replay round trip and checks three things
per fixture: transparency (the client's view of raw replay equals its view of
the recorded upstream), content (the expected payloads arrive), and contrast (a
documented difference between the modes is observed).
`tests/raw_transcript_wire_framing.rs` speaks HTTP/1.1 over a `TcpStream`,
decodes the chunked body itself, and compares chunk payloads with frames
written out by hand.

The OpenAI Python SDK check is `tests/sse_python_client.rs`, ignored by
`make test` because it needs `uv` and network access on first run. Run it with
`make test-sse-clients`; CI does so separately from the main suite.

`tests/sse_clients/openai_python_stream.py` reports the SDK's view as JSON. Its
`chunks` field lists the `delta.content` strings and its `done` field records
whether the `[DONE]` sentinel reached the SSE boundary. The two are observed
separately, because the SDK stops on the sentinel and also ends iteration
normally at HTTP EOF, so completing the loop would otherwise be mistaken for
receiving `[DONE]`. The script therefore reads the event stream through a thin
wrapper around the SDK's own decoder; the pin is `openai==3.71.0`. The
`content_without_done` and `done_without_content` fixtures exist so each half
is exercised alone, and the Rust oracle compares `done` as well as `chunks`.

## Running tests

Use Makefile targets for local gates:

```sh
make test       # nextest + doctests
make lint       # cargo doc + clippy + whitaker
make check-fmt  # formatting check
make fmt        # apply Rust and Markdown formatting
```

See `AGENTS.md` for the full command expansions and commit gating requirements.
