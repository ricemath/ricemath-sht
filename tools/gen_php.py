"""Write the PHP FFI declarations, the wrapper calls and the function table."""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER_DIR = ROOT / "capi" / "include"
PAGE = ROOT / "php" / "README.md"
DECLARATIONS = ROOT / "php" / "src" / "declarations.h"
NATIVE = ROOT / "php" / "src" / "Native.php"
FUNCTIONS = ROOT / "docs" / "pages" / "functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
SCALARS = {"int32_t", "size_t", "double", "float", "uint8_t", "ptrdiff_t"}
FUNC = re.compile(
    r"^int32_t (rm_sht_[A-Za-z0-9_]+)\(([A-Za-z0-9_]+) args, rm_sht_detail \*detail\);$"
)
STRUCT = re.compile(r"^typedef struct \{ (.*) \} ([A-Za-z_]\w*);$")


@dataclass(frozen=True)
class Field:
    """One member of a C argument struct."""

    type_name: str
    name: str
    output: bool
    element: str
    width: int
    members: str
    kind: str


@dataclass(frozen=True)
class Api:
    """One C function and the fields of its argument struct."""

    c_name: str
    fields: tuple[Field, ...]


@dataclass(frozen=True)
class Doc:
    """The plain words, inputs and result of one function."""

    plain: str
    inputs: str
    result: str


