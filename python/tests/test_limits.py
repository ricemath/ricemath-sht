"""Check Python limits against the Rust library with small outputs."""

import math
import re
import unittest
from pathlib import Path

import pyrmathsht as sht
from pyrmathsht._ffi import call


class LimitTests(unittest.TestCase):
    """Check the last supported degree and the next degree in each group."""

    def test_max_degree_matches_rust(self) -> None:
        """Given the Rust constant, when read, then Python has the same limit."""
        root = Path(__file__).resolve().parents[2]
        source = (root / "src/legendre.rs").read_text()
        limit = re.search(r"^pub const MAX_DEGREE: usize = (\d+);", source, re.MULTILINE)
        assert limit is not None
        assert sht.MAX_DEGREE == int(limit[1])

    def test_legendre_degree_boundary(self) -> None:
        """Given degree 16384, when evaluated, then Python returns the Rust value."""
        degree = 16384
        expected = call("legendre_value", m=0, degree=degree, x=1.0, out=1)["out"][0]
        assert math.isfinite(expected)
        assert sht.legendre_value(0, degree, 1.0) == expected
        assert sht.legendre_column(degree, 1.0, 1) == [
            sht.legendre_value(degree, degree, 1.0)
        ]
        with self.assertRaises(sht.ShtError):
            sht.legendre_value(0, degree + 1, 1.0)
        with self.assertRaises(sht.ShtError):
            sht.legendre_column(degree + 1, 1.0, 1)
        with self.assertRaises(sht.ShtError):
            sht.legendre_column(degree, 1.0, 2)

    def test_scalar_degree_boundary(self) -> None:
        """Given scalar limits, when indexed or sized, then only supported degrees pass."""
        degree = 16384
        assert sht.coefficient_index(degree, degree, 0) == degree
        grid = sht.Grid("gauss_legendre", degree + 1, 2 * degree + 1)
        assert sht.grid_scratch_len(grid, degree) > 0
        with self.assertRaises(sht.ShtError):
            sht.coefficient_index(degree + 1, degree, 0)
        with self.assertRaises(sht.ShtError):
            sht.grid_scratch_len(grid, degree + 1)
        for std_dev in (None, 0.0):
            with self.subTest(std_dev=std_dev):
                with self.assertRaises(sht.ShtError) as caught:
                    sht.power_spectrum([], degree, std_dev)
                assert caught.exception.kind == "length"
                assert caught.exception.name == "coefficients"
                with self.assertRaises(sht.ShtError) as caught:
                    sht.power_spectrum([], degree + 1, std_dev)
                assert caught.exception.name == "top"

    def test_spin_degree_boundary(self) -> None:
        """Given spin degrees 4096 and 4097, when called, then only 4096 passes."""
        degree = 4096
        value = sht.spin_value(0, 0, degree, 0.5)
        assert math.isfinite(value)
        assert sht.spin_column(0, 0, 0.5, degree + 1)[-1] == value
        assert sht.spin_coefficient_index(degree, 0, 0) >= 0
        for function in (
            lambda: sht.spin_value(0, 0, degree + 1, 0.5),
            lambda: sht.spin_column(0, 0, 0.5, degree + 2),
            lambda: sht.spin_coefficient_index(degree + 1, 0, 0),
        ):
            with self.assertRaises(sht.ShtError):
                function()

    def test_rotation_degree_boundary(self) -> None:
        """Given rotation limits, when coefficients are empty, then degree is checked."""
        for std_dev in (None, 0.0):
            with self.subTest(std_dev=std_dev):
                with self.assertRaises(sht.ShtError) as caught:
                    sht.rotate([], 1024, 0.0, 0.0, 0.0, std_dev)
                assert caught.exception.kind == "length"
                assert caught.exception.name == "coefficients"
                with self.assertRaises(sht.ShtError) as caught:
                    sht.rotate([], 1025, 0.0, 0.0, 0.0, std_dev)
                assert caught.exception.name == "top"
        with self.assertRaises(sht.ShtError) as caught:
            sht.wigner_d(1025, 0.0)
        assert caught.exception.name == "l"

    def test_equal_area_boundary(self) -> None:
        """Given n_side 4096 and 4097, when counted, then only 4096 passes."""
        assert sht.equal_area_pixels(4096) == 12 * 4096**2
        with self.assertRaises(sht.ShtError) as caught:
            sht.equal_area_pixels(4097)
        assert caught.exception.name == "n_side"
