"""Compile and run each complete C program of docs/c-api.md; compare its output.

Usage: check_c_page.py LIBRARY_DIR
A complete program is a ~~~c block with `int main`. The ~~~text block after it is its output.
The check fails when the page has no complete program.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(
    r"~~~c\n(.*?)~~~\n(?:\s*\n)?(?:[^\n~]*\n\s*\n)?(?:~~~text\n(.*?)~~~)?", re.DOTALL
)


def main() -> None:
    """Build and run each program."""
    library = Path(sys.argv[1]).resolve()
    text = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    programs = [(m[1], m[2]) for m in BLOCK.finditer(text) if "int main" in m[1]]
    if not programs:
        sys.exit("docs/c-api.md has no complete C program")
    errors = []
    with tempfile.TemporaryDirectory() as work:
        for number, (code, wanted) in enumerate(programs, 1):
            source, binary = Path(work) / f"p{number}.c", Path(work) / f"p{number}"
            source.write_text(code, encoding="utf-8")
            cc = ["cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"]
            cc += [str(ROOT / "capi/include"), str(source), "-L", str(library)]
            cc += ["-lricemath_sht_capi", "-lm", "-o", str(binary)]
            subprocess.run(cc, check=True)  # noqa: S603
            env = {"LD_LIBRARY_PATH": str(library)}
            run = [str(binary)]
            done = subprocess.run(run, capture_output=True, text=True, env=env, check=True)  # noqa: S603
            if not wanted or done.stdout != wanted:
                errors.append(f"program {number}: output {done.stdout!r} is not {wanted!r}")
    if errors:
        sys.exit("\n".join(errors))
    print(f"c page: good, {len(programs)} programs")


if __name__ == "__main__":
    main()
