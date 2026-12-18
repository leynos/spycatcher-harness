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

The scratch tree holds only the proof sources. The pinned verifier and its
version file stay in the repository, so the runner is given the repository root
explicitly and the scratch proof by absolute path; the scratch directory is
only its working directory, which keeps compiler output out of the checkout.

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

import re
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
# The verifier's summary line, for example "verification results:: 3 verified,
# 7 errors". The count is parsed exactly rather than substring-matched: a test
# for "0 errors" would accept "10 errors" as a clean run.
RESULT_PATTERN = re.compile(r"verification results::\s*(\d+) verified,\s*(\d+) errors")
# The Makefile supplies the pinned runner without these flags; the gate appends
# both so the pin resolves under the repository and the compile targets the
# scratch copy.
RUNNER_ENV_VAR = "PROVER_RUN"
RESERVED_RUNNER_FLAGS = ("--repo-root", "--proof-file")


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


def runner_template() -> str:
    """Return the caller's verifier invocation, which must omit path flags.

    ``make verus-mutation`` supplies ``PROVER_RUN``: the pinned ``prover-tools
    verus run --no-install-missing`` command without ``--repo-root`` or
    ``--proof-file``. The gate appends both itself, so a template that already
    names them is rejected rather than silently duplicated.
    """
    # Read the same environment plumbum hands to the shell, so the value
    # validated here is the value that runs.
    template = local.env.get(RUNNER_ENV_VAR, "").strip()
    if not template:
        msg = (
            f"{RUNNER_ENV_VAR} is not set; run this gate through "
            "`make verus-mutation`, which supplies the pinned runner"
        )
        raise SystemExit(msg)
    present = [flag for flag in RESERVED_RUNNER_FLAGS if flag in template]
    if present:
        msg = (
            f"{RUNNER_ENV_VAR} must not contain {', '.join(present)}; "
            "the gate supplies them so they name the repository and scratch proof"
        )
        raise SystemExit(msg)
    return template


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


def run_verus(repository: Path, scratch: Path) -> str:
    """Run Verus over the scratch proof and return its combined output.

    The runner resolves ``tools/verus/VERSION`` and the installed verifier under
    ``repository``. The proof file is the scratch copy by absolute path, so the
    ``#[path]`` includes resolve inside the scratch tree, and the scratch
    directory is the working directory, so any compiler output lands there
    rather than in the checkout.
    """
    # Validate the environment here, so an unset or over-specified runner fails
    # with the gate's own diagnostic rather than a confusing shell error.
    runner_template()
    proof_file = scratch / PROOF_RELATIVE_PATH
    command = local["sh"][
        "-c",
        'exec $PROVER_RUN --repo-root "$1" --proof-file "$2"',
        "_",
        str(repository),
        str(proof_file),
    ]
    with local.cwd(scratch):
        try:
            result = command.run(retcode=None)
        except ProcessExecutionError as error:  # pragma: no cover - defensive
            msg = f"could not invoke Verus: {error}"
            raise SystemExit(msg) from error
    return f"{result[1]}\n{result[2]}"


def reported_errors(output: str) -> int | None:
    """Return the verifier's error count, or ``None`` when it never reported.

    The mutation gate and its baseline both need the same three-way reading:
    the run never reached the verifier, it reported a clean result, or it
    reported failures. Keeping the exact parse here means the two callers
    cannot disagree about what the output says, and a multi-digit error count
    cannot pass as zero.
    """
    match = RESULT_PATTERN.search(output)
    return int(match.group(2)) if match else None


def baseline_problem(repository: Path) -> str | None:
    """Return why the unmutated proof is unusable, or ``None`` when it verifies.

    A mutation gate is only meaningful against a proof that passes: if the
    baseline already fails, every mutant fails too, and the control would pass
    without proving anything about the mutants. A run that never reaches the
    verifier is reported as a tooling failure, so a missing pin or install is
    not mistaken for an incomplete proof.
    """
    with tempfile.TemporaryDirectory(prefix="verus-mutation-baseline-") as raw:
        scratch = Path(raw)
        copy_tree(repository, scratch)
        output = run_verus(repository, scratch)
    errors = reported_errors(output)
    if errors is None:
        return f"the verifier never reported results, so this is a tooling failure:\n{output}"
    if errors > 0:
        return (
            "the unmutated proof does not verify, so a mutant's failure would "
            f"not show anything about the mutation; complete EP-M4 first:\n{output}"
        )
    return None


def check_mutation(repository: Path, mutation: Mutation) -> str | None:
    """Return an error message when the mutation is not rejected as required."""
    with tempfile.TemporaryDirectory(prefix=f"verus-mutation-{mutation.name}-") as raw:
        scratch = Path(raw)
        copy_tree(repository, scratch)
        apply_mutation(scratch, mutation)
        output = run_verus(repository, scratch)
    errors = reported_errors(output)
    if errors is None:
        return f"mutation {mutation.name!r}: Verus never reported results:\n{output}"
    if errors == 0:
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

    problem = baseline_problem(root)
    if problem is not None:
        raise SystemExit(problem)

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
