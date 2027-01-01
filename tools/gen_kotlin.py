"""Write the Kotlin wrapper, the function table of its page and the list of missing functions."""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/sht/Sht.java"
HEADER = ROOT / "capi/include/ricemath_sht.h"
KOTLIN = ROOT / "kotlin/src/main/kotlin/com/ricemath/sht/kotlin/Sht.kt"
PAGE = ROOT / "kotlin/README.md"
MISSING = ROOT / "kotlin/not-in-this-package.tsv"
FUNCTIONS = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
NO_JAVA = "The Java package has no method for this function."
PRIMITIVES = {
    "int": "Int",
    "long": "Long",
    "double": "Double",
    "float": "Float",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "int[]": "IntArray",
}
DEFAULTS = {"radius": {"Double": "1.0", "Float": "1.0f"}}
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*public static (\S+) (\w+)\(([^)]*)\)\s*\{", re.DOTALL
)


@dataclass
class Param:
    """One argument of a method."""

    name: str
    java: str
    doc: str = ""

    @property
    def kotlin(self) -> str:
        """Return the Kotlin type."""
        return kotlin_type(self.java)


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    returns: str
    summary: str
    params: list[Param] = field(default_factory=list)
    result_doc: str = ""

    @property
    def is_float(self) -> bool:
        """Return true when an argument is a float or a float array."""
        return any(p.java in ("float", "float[]") for p in self.params)


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java in PRIMITIVES:
        return PRIMITIVES[java]
    if java == "Grid":
        return "Grid"
    return "JavaSht." + java


def snake(camel: str) -> str:
    """Return the snake case form of a camel case name."""
    return re.sub(r"(?<=[a-z])([A-Z0-9])", lambda m: "_" + m.group(1), camel).lower()


def camel(name: str) -> str:
    """Return the camel case form of a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(part.capitalize() for part in rest)


def clean(text: str) -> str:
    """Return a doc text on one line, with no Javadoc tags."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    return " ".join(text.split()).replace("|", "/")


def parse_doc(doc: str) -> tuple[str, dict[str, str], str]:
    """Return the summary, the argument texts and the result text of a Javadoc."""
    lines = [re.sub(r"^\s*\*? ?", "", line) for line in doc.strip().splitlines()]
    text = "\n".join(lines)
    parts = re.split(r"\n@", "\n" + text)
    summary = clean(parts[0])
    args: dict[str, str] = {}
    result = ""
    for part in parts[1:]:
        tag, _, body = part.partition(" ")
        if tag == "param":
            name, _, words = body.strip().partition(" ")
            args[name] = clean(words)
        elif tag == "return":
            result = clean(body)
    return summary, args, result


def parse_params(text: str, docs: dict[str, str]) -> list[Param]:
    """Return the parameters of a Java parameter list."""
    out = []
    for item in text.split(","):
        if item.strip():
            java, name = item.split()
            out.append(Param(name, java, docs.get(name, "")))
    return out


def parse_java(source: str) -> list[Method]:
    """Return the public static methods of the Java source."""
    methods = []
    for found in METHOD.finditer(source):
        summary, docs, result = parse_doc(found.group(1))
        params = parse_params(found.group(4), docs)
        methods.append(Method(found.group(3), found.group(2), summary, params, result))
    return methods


def header_names(text: str) -> list[str]:
    """Return the function names of the C header, with no prefix."""
    return re.findall(r"int32_t rm_sht_(\w+)\(", text)


def has_method(name: str, methods: list[Method]) -> bool:
    """Return true when the C function has a Java method."""
    f32 = name.endswith("_f32")
    base = camel(name[:-4] if f32 else name)
    for method in methods:
        if f32 and method.is_float and method.name == base:
            return True
        if f32 and method.name == base + "F32":
            return True
        if not f32 and not method.is_float and method.name == base:
            return True
    return False


def default_of(param: Param) -> str:
    """Return the default value text of a parameter, with the equal sign, or an empty text."""
    value = DEFAULTS.get(param.name, {}).get(param.kotlin)
    return f" = {value}" if value else ""


def kotlin_function(method: Method) -> str:
    """Return the Kotlin source of one wrapper function."""
    lines = ["/**", f" * {method.summary}"]
    for p in method.params:
        extra = " The default is 1.0, the unit sphere." if default_of(p) else ""
        lines.append(f" * @param {p.name} {p.doc}{extra}")
    lines.extend(
        (
            f" * @return {method.result_doc}",
            " * @throws ShtException when the library rejects an input",
            " */",
        )
    )
    args = ", ".join(f"{p.name}: {p.kotlin}{default_of(p)}" for p in method.params)
    call = ", ".join(p.name for p in method.params)
    lines.append(
        f"fun {method.name}({args}): {kotlin_type(method.returns)} ="
        f" JavaSht.{method.name}({call})"
    )
    return "\n".join(lines)


