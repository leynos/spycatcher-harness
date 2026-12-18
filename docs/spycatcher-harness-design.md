# Spycatcher harness design

## Document status and authority

- **Status:** Living design describing current behaviour and intended evolution.
- **Scope:** Architecture for recording, replaying, and validating LLM API
  interactions in the Spycatcher harness.
- **Audience:** Maintainers and integrators.
- **Decision authority:**
  [ADR 0001](adrs/adr-0001-add-a-diagnostic-switch-for-cli-localization.md)
  governs the diagnostic switch for CLI localization.

## Context and problem statement

End-to-end (E2E) tests that exercise agent flows against real Large Language
Model (LLM) APIs routinely fail repeatability requirements. Even with
“deterministic” settings, upstream providers can vary outputs due to routing,
capacity, and implementation detail. OpenRouter explicitly supports
model/provider normalization and fallbacks, and supports streaming over
Server-Sent Events (SSE), including comment payloads and mid-stream error
signalling.[^1][^2][^3]

The required capability is a harness that captures a complete agent↔LLM session
once (recording against OpenRouter, free or paid models), then replays it as
part of a regression suite with strong repeatability guarantees and failure
diagnostics. The harness must:

- Expose an OpenAI Chat Completions-compatible HTTP endpoint first
  (`/v1/chat/completions` semantics).[^4]
- Extend to OpenAI Responses, Anthropic-compatible Messages streaming, and
  DeepSeek-compatible APIs over time.[^5][^6][^7]
- Provide a Rust library API and a CLI.
- Load configuration via OrthoConfig’s layered precedence model (CLI > env >
  config files > defaults), including subcommand configuration merging.[^8][^9]
  [^10]
- Integrate with VidaiMock for replay realism where it improves test coverage
  (latency/time-to-first-token (TTFT)/jitter, chaos primitives), while keeping
  an early shippable vertical slice that does not depend on undocumented
  VidaiMock fixture formats. VidaiMock advertises OpenAI- and
  Anthropic-compatible endpoints, streaming simulation, and chaos injection via
  headers, and that it runs fully offline/stateless.[^11]

WireMock (or equivalent) can record/play back HTTP interactions by proxying and
producing stub mappings, but the harness should only rely on this class of tool
if VidaiMock or the harness itself cannot provide recording that is fit for LLM
SSE and multi-protocol evolution.[^12][^13]

## Goals and non-goals

### Goals

- Capture and replay LLM API interactions with deterministic matching and
  diagnostics.
- Support streaming capture and replay for OpenRouter/OpenAI-style SSE
  (including comment payloads), because agents frequently stream partial
  output. OpenRouter documents SSE streaming and its comment payloads.[^2][^1]
- Provide two operational modes:
  - **Record**: proxy upstream (OpenRouter) and persist a “cassette”.
  - **Replay**: serve deterministic responses from the cassette, without
    external network.
- Make configuration auditable and reproducible using OrthoConfig:
  - Use `OrthoConfig::load()` precedence rules.
  - Use subcommand config merges for `record`, `replay`, `export`, `verify`.
    [^8][^9]
- Enable progressive enhancement:
  - Initial endpoint: OpenAI Chat Completions-compatible.
  - Later: OpenAI Responses streaming events, Anthropic Messages
    (`/v1/messages`) streaming, and DeepSeek (OpenAI-compatible).
    [^5][^6][^7]
- Provide a stable on-disk format for recorded sessions with explicit
  versioning and forward-compatibility.
- Ensure the library and binary remain localizable:
  - Library messages render from application-injected Fluent language loaders.
  - Binary command help and parse errors localize via OrthoConfig localizer
    integration.

### Non-goals

- Attempt to “make the model deterministic” during recording (temperature
  forcing, seed injection) across all vendors. The harness captures reality and
  replays it.
- Mock external tool/service calls beyond the LLM API boundary. Those belong to
  separate fixtures/mocks.
- Require VidaiMock internals/fixture schemas in the first deployable slice;
  VidaiMock integration should be additive.

## Architecture overview

The harness is an HTTP server plus a cassette store, with a protocol adapter
layer. In record mode it now binds a real local listener, proxies
`POST /v1/chat/completions` to the configured OpenRouter-style OpenAI-
compatible API base, and records the full request/response exchange. OpenRouter
documents its OpenAI-like request/response schema and that streaming is SSE
with occasional comment payloads.[^1][^2]

Replay-mode HTTP serving for `POST /v1/chat/completions` interactions is native
in the harness. Replay starts a local server, loads the configured cassette
read-only, matches inbound requests, and serves recorded non-stream body bytes
or canonical SSE reconstructed from recorded stream events without constructing
an upstream client. Raw-transcript replay mode emits the recorded bytes
verbatim in event-aligned frames (see "Streaming capture and replay"). Verify
mode remains a later slice. VidaiMock can be used as an optional replay backend
to simulate time-to-first-token (TTFT), jitter, and chaos failure modes that it
explicitly advertises.[^11] Comment frames are preserved and re-emitted in
replay output, but they do not participate in canonical stream matching;
comment-only differences do not cause a stream transcript mismatch. During
replay, embedded newlines in comment and data payloads are serialized as one
SSE field line per payload line.

A short diagram description follows. The diagram shows the record/replay data
flow and the adapter boundary.

```mermaid
flowchart LR
  Agent[Agent / system under test] -->|HTTP: OpenAI-compatible| Harness

  subgraph Harness[Spycatcher harness]
    Router[Protocol router]
    Adapter["Protocol adapter<br/>OpenAI chat, later Responses Anthropic DeepSeek"]
    Store["Cassette store<br/>versioned, immutable"]
    Upstream["Upstream client<br/>OpenRouter in record mode"]
    Router --> Adapter
    Adapter --> Store
    Adapter --> Upstream
  end

  Harness -->|HTTP record mode only| OpenRouter[OpenRouter upstream]

  subgraph ReplayBackends[Replay backends]
    Native["Native replay engine<br/>bytes and SSE"]
    VidaiMockBackend["Optional VidaiMock backend<br/>physics and chaos"]
  end

  Adapter --> Native
  Adapter --> VidaiMockBackend
```

_Figure 1: Architecture flow showing request routing, protocol adaptation, and
record/replay backend selection in the Spycatcher harness._

Key architectural points:

- **Protocol router** mounts HTTP routes for supported APIs:
  - Initial: `POST /v1/chat/completions` (OpenAI Chat Completions-compatible).
    [^4]
  - Later: `POST /v1/responses` (OpenAI Responses API).[^5]
  - Later: `POST /v1/messages` (Anthropic Messages) with SSE event types.
    [^6]
  - Later: DeepSeek Chat Completions (OpenAI-compatible).[^7]
- **Protocol adapter** provides:
  - Request canonicalization and matching keys.
  - Streaming parsers/emitters appropriate to each protocol.
- **Cassette store**:
  - Append-only in record mode.
  - Read-only in replay mode.
  - Supports strict sequential replay and keyed replay modes.
- **Upstream client**:
  - Targets the configured upstream base URL, appending
    `chat/completions` to the base path for this slice.
  - Sources the bearer token from `UpstreamConfig.api_key_env`.
  - Adds OpenRouter optional attribution headers if configured (`HTTP-Referer`,
    `X-Title`). [^14][^15]
- **Header policy**:
  - Request capture and forwarding drop hop-by-hop and framing headers.
  - Request persistence additionally excludes `host`, `content-length`, and
    `accept-encoding`.
  - Response persistence excludes hop-by-hop headers and `content-length`.
  - Configured redaction removes matching header names case-insensitively
    immediately before cassette persistence.
