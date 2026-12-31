"""Run the Rust and Python blocks of the task guides and check their printed results.

Use --self-test to also check rejection of wrong results and incomplete pages.
The older uncertainty guide has its own test in tests/guide_uncertainty.rs.
"""

import asyncio
import json
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"^```([^\n]*)\n(.*?)^```$", re.MULTILINE | re.DOTALL)
LINK = re.compile(r"\[[^\]]+\]\(([^)]+)\)")
SECTIONS = (
    "## Rust example", "## Python example", "## Inputs",
    "## Errors and what to do", "## Pitfalls", "## Related",
)


def examples(text: str) -> dict[str, str]:
    """Require one complete program per language and one shared expected result."""
    found = BLOCK.findall(text)
    if sorted(language for language, _ in found) != ["python", "rust", "text"]:
        message = "need exactly one rust, python and text block"
        raise ValueError(message)
    if not text.startswith("# ") or any(section not in text for section in SECTIONS):
        message = "missing guide title or required section"
        raise ValueError(message)
    if "| Name | Unit | Range | Outside the range |" not in text:
        message = "missing input table"
        raise ValueError(message)
    return dict(found)


def pages(root: Path) -> dict[str, str]:
    """Read every task guide and require its link in the index."""
    folder = root / "docs/guide"
    index = (folder / "index.md").read_text(encoding="utf-8")
    if "## Which function do I need?" not in index:
        message = "missing question index"
        raise ValueError(message)
    if "(numbers-with-an-uncertainty.md)" not in index:
        message = "missing uncertainty guide link"
        raise ValueError(message)
    result = {}
    for path in sorted(folder.glob("*.md")):
        if path.name in {"index.md", "numbers-with-an-uncertainty.md"}:
            continue
        if f"({path.name})" not in index:
            message = f"{path.name}: missing index link"
            raise ValueError(message)
        text = path.read_text(encoding="utf-8")
        examples(text)
        result[path.name] = text
    if not 4 <= len(result) <= 8:
        message = "need four to eight task guides"
        raise ValueError(message)
    check_links(folder, {"index.md": index, **result})
    readme = (root / "README.md").read_text(encoding="utf-8")
    if readme.find("(docs/guide/index.md)") < readme.index("## Install"):
        message = "README needs the guide index link after Install"
        raise ValueError(message)
    return result


def check_links(folder: Path, texts: dict[str, str]) -> None:
    """Reject missing local targets, including a guide removed from the directory."""
    for name, text in texts.items():
        for link in LINK.findall(text):
            target = link.partition("#")[0]
            if target and ":" not in target and not (folder / target).is_file():
                message = f"{name}: missing link target: {target}"
                raise ValueError(message)


async def run(program: str, *args: str) -> str:
    """Run a program without a shell and report its output on failure."""
    process = await asyncio.create_subprocess_exec(
        program, *args, cwd=ROOT,
        stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=45)
    except TimeoutError:
        process.kill()
        await process.wait()
        raise
    if process.returncode:
        message = f"{program} failed:\n{stdout.decode()}\n{stderr.decode()}"
        raise ValueError(message)
    return stdout.decode()


async def libraries() -> tuple[Path, Path, list[Path]]:
    """Build both libraries offline and use Cargo artifact paths, including custom targets."""
    output = await run(
        os.environ.get("CARGO", "cargo"), "build", "--offline", "--locked",
        "-p", "ricemath-sht", "-p", "ricemath-sht-capi", "--message-format=json",
    )
    artifacts = [json.loads(line) for line in output.splitlines() if line.startswith("{")]
    files = [
        Path(name) for item in artifacts if item.get("reason") == "compiler-artifact"
        for name in item["filenames"]
    ]
    rust = next(path for path in files if path.name == "libricemath_sht.rlib")
    native = next(path for path in files if path.suffix in {".so", ".dylib", ".dll"})
    dependencies = sorted({path.parent for path in files if path.suffix == ".rlib"})
    return rust, native, dependencies


def compare(expected: str, actual: str, label: str) -> None:
    """Reject a printed result that differs from the result on the page."""
    if actual != expected:
        message = f"{label}: expected {expected!r}, got {actual!r}"
        raise ValueError(message)


def check_results(text: str, outputs: dict[str, str], label: str) -> None:
    """Compare both programs with the expected result extracted from the page."""
    expected = examples(text)["text"]
    for language, output in outputs.items():
        compare(expected, output, f"{label}: {language}")


async def execute(text: str, folder: Path, rust: Path, dependencies: list[Path]) -> dict[str, str]:
    """Compile the exact Rust block and run both complete programs."""
    code = examples(text)
    source, binary = folder / "guide.rs", folder / "guide-bin"
    source.write_text(code["rust"], encoding="utf-8")
    search = [arg for path in dependencies for arg in ("-L", f"dependency={path}")]
    await run(
        "rustc", "--edition=2024", str(source), "--extern", f"ricemath_sht={rust}",
        *search, "-o", str(binary),
    )
    python = f"import sys; sys.path.insert(0, {str(folder)!r})\n" + code["python"]
    return {
        "rust": await run(str(binary)),
        "python": await run(sys.executable, "-I", "-c", python),
    }


def rejects_wrong_results(text: str, outputs: dict[str, str]) -> None:
    """Given a wrong number on a page, reject it for each language."""
    expected = examples(text)["text"]
    wrong = re.sub(r"\d", lambda match: "8" if match[0] == "9" else "9", expected, count=1)
    assert wrong != expected
    damaged = text.replace("```text\n" + expected, "```text\n" + wrong, 1)
    for language, output in outputs.items():
        try:
            check_results(damaged, {language: output}, "wrong number")
        except ValueError:
            continue
        message = f"accepted a wrong number for {language}"
        raise AssertionError(message)


def rejects_incomplete_pages(text: str) -> None:
    """Reject a missing program, missing result, missing table or incomplete guide."""
    for damaged in (
        text.replace("```python", "```", 1),
        text.replace("```rust", "```", 1),
        text.replace("```text", "```", 1),
        text.replace("## Pitfalls", "", 1),
        text.replace("| Name | Unit | Range | Outside the range |", "", 1),
    ):
        try:
            examples(damaged)
        except ValueError:
            continue
        message = "accepted an incomplete guide"
        raise AssertionError(message)


async def main() -> None:
    """Check guide links, execute examples and optionally test the checks."""
    guides = pages(ROOT)
    rust, native, dependencies = await libraries()
    with tempfile.TemporaryDirectory(prefix="sht-guides-") as directory:
        folder = Path(directory)
        package = folder / "pyrmathsht"
        shutil.copytree(ROOT / "python/pyrmathsht", package, ignore=shutil.ignore_patterns("_lib"))
        (package / "_lib").mkdir()
        shutil.copy2(native, package / "_lib" / native.name)
        for name, text in guides.items():
            outputs = await execute(text, folder, rust, dependencies)
            check_results(text, outputs, name)
            if "--self-test" in sys.argv:
                rejects_wrong_results(text, outputs)
                rejects_incomplete_pages(text)
            print(f"{name}: Rust and Python results match")
    if "--self-test" in sys.argv:
        print("Wrong numbers rejected for Rust and Python")
    print(f"GUIDES OK: {len(guides)} guides")


if __name__ == "__main__":
    asyncio.run(main())
