# Use integer fractions; cited marks measurements; exact-ok marks limits or constant tables.
"""Check Rust decimal tokens without rounding their decimal values."""

from __future__ import annotations

import argparse
import re
import sys
from fractions import Fraction
from pathlib import Path

SKIP = re.compile(
    r"(?P<comment>//[^\n]*)|(?P<block>/\*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>(?:b|c)?"(?:\\.|[^"\\])*")'
    r"|(?P<char>(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<identifier>[^\W\d]\w*)|(?P<other>.)",
    re.DOTALL,
)
TOKENS = re.compile(
    r"(?P<identifier>[^\W\d]\w*)"
    r"|(?P<base>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[ui](?:size|128|64|32|16|8))?)"
    r"|(?P<number>[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:(?:f32|f64)|[ui](?:size|128|64|32|16|8))?)"
    r"|(?P<punct>\.\.|[^\s])"
)
MARKS = ("cited", "exact-ok", "cited-begin", "exact-ok-begin")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def mask_rust(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and literals, and retain real line comments for marks."""
    masked = list(text)
    comments: dict[int, str] = {}
    position = 0
    line = 1
    while position < len(text):
        match = SKIP.match(text, position)
        assert match is not None
        end = match.end()
        kind = match.lastgroup
        if kind == "block":
            end = block_end(text, position)
        elif kind == "raw":
            closing = '"' + match.group("hashes")
            found = text.find(closing, end)
            end = len(text) if found < 0 else found + len(closing)
        elif kind == "comment":
            comments[line] = text[position + 2 : end].strip()
        if kind not in {"identifier", "other"}:
            masked[position:end] = [
                "\n" if char == "\n" else " " for char in text[position:end]
            ]
        line += text.count("\n", position, end)
        position = end
    return "".join(masked), comments


def line_mark(comment: str) -> tuple[bool, list[str]]:
    """Read a line mark and reject a missing source or reason."""
    for name in MARKS:
        prefix = name + ":"
        if comment.startswith(prefix):
            if not comment[len(prefix) :].strip():
                return False, [f"{name}: needs text after the colon"]
            return True, []
    return False, []


def is_exact(literal: str) -> bool:
    """Test the exact rational value, without conversion to a binary float."""
    value = Fraction(re.sub(r"f(?:32|64)$", "", literal).replace("_", ""))
    denominator = value.denominator
    return denominator & (denominator - 1) == 0


def refused_literals(code: str) -> list[tuple[int, str]]:
    """Return line numbers and inexact decimals, with tuple dots across lines."""
    refused = []
    previous = ""
    line = 1
    position = 0
    for token in TOKENS.finditer(code):
        line += code.count("\n", position, token.start())
        position = token.end()
        literal = token.group()
        decimal = any(char in literal for char in ".eE") or literal.endswith(
            ("f32", "f64")
        )
        if (
            token.lastgroup == "number"
            and previous != "."
            and decimal
            and not is_exact(literal)
        ):
            refused.append((line, literal))
        previous = literal
    return refused


PASS_CASES = (
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 + 0xFF + 0b1 + 0o7 + 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
    "3f64 + 2_f32 + 1_000.5",
    "#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
    "pair.\n0.1 + 1..=2 + 0xff_f32 + 0o7u8 + 0b1_i64",
    "1. + 125e-3 + 0.000_976_562_5f64",
    "// exact-ok-begin: formula pi\n0.3\n// exact-ok-end\n1.0",
    'r###"0.1 "0.2"## \n0.3"###; br#"0.1"#; cr"0.1"',
    "'0'; '\\n'; '\\x30'; '\\u{30}'; b'0'",
    '"escaped \\" 0.1"; b"0.1"; c"0.1"',
    "/* #[cfg(test)] \n0.1 */ 1.0",
    (
        "// cited-begin: source\n// exact-ok-begin: formula pi\n0.1\n"
        "// exact-ok-end\n0.2\n// cited-end"
    ),
)
FAIL_CASES = (
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:",
    "// cited-begin: source\n0.1\n// cited-end\n0.1",
    "0.1; // note: cited: x",
    "// exact-ok-begin:",
    "// exact-ok-begin: formula pi\n0.3\n// exact-ok-end\n0.1",
    "0.1; // cited:   ",
    '"// cited: source"; 0.1',
    "/* // cited-begin: source */ 0.1",
    'r#"#[cfg(test)]"#; 0.1',
    "pair.\n0.1 + 0.3",
)


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostic messages for code in memory."""
    code, comments = mask_rust(text)
    errors = []
    active: set[str] = set()
    exempt: set[int] = set()
    checked = []
    for line, source in enumerate(code.splitlines(), 1):
        if source.strip() == "#[cfg(test)]":
            break
        checked.append(source)
        comment = comments.get(line, "")
        marked, invalid = line_mark(comment)
        errors.extend(f"{path}:{line}: {error}" for error in invalid)
        for name in ("cited", "exact-ok"):
            if comment == name + "-end":
                active.discard(name)
            elif comment.startswith(name + "-begin:") and marked:
                active.add(name)
        if marked or active:
            exempt.add(line)
    errors.extend(
        f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
        for line, literal in refused_literals("\n".join(checked))
        if line not in exempt
    )
    return errors


def self_test() -> None:
    """Check all required passing forms and failing forms in memory."""
    for case in PASS_CASES:
        assert not check_text(case, "case.rs"), case
    for case in FAIL_CASES:
        assert check_text(case, "case.rs"), case
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope(scope: Path) -> list[str]:
    """Check every listed file, and reject a path that is not a file."""
    errors = []
    for entry in scope.read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = Path(entry)
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run in-memory tests or the scope check from the repository root."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(Path("tools/exact_scope.txt"))
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