- **Streaming boundary**:
  - Record mode supports OpenAI-style `data:` SSE streams by proxying upstream
    byte chunks downstream while recording raw transcript bytes, parsed stream
    events, and timing metadata.
  - Replay mode supports recorded OpenAI-style stream responses by
    reserializing parsed stream events, preserving OpenRouter comment frames
    and data-event ordering. Byte-faithful raw transcript replay is selected
    with `replay.stream_mode = "raw_transcript"` (ADR 0004). Comment frames are
    replayed but excluded from canonical stream matching.
- **Replay no-network boundary**:
  - Replay application state owns a `ReplayMatchEngine` only. It does not hold
    `UpstreamConfig`, environment-variable readers, `ReqwestUpstreamClient`,
    or any outbound provider seam.
- **Replay backend selection**:
  - Native replay: earliest slice, no external dependency.
  - VidaiMock replay: optional enhancement to simulate streaming physics and
    chaos (because VidaiMock advertises both). [^11]

### Record and replay interaction sequence

For screen readers: The following sequence diagram shows end-to-end request
handling in both record mode and replay mode for `POST /v1/chat/completions`.

```mermaid
sequenceDiagram
  actor Agent
  participant Harness as Harness_server
  participant Router as Protocol_router
  participant Adapter as Protocol_adapter
  participant Store as Cassette_store
  participant Upstream as OpenRouter_upstream

  rect rgb(230,230,255)
    note over Agent,Upstream: Record_mode
    Agent->>Harness: POST /v1/chat/completions
    Harness->>Router: route_request
    Router->>Adapter: handle_request_record
    Adapter->>Store: canonicalize_and_hash_request
    Adapter->>Upstream: forward_http_request
    Upstream-->>Adapter: stream_or_nonstream_response
    Adapter->>Store: append_interaction_to_cassette
    Adapter-->>Agent: proxy_response_stream_or_body
  end

  rect rgb(230,255,230)
    note over Agent,Store: Replay_mode
    Agent->>Harness: POST /v1/chat/completions
    Harness->>Router: route_request
    Router->>Adapter: handle_request_replay
    Adapter->>Store: lookup_interaction_by_mode
    Store-->>Adapter: matched_interaction
    Adapter-->>Agent: serve_recorded_response
  end
```

_Figure 2: Record and replay sequence for chat completions requests through the
Spycatcher harness._

## Recording and replay semantics

### Cassette definition

A cassette is a single recorded agent session, consisting of an ordered list of
interactions. On disk, the cassette is a single JSON document with a top-level
`format_version` field and an `interactions` array. The configured
`cassette_name` is used verbatim as the file name within `cassette_dir`; the
harness does not append an implicit `.json` suffix. Each interaction contains:

- Request:
  - Method, path, query.
  - Selected headers (excluding secrets).
  - Body bytes and parsed JSON (when applicable).
  - Canonical request representation and a stable hash.
- Response:
  - Status, selected headers.
  - Either:
    - Non-stream response body bytes, or
    - A stream transcript (SSE events as parsed units + optional timing).
- Metadata:
  - Protocol identifier (e.g., `openai.chat_completions.v1`).
  - Upstream identifier (`openrouter`).
  - Timestamps (recorded and relative offsets).

For the shipped record and replay slices, "selected headers" means the inbound
request-header subset after hop-by-hop and framing removal, with persistence
redaction applied case-insensitively just before writing the cassette. The
recorded request intentionally reflects what the client sent to the harness,
not the enriched outbound upstream request after bearer-token injection and
configured `extra_headers`.

Replay of chat completions reconstructs the HTTP data that the cassette
persisted. Non-stream responses return the recorded status when it is a valid
HTTP status code, the persisted selected response headers in recorded order,
and the stored body bytes. Stream responses return the recorded status and
selected headers, then reserialize the recorded parsed `StreamEvent` values as
SSE frames. Comment events are emitted as `: ...` frames, data events are
emitted as `data: ...` frames, multiline payloads are emitted as one field line
per payload line, and recorded event order is preserved. If the cassette omits
`content-type` for a stream response, the HTTP adapter inserts
`text/event-stream`. Comment frames do not participate in canonical stream
matching, so comment-only differences are ignored while replay output still
preserves recorded comments.

Stream replay has two modes, selected by `replay.stream_mode`
([ADR 0004](adrs/adr-0004-select-stream-replay-mode-and-event-aligned-raw-frames.md)):

- **`parsed_events`** (the default) emits a canonical SSE representation from
  the recorded event model. It is intentionally not byte-faithful: it always
  ends lines with a line feed, always writes `data:` plus one space, and drops
  the fields the parser ignores.
- **`raw_transcript`** replays the recorded `raw_transcript` bytes verbatim.
  No line-ending normalization, comment stripping, synthetic terminator, or BOM
  handling is applied, and the parsed events are never consulted.

Raw mode writes the bytes as _event-aligned frames_: one HTTP body chunk per
SSE dispatch boundary. Upstream chunk boundaries were never persisted and TCP
does not preserve them, so the strongest boundary property available is that
every chunk the harness writes ends where a conformant client dispatches an
event, and no chunk splits a carriage return from its line feed or a multi-byte
UTF-8 character from itself. This also gives roadmap task `3.1.1` candidate
timing insertion points.

The frame boundary comes from `src/sse_frames.rs`, a pure kernel whose abstract
model and four postconditions (ordered, terminated, sound, gap-free over the
dispatch ends) are stated in its module comment. A Verus proof is scaffolded
but does not verify, so the exhaustive and property tests are the evidence
([ADR 0005](adrs/adr-0005-adopt-verus-for-the-sse-frame-kernel.md), proposed).
The adapter `src/server/replay_transcript.rs` slices the recorded bytes by
those offsets after the replay engine's mutex is released.

Two behaviours are specific to raw mode. A matched interaction with recorded
events but an empty `raw_transcript` — possible only in a hand-authored
cassette — is answered with HTTP `501` and error kind `unsupported_stream`
during the peek, so the interaction is not consumed; an empty transcript with
no events replays an empty body. At start-up, raw mode parses each stream
interaction's transcript once and logs at most ten warnings plus one summary
for interactions whose events no longer match the bytes, with the fixed reason
categories `empty_transcript`, `invalid_utf8`, `incomplete_transcript`, and
`events_differ`. Start-up never fails because of one.

Replay intentionally does not reconstruct transport framing, hop-by-hop
headers, or `content-length` because those are not part of the cassette
contract. If an inbound replay request mismatches, the HTTP adapter returns
`409 Conflict` with `request_mismatch` diagnostics derived from
`MismatchDiagnostic`. Replay rejects malformed or non-JSON request bodies with
`400 Bad Request` before matching because body-less canonicalization would
otherwise give different malformed byte sequences the same replay key. If a
`stream: true` request matches a manually authored non-stream response, replay
returns HTTP `501 Not Implemented` with `stream_cassette_required`. Record mode
accepts `stream: true` and stores a `RecordedResponse::Stream` after a clean
upstream SSE completion.

### Matching modes

Two matching modes enable early delivery while covering common regression-suite
needs:

- **Sequential strict mode (default)**:
  - Replay expects the next incoming request to match the next recorded
    interaction.
  - Any mismatch fails fast with a diagnostic response (409) containing:
    - Expected interaction ID.
    - Observed request hash.
    - A diff summary of canonical request JSON (field-level).
  - This mode maximizes repeatability and debugging speed for deterministic,
    single-threaded agent loops.

