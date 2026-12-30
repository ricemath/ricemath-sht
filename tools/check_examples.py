"""Read the examples of docs/pages/examples.md for the gate.

Standard library only, no network. Usage:
  check_examples.py --list          print the name of each example (at least three)
  check_examples.py --show NAME     print the expected output of one example
  check_examples.py --self-test
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"<!-- example: ([a-z_]+) -->\n```text\n(.*?)```", re.DOTALL)
MINIMUM = 3


def blocks(text: str) -> dict[str, str]:
    """Return the expected output of each example named in the page text."""
    return dict(BLOCK.findall(text))


def self_test() -> None:
    """Check the reader on a page text."""
    page = "".join(f"<!-- example: {n} -->\n```text\nx {n}\n```\n" for n in "abc")
    assert blocks(page) == {"a": "x a\n", "b": "x b\n", "c": "x c\n"}
    assert blocks("") == {}


def main() -> int:
    """Run the command of the arguments."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    found = blocks((ROOT / "docs/pages/examples.md").read_text(encoding="utf-8"))
    if len(found) < MINIMUM:
        sys.stderr.write(f"examples page: fewer than {MINIMUM} examples\n")
        return 1
    if "--show" in sys.argv:
        name = sys.argv[sys.argv.index("--show") + 1]
        sys.stdout.write(found.get(name, ""))
        return 0 if name in found else 1
    sys.stdout.write("".join(f"{name}\n" for name in found))
    return 0


if __name__ == "__main__":
    sys.exit(main())
