# Architectural decision record (ADR) 0004: Select stream replay mode and event-aligned raw frames

## Status

Accepted on 2026-12-16.

## Date

2026-12-16

## Context and problem statement

Roadmap tasks `2.1.1` and `2.1.2` made the recorder persist every streamed
interaction twice: as parsed `StreamEvent` values and as the exact upstream
bytes in `raw_transcript`. Replay used only the parsed events, re-serializing
them into one canonical form. That form always ends lines with a line feed,
always writes `data:` followed by one space, and drops fields the parser ignores
(`event:`, `id:`, `retry:`). It was documented as deliberately "not
byte-faithful", with byte-faithful replay deferred to roadmap task `2.1.3`.

The canonical form is the right default: it is stable, readable, and immune to
upstream quirks. Some consumers, however, need the exact wire bytes. A client
that keys behaviour on an `event:` name, a proxy that asserts on framing, or a
regression suite that must reproduce a provider's precise output cannot use a
canonical rendering. Those users also need a way to say so, and no replay
option was reachable from the command line, the environment, or the
configuration file: `match_mode` and the `replay` settings were library-only.

Raw replay raises its own questions. The recorder appends upstream chunks into
one buffer and never persists chunk boundaries, and TCP does not preserve them
anyway, so "the recorded chunking" does not exist to replay. What can be
preserved is the property a conformant client depends on: that each unit the
harness emits ends where the client dispatches an event.

## Decision

- Add a `stream_mode` setting with two values, `parsed_events` (the default,
  byte-identical to the previous behaviour) and `raw_transcript`. Spell it
  `snake_case` in files, the environment, and the command line, matching the
  cassette field and the repository's other enums, and mark the enum
  `#[non_exhaustive]` so a later `auto` value is not a breaking change.
- Make it reachable from all four layers: `HarnessConfig.replay.stream_mode` in
  the library, `[cmds.replay] stream_mode` in a configuration file,
  `SPYCATCHER_HARNESS_CMDS_REPLAY_STREAM_MODE` in the environment, and
  `--stream-mode` on the command line. Precedence is command line over
  environment over file over default. The command-line flag carries no clap
  default, because a default would make the command-line layer always win.
- In raw mode, replay the recorded bytes verbatim. Apply no line-ending
  normalization, strip no comments, add no synthetic terminator, handle no BOM,
  and never consult the parsed events. `StreamCanonicalPolicy` is a matching
  concern and does not apply to emitted bytes.
- Write the bytes as event-aligned frames: one HTTP body chunk per SSE dispatch
  boundary, computed by a pure kernel over the recorded bytes. Frame ends are
  computed after the engine's mutex is released, so no scanning happens under
  the lock, and the bytes are converted to `Bytes` once and sliced without
  copying.
- Always stream raw-mode responses, never using the 64 KiB eager path. Record
  delivery as a new `raw_framed` label, and pass the recorded event count to
  the existing histogram so its meaning does not change.
- Refuse a raw-mode interaction that has recorded events but an empty
  `raw_transcript` with HTTP `501` and error kind `unsupported_stream`, decided
  during the peek so the interaction is not consumed. Only a hand-authored
  cassette can reach it, because record mode always persists the bytes it
  parsed. An empty transcript with no events replays an empty body.
- At start-up in raw mode, parse each stream interaction's transcript once and
  warn, at most ten times plus a summary, when it disagrees with the recorded
  events. Never reject the cassette; a suite that never reaches the interaction
  must still start.
- Test the kernel with exhaustive small-scope enumeration over two independent
  oracles, property tests, and permanent negative controls. A Verus proof of
  its postconditions for all lengths is a deferred milestone, not a merge gate
  (see ADR 0005).
- Validate representative clients: `eventsource-stream` 0.2.3 (the decoder
  behind `async-openai` and `reqwest-eventsource`) in `make test`, and the
  official OpenAI Python SDK through a record-then-replay round trip run by
  `make test-sse-clients`. Also assert the raw HTTP chunk framing over a
  `TcpStream`.

## Options considered

| Option                                                  | Why it was rejected                                                                                                                                                                  |
| ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Make raw mode the default                               | Silently changes output for every existing suite, and breaks hand-authored cassettes whose transcript is empty.                                                                      |
| One eager body for raw mode                             | Keeps the bytes but discards every boundary, removing the timing hook task `3.1.1` needs and giving naive clients no alignment.                                                      |
| Re-derive chunk boundaries from parsed events           | The parsed representation is lossy in order as well as framing: a comment is emitted as soon as its line is read, so `data: a\n: c\ndata: b\n\n` becomes `[Comment c, Data "a\nb"]`. |
| Fail to start when a transcript is inconsistent         | Blocks a suite that never reaches the interaction, and duplicates the verification policy that task `2.2.1` owns.                                                                    |
| Fall back to parsed events when the transcript is empty | Hides the gap, and reintroduces the silent difference raw mode exists to remove.                                                                                                     |
| Record upstream chunk boundaries                        | They were never persisted, TCP does not preserve them, and the schema must not change for this task.                                                                                 |
| Compare a client only with itself                       | Hides a replay that changed the bytes in a way the client also tolerates; hence the separate transparency, content, and contrast obligations.                                        |
| Assert frame alignment on client read boundaries        | hyper may merge or split chunks when reading, so client-observed boundaries are not deterministic; the wire-level test owns this assertion instead.                                  |

