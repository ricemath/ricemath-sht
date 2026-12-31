"""Check number selection against the shared number-form contract."""

import contextlib
import csv
import sys
import unittest
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

import pyrmathsht as sht
from pyrmathsht import _ffi
from pyrmathsht._number_forms import FORMS

ROOT = Path(__file__).resolve().parents[2]


@contextlib.contextmanager
def raises(error: type[Exception]):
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
                if row[form] != "-":
                    assert row["function"] + "_" + form in FORMS
        assert _ffi.integer(1, "count") == 1


if __name__ == "__main__":
    unittest.main()
