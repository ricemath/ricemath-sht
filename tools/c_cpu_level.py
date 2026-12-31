"""Exit 0 when this machine can run code of an x86-64 level, else exit 1.

Usage: python3 -I tools/c_cpu_level.py baseline|x86-64-v3|x86-64-v4
"""

import sys

# Linux flag names that a level needs (on top of the lower level).
LINUX_FLAGS = {
    "x86-64-v3": ("avx", "avx2", "bmi1", "bmi2", "fma", "movbe", "f16c", "abm"),
    "x86-64-v4": ("avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"),
}
# Windows IsProcessorFeaturePresent codes: AVX2 is 40, AVX-512F is 41.
WINDOWS_CODES = {"x86-64-v3": (40,), "x86-64-v4": (40, 41)}


def linux_flags():
    with open("/proc/cpuinfo", encoding="ascii", errors="replace") as handle:
        for line in handle:
            if line.startswith("flags"):
                return set(line.split(":", 1)[1].split())
    return set()


def can_run(level):
    if level == "baseline":
        return True
    if level not in LINUX_FLAGS:
        return False
    if sys.platform == "win32":
        import ctypes

        present = ctypes.windll.kernel32.IsProcessorFeaturePresent
        return all(present(code) for code in WINDOWS_CODES[level])
    have = linux_flags()
    need = set(LINUX_FLAGS["x86-64-v3"])
    if level == "x86-64-v4":
        need |= set(LINUX_FLAGS["x86-64-v4"])
    return need <= have


def main(argv):
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    return 0 if can_run(argv[1]) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
