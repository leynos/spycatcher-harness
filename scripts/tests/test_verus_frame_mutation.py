"""Tests for the Verus frame-kernel mutation gate.

The gate itself needs the pinned Verus verifier, so these tests cover the parts
that must be correct regardless: every mutation must match the production
kernel exactly once, a scratch tree must contain the files the proof reads, and
the runner must be invoked against the repository's pin with the scratch proof.
A mismatch there would let ``make verus-mutation`` pass, or fail misleadingly,
without testing anything. The baseline cases pin the difference between a
tooling failure and an incomplete proof.
"""

from __future__ import annotations

import contextlib
import sys
import tempfile
import unittest
from collections.abc import Generator
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
REPOSITORY_ROOT = SCRIPTS_DIR.parent
sys.path.insert(0, str(SCRIPTS_DIR))

# The gate is a sibling script rather than an installed package, so its
# directory has to join `sys.path` first; that ordering is why the import
# cannot sit with the others at the top of the file.
import verus_frame_mutation as gate  # noqa: E402


@contextlib.contextmanager
def runner_environment(template: str | None) -> Generator[None]:
    """Set or clear ``PROVER_RUN`` in plumbum's environment for one test.

    The production value arrives before the process starts, so it is read from
    plumbum's snapshot rather than the live ``os.environ``.
    """
    previous = gate.local.env.get(gate.RUNNER_ENV_VAR)
    if template is None:
        gate.local.env.pop(gate.RUNNER_ENV_VAR, None)
    else:
        gate.local.env[gate.RUNNER_ENV_VAR] = template
    try:
        yield
    finally:
        if previous is None:
            gate.local.env.pop(gate.RUNNER_ENV_VAR, None)
        else:
            gate.local.env[gate.RUNNER_ENV_VAR] = previous


class MutationMatchTests(unittest.TestCase):
    """Every mutation must match the production kernel exactly once."""

    def test_every_mutation_matches_once(self) -> None:
        """Each ``original`` string must occur exactly once in the kernel."""
        kernel = (REPOSITORY_ROOT / gate.KERNEL_RELATIVE_PATH).read_text(
            encoding="utf-8"
        )
        for mutation in gate.MUTATIONS:
            with self.subTest(mutation=mutation.name):
                self.assertEqual(
                    kernel.count(mutation.original),
                    1,
                    f"{mutation.name!r} must match the kernel exactly once",
                )

    def test_every_mutation_changes_the_kernel(self) -> None:
        """No mutation may be an identity rewrite."""
        for mutation in gate.MUTATIONS:
            with self.subTest(mutation=mutation.name):
                self.assertNotEqual(mutation.original, mutation.replacement)

    def test_each_mutation_names_a_distinct_predicate(self) -> None:
        """The three postconditions are each covered by at least one mutant."""
        predicates = {mutation.expected_predicate for mutation in gate.MUTATIONS}
        self.assertEqual(
            predicates,
            {"frames_sound", "frames_gap_free", "frames_terminated"},
            "each mutation must target a different postcondition",
        )


class ScratchTreeTests(unittest.TestCase):
    """The scratch tree must contain everything the proof includes."""

    def test_copy_tree_includes_kernel_macros_and_proof(self) -> None:
        """A scratch copy holds the kernel, its macro file, and the proof tree."""
        with tempfile.TemporaryDirectory() as raw:
            scratch = Path(raw)
            gate.copy_tree(REPOSITORY_ROOT, scratch)

            self.assertTrue((scratch / gate.KERNEL_RELATIVE_PATH).is_file())
            self.assertTrue((scratch / gate.MACROS_RELATIVE_PATH).is_file())
            self.assertTrue((scratch / gate.PROOF_RELATIVE_PATH).is_file())

    def test_apply_mutation_rejects_a_non_matching_pattern(self) -> None:
        """A pattern that does not match aborts rather than no-opping."""
        with tempfile.TemporaryDirectory() as raw:
            scratch = Path(raw)
            gate.copy_tree(REPOSITORY_ROOT, scratch)
            mutation = gate.Mutation(
                name="absent",
                original="this text is not in the kernel",
                replacement="unused",
                expected_predicate="frames_sound",
            )
            with self.assertRaises(SystemExit):
                gate.apply_mutation(scratch, mutation)

    def test_apply_mutation_rewrites_the_kernel(self) -> None:
        """An applied mutation appears verbatim in the scratch kernel."""
        with tempfile.TemporaryDirectory() as raw:
            scratch = Path(raw)
            gate.copy_tree(REPOSITORY_ROOT, scratch)
            mutation = gate.MUTATIONS[0]
            gate.apply_mutation(scratch, mutation)
            rewritten = (scratch / gate.KERNEL_RELATIVE_PATH).read_text(
                encoding="utf-8"
            )
            self.assertIn(mutation.replacement, rewritten)
            self.assertNotIn(mutation.original, rewritten)


