"""Acceptance checks for the Python interface."""

import inspect
import re
import unittest
from collections.abc import Callable
from pathlib import Path

import pyrmathsht as sht

ROOT = Path(__file__).resolve().parents[2]


def rejected(function: Callable[[], object]) -> sht.ShtError:
    """Return a structured error without an external test dependency."""
    try:
        function()
    except sht.ShtError as error:
        return error
    msg = "expected a structured error"
    raise AssertionError(msg)


class PackageTests(unittest.TestCase):
    """Check the public interface and errors."""

    def test_public_coverage(self) -> None:
        """Given Rust functions, each has a documented, typed Python entry."""
        names = set()
        for source in (ROOT / "src").glob("*.rs"):
            names.update(re.findall(r"^pub (?:const )?fn (\w+)", source.read_text(), re.MULTILINE))
        names.discard("new")
        names.discard("scratch_len")
        # Rust-only Measured/Uncertain forms: not exported, the C and Python forms come with their own task.
        for name in ("legendre_value_u", "apodised_cap_u", "spin_value_u", "synthesis_at_u"):
            names.discard(name)
        for name in names:
            with self.subTest(name=name):
                function = getattr(sht, name)
                assert inspect.getdoc(function)
                signature = inspect.signature(function)
                assert signature.return_annotation is not inspect.Signature.empty
                for parameter in signature.parameters.values():
                    assert parameter.annotation is not inspect.Parameter.empty

    def test_package_metadata(self) -> None:
        """Given Cargo metadata, Python has its version, licences and no dependencies."""
        cargo = (ROOT / "Cargo.toml").read_text()
        project = (ROOT / "python/pyproject.toml").read_text()
        version = re.search(r'^version = "([^\"]+)"', cargo, re.MULTILINE)
        assert version is not None
        assert sht.__version__ == version[1]
        assert f'version = "{version[1]}"' in project
        assert 'requires-python = ">=3.10"' in project
        assert "dependencies = []" in project
        assert (ROOT / "python/LICENSE-MIT").read_bytes() == (ROOT / "LICENSE-MIT").read_bytes()
        assert (ROOT / "python/LICENSE-APACHE").read_bytes() == (
            ROOT / "LICENSE-APACHE"
        ).read_bytes()

    def test_errors(self) -> None:
        """Given rejected inputs, errors retain Rust details."""
        for call, name in (
            (lambda: sht.legendre_value(5, 3, 0.5), "degree"),
            (lambda: sht.spin_column(7, 0, 0.5, 4), "spin"),
            (lambda: sht.polar(0j, [0.1, 0.1, 0]), "value"),
        ):
            error = rejected(call)
            assert isinstance(error, ValueError)
            assert error.name == name
            assert error.kind
            assert error.reason


if __name__ == "__main__":
    unittest.main()
