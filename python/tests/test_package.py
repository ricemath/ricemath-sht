"""Acceptance checks for the Python interface."""

import inspect
import re
import unittest
from pathlib import Path

import pyrmathsht as sht
import pytest

ROOT = Path(__file__).resolve().parents[2]


class PackageTests(unittest.TestCase):
    """Check the public interface and errors."""

    def test_public_coverage(self) -> None:
        """Given Rust functions, each has a documented, typed Python entry."""
        names = set()
        for source in (ROOT / "src").glob("*.rs"):
            names.update(
                re.findall(
                    r"^pub (?:const )?fn (\w+)", source.read_text(), re.MULTILINE
                )
            )
        names.discard("new")
        names.discard("scratch_len")
        for name in names:
            with self.subTest(name=name):
                function = getattr(sht, name)
                assert inspect.getdoc(function)
                signature = inspect.signature(function)
                assert signature.return_annotation is not inspect.Signature.empty
                for parameter in signature.parameters.values():
                    assert parameter.annotation is not inspect.Parameter.empty

    def test_errors(self) -> None:
        """Given rejected inputs, errors retain Rust details."""
        for call, name in [
            (lambda: sht.legendre_value(5, 3, 0.5), "degree"),
            (lambda: sht.spin_column(7, 0, 0.5, 4), "spin"),
            (lambda: sht.polar(0j, [0.1, 0.1, 0]), "value"),
        ]:
            with pytest.raises(sht.ShtError) as caught:
                call()
            error = caught.value
            assert isinstance(error, ValueError)
            assert error.name == name
            assert error.kind
            assert error.reason


if __name__ == "__main__":
    unittest.main()
