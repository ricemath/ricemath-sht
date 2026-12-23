"""Wheel contract: the library comes from pyrmathsht/_lib/ and is the only one in the wheel."""

import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
ROOT = PYTHON.parent
SUFFIXES = (".so", ".dylib", ".dll")
NAME = (
    "ricemath_sht_capi.dll"
    if sys.platform == "win32"
    else "libricemath_sht_capi." + ("dylib" if sys.platform == "darwin" else "so")
)
BUILD = (
    "import sys; sys.path.insert(0, sys.argv[1]);"
    "import build_backend as b; print(b.build_wheel(sys.argv[2]))"
)
CALL = (
    "import sys; sys.path.insert(0, sys.argv[1]);"
    "import pyrmathsht as s; print(s.legendre_value(0, 0, 0.5))"
)


def built_library() -> Path | None:
    """Return the library that Cargo built, or None."""
    found = ROOT / "target" / "release" / NAME
    return found if found.is_file() else None


def run(*args: str, cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    """Run the current interpreter in isolated mode."""
    return subprocess.run(  # noqa: S603
        [sys.executable, "-I", "-c", *args],
        cwd=cwd,
        capture_output=True,
        text=True,
        check=False,
    )


class WheelContract(unittest.TestCase):
    """Check the loader, the package data and the built wheel."""

    def test_loader_looks_in_lib_first(self) -> None:
        """The loader tries _lib/ before the old place."""
        source = (PYTHON / "pyrmathsht" / "_ffi.py").read_text()
        self.assertLess(source.index('"_lib"'), source.index("here / name)"))

    def test_no_library_is_tracked(self) -> None:
        """No built library is a tracked file."""
        listing = subprocess.run(  # noqa: S603
            ["git", "ls-files", "python"],  # noqa: S607
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        if listing.returncode != 0:
            self.skipTest("git is not available")
        self.assertEqual([n for n in listing.stdout.split() if n.endswith(SUFFIXES)], [])

    def test_wheel_has_one_library_and_works_alone(self) -> None:
        """The wheel holds one library and it works from an empty folder."""
        library = built_library()
        if library is None:
            self.skipTest("no built C library in target/release")
        with tempfile.TemporaryDirectory(prefix="wheel-contract-") as directory:
            work = Path(directory)
            copy = work / "python"
            shutil.copytree(
                PYTHON,
                copy,
                ignore=shutil.ignore_patterns("__pycache__", *(f"*{s}" for s in SUFFIXES)),
            )
            (copy / "pyrmathsht" / "_lib").mkdir()
            shutil.copy(library, copy / "pyrmathsht" / "_lib" / NAME)
            dist = work / "dist"
            dist.mkdir()
            build = run(BUILD, str(copy), str(dist))
            self.assertEqual(build.returncode, 0, build.stderr)
            with zipfile.ZipFile(dist / build.stdout.strip()) as archive:
                libraries = [n for n in archive.namelist() if n.endswith(SUFFIXES)]
                self.assertEqual(libraries, ["pyrmathsht/_lib/" + NAME])
                empty = work / "empty"
                empty.mkdir()
                archive.extractall(empty)
            result = run(CALL, str(empty), cwd=empty)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertAlmostEqual(float(result.stdout), 0.28209479177387814, places=12)


if __name__ == "__main__":
    unittest.main()