def kotlin_source(methods: list[Method]) -> str:
    """Return the Kotlin source file."""
    head = [
        "// DO NOT EDIT: written by tools/gen_kotlin.py from java/.../Sht.java.",
        "// Run python3 tools/gen_kotlin.py to write it again.",
        "// Each function calls the Java method of the same name. No calculation is done here.",
        "package com.ricemath.sht.kotlin",
        "",
        "import com.ricemath.sht.Grid",
        "import com.ricemath.sht.ShtException",
        "import com.ricemath.sht.Sht as JavaSht",
        "",
    ]
    return (
        "\n".join(head) + "\n" + "\n\n".join(kotlin_function(m) for m in methods) + "\n"
    )


def group_key(name: str) -> str:
    """Return the C name that a Java method name shares with its float form."""
    return snake(name.removesuffix("F32"))


def plain_words(path: Path) -> dict[str, str]:
    """Return the words after 'In plain words' for each function of functions.md."""
    text = path.read_text(encoding="utf-8").partition("\n## Fortran")[0]
    found = {}
    pattern = r"^### (.+?)\n\n\*\*In plain words:\*\* (.*)$"
    for match in re.finditer(pattern, text, re.MULTILINE):
        for name in match.group(1).split(","):
            found[name.strip()] = match.group(2)
    found["grid_scratch_len"] = found.get("scratch_len", "")
    return found


def signature(method: Method) -> str:
    """Return the call text of a method with the types of its arguments."""
    args = ", ".join(f"{p.name}: {p.kotlin}" for p in method.params)
    return f"`{method.name}({args})`"


def table_row(key: str, group: list[Method], words: dict[str, str]) -> str:
    """Return one line of the function table."""
    plain = [m for m in group if not m.is_float and not m.name.endswith("F32")]
    first = plain[0] if plain else group[0]
    forms = [signature(first)]
    forms += [f"float: `{m.name}`" for m in group if m is not first]
    names = ", ".join(p.name for p in first.params)
    inputs = "; ".join(f"`{p.name}`: {p.doc}" for p in first.params) or "none"
    shown = kotlin_type(first.returns).removeprefix("JavaSht.")
    result = f"`{shown}`. {first.result_doc}"
    what = words.get(key) or first.summary
    return f"| `{key}({names})` | {what} | {'; '.join(forms)} | {inputs} | {result} |"


def missing_row(name: str) -> str:
    """Return one line of the function table for a function that has no Kotlin call."""
    return f"| `{name}()` | Not in this package. | none | none | none |"


def table(methods: list[Method], names: list[str]) -> str:
    """Return the function table of the page."""
    words = plain_words(FUNCTIONS)
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(group_key(method.name), []).append(method)
    head = [
        "| Function | What it does | Kotlin call | Inputs | Result |",
        "| --- | --- | --- | --- | --- |",
    ]
    rows = [table_row(key, group, words) for key, group in groups.items()]
    lost = [n for n in names if not has_method(n, methods)]
    rows += [missing_row(n) for n in sorted({re.sub(r"(_f32)?$", "", n) for n in lost})]
    return "\n".join(head + rows)


def number_reason(name: str) -> str:
    """Give the separate task reason for C number forms."""
    if name.endswith(("_ratio", "_i64")):
        return "The forms of this language come with its own task."
    return NO_JAVA


def missing_file(methods: list[Method], names: list[str]) -> str:
    """Return the text of the list of C functions that have no Kotlin call."""
    lines = [f"{n}\t{number_reason(n)}" for n in names if not has_method(n, methods)]
    return "".join(line + "\n" for line in lines)


def page_text(current: str, new_table: str) -> str:
    """Return the page with the new table between the two marker comments."""
    before, _, rest = current.partition(BEGIN)
    _, _, after = rest.partition(END)
    if not rest or not after:
        message = f"{PAGE}: the marker comments {BEGIN} and {END} are missing"
        raise SystemExit(message)
    return f"{before}{BEGIN}\n{new_table}\n{END}{after}"


def outputs() -> dict[Path, str]:
    """Return the text of each file that this tool writes."""
    methods = parse_java(JAVA.read_text(encoding="utf-8"))
    names = header_names(HEADER.read_text(encoding="utf-8"))
    if not methods or not names:
        message = "no Java method or no C function was found"
        raise SystemExit(message)
    page = page_text(PAGE.read_text(encoding="utf-8"), table(methods, names))
    return {
        KOTLIN: kotlin_source(methods),
        MISSING: missing_file(methods, names),
        PAGE: page,
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them and return 1 on a difference."""
    check = "--check" in argv
    status = 0
    for path, text in outputs().items():
        have = path.read_text(encoding="utf-8") if path.is_file() else None
        if have == text:
            continue
        if check:
            print(
                f"gen_kotlin: {path.relative_to(ROOT)} differs: run python3 tools/gen_kotlin.py"
            )
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
