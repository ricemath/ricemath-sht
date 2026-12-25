"""Check that each language folder has each function of the C header.

Standard library only. Usage: check_language_functions.py [--self-test]
"""

import pathlib
import re
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER_DIR = "capi/include"
COVERAGE = "docs/language-coverage.md"
PREFIXES = ("rm_sht_", "ricemath_sht_", "rmsht_", "rmc_")
# Endings that a language may fold into one generic or overloaded name.
ENDINGS = ("_f32", "_u", "_propagate", "_with", "_batch", "_detail")
# Functions that a user does not call (status text, error kind, work length, struct size).
NOT_CALLED = {
    "status_message", "status_text", "error_kind", "detail_error_kind",
    "detail_size", "version",
}
NOT_CALLED_SUFFIX = ("_scratch_len", "_work_len", "_args_size", "_size")
# Language folders and the extensions of their source files (README is not source).
LANGUAGES = {
    "go": ("go",), "python": ("py",), "wasm": ("rs", "mjs", "ts"),
    "r": ("R", "c", "h"), "perl": ("pm", "pl", "t"), "java": ("java",),
    "csharp": ("cs",), "ada": ("ads", "adb"), "fortran": ("f90",),
    "matlab": ("m", "c", "h"), "excel": ("ts", "mjs"), "excel-xll": ("c", "h"),
    "cobol": ("cob", "cpy", "md"),
}
# Folders inside a language that hold tests or generated tools only.
SKIP_PARTS = {"node_modules", "target", "tests", "test", "t", "tests-package", "examples", "example"}
BAD_REASONS = ("not written yet", "todo", "tbd", "later", "missing", "not done")
UNCERTAINTY = ("_propagate", "_with")


def header_functions() -> list[str]:
    """Return the function names of the C headers, without the prefix."""
    names = []
    for path in sorted((ROOT / HEADER_DIR).glob("*.h")):
        text = path.read_text(encoding="utf-8")
        for m in re.finditer(r"^[A-Za-z_][\w \*]*?\b(rm_sht_\w+)\s*\(", text, re.M):
            names.append(m.group(1)[len("rm_sht_"):])
    if not names:
        raise SystemExit("error: no function name found in the headers")
    return sorted(set(names))


def is_called(name: str) -> bool:
    """Return True when a user calls the function."""
    base = name[: -len("_f32")] if name.endswith("_f32") else name
    return base not in NOT_CALLED and not base.endswith(NOT_CALLED_SUFFIX)


def norm(name: str) -> str:
    """Return a name in lower case without `_`."""
    return name.replace("_", "").lower()


def strip_prefix(ident: str) -> str:
    """Remove the prefix of the header from an identifier."""
    low = ident.lower()
    for p in PREFIXES:
        if low.startswith(p):
            return ident[len(p):]
    return ident


def identifiers(lang: str, base: pathlib.Path) -> set[str]:
    """Return the normalised identifiers of the source files of a language."""
    out: set[str] = set()
    root = base / lang
    for path in root.rglob("*"):
        rel = path.relative_to(root).parts
        if not path.is_file() or path.suffix.lstrip(".") not in LANGUAGES[lang]:
            continue
        if lang != "cobol" and path.suffix == ".md":
            continue
        if path.name.endswith("_test.go") or SKIP_PARTS & set(rel[:-1]):
            continue
        if lang == "cobol" and path.suffix == ".md" and path.name != "README.md":
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        if lang == "cobol":
            text = text.replace("-", "_")
        if lang == "ada":
            text = re.sub(r"--[^\n]*", "", text)
        toks = re.findall(r"[A-Za-z][A-Za-z0-9_]*", text)
        # Ada: a child package name joins the procedure name (Legendre.Column).
        pkg = path.stem.split("-", 1)[1] if lang == "ada" and "-" in path.stem else ""
        for tok in toks:
            out.add(norm(strip_prefix(tok)))
            if pkg:
                out.add(norm(pkg + "_" + tok))
    return out


def variants(name: str) -> list[set[str]]:
    """Return the sets of accepted normalised names for a function.

    The first set is the exact form. The second is the form with the endings
    removed (a generic or overloaded language). An uncertainty form is compared
    with its own name, never with the plain function.
    """
    exact = {norm(name)}
    base = name
    changed = True
    while changed:
        changed = False
        for end in ENDINGS:
            if base.endswith(end) and base != end:
                base = base[: -len(end)]
                changed = True
    return [exact, {norm(base)}] if base != name else [exact]


def uncertain(name: str) -> bool:
    """Return True for the form with an uncertainty."""
    return any(e in name for e in UNCERTAINTY)


