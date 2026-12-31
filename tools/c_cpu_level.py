"""Exit 0 when this machine can run code of an x86-64 level, else exit 1.

Usage: python3 -I tools/c_cpu_level.py baseline|x86-64-v3|x86-64-v4
"""

import ctypes
import sys
from pathlib import Path

# Linux flag names that a level needs (on top of the lower level).
V3_FLAGS = {"avx", "avx2", "bmi1", "bmi2", "fma", "movbe", "f16c", "abm"}
V4_FLAGS = {"avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"}
# Windows IsProcessorFeaturePresent codes: AVX2 is 40, AVX-512F is 41.
WINDOWS_CODES = {"x86-64-v3": (40,), "x86-64-v4": (40, 41)}


def linux_flags() -> set[str]:
    """Return the processor flags that /proc/cpuinfo lists."""
    text = Path("/proc/cpuinfo").read_text(encoding="ascii", errors="replace")
    for line in text.splitlines():
        if line.startswith("flags"):
            return set(line.split(":", 1)[1].split())
    return set()


def can_run(level: str) -> bool:
    """Tell if this machine can run code of the level."""
    if level == "baseline":
        return True
    if level not in WINDOWS_CODES:
        return False
    if sys.platform == "win32":
        present = ctypes.windll.kernel32.IsProcessorFeaturePresent  # type: ignore[attr-defined]
        return all(present(code) for code in WINDOWS_CODES[level])
    need = V3_FLAGS | V4_FLAGS if level == "x86-64-v4" else V3_FLAGS
    return need <= linux_flags()


def main(argv: list[str]) -> int:
    """Run the check for the level in argv[1]."""
    if len(argv) != 2:  # noqa: PLR2004 -- program name and one level
        sys.stderr.write(__doc__ or "")
        return 2
    return 0 if can_run(argv[1]) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
