"""Check the user pages of the languages: the mark, the Languages line and the footer."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
NEEDED = ("README.md", "docs/pages/functions.md", "docs/pages/under-construction.md")
FOLDERS = {
    "capi": ("docs/c-api.md",),
    "wasm": ("wasm/js/README.md",),
    "python": ("python/README.md",),
    "go": ("go/README.md",),
    "ada": ("ada/README.md", "docs/ada.md"),
    "r": ("r/README.md",),
    "java": ("java/README.md",),
    "csharp": ("csharp/README.md",),
    "fortran": ("fortran/README.md",),
    "cobol": ("cobol/README.md",),
    "perl": ("perl/README.md", "docs/perl.md"),
    "matlab": ("matlab/README.md", "docs/matlab.md"),
    "excel": ("excel/README.md", "docs/excel.md"),
    "excel-xll": ("excel-xll/README.md", "docs/excel-xll.md"),
}
# Pages of the languages that have no package yet. Each has its own folder and page.
PREPARING = ("kotlin", "php", "swift", "vb")
IN_PREPARATION = "<!-- package: in preparation -->"
PARTS = ("**Languages:**", "justanyone.com", "LICENSE-MIT", "LICENSE-APACHE")
BANNED = re.compile(r"factory-progress|\bdev-0\d\d\b|PLAN\.md|/home/")
BANNED_REGISTRY = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\b[^\n.]*\b(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
UNDER_CONSTRUCTION = ROOT / "docs" / "pages" / "under-construction.md"
FUNCTIONS = ROOT / "docs" / "pages" / "functions.md"
# Pages of a language that must name every function of docs/pages/functions.md.
FUNCTION_PAGES = ["python/README.md", "r/README.md", "cobol/README.md"]
# Pages that name every function once the line IN_PREPARATION is gone.
PREPARING_PAGES = [f"{folder}/README.md" for folder in PREPARING]
# Names that a language page gives under another name.
ALIASES = {"scratch_len": "grid_scratch_len"}
NOT_HERE = "Not in this language:"


def faults(label: str, text: str) -> list[str]:
    """Return the faults of one page."""
    out = [f"{label}: missing: {part}" for part in (MARK, *PARTS) if part not in text]
    out += [f"{label}: not for a user page: {m}" for m in sorted(set(BANNED.findall(text)))]
    out += [
        f"{label}: registry absence text: {m}"
        for m in sorted(set(BANNED_REGISTRY.findall(text)))
    ]
    if not label.startswith("docs/pages/") and "\n## Release notes" not in text:
        out.append(f"{label}: missing: ## Release notes")
    return out


def user_pages() -> tuple[list[str], list[str]]:
    """Return the pages to check and the faults of the needed pages and of each language page."""
    pages: list[str] = list(NEEDED)
    out: list[str] = []
    for folder, names in FOLDERS.items():
        if (ROOT / folder).is_dir():
            here = [name for name in names if (ROOT / name).is_file()]
            pages += here[:1]
            if not here:
                out.append(f"{names[0]}: missing: the page of {folder}/")
    for folder in PREPARING:
        pages.append(f"{folder}/README.md")
    for name in pages:
        path = ROOT / name
        if path.is_file():
            out += faults(name, path.read_text(encoding="utf-8"))
        else:
            out.append(f"{name}: missing")
    return pages, out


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


def preparing_faults(pages: dict[str, str], functions: dict[str, str]) -> list[str]:
    """Return the function faults of the pages of languages that are no longer in preparation."""
    out: list[str] = []
    for rel, text in pages.items():
        if IN_PREPARATION not in text:
            out += check_functions(rel, text, functions)
    return out


def self_test() -> int:
    """Check that the function check passes a good page and fails a bad one."""
    functions = {"alpha": "It does a.", "beta": "It does b."}
    good = (
        "### alpha\n\n**In plain words:** It does a.\n\nNot in this language: `beta`.\n"
    )
    assert not check_functions("t.md", good, functions)
    missing = "### alpha\n\n**In plain words:** It does a.\n"
    assert len(check_functions("t.md", missing, functions)) == 1
    changed = "### alpha\n\n**In plain words:** It does x.\n\n### rmc_beta\n"
    assert len(check_functions("t.md", changed, functions)) == 1
    near = "### alpha_extra\n\n### beta\n"
    assert len(check_functions("t.md", near, functions)) == 1
    page = "# t\n\n**Languages:** x\n\n## Release notes\n\n<!-- user-page -->\n"
    found = faults("t.md", page)
    assert any("justanyone.com" in line and line.startswith("t.md") for line in found)
    assert any("LICENSE-MIT" in line for line in found)
    done = "# t\n\nNo function here.\n"
    assert len(preparing_faults({"kotlin/README.md": done}, functions)) == len(functions)
    assert not preparing_faults({"kotlin/README.md": IN_PREPARATION + "\n" + done}, functions)
    bad_reg = (
        "# t\n\n**Languages:** x\n\n## Release notes\n\n"
        "The package is not on NuGet yet.\n\n<!-- user-page -->\n"
    )
    reg_faults = faults("bad-nuget.md", bad_reg)
    assert any("bad-nuget.md" in line and "registry absence text" in line for line in reg_faults)
    print("PAGES SELF-TEST OK")
    return 0


def main() -> int:
    """Check all pages and return the exit code."""
    pages, errors = user_pages()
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
    errors += preparing_faults(
        {rel: (ROOT / rel).read_text(encoding="utf-8") for rel in PREPARING_PAGES
         if (ROOT / rel).is_file()},
        functions,
    )
    for e in errors:
        print(e)
    print(f"PAGES OK, {len(pages)} user pages" if not errors else "PAGES FAILED")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else main())
