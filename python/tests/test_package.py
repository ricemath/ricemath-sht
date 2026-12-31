"""Acceptance checks for the Python interface."""

import inspect
import re
import unittest
from collections.abc import Callable
from pathlib import Path

import pyrmathsht as sht

ROOT = Path(__file__).resolve().parents[2]


def deferred_uncertainty_forms(document: str, names: set[str]) -> set[str]:
    """Accept only documented, absent uncertainty forms with a Python base function."""
    section = document.split("## Forms with uncertainty that are not in this language yet\n", 1)[1]
    section = section.split("\n## ", 1)[0]
    deferred = set()
    for name, reason in re.findall(r"^\| `([^`]+)` \| ([^|]+) \|$", section, re.MULTILINE):
        base = re.sub(r"_(u|propagate)$", "", name)
        assert base != name, name
        assert name in names, name
        assert hasattr(sht, base), base
        assert not hasattr(sht, name), name
        assert reason.strip() == "Not exported. The Python form comes with its own task.", name
        assert name not in deferred, name
        deferred.add(name)
    return deferred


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
        document = (ROOT / "python/README.md").read_text()
        names.difference_update(deferred_uncertainty_forms(document, names))
        for name in names:
            with self.subTest(name=name):
                function = getattr(sht, name)
                assert inspect.getdoc(function)
                signature = inspect.signature(function)
                assert signature.return_annotation is not inspect.Signature.empty
                for parameter in signature.parameters.values():
                    assert parameter.annotation is not inspect.Parameter.empty

    def test_uncertainty_deferrals_are_strict(self) -> None:
        """Given invalid deferrals, when coverage reads them, then each is rejected."""
        heading = "## Forms with uncertainty that are not in this language yet\n"
        reason = "Not exported. The Python form comes with its own task."
        names = {"legendre_value_u", "synthesis_u", "legendre_value", "missing_u"}
        valid = f"| `legendre_value_u` | {reason} |\n"
        assert deferred_uncertainty_forms(heading + valid, names) == {"legendre_value_u"}
        for row in (
            f"| `legendre_value` | {reason} |\n",
            f"| `synthesis_u` | {reason} |\n",
            f"| `unknown_u` | {reason} |\n",
            f"| `missing_u` | {reason} |\n",
            "| `legendre_value_u` | No reason. |\n",
            valid + valid,
        ):
            with self.subTest(row=row):
                try:
                    deferred_uncertainty_forms(heading + row, names)
                except AssertionError:
                    continue
                msg = "invalid deferral accepted"
                raise AssertionError(msg)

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
