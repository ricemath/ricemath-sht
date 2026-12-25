"""Check the spec files in spec/ against the public functions of the crate.

Standard library only; run with `python3 -I tools/check_specs.py`.
Each spec file is JSON text (JSON is valid YAML), so the standard library can read it.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULES = [
    "src/complex.rs", "src/legendre.rs", "src/quadrature.rs", "src/rings.rs", "src/rotation.rs",
    "src/masked/mod.rs",
    "src/spin.rs", "src/transform.rs", "src/uncertainty.rs", "src/vector/mod.rs",
    "src/wigner3j/mod.rs",
]
KEYS = ["name", "module", "status", "functions", "signatures", "summary", "fixture", "formula",
        "range_note", "citations", "validation", "types"]
PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)")


def public_functions(path: str) -> set[str]:
    """Names of `pub fn` outside the test module (a private module is not callable)."""
    names = set()
    for line in (ROOT / path).read_text(encoding="utf-8").splitlines():
        if line.startswith("#[cfg(test)]"):
            break
        found = PUB_FN.match(line)
        if found:
            names.add(found.group(1))
    return names


def check_spec(spec_path: Path, covered: dict[str, set[str]]) -> list[str]:
    """Check one spec file; add the functions it names to `covered`."""
    label = spec_path.name
    try:
        spec = json.loads(spec_path.read_text(encoding="utf-8"))
    except ValueError as exc:
        return [f"{label}: cannot read: {exc}"]
    errors = [f"{label}: key missing: {k}" for k in KEYS if k not in spec]
    module = spec.get("module")
    if module not in covered:
        return [*errors, f"{label}: module {module!r} is not a listed module"]
    existing = public_functions(module)
    for fn in spec.get("functions", []):
        if fn not in existing:
            errors.append(f"{label}: function {fn} does not exist in {module}")
        covered[module].add(fn)
    for item in spec.get("validation", []):
        test = item.get("test", "")
        if not test or not (ROOT / test.split("::")[0]).is_file():
            errors.append(f"{label}: test file does not exist: {test!r}")
    return errors


def main() -> int:
    """Run all checks and print the errors."""
    errors = []
    covered = {m: set() for m in MODULES}
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    if not specs:
        errors.append("spec/: no spec file")
    for spec_path in specs:
        errors += check_spec(spec_path, covered)
    for module in MODULES:
        errors += [
            f"{module}: pub fn {fn} is in no spec"
            for fn in sorted(public_functions(module) - covered[module])
        ]
    print("\n".join(errors) or "specs: OK")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