class RunnerInvocationTests(unittest.TestCase):
    """The runner must resolve the pin in the repository, not the scratch tree."""

    def test_runner_template_requires_the_variable(self) -> None:
        """An unset runner aborts with the gate's diagnostic."""
        with runner_environment(None), self.assertRaises(SystemExit):
            gate.runner_template()

    def test_runner_template_rejects_supplied_path_flags(self) -> None:
        """A runner that already names either path flag is rejected."""
        for flag in gate.RESERVED_RUNNER_FLAGS:
            with self.subTest(flag=flag):
                template = f"prover-tools verus run {flag} value"
                with runner_environment(template), self.assertRaises(SystemExit):
                    gate.runner_template()

    def test_run_verus_compiles_the_scratch_copy_under_the_repository_pin(
        self,
    ) -> None:
        """The runner sees the repository root and the scratch proof by path."""
        with tempfile.TemporaryDirectory() as raw:
            scratch = Path(raw) / "scratch"
            gate.copy_tree(REPOSITORY_ROOT, scratch)
            fake_runner = Path(raw) / "fake-prover"
            fake_runner.write_text(
                '#!/bin/sh\nprintf "%s\\n" "$PWD" "$@"\n', encoding="utf-8"
            )
            fake_runner.chmod(0o755)
            with runner_environment(str(fake_runner)):
                output = gate.run_verus(REPOSITORY_ROOT, scratch)

        arguments = output.strip().splitlines()
        self.assertEqual(
            arguments[0],
            str(scratch),
            "Verus must run inside the scratch tree so output stays out of the checkout",
        )
        self.assertEqual(
            arguments[1:],
            [
                "--repo-root",
                str(REPOSITORY_ROOT),
                "--proof-file",
                str(scratch / gate.PROOF_RELATIVE_PATH),
            ],
            "the pin must resolve in the repository and the proof in the scratch tree",
        )


def fake_prover(directory: Path, body: str) -> Path:
    """Write a fake verifier that prints ``body`` and return its path."""
    path = directory / "fake-prover"
    path.write_text(f"#!/bin/sh\nprintf '%s\\n' '{body}'\n", encoding="utf-8")
    path.chmod(0o755)
    return path


class BaselineDiagnosisTests(unittest.TestCase):
    """A broken toolchain must not be reported as an incomplete proof."""

    def run_baseline(self, body: str) -> str | None:
        """Run the baseline against a fake verifier printing ``body``."""
        with tempfile.TemporaryDirectory() as raw:
            with runner_environment(str(fake_prover(Path(raw), body))):
                return gate.baseline_problem(REPOSITORY_ROOT)

    def baseline_diagnostic(self, body: str) -> str:
        """Return the diagnostic, failing the test when there is none."""
        problem = self.run_baseline(body)
        if problem is None:
            self.fail(f"the baseline accepted {body!r}, which it must reject")
        return problem

    def test_a_verifier_that_never_reports_is_a_tooling_failure(self) -> None:
        """Output without a results marker names tooling, not the proof."""
        problem = self.baseline_diagnostic("error: verus binary not found")
        self.assertIn("tooling failure", problem)

    def test_a_failing_baseline_names_ep_m4(self) -> None:
        """A real verification failure points at the incomplete proof."""
        problem = self.baseline_diagnostic("verification results:: 12 verified, 1 errors")
        self.assertIn("EP-M4", problem)

    def test_a_verifying_baseline_reports_no_problem(self) -> None:
        """A zero-error results line passes the baseline guard."""
        problem = self.run_baseline("verification results:: 13 verified, 0 errors")
        self.assertIsNone(problem, "a verifying baseline must let the mutants run")

    def test_multi_digit_error_counts_are_not_read_as_zero(self) -> None:
        """A count such as 10 or 20 must not match a zero-error test."""
        for count in (10, 20):
            with self.subTest(count=count):
                problem = self.baseline_diagnostic(
                    f"verification results:: 3 verified, {count} errors"
                )
                self.assertIn("EP-M4", problem)


class ErrorCountTests(unittest.TestCase):
    """The verifier's error count is parsed exactly, not substring-matched."""

    def test_counts_are_read_as_integers(self) -> None:
        """Each reported count yields that number, not a truthiness flag."""
        for count in (0, 1, 7, 10, 20):
            with self.subTest(count=count):
                output = f"verification results:: 3 verified, {count} errors"
                self.assertEqual(gate.reported_errors(output), count)

    def test_output_without_a_result_line_reports_nothing(self) -> None:
        """A compile error or a missing verifier yields ``None``."""
        self.assertIsNone(gate.reported_errors("error: verus binary not found"))

    def test_a_mutant_with_ten_errors_is_rejected(self) -> None:
        """Ten errors count as failures, so the mutant is accepted as rejected."""
        with tempfile.TemporaryDirectory() as raw:
            with runner_environment(
                str(
                    fake_prover(
                        Path(raw),
                        "verification results:: 3 verified, 10 errors; "
                        "frames_sound at the end of the body",
                    )
                )
            ):
                problem = gate.check_mutation(REPOSITORY_ROOT, gate.MUTATIONS[0])
        self.assertIsNone(
            problem, "a mutant with ten errors and the named predicate must pass"
        )


if __name__ == "__main__":
    unittest.main()
