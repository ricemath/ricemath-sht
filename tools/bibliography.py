"""The register of sources and methods: check it, or write the files that come from it.

Standard library only. Run `python3 -I tools/bibliography.py --check` or `--write`.
The form of the register files is in docs/bibliography/README.md.
"""
import json
import re
import sys
import tomllib
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
MODULES = [
    "src/complex.rs", "src/legendre.rs", "src/quadrature.rs", "src/rings.rs", "src/rotation.rs",
    "src/masked/mod.rs", "src/spin.rs", "src/transform.rs", "src/uncertainty.rs",
    "src/vector/mod.rs", "src/wigner3j/mod.rs",
]
PUB_FN = re.compile(r"^(\s*)pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:.*\s+for\s+)?([A-Za-z_][A-Za-z0-9_]*)")
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READ_RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    0: "nobody has read this work for this library",
    1: "read only through another work",
    2: "read directly",
}
MARK_OPEN = "<!-- bibliography-counts -->"
MARK_CLOSE = "<!-- /bibliography-counts -->"


class Reg(NamedTuple):
    """The register: works, function entries, gaps and the repository root."""

    works: dict
    functions: dict
    gaps: dict
    root: Path


def load_reg(root: Path) -> Reg:
    """Read the register files of a repository."""
    return Reg(load_toml("docs/bibliography/works.toml", root),
               load_toml("docs/bibliography/functions.toml", root),
               read_pairs("docs/missing-citations.txt", root), root)


def load_toml(rel: str, root: Path) -> dict:
    """Read a TOML file; an absent file is an empty table."""
    path = root / rel
    return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def read_pairs(rel: str, root: Path) -> dict[str, str]:
    """Read `name<TAB>reason` lines (a bare name has an empty reason)."""
    path = root / rel
    found = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                found[name.strip()] = reason.strip()
    return found


def public_functions(root: Path) -> dict[str, tuple[str, int]]:
    """Name (`f` or `Type::f`) of each public function with its file and line number."""
    found = {}
    for rel in MODULES:
        owner = None
        if not (root / rel).is_file():
            continue
        lines = (root / rel).read_text(encoding="utf-8").splitlines()
        for number, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("}"):
                owner = None
            impl = IMPL.match(line)
            if impl:
                owner = impl.group(1)
            hit = PUB_FN.match(line)
            if hit:
                name = f"{owner}::{hit.group(2)}" if hit.group(1) and owner else hit.group(2)
                found[name] = (rel, number)
    return found