- **Keyed mode (optional)**:
  - Replay matches by request hash and consumes the next unused interaction
    with that hash.
  - Supports limited reordering and concurrent requests, at the cost of less
    precise failure locations.

#### Implementation details (task 1.1.1)

The matching engine is implemented as a domain type `ReplayMatchEngine` in
`src/cassette/matching/mod.rs`. Candidate selection and sequential/keyed state
updates live in `src/cassette/matching/selection.rs`. The engine takes
ownership of a loaded `Cassette` and a `MatchMode` at construction, extracting
interaction data for efficient matching.

**Construction.** `ReplayMatchEngine::new(cassette, mode)` returns
`HarnessResult<Self>`. It validates that every interaction in the cassette has
a populated `stable_hash` and returns `HarnessError::InvalidCassette` if any
interaction lacks one, identifying the offending interaction by its zero-based
index.

**Matching.** The `next_match` method accepts:

- The observed request hash (pre-computed by the canonical module).
- The observed canonical request JSON value.

Because the engine owns the cassette, callers do not pass a cassette reference
to `next_match`.

The method returns a `MatchOutcome<'_>` enum:

- `Matched(&'a Interaction)` — the incoming request matched a recorded
  interaction.
- `Mismatch(MismatchDiagnostic)` — no match was found; diagnostics explain
  why.

The `MismatchDiagnostic` type carries structured information for the adapter
layer to map to an HTTP 409 response:

- `position: InteractionPosition` — structured position information for the
  expected interaction, cassette exhaustion, or keyed-mode miss.
- `expected_hash: String` — stable hash of the expected canonical request, or
  empty string for keyed misses and exhaustion cases.
- `observed_hash: String` — stable hash of the observed incoming request.
- `diff_summary: String` — field-level diff summary of the two canonical
  request JSON values, or bounded diagnostic text for exhaustion, no-match,
  consumed, and internal-error paths.

**Diagnostic constants.** The `diff_summary` field in mismatch diagnostics is
prefixed with a stable, parseable token so that adapters can branch on failure
class without string-matching free-form text:

- `DIAGNOSTIC_EXHAUSTED` (`"cassette-exhausted"`) — the cassette has no
  more interactions to serve.
- `DIAGNOSTIC_NO_MATCH` (`"no-matching-interaction"`) — keyed mode found
  no interaction with the observed hash.
- `DIAGNOSTIC_CONSUMED` (`"interaction-already-consumed"`) — keyed mode
  found the hash, but all matching interactions have already been served.

All three constants are re-exported from `spycatcher_harness::cassette`.

The diff summary body (after the prefix) is generated by
`canonical_diff_summary` in `src/cassette/diff.rs`, which walks two
`serde_json::Value` trees and reports:

- `added: <path>: <value>` — field present in observed but not expected.
- `removed: <path>` — field present in expected but not observed.
- `changed: <path>: <expected_value> -> <observed_value>` — differing
  values.

Paths use dotted notation for nested objects (`canonical_body.metadata.run_id`)
and bracket notation for array elements (`messages[0].role`).

### Canonicalization and hashing

Canonicalization normalizes inputs so that stable matching does not depend on:

- JSON key ordering.
- Insignificant whitespace.
- Runtime-generated metadata fields, when configured to ignore them.

The canonicalization pipeline should be explicit and configurable per protocol
adapter. For OpenAI Chat Completions, the request body schema includes fields
like `stream` and `stream_options`, which materially affect response shape, so
those fields must participate in the canonical form.[^4]

Recommended approach:

- Canonicalize query parameters into a stable representation:
  - Parse query pairs from the URL.
  - Sort by key, then value, preserving repeated keys.
  - Re-encode in a consistent form for hashing.
- Parse JSON into a `serde_json::Value`.
- Apply a protocol-specific “normalization pass”:
  - Drop configured paths (example: `metadata.run_id`).
  - Optionally coerce numeric types (avoid `1` vs `1.0` drift).
- Serialize with a canonical serializer (sorted object keys, stable float
  formatting).
- Hash (SHA-256) the UTF-8 encoding of the compact canonical JSON request
  envelope.

Current implementation notes:

- The domain entry points are
  `spycatcher_harness::cassette::canonicalize`,
  `spycatcher_harness::cassette::stable_hash`, and
  `RecordedRequest::populate_canonical_fields`.
- Hash input is the UTF-8 encoding of the compact JSON envelope
  `{"method":<METHOD_JSON_STRING>,"path":<PATH_JSON_STRING>,"canonical_query":<QUERY_JSON_STRING>,"canonical_body":<BODY_JSON_VALUE_OR_NULL>}`.
  Members are emitted in that fixed order, strings use JSON escaping, a
  non-JSON body is represented by JSON `null`, and no insignificant whitespace
  or trailing newline is emitted.
- Methods are uppercased before hashing.
- Query parameters decode percent triplets, preserve literal `+`, sort by key
  then value, then re-encoded with uppercase hex escapes.
- JSON bodies are normalized by recursively sorting object keys and removing
  configured JSON Pointer paths before compact serialization.
- Ignore-path configuration is currently exposed as the additive domain type
  `IgnorePathConfig` rather than via `HarnessConfig`, preserving the existing
  public startup API surface for callers using struct literals.

### Streaming capture and replay

#### OpenRouter / OpenAI Chat Completions streaming

OpenRouter supports SSE streaming for Chat Completions; its documentation notes
that comment payloads may be sent (e.g., `: OPENROUTER PROCESSING`) and should
be ignored per SSE rules.[^2]

OpenAI’s Chat Completions API streams “chat completion chunk” objects via SSE
when `stream: true`, and supports `stream_options.include_usage` producing an
additional final chunk with usage.[^4]

Implemented recording strategy for OpenAI-style SSE:

- Streaming proxy:
  - Read upstream bytes incrementally.
  - Parse SSE frames into event records:
    - `comment` frames (leading `:`) recorded as `comment` type.
    - `data:` frames captured as raw string and, when JSON, parsed into `Value`.
    - `data: [DONE]` retained as a terminal data event with no parsed JSON.
  - Forward received upstream byte chunks to the downstream client without
    reserializing SSE frames.
- Store both:
  - The parsed event list (for deterministic replay), and
  - The raw byte transcript (for fidelity/debugging).
- Store coarse timing metadata:
  - Time to first upstream byte chunk (`ttft_ms`).
  - One relative offset for each parsed event (`chunk_offsets_ms`).
- Malformed stream policy:
  - Invalid UTF-8 or an incomplete final event is treated as a stream parse
    failure.
  - Bytes already received from upstream may already have been forwarded to the
    client, but the recorder does not append a successful cassette entry for
    the malformed stream.

Replay strategy:

- Parsed-event replay emits SSE frames from recorded `StreamEvent` values:
  - Comment events become `: ...` frames.
  - Data events become `data: ...` frames.
  - Multiline payloads become one SSE field line per payload line.
  - Event order is preserved.
  - Comment frames are excluded from canonical stream matching; comment-only
    differences do not cause a mismatch.
- Replay inserts `text/event-stream` when a stream cassette omits a
  `content-type` response header.
- Raw-transcript replay emits the recorded bytes verbatim in event-aligned
  frames; parsed-event replay remains the default.
- Provide a configuration flag to apply “physics” timing:
  - TTFT delay before first token.
  - Inter-chunk spacing (fixed or recorded).
- When VidaiMock is used as a replay backend, prefer VidaiMock’s existing
  streaming physics/chaos semantics where feasible, because those behaviours
  are explicitly a VidaiMock feature.[^11]

