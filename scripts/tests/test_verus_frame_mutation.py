"""Tests for the Verus frame-kernel mutation gate.

The gate itself needs the pinned Verus verifier, so these tests cover the parts
that must be correct regardless: every mutation must match the production
kernel exactly once, and a scratch tree must contain the files the proof reads.
A mismatch there would let ``make verus-mutation`` pass without testing
anything.
"""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
REPOSITORY_ROOT = SCRIPTS_DIR.parent
sys.path.insert(0, str(SCRIPTS_DIR))

import verus_frame_mutation as gate  # noqa: E402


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


if __name__ == "__main__":
    unittest.main()
