"""Check the user pages of the languages: the mark, the Languages line and the footer."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
# Pages that have the full user-page layout (mark, Languages line, footer).
PAGES = ["fortran/README.md", "cobol/README.md"]
UNDER_CONSTRUCTION = ROOT / "docs" / "pages" / "under-construction.md"
FUNCTIONS = ROOT / "docs" / "pages" / "functions.md"
# Pages of a language that must name every function of docs/pages/functions.md.
FUNCTION_PAGES = ["python/README.md", "r/README.md", "cobol/README.md"]
# Names that a language page gives under another name.
ALIASES = {"scratch_len": "grid_scratch_len"}
NOT_HERE = "Not in this language:"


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


def function_sections(text: str) -> dict[str, str]:
    """Return each function name of functions.md with its words after 'In plain words'."""
    text = text.partition("\n## Fortran")[0]
    found = {}
    pattern = r"^### (.+?)\n\n\*\*In plain words:\*\* (.*)$"
    for match in re.finditer(pattern, text, re.MULTILINE):
        for name in match.group(1).split(","):
            found[name.strip()] = match.group(2)
    return found


def check_functions(rel: str, text: str, functions: dict[str, str]) -> list[str]:
    """Return the faults of a page: each function has a section or is on the not-here line."""
    errors = []
    lines = text.splitlines()
    not_here = " ".join(line for line in lines if line.startswith(NOT_HERE))
    headings = [line for line in lines if line.startswith("### ")]
    for name in functions:
        local = ALIASES.get(name, name)
        edge = r"(?<![A-Za-z0-9_])(?:rmc_)?" + re.escape(local) + r"(?![A-Za-z0-9_])"
        in_heading = any(re.search(edge, h) for h in headings)
        in_table = any(
            re.match(r"\|\s*`" + re.escape(local) + r"\(", line) for line in lines
        )
        in_not_here = re.search(r"`" + re.escape(name) + r"`", not_here) is not None
        if not (in_heading or in_table or in_not_here):
            errors.append(
                f"{rel}: function {name} has no section and is not on the line '{NOT_HERE}'"
            )
    for index, line in enumerate(lines):
        match = re.match(r"### (?:rmc_)?(\w+)", line)
        if not match or match.group(1) not in functions:
            continue
        for later in lines[index + 1 : index + 12]:
            if later.startswith("**In plain words:**"):
                if later[len("**In plain words:** ") :] != functions[match.group(1)]:
                    errors.append(
                        f"{rel}: words after 'In plain words' of {match.group(1)}"
                        " differ from functions.md"
                    )
                break
            if later.startswith("### "):
                break
    return errors


def self_test() -> int:
    """Check that the function check passes a good page and fails a bad one."""
    functions = {"alpha": "It does a.", "beta": "It does b."}
    good = (
        "### alpha\n\n**In plain words:** It does a.\n\nNot in this language: `beta`.\n"
    )
    assert check_functions("t.md", good, functions) == []
    missing = "### alpha\n\n**In plain words:** It does a.\n"
    assert len(check_functions("t.md", missing, functions)) == 1
    changed = "### alpha\n\n**In plain words:** It does x.\n\n### rmc_beta\n"
    assert len(check_functions("t.md", changed, functions)) == 1
    near = "### alpha_extra\n\n### beta\n"
    assert len(check_functions("t.md", near, functions)) == 1
    print("PAGES SELF-TEST OK")
    return 0


def main() -> int:
    """Check all pages and return the exit code."""
    errors = []
    for rel in PAGES:
        errors += check(rel)
    functions = function_sections(FUNCTIONS.read_text(encoding="utf-8"))
    for rel in FUNCTION_PAGES:
        page = ROOT / rel
        if page.is_file():
            errors += check_functions(rel, page.read_text(encoding="utf-8"), functions)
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
    sys.exit(self_test() if "--self-test" in sys.argv else main())
