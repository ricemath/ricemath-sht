"""Build a platform wheel with the C library, without build dependencies."""

from __future__ import annotations

import base64
import csv
import hashlib
import io
import os
import re
import shutil
import subprocess
import sys
import sysconfig
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent


def build_wheel(
    wheel_directory: str,
    config_settings: dict[str, str] | None = None,
    metadata_directory: str | None = None,
) -> str:
    """Build the Rust C library offline and place it in a platform wheel."""
    del config_settings, metadata_directory
    project = (HERE / "pyproject.toml").read_text()
    suffix = ".dll" if sys.platform == "win32" else ".dylib" if sys.platform == "darwin" else ".so"
    prefix = "" if sys.platform == "win32" else "lib"
    library = prefix + "ricemath_sht_capi" + suffix
    prebuilt = HERE / "pyrmathsht" / "_lib" / library
    if (ROOT / "Cargo.toml").is_file():
        version = re.search(
            r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE
        )
        if version is None:
            msg = "Cargo.toml has no version"
            raise ValueError(msg)
        release = version[1]
        if f'version = "{release}"' not in project:
            msg = "Python and Rust versions differ"
            raise ValueError(msg)
    else:
        version = re.search(r'^version = "([^"]+)"', project, re.MULTILINE)
        if version is None:
            msg = "pyproject.toml has no version"
            raise ValueError(msg)
        release = version[1]
    content = prebuilt.read_bytes() if prebuilt.is_file() else _compile(library)
    return _write_wheel(wheel_directory, release, library, content)


def _compile(library: str) -> bytes:
    """Compile the C library with Cargo and return its bytes."""
    cargo = shutil.which("cargo")
    if cargo is None:
        msg = "cargo is required to build from source"
        raise RuntimeError(msg)
    subprocess.run(
        [
            cargo,
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--release",
            "--manifest-path",
            str(ROOT / "capi/Cargo.toml"),
        ],
        check=True,
        cwd=ROOT,
    )
    target = Path(os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target")))
    if not target.is_absolute():
        target = ROOT / target
    return (target / "release" / library).read_bytes()


def _write_wheel(wheel_directory: str, release: str, library: str, content: bytes) -> str:
    """Write the wheel with exactly one C library in pyrmathsht/_lib/."""
    platform = sysconfig.get_platform().replace("-", "_").replace(".", "_")
    tag = "py3-none-" + platform
    filename = f"pyrmathsht-{release}-{tag}.whl"
    dist = f"pyrmathsht-{release}.dist-info"
    files = {
        f"pyrmathsht/{path.name}": path.read_bytes()
        for path in (HERE / "pyrmathsht").iterdir()
        if path.suffix in (".py", ".pyi") or path.name in ("py.typed", "assistant.json")
    }
    files["pyrmathsht/_lib/" + library] = content
    for license_file in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        files[dist + "/licenses/" + license_file] = (HERE / license_file).read_bytes()
    metadata = (
        f"Metadata-Version: 2.4\nName: pyrmathsht\nVersion: {release}\n"
        "Summary: Spherical harmonic transforms through the C library\n"
        "Requires-Python: >=3.10\nLicense-Expression: MIT OR Apache-2.0\n"
        "License-File: LICENSE-MIT\nLicense-File: LICENSE-APACHE\n"
        "Description-Content-Type: text/markdown\n\n"
    )
    files[dist + "/METADATA"] = (metadata + (HERE / "README.md").read_text()).encode()
    files[dist + "/WHEEL"] = (
        f"Wheel-Version: 1.0\nGenerator: pyrmathsht\nRoot-Is-Purelib: false\nTag: {tag}\n"
    ).encode()
    records = io.StringIO(newline="")
    writer = csv.writer(records, lineterminator="\n")
    for name, data in files.items():
        digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
        writer.writerow([name, "sha256=" + digest, len(data)])
    writer.writerow([dist + "/RECORD", "", ""])
    files[dist + "/RECORD"] = records.getvalue().encode()
    with zipfile.ZipFile(Path(wheel_directory) / filename, "w", zipfile.ZIP_DEFLATED) as wheel:
        for name, data in files.items():
            wheel.writestr(name, data)
    return filename
