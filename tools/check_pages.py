"""Check the user pages of the languages: the mark, the Languages line and the footer."""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
# Pages that have the full user-page layout (mark, Languages line, footer).
PAGES = ["fortran/README.md", "cobol/README.md"]
UNDER_CONSTRUCTION = ROOT / "docs" / "pages" / "under-construction.md"


def check(rel: str) -> list[str]:
    """Return the faults of one user page."""
    errors = []
    path = ROOT / rel
    if not path.is_file():
        return [f"{rel}: file is missing"]
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    if text.count(MARK) != 1:
        errors.append(f"{rel}: the mark {MARK} must appear exactly once")
    if not any(line.startswith("Languages:") for line in lines[:6]):
        errors.append(f"{rel}: no Languages line near the top")
    if "Licence: MIT OR Apache-2.0." not in lines[-1:] + lines[-3:]:
        errors.append(f"{rel}: no Licence footer at the end")
    return errors


def main() -> int:
    """Check all pages and return the exit code."""
    errors = []
    for rel in PAGES:
        errors += check(rel)
    if UNDER_CONSTRUCTION.is_file():
        language = "fortran"
        for line in UNDER_CONSTRUCTION.read_text(encoding="utf-8").splitlines():
            if line.startswith("#") and language in line.lower():
                errors.append(
                    f"docs/pages/under-construction.md: section for {language} must be removed"
                )
    for e in errors:
        print(e)
    print("PAGES OK" if not errors else "PAGES FAILED")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
