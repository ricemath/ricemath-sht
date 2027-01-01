"""Check number selection against the shared number-form contract."""

import contextlib
import csv
import importlib
import struct
import sys
import unittest
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

import pyrmathsht as sht
from pyrmathsht import _ffi
from pyrmathsht._number_forms import EXPLICIT, FORMS
from pyrmathsht._numbers import explicit_f32

ROOT = Path(__file__).resolve().parents[2]


@contextlib.contextmanager
def raises(error: type[Exception]) -> Iterator[None]:
    """Require the error type without a third-party test dependency."""
    try:
        yield
    except error:
        return
    msg = "expected a rejected input"
    raise AssertionError(msg)


class NumberFormsTests(unittest.TestCase):
    """Given typed arguments, select the declared ABI without losing integers."""

    def test_large_integer(self) -> None:
        """Given a rounded ratio, when 2^53+1 is passed, then reject it."""
        with raises(sht.ShtError):
            sht.apodised_cap(0, 2**53 + 1, 1)
        with raises(sht.ShtError):
            sht.apodised_cap(0.0, 2**53 + 1, 1.0)

    def test_fraction_and_mixed(self) -> None:
        """Given rational or mixed inputs, then match the existing float result."""
        expected = sht.apodised_cap(0.75, 1.0, 0.5)
        assert sht.apodised_cap(Fraction(3, 4), 1, Fraction(1, 2)) == expected
        assert sht.apodised_cap(0.75, 1, Fraction(1, 2)) == expected
        with raises(ZeroDivisionError):
            sht.apodised_cap(Fraction(1, 0), 1, 1)

    def test_bool(self) -> None:
        """Given booleans in real or integer slots, then reject them."""
        for arguments in ((False, 1.0, 0.5), (0.0, True, 0.5)):
            with raises(sht.ShtError):
                sht.apodised_cap(*arguments)
        with raises(sht.ShtError):
            sht.legendre_value(m=True, degree=1, x=0.0)

    def test_no_numpy_import(self) -> None:
        """Given float calls, then no numpy import is needed."""
        with patch.dict(sys.modules, {"numpy": None}):
            assert sht.apodised_cap(0.75, 1.0, 0.5) >= 0

    def test_coverage(self) -> None:
        """Given the index, then every form is bound or has a page reason."""
        with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
            rows = list(csv.DictReader(stream, delimiter="\t"))
        for row in rows:
            for form in ("f32", "ratio"):
                export = row["function"] + "_" + form
                if row[form] != "-":
                    assert export in FORMS
                else:
                    assert export not in FORMS
        assert _ffi.integer(1, "count") == 1
        page = (ROOT / "python/README.md").read_text(encoding="utf-8")
        for row in rows:
            if row["ratio"] == "-" and row["f32"] != "-":
                assert "`" + row["function"] + "`" in page
        for name in EXPLICIT:
            assert callable(getattr(sht, name + "_f32"))
            assert name + "_f32" in sht.__all__


# These are binding calls for the examples in the shared list. Counts replace
# output buffers, and the binding provides all work storage.
CASES = {
    "legendre_column": (0, 1.0, 3),
    "legendre_value": (1, 1, 0.0),
    "mask_coupling": ([1.0, 0.0, 0.0], 1),
    "bin_matrix": ([1.0, 0.0, 0.0, 1.0], 1, [0, 2]),
    "bin_spectrum": ([1.0, 3.0, 5.0, 7.0], [0, 2, 4]),
    "decouple": ([2.0, 0.0, 0.0, 4.0], 2, [2.0, 2.0]),
    "apodised_cap": (0.75, 1.0, 0.5),
    "apodised_cap_spectrum": (1.0, 0.0, 0),
    "gauss_legendre_rings": (1,),
    "ring_weights": (sht.Grid("gauss_legendre", 1),),
    "wigner_d": (0, 0.5),
    "rotate": ([2 + 0j], 0, 0.1, 0.2, 0.3),
    "power_spectrum": ([2 + 0j], 0),
    "spin_column": (0, 0, 1.0, 2),
    "spin_value": (0, 0, 0, 1.0),
    "equal_area_rings": (1,),
    "spin_synthesis": (0, [0j], 0, 1),
    "spin_analysis": (0, [0j] * 12, 1, 0),
    "spin_analysis_refined": (0, [0j] * 12, 1, 0, 0),
    "synthesis_at": ([1 + 0j], 0, 0.0, 0.0),
    "synthesis": ([1 + 0j], 0, sht.Grid("gauss_legendre", 1, 1)),
    "analysis": ([1.0], sht.Grid("gauss_legendre", 1, 1), 0),
    "polar": (1 + 0j, [0.0, 0.0, 0.0]),
    "vector_synthesis": ([0j] * 3, [0j] * 3, 1, 1.0, 1),
    "gradient_field": ([0j] * 3, 1, 1.0, 1),
    "vector_analysis": ([0.0] * 12, [0.0] * 12, 1, 1, 1.0, 1),
    "divergence": ([0.0] * 12, [0.0] * 12, 1, 1, 1.0, 1),
    "vertical_curl": ([0.0] * 12, [0.0] * 12, 1, 1, 1.0, 1),
    "laplacian": ([1 + 0j] * 6, 2, 2.0),
    "inverse_laplacian": ([1 + 0j] * 6, 2, 1.0),
    "gaussian_smooth": ([1 + 0j] * 3, 1, 1.0, 0.0),
    "wigner_3j": (0, 0, 0, 0, 0, 0),
    "wigner_3j_all": (0, 0, 0, 0),
    "clebsch_gordan": (0, 0, 0, 0, 0, 0),
    "gaunt": (0, 0, 0, 0, 0, 0),
}