#### Anthropic Messages streaming

Anthropic streaming uses SSE with explicit `event:` names and a defined event
flow (`message_start`, content block events, `message_delta`, `message_stop`),
and may include `ping` and `error` events.[^6]

Adapter implications:

- SSE parser must support `event:` and `data:` framing.
- Recorder must store event names and JSON payload.
- Replayer must preserve event ordering and allow unknown event types to pass
  through unchanged, because Anthropic may add new event types.

#### OpenAI Responses streaming

OpenAI Responses streaming emits a set of typed events such as
`response.created`, `response.output_text.delta`, `response.completed`, and
`error`.[^5][^16]

Adapter implications:

- Recorder should store the event `type` field and sequence ordering.
- Replayer should preserve:
  - Event ordering,
  - Event payload content exactly,
  - The final “completed/failed/incomplete” event semantics.

#### DeepSeek compatibility

DeepSeek documents that its API format is compatible with OpenAI, and that
clients can use `https://api.deepseek.com/v1` as an OpenAI-compatible base
URL.[^7]

Compatibility implications:

- The “DeepSeek adapter” may be a thin configuration preset over the OpenAI
  Chat Completions adapter.
- Recording against DeepSeek in future should only require:
  - Upstream base URL and API key,
  - Potentially model name mapping.

### VidaiMock and recording tooling

VidaiMock’s public product description emphasizes offline mocking,
provider-compatible endpoints, streaming physics, and chaos injection via
headers, but does not describe an HTTP recording feature.[^11]

Therefore, the early design assumes recording must be implemented by the
harness itself. WireMock is a proven recording/proxy tool (record/snapshot via
proxying), but it introduces a JVM runtime and produces generic HTTP stub
mappings, which are typically insufficient for protocol-aware SSE replay and
multi-protocol evolution without additional transformation.[^12][^13]

A practical compromise:

- Implement native recording/replay in Rust as the primary path.
- Provide an optional “WireMock export” later if compatibility with existing
  teams/tooling is needed.

## Rust API and module boundaries

### Crate layout

- `spycatcher_harness` (library, `src/lib.rs`)
  - `error`: typed error enum (`HarnessError`) and result alias
  - `config`: configuration structs and OrthoConfig integration
  - `cli` (`src/cli/mod.rs`): parsing and layered configuration loading
  - `i18n`: embedded Fluent Translation List (FTL) resources and message IDs
  - `protocol`: protocol adapter traits and implementations
  - `cassette`: cassette schema, canonicalization, hashing, store trait
  - `server`: HTTP server wiring (Axum/Hyper)
  - `upstream`: OpenRouter/OpenAI/Anthropic/DeepSeek clients
  - `replay`: native replay engine; optional VidaiMock backend driver
- `spycatcher-harness` (binary, `src/bin/spycatcher_harness.rs`)
  - Startup localization and process orchestration
  - Delegates parsing and semantic work to the library

