#!/usr/bin/env -S uv run python
# /// script
# requires-python = ">=3.13"
# dependencies = ["openai==3.71.0", "cyclopts>=2.9"]
# [tool.uv]
# exclude-newer = "2026-12-16"
# ///

"""Stream one chat completion through the harness and report what arrived.

This script is the Python-side half of the representative-client compatibility
check. A Rust test owns the harness lifecycle and the stub upstream; this script
only talks to whatever base URL it is given, so it can be pointed at a
record-mode harness and then at a raw-mode replay harness over the same
cassette.

The official OpenAI Python SDK has its own SSE decoder, so it exercises a
different set of quirks from `eventsource-stream`. Its output is a JSON
document that the Rust test compares across the two runs:

* ``chunks`` — the ``delta.content`` strings the SDK yielded, in order.
* ``done`` — whether the ``[DONE]`` sentinel arrived at the SSE boundary. It is
  observed separately from content, because a stream can carry one without the
  other and iteration also ends normally at HTTP EOF.
* ``error`` — the exception class name when streaming failed, otherwise null.
* ``error_detail`` — the harness's error body when an HTTP error ended the run.

Usage:

    uv run --script tests/sse_clients/openai_python_stream.py \\
        --base-url http://127.0.0.1:8787/v1 --output result.json
"""

from __future__ import annotations

import json
import sys
from collections.abc import AsyncIterator, Iterator
from pathlib import Path
from typing import Annotated, Any

import cyclopts
from openai import DefaultHttpxClient, OpenAI
from openai.types.chat import ChatCompletionChunk

app = cyclopts.App(help="Stream one chat completion and report the SDK's view.")

MODEL = "test"
PROMPT = "hi"


def _build_client(base_url: str) -> OpenAI:
    """Build an SDK client that never trusts ambient proxies or credentials."""
    return OpenAI(
        base_url=base_url,
        api_key="test",
        timeout=10.0,
        max_retries=0,
        http_client=DefaultHttpxClient(trust_env=False),
    )


def _delta_contents(chunk: ChatCompletionChunk) -> list[str]:
    """Return the non-null content deltas in one streamed chunk."""
    return [
        choice.delta.content
        for choice in chunk.choices
        if choice.delta.content is not None
    ]


class _SentinelRecorder:
    """Wraps the SDK's SSE decoder and records whether ``[DONE]`` arrived.

    The SDK consumes the sentinel inside ``Stream.__stream__`` and stops
    iterating, so a caller sees only the chunks. Iteration also ends normally at
    HTTP EOF, so completion of the loop does not prove the sentinel arrived.
    Recording the event on the decoder is the only place the distinction is
    still visible.
    """

    def __init__(self, decoder: Any) -> None:
        """Wrap ``decoder`` and start with the sentinel unobserved."""
        self._decoder = decoder
        self.seen = False

    def iter_bytes(self, iterator: Iterator[bytes]) -> Iterator[Any]:
        """Yield every decoded event, noting the ``[DONE]`` sentinel."""
        for event in self._decoder.iter_bytes(iterator):
            if event.data.startswith("[DONE]"):
                self.seen = True
            yield event

    async def aiter_bytes(self, iterator: AsyncIterator[bytes]) -> AsyncIterator[Any]:
        """Async counterpart of :meth:`iter_bytes`; unused by this script."""
        async for event in self._decoder.aiter_bytes(iterator):
            if event.data.startswith("[DONE]"):
                self.seen = True
            yield event


def _collect_chunks(client: OpenAI) -> tuple[list[str], bool]:
    """Stream one completion, returning the content deltas and ``[DONE]`` receipt.

    Content and the sentinel are observed independently: a stream can carry
    content without a sentinel, and a sentinel without content. The Rust oracle
    compares both fields, so dropping only ``[DONE]`` in replay is visible.
    """
    stream = client.chat.completions.create(
        model=MODEL,
        messages=[{"role": "user", "content": PROMPT}],
        stream=True,
    )
    # The decoder is read when iteration starts, so substituting the recorder
    # here still observes every event the SDK decodes for this stream. The SDK
    # has no public seam for this: ``[DONE]`` is consumed inside ``__stream__``
    # and never reaches the caller.
    recorder = _SentinelRecorder(stream._decoder)
    stream._decoder = recorder
    deltas: list[str] = []
    for chunk in stream:
        if isinstance(chunk, ChatCompletionChunk):
            deltas.extend(_delta_contents(chunk))
    return deltas, recorder.seen


@app.default
def main(
    *,
    base_url: Annotated[str, cyclopts.Parameter(required=True)],
    output: Path,
) -> None:
    """Run one streamed completion and write the observed result as JSON.

    Parameters
    ----------
    base_url : str
        Root the SDK is pointed at, including the ``/v1`` suffix.
    output : pathlib.Path
        File the JSON result is written to, replacing any existing file.

    Notes
    -----
    A streaming failure is recorded in the result rather than raised, so the
    Rust oracle can compare a named failure across the record and replay runs.
    """
    result: dict[str, object] = {
        "chunks": [],
        "done": False,
        "error": None,
        "error_detail": None,
    }
    try:
        chunks, done = _collect_chunks(_build_client(base_url))
        result["chunks"] = chunks
        result["done"] = done
    except Exception as error:  # noqa: BLE001 - the class name is the evidence
        result["error"] = type(error).__name__
        result["error_detail"] = _describe_error(error)

    output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    if result["error"] is not None:
        print(f"SDK reported {result['error']}", file=sys.stderr)
    print(json.dumps(result, sort_keys=True))


def _describe_error(error: BaseException) -> str:
    """Return the response body when the SDK failed on an HTTP status.

    Parameters
    ----------
    error : BaseException
        Exception the SDK raised while streaming.

    Returns
    -------
    str
        The HTTP response body when the exception carries one, otherwise the
        exception's own string form.
    """
    response = getattr(error, "response", None)
    if response is None:
        return str(error)
    body = getattr(response, "text", "")
    return body or str(error)


if __name__ == "__main__":
    app()