def flatten(value: object) -> list[complex]:
    """Flatten binding results for a numeric comparison."""
    if isinstance(value, (list, tuple)):
        return [number for item in value for number in flatten(item)]
    assert isinstance(value, (int, float, complex, Fraction))
    return [complex(value)]


class FormExamplesTests(unittest.TestCase):
    """Compare each declared form to the corresponding plain example."""

    def test_each_example(self) -> None:
        """Given every form, when its example runs, then it matches plain values."""
        for export in FORMS:
            name, form = export.rsplit("_", 1)
            uncertain = name.endswith("_u")
            name = name.removesuffix("_u")
            assert name in CASES, export
            function = getattr(sht, name)
            args = CASES[name]
            deviation = [0.0, 0.0] if name == "decouple" else 0.0
            options = {"std_dev": deviation} if uncertain else {}
            plain = flatten(function(*args, **options))
            with self.subTest(export=export):
                if form == "ratio":
                    actual = function(
                        *(Fraction(str(a)) if isinstance(a, float) else a for a in args)
                    )
                else:
                    actual = explicit_f32(function)(*args, **options)
                for got, expected in zip(flatten(actual), plain, strict=True):
                    assert abs(got - expected) <= 2e-6 * max(1, abs(expected)), export

    def test_plain_bits(self) -> None:
        """Given plain float calls, then every result keeps the original ABI bits."""
        for name, args in CASES.items():
            function = getattr(sht, name)
            for measured in (False, True):
                if measured and name + "_u_f32" not in FORMS:
                    continue
                deviation = [0.0, 0.0] if name == "decouple" else 0.0
                options = {"std_dev": deviation} if measured else {}
                with self.subTest(function=name, measured=measured):
                    # Bypass number selection to call the original f64 ABI.
                    with patch("pyrmathsht._ffi.select", side_effect=lambda name, *_: name):
                        expected = flatten(function(*args, **options))
                    actual = flatten(function(*args, **options))
                    assert [struct.pack("dd", v.real, v.imag) for v in actual] == [
                        struct.pack("dd", v.real, v.imag) for v in expected
                    ]

    def test_integer_forms(self) -> None:
        """Given each rounded scalar form, then exact integers use checked calls."""
        for export in FORMS:
            if not export.endswith("_ratio"):
                continue
            name = export.removesuffix("_ratio")
            args = CASES[name]
            integers = tuple(int(a) if isinstance(a, float) else a for a in args)
            floats = tuple(float(int(a)) if isinstance(a, float) else a for a in args)
            function = getattr(sht, name)
            with self.subTest(export=export):
                assert function(*integers) == function(*floats)
                for index, argument in enumerate(args):
                    if isinstance(argument, float):
                        invalid = list(integers)
                        invalid[index] = 2**53 + 1
                        with raises(sht.ShtError):
                            function(*invalid)

    def test_f32_dispatch(self) -> None:
        """Given numpy scalars, then use native f32 rather than f64 arithmetic."""
        try:
            np = importlib.import_module("numpy")
        except ImportError:
            self.skipTest("numpy is optional")

        expected = _ffi.call("apodised_cap_f32", theta=0.75, radius=1.0, width=0.5, out=1)["out"][0]
        assert sht.apodised_cap(np.float32(0.75), np.float32(1), np.float32(0.5)) == expected
        assert sht.bin_spectrum([np.float32(1), np.float32(3)], [0, 2]) == [2.0]

    def test_f32_overflow(self) -> None:
        """Given a value above f32 range, then reject it before native truncation."""
        with raises(sht.ShtOverflowError):
            explicit_f32(sht.apodised_cap)(0.0, 1e100, 1.0)


if __name__ == "__main__":
    unittest.main()