Path fields use `camino::Utf8PathBuf` rather than `std::path::PathBuf`; see
[Implementation decisions](#implementation-decisions) for rationale.

Private implementation children refine these boundaries. Canonical JSON writing
lives in `src/cassette/canonical/json/serialize.rs`.
`src/cassette/matching/mod.rs` delegates candidate selection and state updates
to `src/cassette/matching/selection.rs`. The CLI's `src/cli/config_build.rs`
child applies overrides and constructs `HarnessConfig`; `src/replay_request.rs`
prepares canonical replay requests. Record streaming is orchestrated in
`src/server/record_stream/mod.rs`, with chunk and completion state in its
private `state.rs` child. The adapter-neutral replay context, response, body
and error contracts live in `src/replay_types.rs`; they retain crate-visible
access and are re-exported through `src/replay.rs`. How a matched recording
becomes a response body by stream mode lives in `src/replay_response.rs`, and
the SSE dispatch-boundary kernel in `src/sse_frames.rs`. Record-mode
application state construction from validated configuration lives in the private
`src/server/record_state.rs` child. The existing `RecordAppState::from_config`
API and its initialization behaviour are preserved.

The binary's private `src/bin/spycatcher_harness/process_output.rs` child owns
stdout/stderr writes and flushing. Its `cli_startup.rs` sibling owns localizer
selection, the parse span, and configuration-result exits. Its
`startup_localization.rs` sibling owns configured locale planning and embedded
catalogue loading. These binary child modules use `pub(super)` where their
declaring parent needs access; none adds a public library API. The library
replay contracts and record-state constructor retain their existing
crate-visible interfaces. The
[developer guide](developers-guide.md#private-implementation-boundaries)
records exact paths and test-module wiring.

Before parsing CLI arguments, the executable installs a fallible process-wide
tracing subscriber at WARN level. It sends diagnostics to stderr without ANSI
escapes; help and version output remains on stdout. The library does not
install a subscriber, leaving process-wide subscriber ownership to embedding
applications. See the
[developer guide](developers-guide.md#private-implementation-boundaries) for
the diagnostics boundary.

### Localization architecture

The harness should follow the localization pattern described in
`docs/localizable-rust-libraries-with-fluent.md` and the CLI localization
guidance in `docs/ortho-config-users-guide.md`.

Library responsibilities:

- Embed library-owned Fluent Translation List (FTL) resources under `i18n/`.
  The initial library asset path is `i18n/en-US/spycatcher-harness.ftl`, the
  source catalogue; translated catalogues sit beside it as
  `i18n/<tag>/spycatcher-harness.ftl`, and `src/i18n/catalogues.rs` registers
  the shipped tags. The [translator's guide](translators-guide.md) owns the
  list of locales and the selection behaviour.
- Expose localized rendering APIs that accept an application-provided
  `FluentLanguageLoader` via dependency injection. The initial public surface is
  `HarnessLocalizations` plus
  `localize_harness_error(&FluentLanguageLoader, &HarnessError)`.
- Keep domain-facing APIs semantic by returning typed errors with stable message
  IDs, rather than preformatted user-facing strings. Harness error messages use
  IDs such as `harness-error-invalid-config`,
  `harness-error-cassette-not-found`, and `harness-error-request-mismatch`.
- Avoid locale detection and avoid constructing process-global language loaders
  inside the library.

Application responsibilities:

- Act as the single authority for locale negotiation and fallback policy.
- Build a best-effort CLI localizer before parsing so help, version, and parse
  errors can be localized. The localizer renders the shipped catalogue that
  `i18n::resolve_catalogue` selects for the early locale; the startup language
  loader resolves its requested and fallback locales through the same function,
  so regional and script variants are never treated as interchangeable.
  [ADR 0003](adrs/adr-0003-resolve-locales-to-shipped-catalogues-with-per-language-rules.md)
  records the rules.
- Build one authoritative library language loader after layered CLI
  configuration has been merged.
- Inject the configured loader into any library helper that renders localized
  text.
- Load `locale` and `fallback_locale` through the same OrthoConfig layering as
  other subcommand-local binary settings.

CLI localization responsibilities:

- Configure CLI copy via `ortho_config::Localizer`, preferring
  `ortho_config::FluentLocalizer` for Fluent-backed messages.
- Localize `clap` help, `--version`, and parse errors through the pre-parse
  locale flow with OrthoConfig's `LocalizeCmd::with_base("cli")` and
  `parse_localized_command(...)`. The project adapter applies that pass one
  command at a time so every command-copy lookup receives the legacy `$binary`
  and `$version` interpolation arguments; the catalogue uses v0.12.0's
  `long_about` and `after_long_help` suffix spellings.
- Fall back to `NoOpLocalizer` if localization resources fail to load, or when
  `SPYCATCHER_HARNESS_DISABLE_LOCALIZATION` explicitly opts out of CLI
  localization, so the CLI remains usable while reporting localization setup
  failures.

### Configuration via OrthoConfig

OrthoConfig provides a `load()` method that loads configuration using
precedence rules where command-line arguments have the highest precedence,
environment variables next, then configuration files, with default attribute
values at the lowest.[^8]

OrthoConfig also supports subcommand configuration merging (
`load_and_merge_subcommand_for` / `SubcmdConfigMerge`) that reads per-command
defaults from configuration under a `cmds` namespace and merges them beneath CLI
args.[^9]

The binary's process-backed loader remains the normal entry point. Tests and
embedding callers can use `load_subcommand_config_from_iter_with_sources(...)`
with a `SubcommandFileContext` and `MapEnv` to supply discovery and merge
sources explicitly. This uses the same `cmds.record`, `cmds.replay`, and
`cmds.verify` namespaces and preserves `CLI > environment > files > defaults`
precedence. Explicit values remain present even when they equal the
application's default.

The explicit-source loader scans the prefixed environment with `CsvEnv`. The
process-backed loader keeps Figment's value parsing and applies the same
conflict rule through a pre-merge scan. Environment keys split on `__` into
nested paths, sibling keys under a shared parent merge recursively, and a
parent supplied both as a scalar and as an object is rejected with a diagnostic
naming the conflicting path. Configuration conflicts therefore fail startup
instead of depending on environment enumeration order.

File format support notes:

- TOML parsing is enabled by default, and JSON5/YAML can be enabled by feature
  flags.[^10]

### Core traits and types

```rust,no_run
use camino::Utf8PathBuf;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
pub struct HarnessConfig {
    pub listen: ListenAddr,
    pub mode: Mode,
    pub localization: LocalizationConfig,

    pub protocol: Protocol,         // openai_chat_completions initially
    pub match_mode: MatchMode,      // sequential_strict default
    pub cassette_dir: Utf8PathBuf,
    pub cassette_name: String,

    pub upstream: Option<UpstreamConfig>, // required for record mode
    pub redaction: RedactionConfig,

    pub replay: ReplayConfig,       // timing, strictness, vv
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpstreamConfig {
    pub kind: UpstreamKind,         // openrouter initially
    pub base_url: Url,              // e.g. https://openrouter.ai/api/v1
    pub api_key_env: String,        // env var name, not the key itself
    pub extra_headers: BTreeMap<String, String>, // header name -> value
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationConfig {
    pub locale: Option<String>,     // explicit locale override
    pub fallback_locale: String,    // default "en-US"
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum Mode { Record, Replay }

pub trait ProtocolAdapter: Send + Sync {
    fn protocol_id(&self) -> &'static str;

    fn canonical_request(&self, req: &HttpRequest) -> CanonicalRequest;
    fn parse_stream(&self, bytes: &[u8]) -> Vec<StreamEvent>; // protocol-specific

    fn build_response(&self, interaction: &Interaction) -> HttpResponse;
    fn build_stream(&self, interaction: &Interaction) -> StreamEmitter;
}
```

When library components need to render user-facing text, they should accept an
application-provided language loader rather than constructing one internally:

```rust,no_run
use i18n_embed::fluent::FluentLanguageLoader;
use spycatcher_harness::HarnessError;

pub struct HarnessLocalizations;

pub fn localize_harness_error(
    loader: &FluentLanguageLoader,
    error: &HarnessError,
) -> String;
```

If a caller passes a loader that has not loaded the library's Fluent resources,
the rendering helper falls back to the stable non-localized `Display` text for
the typed error. This preserves existing semantic error handling while allowing
applications to opt into localized rendering.

### Core type and module relationships

For screen readers: The following class diagram summarizes the main
configuration types, protocol interfaces, runtime modules, and their
dependencies.

```mermaid
classDiagram
  class HarnessConfig {
    +ListenAddr listen
    +Mode mode
    +LocalizationConfig localization
    +Protocol protocol
    +MatchMode match_mode
    +camino::Utf8PathBuf cassette_dir
    +String cassette_name
    +Option~UpstreamConfig~ upstream
    +RedactionConfig redaction
    +ReplayConfig replay
  }

  class UpstreamConfig {
    +UpstreamKind kind
    +Url base_url
    +String api_key_env
    +BTreeMap~String,String~ extra_headers
  }

  class LocalizationConfig {
    +Option~String~ locale
    +String fallback_locale
  }

  class Mode {
    <<enum>>
    Record
    Replay
  }

  class ProtocolAdapter {
    <<interface>>
    +protocol_id() str
    +canonical_request(req HttpRequest) CanonicalRequest
    +parse_stream(bytes u8[]) Vec~StreamEvent~
    +build_response(interaction Interaction) HttpResponse
    +build_stream(interaction Interaction) StreamEmitter
  }

  class CassetteStore {
    <<interface>>
    +append(interaction Interaction) Result
    +load(path camino::Utf8PathBuf) Result~Cassette~
    +lookup_sequential(hash String) Option~Interaction~
    +lookup_keyed(hash String) Option~Interaction~
  }

  class RunningHarness {
    +SocketAddr addr
    +camino::Utf8PathBuf cassette_path
    +shutdown() Result
  }

  class ServerModule {
    <<module>>
    +start_harness(cfg HarnessConfig) Result~RunningHarness~
  }

  class ConfigModule {
    <<module>>
    +load() Result~HarnessConfig~
    +load_and_merge_subcommand_for(name String) Result~HarnessConfig~
  }

  class ReplayEngine {
    <<component>>
    +replay_interaction(interaction Interaction, adapter ProtocolAdapter) HttpResponse
    +replay_stream(interaction Interaction, adapter ProtocolAdapter, timing ReplayTiming) StreamEmitter
  }

  class FluentLanguageLoader {
    <<component>>
    +lookup(message_id String) String
  }

  class Localizer {
    <<interface>>
    +lookup(message_id String, args Map) Option~String~
  }

  class FluentLocalizer {
    <<component>>
    +builder(locale String) FluentLocalizer
  }

  class UpstreamClient {
    <<component>>
    +send_request(req HttpRequest, cfg UpstreamConfig) Result~HttpResponse~
  }

  class CliBinary {
    <<binary>>
    +main(args String[]) void
  }

  HarnessConfig --> UpstreamConfig : uses
  HarnessConfig --> Mode : uses
  HarnessConfig --> LocalizationConfig : uses

  ServerModule ..> HarnessConfig : config_input
  ServerModule ..> RunningHarness : returns

  ConfigModule ..> HarnessConfig : constructs

  RunningHarness ..> CassetteStore : owns

  ReplayEngine ..> CassetteStore : reads
  ReplayEngine ..> ProtocolAdapter : calls
  ReplayEngine ..> FluentLanguageLoader : localized output

  UpstreamClient ..> UpstreamConfig : uses
  UpstreamClient ..> ProtocolAdapter : cooperates

  FluentLocalizer ..|> Localizer : implements
  CliBinary ..> Localizer : localizes help and errors
  CliBinary ..> FluentLanguageLoader : injects into library localization APIs
  CliBinary ..> ConfigModule : loads_config
  CliBinary ..> ServerModule : starts_server
```

_Figure 3: Core type and module relationships for configuration, request
handling, replay execution, and CLI orchestration._

### Public library API surface

The library API should allow both:

- CLI-driven execution, and
- Test harness embedding (spawn server on ephemeral port, run scenario, extract
  diagnostics).

```rust,no_run
use std::net::SocketAddr;
use thiserror::Error;

pub type HarnessResult<T> = std::result::Result<T, HarnessError>;

#[derive(Debug, Error)]
pub enum HarnessError {
    #[error("invalid configuration: {message}")]
    InvalidConfig { message: String },
    #[error("cassette not found: {cassette_name}")]
    CassetteNotFound { cassette_name: String },
    #[error(
        "request mismatch at interaction {interaction_id}: expected {expected_hash}, observed {observed_hash}"
    )]
    RequestMismatch {
        interaction_id: usize,
        expected_hash: String,
        observed_hash: String,
        diff_summary: String,
    },
    #[error("invalid cassette: {message}")]
    InvalidCassette { message: String },
    #[error("unsupported cassette format version {found}; supported version is {supported}")]
    UnsupportedCassetteFormatVersion { found: u32, supported: u32 },
    #[error("upstream request failed")]
    UpstreamRequestFailed,
    #[error("io failure")]
    Io {
        #[from]
        #[source]
        source: std::io::Error,
    },
}

pub struct RunningHarness {
    pub addr: SocketAddr,
    pub cassette_path: camino::Utf8PathBuf,
}

impl RunningHarness {
    pub async fn shutdown(self) -> HarnessResult<()>;
}

pub async fn start_harness(cfg: HarnessConfig) -> HarnessResult<RunningHarness>;
```

Library-facing APIs should return typed error enums, so callers can branch on
retryability, map failures to HTTP status codes, and preserve semantic handling
without string matching. Opaque reports (`eyre::Report` or `anyhow::Error`)
should be reserved for the CLI binary entrypoint and other app-layer boundaries.

Recommended additions for regression suite integration:

- `CassetteVerifier`:
  - Verifies cassette format version.
  - Verifies no secrets leaked (headers scrubbed).
  - Verifies sequential integrity.
- `MismatchReport`:
  - Structured diff output for CI annotations.

## CLI integration and configuration

### CLI shape

Subcommands map directly to vertical-slice deliverables:

- `record`: run proxy server, write cassette
- `replay`: run replay server from cassette
- `verify`: validate cassette integrity and redaction
- `export vidaimock`: generate VidaiMock-compatible fixtures (introduced once
  VidaiMock schema is confirmed)
- `export wiremock`: optional later

Global CLI localization behaviour:

- `--locale <LANGID>` allows explicit locale override for application messages
  after full configuration merging.
- `--fallback-locale <LANGID>` controls the deterministic fallback locale and
  defaults to `en-US`.
- Before CLI parsing, help, version, and parse-error localization uses
  `SPYCATCHER_HARNESS_LOCALE`, then `SPYCATCHER_HARNESS_FALLBACK_LOCALE`, then
  `en-US`.
- `clap` parsing errors should be routed through
  `localize_clap_error_with_command(...)` before rendering to users.

Subcommand-specific config merging should be enabled via OrthoConfig to support
per-command defaults in config files.[^9]

### Example CLI usage

```bash
# Record a session by running a local OpenAI-compatible endpoint.
spycatcher-harness record \
  --listen 127.0.0.1:8787 \
  --cassette-name podbot_smoke_001 \
  --upstream.kind openrouter \
  --upstream.base-url https://openrouter.ai/api/v1 \
  --upstream.api-key-env OPENROUTER_API_KEY
```

```bash
# Replay the recorded session without network access.
spycatcher-harness replay \
  --listen 127.0.0.1:8787 \
  --cassette-name podbot_smoke_001
```

### Example configuration file

TOML is the default supported file format for OrthoConfig.[^10][^8]

In replay configuration, `ttft_ms` is the time-to-first-token (TTFT) delay in
milliseconds, and `tps` is tokens per second (TPS). In upstream configuration,
`extra_headers` is a map of HTTP header names to header values. This uses TOML
table syntax so it deserializes directly into `BTreeMap<String, String>` in
`UpstreamConfig`. For localization, `locale` can be set from CLI flags, nested
environment variables, or configuration files using OrthoConfig precedence, and
`fallback_locale` provides a deterministic default when no explicit locale is
configured.

```toml
[cmds.replay]
listen = "127.0.0.1:8787"
cassette_dir = "fixtures/llm"
cassette_name = "podbot_smoke_001"

[cmds.replay.localization]
locale = "en-GB"
fallback_locale = "en-US"

[cmds.record.upstream]
kind = "openrouter"
base_url = "https://openrouter.ai/api/v1"
api_key_env = "OPENROUTER_API_KEY"

# Optional OpenRouter attribution headers.
# OpenRouter documents HTTP-Referer and X-Title as optional. [^14][^15]
[cmds.record.upstream.extra_headers]
"HTTP-Referer" = "https://example.invalid"
"X-Title" = "CI Regression Harness"
```

The corresponding nested environment keys use a double underscore between path
segments, for example `SPYCATCHER_HARNESS_CMDS_REPLAY_LOCALIZATION__LOCALE` and
`SPYCATCHER_HARNESS_CMDS_REPLAY_LOCALIZATION__FALLBACK_LOCALE`.

## Testing, observability, and rollout roadmap

### Test strategy

- Unit tests:
  - Canonicalization stability (JSON key order, whitespace).
  - Hash stability for known request fixtures.
  - SSE parser correctness for:
    - OpenAI-style `data:` frames and end markers.
    - OpenRouter comment frames (leading `:`). [^2][^4]
    - Anthropic `event:` + `data:` frames and event flow ordering.
      [^6]
- Integration tests:
  - Full record→replay cycle with a stub upstream server (no real OpenRouter
    calls).
  - Mismatch diagnostics content and exit codes.
- Contract tests:
  - Ensure response shapes remain OpenAI-compatible for Chat Completions.
    [^4]
- Localization tests:
  - Verify library-localized message rendering works with an injected
    `FluentLanguageLoader`.
  - Verify the library does not construct its own loader or mutate global
    locale state.
  - Verify CLI help and parse errors are localized through
    `ortho_config::Localizer`, with fallback to `NoOpLocalizer` on load
    failures.

### Observability

VidaiMock advertises built-in Prometheus metrics and request tracing for
simulation runs.[^11]

The harness should provide, at minimum:

- Structured logs:
  - Interaction index/ID.
  - Record/replay mode.
  - Upstream latency and stream duration (record mode).
  - Mismatches (expected vs observed hashes).
- Metrics (Prometheus optional):
  - `harness_requests_total{mode,protocol}`
  - `harness_mismatches_total{protocol}`
  - `harness_recorded_interactions_total{cassette}`
  - `harness_replayed_interactions_total{cassette}`

### Roadmap tasks

The following tasks focus on early, deployable slices and measurable outcomes,
avoiding time commitments.

#### 1.1. Configuration and executable skeleton

- [x] 1.1.1. Implement the library and binary crate skeleton for harness
      startup.
  - [x] `spycatcher_harness` exposes `start_harness(cfg)` and
        `RunningHarness::shutdown()` as compile-checked public APIs.
  - [x] Public library entry points return typed error enums and do not
        export opaque error types.
  - [x] `spycatcher-harness` CLI binary delegates all startup and shutdown
        behaviour to library entry points.
  - [x] `cargo test --workspace` passes with baseline smoke tests.
- [x] 1.1.2. Integrate layered configuration loading for all subcommands.
  - [x] Configuration precedence is proven by tests:
        `CLI > env > config files > defaults`.
  - [x] `record`, `replay`, and `verify` support `cmds.<subcommand>` merge
        values with test coverage for overrides.
  - [x] CLI help and docs describe the merged configuration shape.

#### 1.2. Cassette model and matching engine

- [x] 1.2.1. Implement cassette schema versioning and append-only persistence.
  - [x] Store cassette at the configured `cassette_dir/cassette_name` path
        with `format_version` and ordered interactions.
  - [x] Replay mode opens cassettes read-only and rejects unsupported
        `format_version` values with actionable errors.
  - [x] Schema round-trip tests verify lossless serialization.
- [x] 1.2.2. Implement canonical request generation and stable hashing.
  - [x] Canonicalization includes query parameter normalization and request
        body normalization.
  - [x] Canonicalization normalizes JSON key ordering and insignificant
        whitespace.
  - [x] Ignore-path configuration supports metadata drift without affecting
        hash stability.
- [x] 1.2.3. Deliver strict sequential and keyed replay matching modes.
  - [x] Sequential strict mode fails mismatches with HTTP 409 and includes
        expected interaction ID, observed hash, and field-level diff summary.
  - [x] Keyed mode consumes the next unused interaction for a matching hash.
  - [x] Integration tests cover mismatch diagnostics and concurrent replay
        order handling.

#### 1.3. OpenAI chat completions non-stream path

- [x] 1.3.1. Implement `POST /v1/chat/completions` record mode proxying.
  - [x] Requests are proxied to configured upstream with selected headers and
        body capture.
  - [x] Non-stream responses are stored as exact bytes plus parsed JSON when
        valid.
  - [x] Redaction rules remove configured secret headers before persistence.
  - [x] Requests with `stream: true` return HTTP 501 Not Implemented and
        produce zero cassette writes (shipped: `stream: true` guardrail).
- [x] 1.3.2. Implement non-stream replay for `POST /v1/chat/completions`.
  - [x] Replay returns recorded status, headers, and body bytes verbatim for
        non-stream interactions.
  - [x] Replay requires no outbound network access and fails fast if network
        calls are attempted.
  - [x] End-to-end record to replay integration tests pass using a stub
        upstream service.

#### 1.4. Localization foundation

- [ ] 1.4.1. Embed library Fluent resources and expose loader-injected message
      rendering.
  - [ ] Library-owned FTL assets are embedded in the library crate and
        versioned with the API.
  - [ ] Localized message rendering APIs accept an application-provided
        `FluentLanguageLoader`.
  - [ ] Library components do not create process-global language loaders.
- [ ] 1.4.2. Add localization configuration layering for the binary application.
  - [ ] `locale` and `fallback_locale` are loadable through
        `CLI > env > config files > defaults`.
  - [ ] Startup locale negotiation is deterministic and tested for fallback
        behaviour.
  - [ ] One authoritative language loader is created at startup and reused.
- [x] 1.4.3. Localize CLI help, version, and parse errors via OrthoConfig
      localizer hooks.
  - [x] CLI help output uses `Command::localize(&localizer)` with a Fluent
        localizer implementation.
  - [x] Clap version output is localized through the same pre-parse command
        localization path.
  - [x] `clap` parsing failures are rendered via
        `localize_clap_error_with_command(...)`.

## Known risks and limitations

- **Private VidaiMock fixture schema uncertainty**: VidaiMock advertises
  powerful simulation features and provider compatibility but its public
  description does not specify a recording feature or an on-disk fixture
  schema.[^11] Mitigation: ship with native recording/replay first; add
  VidaiMock export/backend once the schema is confirmed from authoritative
  documentation.
- **Streaming fidelity edge cases**: SSE proxying can break clients if frame
  boundaries or headers differ. OpenRouter’s comment frames and mid-stream
  error reporting increase edge cases.[^2][^3] Mitigation, delivered by task
  `2.1.3`: raw-transcript replay emits the recorded bytes verbatim as an
  option, and representative SSE clients are tested against both modes (see
  [ADR 0004](adrs/adr-0004-select-stream-replay-mode-and-event-aligned-raw-frames.md)).
  Raw mode reproduces upstream quirks rather than smoothing them, so a
  lone-CR-terminated final event that a client drops stays dropped; the users'
  guide says so.
- **Redaction gaps in raw transcripts**: `raw_transcript` is replayed verbatim
  in raw mode, so a redaction pass that scrubs only `events` leaves the
  original bytes replayable. Mitigation: raw mode warns at start-up when a
  transcript disagrees with its events, and roadmap task `2.2.1` requires
  `verify` to reject unredacted `raw_transcript` bytes even when `events` have
  been scrubbed.
- **Cassette size and load time for raw transcripts**: `raw_transcript` is
  serialized as a pretty-printed JSON integer array, so it dominates cassette
  size, and replay start-up parses the cassette twice without buffering.
  `EP-M0` question 5 measured one representative cassette: a 1,048,630-byte
  transcript became 20,905,733 bytes (19.94 bytes on disk per transcript byte),
  and `start_harness` took 35.1 s, 33.8 s, and 33.7 s across three replays in
  the test profile, and 31.0 s, 30.8 s, and 30.9 s in the release profile, on a
  busy host. The near-identical profiles show the cost is the unbuffered,
  byte-at-a-time `serde_json::from_reader` read that start-up performs twice,
  not code generation. ADR 0004's trigger fires when a representative cassette
  exceeds roughly 50 MiB or loads in more than two seconds, so the load-time
  half has fired and a `format_version` 2 encoding (base64 or a sidecar `.sse`
  file) is owed as follow-up work; the size half would fire at about 2.5 MiB of
  transcript at the measured ratio. Buffered reading and a single read per
  start-up remain recorded follow-ups too.
- **Request drift due to metadata**: Agents may include run IDs or timestamps
  in `metadata`, breaking strict matching. Mitigation: configurable
  normalization rules with explicit ignored JSON paths and clear mismatch
  diagnostics showing ignored vs compared fields.
- **Concurrency in agents**: Parallel LLM calls can defeat sequential strict
  mode. Mitigation: keyed matching mode and per-request “interaction group”
  tags; document limitations and recommend deterministic single-threaded test
  profiles for core regressions.
- **WireMock dependency pressure**: WireMock record/playback works well for
  generic HTTP but is not tailored for LLM streaming protocols, and adds
  operational complexity.[^12][^13] Mitigation: keep WireMock integration
  optional and export-only; avoid requiring it for baseline harness operation.

## Implementation decisions

Decisions recorded during implementation that refine or clarify the design.

### Byte-faithful stream replay (task 2.1.3)

Stream replay mode, event-aligned raw framing, the empty-transcript `501`, and
the start-up consistency warning are recorded in
[ADR 0004](adrs/adr-0004-select-stream-replay-mode-and-event-aligned-raw-frames.md).
The Verus proof of the frame kernel is recorded in
[ADR 0005](adrs/adr-0005-adopt-verus-for-the-sse-frame-kernel.md). Two
implementation details are worth stating here because they constrain future
edits:

- Frame ends are computed after the replay engine's mutex is released, so no
  transcript scanning happens under the lock. The domain clones the recorded
  bytes and returns them; the Axum adapter converts them to `Bytes` once and
  slices per frame without copying.
- Raw mode never uses the 64 KiB eager path. Frame alignment is the point of
  the mode, and buffering a small transcript into one `Content-Length` body
  would discard the boundaries the caller asked for.

### Path types (task 1.1.1)

The library uses `camino::Utf8PathBuf` for all path fields (
`HarnessConfig.cassette_dir`, `RunningHarness.cassette_path`) rather than
`std::path::PathBuf`. This follows the project coding standard documented in
[`developers-guide.md`](developers-guide.md), which mandates `camino` over
`std::path` for enhanced cross-platform support and UTF-8 path guarantees.

### Crate structure (task 1.1.1)

The project uses a single `Cargo.toml` package with both `[lib]` and `[[bin]]`
sections rather than a Cargo workspace. Cargo automatically names the library
crate `spycatcher_harness` (underscores) for the package `spycatcher-harness`.
This avoids unnecessary `Cargo.toml` duplication and cross-crate dependency
wiring. The decision should be revisited if the project grows to require
additional packages.

### Async API contract (task 1.1.1)

Both `start_harness` and `RunningHarness::shutdown` are `async fn` from the
outset, even though the skeleton performs no asynchronous work. This
establishes the public API contract so that downstream code does not need to
change when HTTP server binding (task 1.3.1) introduces genuine async
operations. The `clippy::unused_async` lint is suppressed with an `#[expect]`
annotation documenting this rationale.

### Layered subcommand loading scope (task 1.1.2)

Task 1.1.2 implements layered loading with OrthoConfig's subcommand merge
helpers in the dedicated CLI adapter module (`src/cli/mod.rs`). The v0.12.0
migration keeps `load_and_merge_subcommand` for Figment value parsing and runs
`validate_environment_conflicts` first, so the process-backed loader rejects
scalar/object conflicts without adopting `CsvEnv`'s value parsing. The
implementation currently scopes file loading to the `cmds.<subcommand>`
namespace plus subcommand-specific environment variables:

- `SPYCATCHER_HARNESS_CMDS_RECORD_*`
- `SPYCATCHER_HARNESS_CMDS_REPLAY_*`
- `SPYCATCHER_HARNESS_CMDS_VERIFY_*`

This keeps command selection explicit and deterministic while preserving the
required precedence `CLI > env > config files > defaults`. The source-aware
adapter in `src/cli/source_loader.rs` supplies a temporary file base and
injected environment for isolated configuration tests without changing the
process-backed production path.

The adapter maps merged command arguments into domain `HarnessConfig` values in
one step before invoking `start_harness`, maintaining a clean boundary between
domain config types and adapter-level loading concerns.

### Cassette file naming and schema versioning (task 1.2.1)

Task `1.2.1` stores cassettes as single JSON documents at the configured
`cassette_dir/cassette_name` path. The harness keeps `cassette_name` as an
explicit user-supplied file name rather than silently appending `.json`,
because the existing configuration API, `RunningHarness.cassette_path`, and the
user's guide already treat `cassette_name` as the full file name.

The on-disk schema is versioned through a top-level `format_version` field. A
build of the harness supports one schema version at a time and rejects other
versions during replay startup with a typed `UnsupportedCassetteFormatVersion`
error before any replay logic begins.

### Append-only persistence semantics (task 1.2.1)

Task `1.2.1` implements append-only persistence at the behavioural level. The
record-mode cassette store only appends new interactions to the logical end of
the session and never reorders or mutates earlier interactions. The current
filesystem adapter keeps the full cassette model in memory and rewrites the
single JSON document after each append. This is sufficient for the roadmap
slice because the requirement is deterministic append-only behaviour, not a
journaled `O_APPEND` file format.

### Structural module split (Rust baseline)

Split implementation and test modules to keep Rust source files within the
400-line repository limit while retaining the existing domain and adapter
boundaries. Directory roots now use `mod.rs`; focused private children own JSON
writing, match selection, CLI configuration construction, replay request
preparation, record-stream state, and process output. Existing visibility is
retained, including `pub(super)` helpers and the crate-visible replay contracts
and `RecordAppState::from_config` constructor; function bodies and existing
APIs are preserved.

Extract HTTP and replay-stream tests into private test-only siblings, retain
replay tests under `src/replay_tests/mod.rs`, and keep CLI test support nested
under `tests/cli_layering/`. The integration tests retain their original target
and case names, and the binary output child remains below the existing binary's
subdirectory. Configuration precedence, cursor/consumption semantics, cassette
bytes, stream append boundaries, and output flushing remain unchanged. This
structural decision does not mark further Rust baseline enforcement or roadmap
work complete; earlier implementation decisions retain their historical paths.

2026-10-14 addendum: The chat-completions replay integration-test target keeps
its `pub(super)` record/replay builders and cassette-path decomposition in the
private `tests/chat_completions_replay/harness_config.rs` module, shared by
chat and stream steps through `steps.rs`. The replay-matching target keeps its
`pub(super)` response-ID slot assertion in the private
`tests/replay_matching_modes/helpers.rs` module. These boundaries preserve the
existing integration-test targets and scenario names.

2026-10-15 addendum: The structural split also places adapter-neutral replay
context, response, body and error contracts in `src/replay_types.rs`, while
re-exporting them through `src/replay.rs` with their existing `pub(crate)`
visibility. Construction of record-mode application state from validated
configuration moves to the private `src/server/record_state.rs` child; the
existing `RecordAppState::from_config` API and initialization behaviour remain
unchanged. These focused children support the line limit while preserving
parent re-exports and constructor access. Field visibility remains unchanged.

## Source references

[^1]: `turn2search0` OpenRouter API behaviour and model/provider compatibility
      overview: <https://openrouter.ai/docs/api-reference/overview>.
[^2]: `turn2search1` OpenRouter Server-Sent Events (SSE) streaming behaviour
      and framing guidance:
      <https://openrouter.ai/docs/api-reference/streaming>.
[^3]: `turn2search10` OpenRouter error signalling and error handling guidance:
      <https://openrouter.ai/docs/api-reference/errors>.
[^4]: `turn7search1` OpenAI Chat Completions API reference:
      <https://platform.openai.com/docs/api-reference/chat/create>.
[^5]: `turn7search0` OpenAI Responses API reference:
      <https://platform.openai.com/docs/api-reference/responses>.
[^6]: `turn3search10` Anthropic Messages API streaming reference:
      <https://docs.anthropic.com/en/api/messages-streaming>.
[^7]: `turn3search0` DeepSeek OpenAI-compatible API guidance:
      <https://api-docs.deepseek.com/guides/openai_sdk>.
[^8]: `turn4search1` OrthoConfig loading and precedence documentation:
      <https://docs.rs/ortho_config/latest/ortho_config/>.
[^9]: `turn4search9` OrthoConfig subcommand merge documentation
      (`SubcmdConfigMerge`):
      <https://docs.rs/ortho_config/latest/ortho_config/trait.SubcmdConfigMerge.html>.
[^10]: `turn4search3` OrthoConfig feature flags and file-format support:
       <https://docs.rs/crate/ortho_config/latest/features>.
[^11]: `turn2search7` VidaiMock capability documentation for offline
       provider-compatible mocks, streaming simulation, and chaos primitives
       (source URL not retained in this repository).
[^12]: `turn0search0` WireMock record and playback documentation:
       <https://wiremock.org/docs/record-playback/>.
[^13]: `turn0search1` WireMock proxying documentation:
       <https://wiremock.org/docs/proxying/>.
[^14]: `turn2search2` OpenRouter optional attribution headers (`HTTP-Referer`,
       `X-Title`) documentation (source URL not retained in this repository).
[^15]: `turn0search3` OpenRouter optional attribution headers (`HTTP-Referer`,
       `X-Title`) documentation (source URL not retained in this repository).
[^16]: `turn7search4` OpenAI Responses streaming event model documentation:
       <https://platform.openai.com/docs/api-reference/responses-streaming>.
