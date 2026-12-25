"""Build and run each COBOL example of the README that has an Output block.

Usage: check_readme.py <shim.o> <library-folder>. It compares the printed text with the page.
"""

import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
PAIR = re.compile(
    r"```cobol\n((?:(?!```).)*?)```\n\nOutput:\n\n```text\n(.*?)```", re.DOTALL
)


def main(shim: str, libdir: str) -> int:
    """Return 0 when each example prints the shown output."""
    text = (ROOT / "cobol" / "README.md").read_text(encoding="utf-8")
    pairs = PAIR.findall(text)
    if len(pairs) < 4:
        print(f"expected at least 4 examples with output, found {len(pairs)}")
        return 1
    failed = 0
    with tempfile.TemporaryDirectory() as tmp:
        for index, (code, shown) in enumerate(pairs):
            source = pathlib.Path(tmp) / f"example{index}.cob"
            exe = pathlib.Path(tmp) / f"example{index}"
            source.write_text(code, encoding="utf-8")
            subprocess.run(
                [
                    "cobc",
                    "-x",
                    "-fixed",
                    "-I",
                    str(ROOT / "cobol" / "copy"),
                    "-o",
                    str(exe),
                    str(source),
                    shim,
                    f"-L{libdir}",
                    "-l:libricemath_sht_capi.a",
                    "-lm",
                    "-ldl",
                    "-lpthread",
                ],
                check=True,
            )
            got = subprocess.run(
                [str(exe)], check=True, capture_output=True, text=True
            ).stdout
            if got != shown:
                print(f"example {index}: printed {got!r}, page shows {shown!r}")
                failed += 1
    print("COBOL README OK" if not failed else "COBOL README FAILED")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
