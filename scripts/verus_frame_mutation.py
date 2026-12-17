#!/usr/bin/env -S uv run python
# /// script
# requires-python = ">=3.13"
# dependencies = ["cyclopts>=2.9", "plumbum"]
# ///

"""Confirm each frame-kernel mutant is rejected by Verus.

The proof in ``verus/lib.rs`` is only meaningful if a wrong kernel fails it.
This gate copies the production kernel and proof tree into a scratch directory
that mirrors the repository layout (so the ``#[path]`` include still resolves),
applies one textual mutation at a time, runs Verus, and requires the run to
print a ``verification results::`` line with errors and to name the predicate
the mutation breaks.

Three mutants cover the three ways to get the boundary rule wrong:

* ``crlf-lookahead`` drops the CRLF look-ahead, so a CRLF pair splits and a
  frame ends between CR and LF. It must fail ``frames_sound``.
* ``lf-only-dispatch`` pushes only after LF-terminated blank lines, so a
  lone-CR dispatch point is missed. It must fail ``frames_gap_free``.
* ``drop-final-end`` omits the final push, so the last frame does not reach the
  end of the transcript. It must fail ``frames_terminated``.

Each mutation is asserted to have applied: a silent no-op would let the gate
pass without testing anything.
"""

from __future__ import annotations

import shutil
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

import cyclopts
from plumbum import local
from plumbum.commands.processes import ProcessExecutionError

app = cyclopts.App(
    config=cyclopts.config.Env("INPUT_", command=False),
    help="Run the Verus mutation gate for the SSE frame kernel.",
)

KERNEL_RELATIVE_PATH = Path("src") / "sse_frames.rs"
MACROS_RELATIVE_PATH = Path("src") / "sse_frames_macros.rs"
PROOF_RELATIVE_PATH = Path("verus") / "lib.rs"
RESULT_MARKER = "verification results::"


@dataclass(frozen=True)
class Mutation:
    """One textual change to the kernel and the predicate it must break."""

    name: str
    original: str
    replacement: str
    expected_predicate: str


MUTATIONS: tuple[Mutation, ...] = (
    Mutation(
        name="crlf-lookahead",
        original=(
            "let is_crlf =\n"
            "        transcript.get(cursor) == Some(&b'\\r') "
            "&& transcript.get(cursor + 1) == Some(&b'\\n');"
        ),
        replacement="let is_crlf = false;",
        expected_predicate="frames_sound",
    ),
    Mutation(
        name="lf-only-dispatch",
        original="if cursor == line_start {",
        replacement="if cursor == line_start && byte == b'\\n' {",
        expected_predicate="frames_gap_free",
    ),
    Mutation(
        name="drop-final-end",
        original="if length > 0 && ends.last() != Some(&length) {",
        replacement="if false {",
        expected_predicate="frames_terminated",
    ),
)


def copy_tree(repository: Path, scratch: Path) -> None:
    """Copy the production kernel, its macro file, and the proof tree.

    Only the files the proof reads are copied, so the scratch tree stays small
    and cannot inherit unrelated build state.
    """
    for relative in (KERNEL_RELATIVE_PATH, MACROS_RELATIVE_PATH):
        destination = scratch / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(repository / relative, destination)
    shutil.copytree(repository / "verus", scratch / "verus")


def apply_mutation(scratch: Path, mutation: Mutation) -> None:
    """Apply ``mutation`` to the scratch kernel, requiring it to match once."""
    kernel = scratch / KERNEL_RELATIVE_PATH
    source = kernel.read_text(encoding="utf-8")
    occurrences = source.count(mutation.original)
    if occurrences != 1:
        msg = (
            f"mutation {mutation.name!r} matched {occurrences} times in the kernel; "
            "expected exactly one so the gate cannot silently no-op"
        )
        raise SystemExit(msg)
    kernel.write_text(
        source.replace(mutation.original, mutation.replacement), encoding="utf-8"
    )


def run_verus(scratch: Path) -> str:
    """Run Verus over the scratch proof file and return its combined output."""
    verus_run = local["env"]["-u", "RUSTUP_TOOLCHAIN"]
    command = verus_run["sh"]["-c", 'exec $VERUS_RUN --proof-file verus/lib.rs']
    with local.cwd(scratch):
        try:
            result = command.run(retcode=None)
        except ProcessExecutionError as error:  # pragma: no cover - defensive
            msg = f"could not invoke Verus: {error}"
            raise SystemExit(msg) from error
    return f"{result[1]}\n{result[2]}"


def baseline_verifies(repository: Path) -> bool:
    """Report whether the unmutated proof verifies at all.

    A mutation gate is only meaningful against a proof that passes: if the
    baseline already fails, every mutant fails too, and the control would pass
    without proving anything about the mutants.
    """
    with tempfile.TemporaryDirectory(prefix="verus-mutation-baseline-") as raw:
        scratch = Path(raw)
        copy_tree(repository, scratch)
        output = run_verus(scratch)
    marker_line = output.split(RESULT_MARKER, 1)[1].splitlines()[0] if RESULT_MARKER in output else ""
    return "0 errors" in marker_line


def check_mutation(repository: Path, mutation: Mutation) -> str | None:
    """Return an error message when the mutation is not rejected as required."""
    with tempfile.TemporaryDirectory(prefix=f"verus-mutation-{mutation.name}-") as raw:
        scratch = Path(raw)
        copy_tree(repository, scratch)
        apply_mutation(scratch, mutation)
        output = run_verus(scratch)
    if RESULT_MARKER not in output:
        return (
            f"mutation {mutation.name!r}: Verus never reported results, so a "
            f"compile error could pass the gate:\n{output}"
        )
    if "0 errors" in output.split(RESULT_MARKER, 1)[1].splitlines()[0]:
        return (
            f"mutation {mutation.name!r}: Verus still reported no errors, so the "
            f"proof does not constrain this case:\n{output}"
        )
    if mutation.expected_predicate not in output:
        return (
            f"mutation {mutation.name!r}: Verus failed without naming "
            f"{mutation.expected_predicate!r}:\n{output}"
        )
    return None


@app.default
def main(repository: Path) -> None:
    """Run every mutation and fail if any is not rejected as required."""
    root = repository.resolve()
    if not (root / PROOF_RELATIVE_PATH).is_file():
        msg = f"{root} does not look like the repository root: {PROOF_RELATIVE_PATH} is missing"
        raise SystemExit(msg)

    if not baseline_verifies(root):
        msg = (
            "the unmutated proof does not verify, so a mutant's failure would not "
            "show anything about the mutation; complete EP-M4 first"
        )
        raise SystemExit(msg)

    failures = [
        message
        for mutation in MUTATIONS
        if (message := check_mutation(root, mutation)) is not None
    ]
    if failures:
        print("\n\n".join(failures), file=sys.stderr)
        raise SystemExit(1)
    print(f"verus-mutation: all {len(MUTATIONS)} mutants rejected as expected")


if __name__ == "__main__":
    app()
