"""Run each example named in docs/pages/examples.md and compare its output with the page.

Standard library only, no network. Usage: check_examples.py [--self-test]
"""

import re
import shutil
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"<!-- example: ([a-z_]+) -->\n```text\n(.*?)```", re.DOTALL)
MINIMUM = 3


def blocks(text: str) -> dict[str, str]:
    """Return the expected output of each example named in the page text."""
    return dict(BLOCK.findall(text))


def run(name: str) -> str:
    """Run one example and return its standard output."""
    cargo = shutil.which("cargo") or "cargo"
    done = subprocess.run(
        [cargo, "run", "--offline", "--locked", "--quiet", "--example", name],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    return done.stdout


def check(text: str, runner: Callable[[str], str] = run) -> list[str]:
    """Return the problems of the page text: too few examples, a missing file, a wrong output."""
    found = blocks(text)
    out = [] if len(found) >= MINIMUM else [f"examples page: fewer than {MINIMUM} examples"]
    for name, want in found.items():
        if runner(name) != want:
            out.append(f"{name}: output differs from docs/pages/examples.md")
    return out


def self_test() -> None:
    """Check the checker on a good page and on a bad page."""
    page = "".join(f"<!-- example: e{"abc"[i]} -->\n```text\nx{"abc"[i]}\n```\n" for i in range(3))
    assert check(page, lambda n: f"x{n[1:]}\n") == []
    assert len(check(page, lambda _n: "bad\n")) == 3
    assert check("", lambda _n: "") == ["examples page: fewer than 3 examples"]


def main() -> int:
    """Run the checks."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    problems = check((ROOT / "docs/pages/examples.md").read_text(encoding="utf-8"))
    for line in problems:
        print(line)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
