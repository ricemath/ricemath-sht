"""Build and check the wheel in an isolated temporary directory."""

from __future__ import annotations

import importlib
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(HERE))


def main() -> int:
    """Test installed wheel contents without pip or a network request."""
    build_backend = importlib.import_module("build_backend")

    with tempfile.TemporaryDirectory(prefix="pyrmathsht-") as directory:
        name = build_backend.build_wheel(directory)
        wheel_path = Path(directory) / name
        with zipfile.ZipFile(wheel_path) as wheel:
            names = wheel.namelist()
            assert any(name.endswith("/py.typed") for name in names)
            assert any(name.endswith("/LICENSE-MIT") for name in names)
            assert any(name.endswith("/LICENSE-APACHE") for name in names)
            for licence in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
                member = next(n for n in names if n.endswith("/licenses/" + licence))
                assert wheel.read(member) == (ROOT / licence).read_bytes(), licence
            assert any(name.endswith((".so", ".dll", ".dylib")) for name in names)
            wheel.extractall(directory)
        sys.path.insert(0, directory)
        pyrmathsht = importlib.import_module("pyrmathsht")

        package_file = pyrmathsht.__file__
        assert package_file is not None
        assert Path(package_file).is_relative_to(directory)
        tests = unittest.defaultTestLoader.discover(str(HERE / "tests"))
        result = unittest.TextTestRunner(verbosity=2).run(tests)
        return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    raise SystemExit(main())