def prepare(text: str) -> str:
    """Return header text with comments and preprocessor lines removed."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    text = re.sub(r"//[^\n]*", " ", text)
    kept: list[str] = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("#") or stripped in {'extern "C" {', "}"}:
            continue
        kept.append(line)
    return "\n".join(kept)


def scan(text: str) -> list[str]:
    """Return each declaration, from its first character through its semicolon."""
    items: list[str] = []
    index = 0
    size = len(text)
    while index < size:
        while index < size and text[index].isspace():
            index += 1
        if index >= size:
            break
        start = index
        depth = 0
        while index < size:
            char = text[index]
            depth += int(char == "{") - int(char == "}")
            index += 1
            if char == ";" and depth == 0:
                break
        item = text[start:index].strip()
        if item:
            items.append(item)
    return items


def declaration_name(item: str) -> str:
    """Return the type or function name of one declaration."""
    match = re.search(r"\}\s*([A-Za-z_]\w*)\s*;$", item)
    if match and item.startswith("typedef"):
        return match.group(1)
    match = re.match(r"enum\s+([A-Za-z_]\w*)", item)
    if match:
        return match.group(1)
    match = re.match(r"int32_t\s+([A-Za-z_]\w*)\s*\(", item)
    if match:
        return match.group(1)
    return ""


def canonical(item: str) -> str:
    """Return a declaration on one line."""
    return re.sub(r"\s+", " ", item).strip()


def unique(items: list[str]) -> list[str]:
    """Return declarations with each type and function one time."""
    seen: set[str] = set()
    out: list[str] = []
    for item in items:
        name = declaration_name(item) or item
        if name in seen:
            continue
        seen.add(name)
        out.append(canonical(item))
    return out


def header_items() -> list[str]:
    """Return the unique declarations of every C header."""
    paths = sorted(HEADER_DIR.glob("*.h"))
    if not paths:
        message = "no C header was found"
        raise SystemExit(message)
    items: list[str] = []
    for path in paths:
        items.extend(scan(prepare(path.read_text(encoding="utf-8"))))
    return unique(items)


def one_member(piece: str) -> tuple[str, str]:
    """Return the type text and the name of one declarator."""
    match = re.match(r"^(.*?)([A-Za-z_]\w*)(?:\[\d+\])?$", piece.strip())
    if match is None or match.group(1).strip() == "":
        message = "cannot read struct member " + piece
        raise SystemExit(message)
    return match.group(1).strip(), match.group(2)


def struct_fields(body: str) -> list[tuple[str, str]]:
    """Return the type and name of each member in a struct body."""
    found: list[tuple[str, str]] = []
    for part in body.split(";"):
        chunks = [chunk.strip() for chunk in part.split(",") if chunk.strip()]
        if not chunks:
            continue
        type_name, name = one_member(chunks[0])
        found.append((type_name, name))
        found.extend(
            [
                (type_name, one_member(type_name + " " + extra)[1])
                for extra in chunks[1:]
            ]
        )
    return found


def struct_map(items: list[str]) -> dict[str, list[tuple[str, str]]]:
    """Return each typedef struct and its members."""
    found: dict[str, list[tuple[str, str]]] = {}
    for item in items:
        match = STRUCT.match(item)
        if match:
            found[match.group(2)] = struct_fields(match.group(1))
    return found


def is_span(fields: list[tuple[str, str]]) -> bool:
    """Return true when the struct is a pointer and a length."""
    return [item[1] for item in fields] == ["ptr", "len"]


def span_field(
    type_name: str,
    name: str,
    pointer: str,
    structs: dict[str, list[tuple[str, str]]],
) -> Field:
    """Return a buffer field."""
    output = "const" not in pointer
    element = pointer.replace("const", "").replace("*", "").strip()
    if element in {"double", "float", "size_t"}:
        return Field(
            type_name=type_name,
            name=name,
            output=output,
            element=element,
            width=1,
            members="",
            kind="span",
        )
    inner = structs.get(element)
    if inner is None:
        message = "unknown element " + element
        raise SystemExit(message)
    members = ",".join(item[1] for item in inner)
    return Field(
        type_name=type_name,
        name=name,
        output=output,
        element=element,
        width=len(inner),
        members=members,
        kind="span",
    )


def classify(
    type_name: str, name: str, structs: dict[str, list[tuple[str, str]]]
) -> Field:
    """Return the PHP kind of one argument field."""
    if type_name in SCALARS:
        return Field(
            type_name=type_name,
            name=name,
            output=False,
            element="",
            width=0,
            members="",
            kind="scalar",
        )
    fields = structs.get(type_name)
    if fields is None:
        message = "unknown type " + type_name
        raise SystemExit(message)
    if is_span(fields):
        return span_field(type_name, name, fields[0][0], structs)
    members = ",".join(item[1] for item in fields)
    return Field(
        type_name=type_name,
        name=name,
        output=False,
        element=type_name,
        width=len(fields),
        members=members,
        kind="struct",
    )


def apis(items: list[str], structs: dict[str, list[tuple[str, str]]]) -> list[Api]:
    """Return one API value for each C function."""
    found: list[Api] = []
    for item in items:
        match = FUNC.match(item)
        if match is None:
            continue
        if match.group(1).endswith(("_ratio", "_i64")):
            continue
        args = structs.get(match.group(2))
        if args is None:
            message = "missing argument struct " + match.group(2)
            raise SystemExit(message)
        fields = tuple(classify(typ, name, structs) for typ, name in args)
        found.append(Api(match.group(1), fields))
    if not found:
        message = "no C function was found"
        raise SystemExit(message)
    return found


def method_name(c_name: str) -> str:
    """Return the PHP method name of a C function."""
    short = c_name.removeprefix("rm_sht_")
    f32 = short.endswith("_f32")
    base = short[:-4] if f32 else short
    head, *rest = base.split("_")
    name = head + "".join(part.capitalize() for part in rest)
    if f32:
        name += "F32"
    return name


def suffix(name: str) -> str:
    """Return a PHP variable suffix for a field name."""
    head, *rest = name.split("_")
    return head[:1].upper() + head[1:] + "".join(part.capitalize() for part in rest)


def php_span(field: Field) -> list[str]:
    """Return the PHP lines that bind one buffer field."""
    suf = suffix(field.name)
    return [
        f"        $made{suf} = Library::alloc(",
        "            $ffi,",
        f"            '{field.element}',",
        f"            {field.width},",
        f"            '{field.members}',",
        f"            $in['{field.name}']",
        "        );",
        f"        $buf{suf} = $made{suf}[0];",
        f"        $n{suf} = $made{suf}[1];",
        f"        $ptr{suf} = $ffi->type('{field.element}*');",
        f"        if ($buf{suf} instanceof \\FFI\\CData) {{",
        f"            $args->{field.name}->ptr = $ffi->cast($ptr{suf}, $buf{suf});",
        "        } else {",
        f"            $args->{field.name}->ptr = $ffi->cast($ptr{suf}, null);",
        "        }",
        f"        $args->{field.name}->len = $n{suf};",
    ]


def php_read(field: Field) -> str:
    """Return the PHP line that copies one output buffer after the call."""
    suf = suffix(field.name)
    return (
        "        $back['"
        + field.name
        + "'] = Library::readBack($buf"
        + suf
        + ", $n"
        + suf
        + ", '"
        + field.members
        + "');"
    )


def php_struct(field: Field) -> list[str]:
    """Return the PHP lines that copy one struct field."""
    return [
        f"        $args->{field.name}->{member} = $in['{field.name}']['{member}'];"
        for member in field.members.split(",")
    ]


def php_method(api: Api) -> str:
    """Return one PHP method that calls one C function."""
    lines = [
        "    /**",
        f"     * Call {api.c_name}.",
        "     *",
        "     * @param array<string, mixed> $in field values and output lengths",
        "     * @return array<string, array<int, float|int>> output fields",
        "     */",
        f"    public static function {method_name(api.c_name)}(array $in): array",
        "    {",
        "        $ffi = Library::ffi();",
        "        $args = $ffi->new('" + api.c_name + "_args');",
        "        $back = [];",
    ]
    for field in api.fields:
        if field.kind == "scalar":
            lines.append(f"        $args->{field.name} = $in['{field.name}'];")
        elif field.kind == "struct":
            lines.extend(php_struct(field))
        else:
            lines.extend(php_span(field))
    lines.extend(
        (
            "        $detail = $ffi->new('rm_sht_detail');",
            "        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \\FFI::addr($detail));",
            f"        $status = $ffi->{api.c_name}($args, $detailPtr);",
            "        Library::check($ffi, $status, $detail);",
        )
    )
    lines.extend(php_read(field) for field in api.fields if field.output)
    lines.extend(("        return $back;", "    }"))
    return "\n".join(lines)


def php_source(found: list[Api]) -> str:
    """Return the generated PHP wrapper."""
    head = [
        "<?php // DO NOT EDIT. tools/gen_php.py writes this file.",
        "// DO NOT EDIT. Run python3 tools/gen_php.py to write it again.",
        "// DO NOT EDIT. Each method calls one C function.",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\Sht;",
        "",
        "/** Static calls of the C library. A number is a field. A list is a buffer. */",
        "final class Native",
        "{",
        "    private function __construct()",
        "    {",
        "    }",
        "",
    ]
    body = "\n\n".join(php_method(api) for api in found)
    return "\n".join(head) + body + "\n}\n"


def declarations_text(items: list[str]) -> str:
    """Return declarations.h."""
    head = [
        "/* DO NOT EDIT. tools/gen_php.py writes this file. */",
        "/* DO NOT EDIT. Run python3 tools/gen_php.py to write it again. */",
        "/* DO NOT EDIT. Declarations for FFI, with no preprocessor line. */",
        "",
    ]
    return "\n".join(head + items) + "\n"


def line_value(text: str, label: str) -> str:
    """Return the text after one bold label, or an empty string."""
    match = re.search(r"^\*\*" + re.escape(label) + r":\*\* (.*)$", text, re.MULTILINE)
    if match is None:
        return ""
    return match.group(1).strip()


def function_docs(text: str) -> dict[str, Doc]:
    """Return the page words of each function in functions.md."""
    body = text.partition("\n## Fortran")[0]
    found: dict[str, Doc] = {}
    for part in re.split(r"\n### ", body)[1:]:
        title, _, rest = part.partition("\n")
        doc = Doc(
            line_value(rest, "In plain words"),
            line_value(rest, "Inputs"),
            line_value(rest, "Result"),
        )
        for name in title.split(","):
            cleaned = name.strip()
            if cleaned:
                found[cleaned] = doc
    if "scratch_len" in found:
        found["grid_scratch_len"] = found["scratch_len"]
    return found


def base_name(c_name: str) -> tuple[str, bool]:
    """Return the function name without a float suffix, and whether it is float."""
    short = c_name.removeprefix("rm_sht_")
    if short.endswith("_f32"):
        return short[:-4], True
    return short, False


def signature(fields: tuple[Field, ...]) -> str:
    """Return the argument list shown on the page."""
    names = [field.name for field in fields if field.kind != "span" or not field.output]
    if not names:
        names = [field.name for field in fields]
    return ", ".join(names)


def cell(text: str) -> str:
    """Return one table cell on one line."""
    return " ".join(text.replace("|", "/").split())


def fallback(fields: tuple[Field, ...], *, want_output: bool) -> str:
    """Return a short input or result line from the C fields."""
    names = [f"`{field.name}`" for field in fields if field.output is want_output]
    if not names:
        return "none"
    return ", ".join(names)


def row_plain(base: str, doc: Doc, groups: set[str], *, has_f32: bool) -> str:
    """Return the words of one table row, including the shared forms."""
    plain = doc.plain or "It calls the C library."
    if has_f32:
        plain += " The float form shares this line and uses float values."
    if not base.endswith("_u") and base + "_u" in groups:
        plain += f" The uncertain form `{base}_u` has its own line."
    if "bulk" in base:
        plain += " This is a bulk call."
    if "batch" in base:
        plain += " This is a batch call."
    return plain


def one_row(
    base: str,
    fields: tuple[Field, ...],
    docs: dict[str, Doc],
    groups: set[str],
    *,
    has_f32: bool,
) -> str:
    """Return one function-table line."""
    doc = docs.get(base, Doc("", "", ""))
    inputs = doc.inputs or fallback(fields, want_output=False)
    result = doc.result or fallback(fields, want_output=True)
    parts = [
        "| `",
        base,
        "(",
        signature(fields),
        ")` | ",
        cell(row_plain(base, doc, groups, has_f32=has_f32)),
        " | ",
        cell(inputs),
        " | ",
        cell(result),
        " |",
    ]
    return "".join(parts)


def table(found: list[Api], docs: dict[str, Doc]) -> str:
    """Return the function table, with float forms on the same line."""
    groups: dict[str, tuple[tuple[Field, ...], bool]] = {}
    order: list[str] = []
    for api in found:
        base, f32 = base_name(api.c_name)
        if base not in groups:
            order.append(base)
            groups[base] = (api.fields, f32)
        elif not f32:
            groups[base] = (api.fields, groups[base][1])
        else:
            groups[base] = (groups[base][0], True)
    names = set(groups)
    rows = [
        one_row(base, groups[base][0], docs, names, has_f32=groups[base][1])
        for base in order
    ]
    head = [
        "| Function | What it does | Inputs | Result |",
        "| --- | --- | --- | --- |",
    ]
    return "\n".join(head + rows)


def page_text(current: str, new_table: str) -> str:
    """Return the page with the table between the marker comments."""
    before, mark, rest = current.partition(BEGIN)
    _, end, after = rest.partition(END)
    if not mark or not end:
        message = "php/README.md: the marker comments are missing"
        raise SystemExit(message)
    return f"{before}{BEGIN}\n{new_table}\n{END}{after}"


def outputs() -> dict[Path, str]:
    """Return the text of each generated file."""
    items = header_items()
    structs = struct_map(items)
    found = apis(items, structs)
    docs = function_docs(FUNCTIONS.read_text(encoding="utf-8"))
    page = page_text(PAGE.read_text(encoding="utf-8"), table(found, docs))
    missing = "".join(
        f"{m[1]}\tThe forms of this language come with its own task.\n"
        for item in items
        if (m := FUNC.match(item)) and m[1].endswith(("_ratio", "_i64"))
    )
    return {
        DECLARATIONS: declarations_text(items),
        NATIVE: php_source(found),
        PAGE: page,
        ROOT / "php/not-in-this-package.tsv": missing,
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
            print("gen_php: " + str(path.relative_to(ROOT)) + " differs")
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