def slug(heading: str) -> str:
    """Return the anchor of a heading, as the website makes it."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.lower().strip()).replace(" ", "-")


def method_ok(method: str, root: Path) -> bool:
    """Check that `docs/methods/<module>.md#<heading>` names a heading that exists."""
    path, _, anchor = method.partition("#")
    file = root / path
    if not file.is_file() or not anchor:
        return False
    text = file.read_text("utf-8")
    heads = [slug(m.group(1)) for m in re.finditer(r"^#+ (.+)$", text, re.MULTILINE)]
    return anchor in heads


def entry_for(name: str, functions: dict) -> dict | None:
    """Return the entry of a function, or the `Type::*` entry that covers it."""
    if name in functions:
        return functions[name]
    owner, sep, _ = name.partition("::")
    return functions.get(f"{owner}::*") if sep else None


def is_complete(name: str, reg: Reg, seen: tuple = ()) -> bool:
    """Apply the completeness rule of docs/bibliography/README.md."""
    entry = entry_for(name, reg.functions)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return is_complete(entry.get("of", ""), reg, (*seen, name))
    if kind in ("definition", "derived"):
        return method_ok(entry.get("method", ""), reg.root)
    for ref in entry.get("refs", []):
        if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") != "missing":
            return method_ok(entry.get("method", ""), reg.root)
    return False


def check_functions(reg: Reg, errors: list[str]) -> None:
    """Check each public function for an entry, and the gap list against the entries."""
    for name in public_functions(reg.root):
        entry = entry_for(name, reg.functions)
        complete = entry is not None and is_complete(name, reg)
        if entry is None and name not in reg.gaps:
            errors.append(f"{name}: public function has no entry in"
                          " docs/bibliography/functions.toml; add one, or add the name to"
                          " docs/missing-citations.txt with a reason")
        if complete and name in reg.gaps:
            errors.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        if entry is not None and not complete and name not in reg.gaps:
            errors.append(f"{name}: not complete; fix the entry or add `{name}<TAB>reason`"
                          " to docs/missing-citations.txt")


def check_entries(root: Path, errors: list[str]) -> None:
    """Check the register files against the code."""
    reg = load_reg(root)
    first = read_pairs("docs/bibliography/first-gaps.txt", root)
    code = public_functions(root)
    check_functions(reg, errors)
    errors.extend(f"{name}: in docs/missing-citations.txt but not in first-gaps.txt;"
                  " the list of gaps may only get shorter"
                  for name in reg.gaps if name not in first)
    for name in (*reg.functions, *reg.gaps, *first):
        if name.endswith("::*"):
            if not any(c.startswith(name[:-1]) for c in code):
                errors.append(f"{name}: no such type with public functions in src/")
        elif name not in code:
            errors.append(f"{name}: does not exist in src/")
    for name, entry in reg.functions.items():
        check_entry(name, entry, reg, errors)


def check_entry(name: str, entry: dict, reg: Reg, errors: list[str]) -> None:
    """Check the keys of one function entry."""
    kind = entry.get("kind")
    if kind not in KINDS:
        errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if entry.get("of") not in reg.functions:
            errors.append(f"{name}: `of` must name a function of functions.toml")
        return
    method = entry.get("method", "")
    if not method_ok(method, reg.root):
        errors.append(f"{name}: method {method!r} must be docs/methods/<module>.md#<heading>"
                      " with that heading in the file")
    for ref in entry.get("refs", []):
        key = ref.get("work")
        if key not in reg.works:
            errors.append(f"{name}: ref names work {key!r}, which is not in works.toml")
        read = ref.get("read")
        if read not in READ_RANK:
            errors.append(f"{name}: ref {key}: read must be direct, via or none")
        if read == "via" and ref.get("via") not in reg.works:
            errors.append(f"{name}: ref {key}: read is via, so `via` must name a work of"
                          " works.toml")
        if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
            errors.append(f"{name}: ref {key}: a direct or via ref needs a locator"
                          " (page or section)")


def check_specs(root: Path, errors: list[str]) -> None:
    """Check that a spec citation with `work` does not say more than the register."""
    reg = load_reg(root)
    for path in sorted((root / "spec").glob("*.yaml")):
        spec = json.loads(path.read_text(encoding="utf-8"))
        for cite in spec.get("citations", []):
            key = cite.get("work")
            if key is None:
                continue
            if key not in reg.works:
                errors.append(f"{path.name}: citation work {key!r} is not in works.toml")
                continue
            best = 0
            for fn in spec.get("functions", []):
                for ref in (entry_for_any(fn, reg.functions) or {}).get("refs", []):
                    if ref.get("work") == key:
                        best = max(best, READ_RANK.get(ref.get("read"), 0))
            if READ_RANK.get(cite.get("read"), 0) > best:
                errors.append(f"{path.name}: citation of {key} says read {cite.get('read')!r}"
                              " but the register says less")


def entry_for_any(simple: str, functions: dict) -> dict | None:
    """Find the entry for a simple function name, with or without a type."""
    for name, entry in functions.items():
        if name == simple or name.endswith("::" + simple):
            return entry
    return None


def summary_parts(name: str, reg: Reg) -> list[str]:
    """List the plain facts about the sources and the status of a function."""
    entry = entry_for(name, reg.functions) or {}
    parts = []
    if entry.get("kind") == "same-as":
        parts.append(f"same method as `{entry['of']}`")
    elif entry.get("method"):
        parts.append(f"method in {entry['method']}")
    for ref in entry.get("refs", []):
        work = reg.works.get(ref["work"], {})
        who = (work.get("authors") or ["?"])[0].split(",")[0]
        loc = ref.get("locator", "missing")
        state = {"none": "not read", "via": "read via another work", "direct": "read"}[ref["read"]]
        parts.append(f"{who} {work.get('year', '')} ({ref.get('role', '')}; {state};"
                     f" locator {loc})")
    if name in reg.gaps:
        parts.append(f"incomplete: {reg.gaps[name]}")
    elif entry and is_complete(name, reg):
        parts.append("complete")
    return parts or ["no entry yet"]


def summary(name: str, reg: Reg) -> str:
    """Give one plain line about the sources and the status of a function."""
    return "; ".join(summary_parts(name, reg))


def rustdoc_block(name: str, reg: Reg) -> list[str]:
    """List the `# References` lines of a function."""
    lines = ["/// # References", "///"]
    for part in summary_parts(name, reg):
        item = re.sub(r"(docs/methods/\S+?)(?=$| )", r"`\1`", part)
        lines.append(f"/// - {item[0].upper() + item[1:]}.")
    return lines


def with_rustdoc(text: str, rel: str, code: dict, reg: Reg) -> str:
    """Return the source text with a current `# References` part in each listed function."""
    lines = text.split("\n")
    names = {n: name for name, (f, n) in code.items() if f == rel}
    for number in sorted(names, reverse=True):
        name = names[number]
        end = number
        while end > 0 and lines[end - 1].lstrip().startswith("#["):
            end -= 1
        start = end
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        indent = lines[number][: len(lines[number]) - len(lines[number].lstrip())]
        doc = lines[start:end]
        cut = next((i for i, d in enumerate(doc) if d.strip() == "/// # References"), len(doc))
        doc = doc[:cut]
        while doc and doc[-1].strip() == "///":
            doc.pop()
        if not doc or (entry_for(name, reg.functions) is None and name not in reg.gaps):
            continue
        block = [indent + b for b in rustdoc_block(name, reg)]
        lines[start:end] = [*doc, indent + "///", *block]
    return "\n".join(lines)


def bib_text(works: dict) -> str:
    """Return the BibTeX file."""
    kinds = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc"}
    out = ["% Written by tools/bibliography.py from docs/bibliography/works.toml. Do not edit.\n"]
    for key, w in works.items():
        authors = [a for a in w["authors"] if a != "et al."]
        names = " and ".join(authors) + (" and others" if "et al." in w["authors"] else "")
        fields = [("author", names), ("title", w["title"]), ("year", w["year"]),
                  ("journal", w.get("container")), ("volume", w.get("volume")),
                  ("number", w.get("issue")), ("pages", w.get("pages")),
                  ("publisher", w.get("publisher")), ("doi", w.get("doi")),
                  ("url", w.get("url")), ("note", "checked: " + w.get("checked", "no"))]
        body = "".join(f"  {k} = {{{v}}},\n" for k, v in fields if v)
        out.append(f"@{kinds.get(w['kind'], 'misc')}{{{key},\n{body}}}\n")
    return "\n".join(out)


def page_text(reg: Reg) -> str:
    """Return the page docs/pages/bibliography.md."""
    intro = ("Written by `tools/bibliography.py` from `docs/bibliography/works.toml` and"
             " `functions.toml`. Do not edit. The register proves publication data, not that a"
             " work was read: the read state of each work is below, in plain words.")
    out = ["# Bibliography", "", intro, ""]
    for key, w in reg.works.items():
        users = []
        best = 0
        for name, entry in reg.functions.items():
            for ref in entry.get("refs", []):
                if ref["work"] == key:
                    users.append(f"`{name}`")
                    best = max(best, READ_RANK[ref["read"]])
        title = f"{', '.join(w['authors'])} ({w['year']}). {w['title']}."
        where = " ".join(str(w[k]) for k in ("container", "volume", "pages") if k in w)
        out += [f"## {key}", "", f"{title} {where}".strip(),
                f"- Checked: {w.get('checked', 'no')}."]
        if "doi" in w:
            out.append(f"- DOI: https://doi.org/{w['doi']}")
        out += [f"- Read state: {READ_WORDS[best]}.",
                f"- Functions that cite it: {', '.join(users) if users else 'none'}.", ""]
    total = len(public_functions(reg.root))
    note = (f"{len(reg.gaps)} of {total} public functions are listed in"
            " `docs/missing-citations.txt`. Each gap stays visible until it is closed.")
    out += ["## Gaps", "", note, ""]
    out += [f"- `{n}`: {r}" for n, r in reg.gaps.items()]
    return "\n".join(out) + "\n"


def counts_line(reg: Reg) -> str:
    """Return the README line with the true counts."""
    total = len(public_functions(reg.root))
    return (f"{MARK_OPEN}Sources: {total - len(reg.gaps)} of {total} public functions have a"
            f" complete source and method entry; {len(reg.gaps)} are open gaps, listed in"
            f" [docs/pages/bibliography.md](docs/pages/bibliography.md).{MARK_CLOSE}")


def with_sources(text: str, reg: Reg) -> str:
    """Return functions.md with a `**Sources:**` line after the plain words of each function."""
    out = []
    names = list(public_functions(reg.root))
    heading = ""
    skip = False
    for line in text.split("\n"):
        if line.startswith("**Sources:**"):
            skip = True
            continue
        if skip and line == "":
            skip = False
            continue
        skip = False
        if line.startswith("#"):
            heading = line
        out.append(line)
        if line.startswith("**In plain words:**") and heading.startswith("### "):
            simple = [h.strip() for h in heading[4:].split(",")]
            found = [n for n in names if n in simple or n.split("::")[-1] in simple]
            if found:
                sums = " ".join(f"`{n}`: {summary(n, reg)}." for n in found)
                out += ["", f"**Sources:** {sums}"]
    return "\n".join(out)


def expected_files(reg: Reg) -> dict[Path, str]:
    """Give each written file, as the register says it must be."""
    root = reg.root
    code = public_functions(root)
    files = {root / "docs/bibliography/works.bib": bib_text(reg.works),
             root / "docs/pages/bibliography.md": page_text(reg)}
    for rel in MODULES:
        path = root / rel
        if path.is_file():
            files[path] = with_rustdoc(path.read_text("utf-8"), rel, code, reg)
    page = root / "docs/pages/functions.md"
    if page.is_file():
        files[page] = with_sources(page.read_text("utf-8"), reg)
    readme = root / "README.md"
    if readme.is_file():
        text = readme.read_text("utf-8")
        line = counts_line(reg)
        if MARK_OPEN in text:
            text = re.sub(re.escape(MARK_OPEN) + ".*?" + re.escape(MARK_CLOSE), lambda _: line,
                          text, flags=re.DOTALL)
        files[readme] = text
    return files


def run(root: Path, *, write: bool) -> list[str]:
    """Check (and with `write` rewrite) the register; return the errors."""
    errors: list[str] = []
    check_entries(root, errors)
    check_specs(root, errors)
    if errors and write:
        return errors
    for path, text in expected_files(load_reg(root)).items():
        current = path.read_text("utf-8") if path.is_file() else None
        if current != text:
            if write:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
            else:
                errors.append(f"{path.relative_to(root)}: differs from what `--write` gives;"
                              " run `python3 -I tools/bibliography.py --write`")
    return errors


def main() -> int:
    """Run the command line."""
    if len(sys.argv) != 2 or sys.argv[1] not in ("--check", "--write"):
        print("usage: tools/bibliography.py --check | --write")
        return 2
    errors = run(ROOT, write=sys.argv[1] == "--write")
    for error in errors:
        print(f"FAIL: {error}")
    print("BIBLIOGRAPHY OK" if not errors else f"BIBLIOGRAPHY FAILED: {len(errors)} faults")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