def parse_exceptions(path: pathlib.Path) -> tuple[dict[tuple[str, str], str], list[str]]:
    """Return the exceptions of the table and the faults of its rows."""
    table: dict[tuple[str, str], str] = {}
    errors: list[str] = []
    if not path.is_file():
        return table, [f"{COVERAGE}: file is missing"]
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if len(cells) != 3 or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
            continue
        lang, func, why = cells
        if lang not in LANGUAGES:
            errors.append(f"{COVERAGE}: unknown language {lang}")
        elif any(why.lower().strip(" .") == b or why.lower().startswith(b) for b in BAD_REASONS) or not why:
            errors.append(f"{lang}: {func}: reason '{why}' is not a reason")
        table[(lang, func)] = why
    return table, errors


def covers(lang: str, func: str, funcs: list[str]) -> list[str]:
    """Return the functions that an exception entry stands for."""
    if func == "*_f32":
        return [f for f in funcs if f.endswith("_f32")]
    return [func] if func in funcs else []


def run(base: pathlib.Path) -> tuple[list[str], list[str]]:
    """Return the lines of the report and the errors."""
    funcs = [f for f in header_functions() if is_called(f)]
    table, errors = parse_exceptions(base / COVERAGE)
    report = []
    used: set[tuple[str, str]] = set()
    for lang in LANGUAGES:
        if not (base / lang).is_dir():
            errors.append(f"{lang}: folder is missing")
            continue
        idents = identifiers(lang, base)
        have = 0
        for f in funcs:
            vs = variants(f)
            found = any(v & idents for v in vs[:1]) or (
                not uncertain(f) and len(vs) > 1 and bool(vs[1] & idents) and f.endswith(("_f32", "_u", "_batch", "_detail"))
            )
            plain = f[: -len("_f32")] if f.endswith("_f32") else f
            # An entry for the 64-bit form also covers its `_f32` form.
            cands = [(lang, f), (lang, plain)] + ([(lang, "*_f32")] if plain != f else [])
            key = next((k for k in cands if k in table), None)
            if found:
                have += 1
                if key and key[1] != "*_f32":
                    errors.append(f"{lang}: exception for {f} is not necessary: the function is there")
                    used.add(key)
                elif key:
                    pass
            elif key:
                used.add(key)
                if key[1] == plain and plain != f:
                    used.add((lang, f))
                have += 1
            else:
                errors.append(f"{lang}: function {f} is absent")
        report.append(f"{lang}: {have} of {len(funcs)} functions")
    for key in table:
        if key not in used and key[0] in LANGUAGES:
            if key[1] == "*_f32" or key[1] in funcs:
                # an `*_f32` line is needed only when some _f32 function is absent
                if key[1] == "*_f32" and any(
                    f.endswith("_f32") for f in funcs
                ):
                    errors.append(f"{key[0]}: exception {key[1]} is not necessary")
                elif key[1] != "*_f32":
                    errors.append(f"{key[0]}: exception for {key[1]} is not necessary")
            else:
                errors.append(f"{key[0]}: exception for {key[1]}: no such function")
    return report, errors


def self_test() -> int:
    """Remove one function from a copy of a folder; the check must name it."""
    funcs = [f for f in header_functions() if is_called(f)]
    target_lang, target = "go", "wigner_d"
    if target not in funcs:
        target = funcs[0]
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp)
        for item in (ROOT / HEADER_DIR, ROOT / COVERAGE):
            dest = base / item.relative_to(ROOT)
            dest.parent.mkdir(parents=True, exist_ok=True)
            if item.is_dir():
                shutil.copytree(item, dest)
            else:
                shutil.copy2(item, dest)
        for lang in LANGUAGES:
            shutil.copytree(ROOT / lang, base / lang, ignore=shutil.ignore_patterns("node_modules", "target"))
        _, errors = run(base)
        if errors:
            print("self-test: copy is not clean:", errors[:3])
            return 1
        pat = re.compile(r"(?i)" + r"_?".join(re.escape(p) for p in target.split("_")))
        for path in (base / target_lang).rglob("*"):
            if path.is_file() and path.suffix in (".go",):
                text = path.read_text(encoding="utf-8")
                path.write_text(pat.sub("zzremoved", text), encoding="utf-8")
        _, errors = run(base)
        if not any(e.startswith(f"{target_lang}: function {target} is absent") for e in errors):
            print(f"self-test: the check did not name {target_lang} {target}")
            return 1
        # reason "not written yet" must fail
        cov = base / COVERAGE
        cov.write_text(cov.read_text(encoding="utf-8") + f"\n| go | {target} | not written yet |\n", encoding="utf-8")
        _, errors = run(base)
        if not any("is not a reason" in e for e in errors):
            print("self-test: 'not written yet' was accepted")
            return 1
    print(f"self-test: ok ({target_lang} {target} named)")
    return 0


def main() -> int:
    """Run the check."""
    if "--self-test" in sys.argv:
        return self_test()
    report, errors = run(ROOT)
    for line in report:
        print(line)
    for err in errors:
        print("FAILED:", err)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
