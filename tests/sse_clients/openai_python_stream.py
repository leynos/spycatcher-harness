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
* ``done`` — whether the SDK saw the ``[DONE]`` sentinel.
* ``error`` — the exception class name when streaming failed, otherwise null.
* ``error_detail`` — the harness's error body when an HTTP error ended the run.

Usage:

    uv run --script tests/sse_clients/openai_python_stream.py \\
        --base-url http://127.0.0.1:8787/v1 --output result.json
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Annotated

import cyclopts
from openai import DefaultHttpxClient, OpenAI
from openai.types.chat import ChatCompletionChunk

app = cyclopts.App(help="Stream one chat completion and report the SDK's view.")

MODEL = "test"
PROMPT = "hi"


def build_client(base_url: str) -> OpenAI:
    """Build an SDK client that never trusts ambient proxies or credentials."""
    return OpenAI(
        base_url=base_url,
        api_key="test",
        timeout=10.0,
        max_retries=0,
        http_client=DefaultHttpxClient(trust_env=False),
    )


def delta_contents(chunk: ChatCompletionChunk) -> list[str]:
    """Return the non-null content deltas in one streamed chunk."""
    return [
        choice.delta.content
        for choice in chunk.choices
        if choice.delta.content is not None
    ]


def collect_chunks(client: OpenAI) -> tuple[list[str], bool]:
    """Stream one completion, returning the deltas and whether it completed.

    The SDK stops on `[DONE]`; reaching the end of iteration means the sentinel
    was consumed, so a chunk of any shape counts as completion.
    """
    stream = client.chat.completions.create(
        model=MODEL,
        messages=[{"role": "user", "content": PROMPT}],
        stream=True,
    )
    deltas: list[str] = []
    completed = False
    for chunk in stream:
        if isinstance(chunk, ChatCompletionChunk):
            deltas.extend(delta_contents(chunk))
            completed = True
    return deltas, completed


@app.default
def main(
    *,
    base_url: Annotated[str, cyclopts.Parameter(required=True)],
    output: Path,
) -> None:
    """Run one streamed completion and write the observed result as JSON."""
    result: dict[str, object] = {
        "chunks": [],
        "done": False,
        "error": None,
        "error_detail": None,
    }
    try:
        chunks, done = collect_chunks(build_client(base_url))
        result["chunks"] = chunks
        result["done"] = done
    except Exception as error:  # noqa: BLE001 - the class name is the evidence
        result["error"] = type(error).__name__
        result["error_detail"] = describe_error(error)

    output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    if result["error"] is not None:
        print(f"SDK reported {result['error']}", file=sys.stderr)
    print(json.dumps(result, sort_keys=True))


def describe_error(error: BaseException) -> str:
    """Return the response body when the SDK failed on an HTTP status."""
    response = getattr(error, "response", None)
    if response is None:
        return str(error)
    body = getattr(response, "text", "")
    return body or str(error)


if __name__ == "__main__":
    app()
