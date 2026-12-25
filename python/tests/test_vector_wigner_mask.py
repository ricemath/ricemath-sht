"""Wigner, mask and vector functions replayed against the common reference files."""

from __future__ import annotations

import unittest
from pathlib import Path

from test_package import rejected

import pyrmathsht as sht

ROOT = Path(__file__).resolve().parents[2]


def rows(path: str, name: str) -> list[tuple[list[str], str]]:
    """Read the rows of one function from a reference file in place."""
    found = []
    for line in (ROOT / path).read_text().splitlines()[2:]:
        c = line.split("\t")
        if c[0] == name:
            found.append((c[1].split(";"), c[3]))
    return found


def numbers(text: str) -> list[float]:
    """Read a comma list."""
    return [float(v) for v in text.split(",")]


class WignerAndMask(unittest.TestCase):
    """Each test replays one group of reference rows with the Rust tolerance."""

    def test_single_symbols_gaunt_and_clebsch_gordan(self) -> None:
        """Given reference rows, the values agree within 1e-14."""
        f = "tests/fixtures/wigner.tsv"
        for a, v in rows(f, "w3j_big"):
            got = sht.wigner_3j(*(int(x) for x in a))
            self.assertAlmostEqual(got, float(v), delta=1e-14)
        for a, v in rows(f, "gaunt"):
            got = sht.gaunt(*(int(x) for x in a))
            self.assertAlmostEqual(got, float(v), delta=1e-14)
        for a, v in rows(f, "cg"):
            got = sht.clebsch_gordan(*(int(x) for x in a))
            self.assertAlmostEqual(got, float(v), delta=1e-14)

    def test_families(self) -> None:
        """Given the family rows, every symbol agrees within 1e-14."""
        for a, v in rows("tests/fixtures/wigner.tsv", "w3j_all"):
            j1, j2, m1, m2 = (int(x) for x in a)
            low, got = sht.wigner_3j_all(j1, j2, m1, m2)
            self.assertEqual(low, sht.wigner_3j_range(j1, j2, m1, m2)[0])
            want = numbers(v)
            self.assertEqual(len(got), len(want))
            self.assertLessEqual(max(abs(g - w) for g, w in zip(got, want, strict=True)), 1e-14)

    def test_mask_matrix_and_solve(self) -> None:
        """Given the mask rows, matrix and solution agree with the reference."""
        f = "tests/fixtures/masked.tsv"
        for a, v in rows(f, "mask_m"):
            got = sht.mask_coupling(numbers(a[1]), int(a[0]))
            diff = max(abs(g - w) for g, w in zip(got, numbers(v), strict=True))
            self.assertLessEqual(diff, 1e-12)
        for a, v in rows(f, "mask_solve"):
            got = sht.decouple(numbers(a[1]), int(a[0]), numbers(a[2]))
            diff = max(abs(g - w) for g, w in zip(got, numbers(v), strict=True))
            self.assertLessEqual(diff, 1e-13)

    def test_vector_round_trip_and_laplacian(self) -> None:
        """Given zero coefficients, the maps are zero; the Laplacian scales degree 1 by -2."""
        north, east = sht.vector_synthesis([0j] * 3, [0j] * 3, 1, 1.0, 1)
        self.assertEqual(max(map(abs, north + east)), 0.0)
        grad, curl = sht.vector_analysis(north, east, 1, 1, 1.0)
        self.assertEqual(len(grad), 3)
        self.assertEqual(len(curl), 3)
        out = sht.laplacian([0j, 1 + 0j, 0j], 1, 2.0)
        self.assertAlmostEqual(out[1].real, -0.5)

    def test_invalid_inputs(self) -> None:
        """Given an invalid argument, the error names it."""
        self.assertEqual(rejected(lambda: sht.gaunt(2000, 1, 1, 0, 0, 0)).name, "l1")
        self.assertEqual(rejected(lambda: sht.wigner_3j(1, 1, 5000, 0, 0, 0)).name, "j3")
        self.assertEqual(rejected(lambda: sht.mask_coupling([1.0], 5000)).name, "top")
        self.assertEqual(rejected(lambda: sht.decouple([0.0], 1, [1.0])).name, "k")


if __name__ == "__main__":
    unittest.main()