## Consequences

- Existing users see no change: `parsed_events` remains the default and its
  output is byte-identical. The public additions are a new enum and a new field
  on an existing configuration struct; the crate is pre-1.0 and every
  in-repository `HarnessConfig` literal already uses
  `..HarnessConfig::default()`.
- The cassette schema does not change. `format_version` stays `1` and
  `RecordedStream` keeps its fields.
- Raw mode reproduces upstream quirks faithfully, including ones that break
  some clients. A final event terminated only by a lone carriage return cannot
  be recognized as complete by a streaming parser until the next byte arrives,
  and at end of stream some parsers drop it; `eventsource-stream` 0.2.3 does
  exactly that. This is the point of the mode, and the users' guide says so.
- `raw_transcript` is authoritative in raw mode, so editing `events` has no
  effect there. The start-up warning is the mitigation, and the users' guide
  states it. Redacting `raw_transcript` itself is required by roadmap task
  `2.2.1`, whose success criteria now cover both representations.
- Cassette size becomes load-bearing for raw-mode users. `raw_transcript` is
  pretty-printed as a JSON integer array, about twenty bytes on disk per
  transcript byte, and replay start-up reads the cassette unbuffered and twice.
  This already existed, but raw mode makes users depend on the field. The
  measurement below fires the recorded load-time trigger, so the schema change
  is now owed rather than hypothetical.
- Raw-mode responses are always chunked. A user who relied on
  `content-length` for a small stream will not find it, and the users' guide
  says so.

## Deferred work and triggers

- Introduce a cassette `format_version` `2` (for example base64, or a sidecar
  `.sse` file) when either a representative cassette exceeds roughly 50 MiB on
  disk, or `start_harness` takes longer than two seconds to load one. Record
  the measurement that fires the trigger in the design document.

  `EP-M0` question 5 measured one representative cassette: a transcript of
  1,048,630 bytes (one mebibyte of `data:` frames) serialized to 20,905,733
  bytes, a ratio of 19.94 bytes on disk per transcript byte. Three replays in
  raw mode through `start_harness` took 35.1 s, 33.8 s, and 33.7 s in the test
  profile, and 31.0 s, 30.8 s, and 30.9 s in the release profile, on an
  otherwise busy six-core host. The near-identical figures show the cost is I/O
  rather than code generation: start-up reads the cassette through
  `serde_json::from_reader` over an unbuffered capability file, which reads a
  byte at a time, and it does so twice. Buffered reading is already a recorded
  follow-up below. The size is below 50 MiB, but the load time is more than
  fifteen times the two-second bound, so **the load-time half of this trigger
  has fired**. The design document records the measurement and the resulting
  follow-up. The size half has not fired at one mebibyte, and the ratio
  predicts it at about 2.5 MiB of transcript, so a 50 MiB bound on a
  multi-mebibyte transcript would fire both.
- Buffer cassette reads, and read the cassette once rather than twice at
  start-up. Neither is required by this task.
- Record upstream chunk boundaries, natural to revisit with the schema change
  task `4.2.1` is likely to need for `event:` names.
- Make the binary long-running. `spycatcher-harness replay` starts the harness
  and immediately shuts it down today, so no subprocess test can send it a
  request; this task's subprocess tests check configuration wiring only.

## Proof obligations that shaped the kernel API

The kernel is a small pure loop over arbitrary bytes whose postconditions must
hold for transcripts of any length, and a wrong boundary silently changes every
client's view of a stream. A Verus proof of those postconditions is planned but
not yet discharged; the executable tests carry the kernel meanwhile. The API is
shaped for that plan regardless: it takes only `&[u8]` and returns
`Vec<usize>`, with no I/O, no allocator policy, no framework types, and nothing
the Verus subset cannot include. It indexes the slice directly under an
item-scoped `#[expect(clippy::indexing_slicing, reason = "...")]` whose reason
names the intended proof, because the `get`-and-`match` rewrite Clippy prefers
produces control flow the verifier handles poorly. The frame ends, not the
frames, are returned so the specification talks about integer positions and the
adapter owns slicing.

## References

- [ADR 0005](adr-0005-adopt-verus-for-the-sse-frame-kernel.md) records the
  Verus adoption for this kernel.
- Roadmap task `2.1.3` in [the roadmap](../roadmap.md).
- "Streaming capture and replay" and "Known risks and limitations" in
  [the design document](../spycatcher-harness-design.md#streaming-capture-and-replay).
