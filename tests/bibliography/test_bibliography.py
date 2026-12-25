"""Tests of tools/bibliography.py: each failure of the check, proved on a small sample."""
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
SPEC = importlib.util.spec_from_file_location("bibliography", TOOL)
BIB = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BIB)

SOURCE = (
    "/// Alpha.\npub fn alpha() {}\n\npub struct X;\nimpl X {\n    /// Beta.\n"
    "    pub fn beta() {}\n}\n"
)
WORKS = '[a1999]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 1999\nchecked = "no"\n'
METHODS = "# Methods\n\n## alpha\n\nText.\n\n## Xbeta\n\nText.\n"
ALPHA = '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
BETA = '["X::beta"]\nkind = "same-as"\nof = "alpha"\n'
GOOD = ALPHA + "\n" + BETA
OPEN_REF = (
    'refs = [{ work = "a1999", locator = "missing", read = "none", role = "formula" }]\n'
)
OPEN_ALPHA = (
    '["alpha"]\nkind = "published"\nmethod = "docs/methods/m.md#alpha"\n' + OPEN_REF
)
HEAD = 'method = "docs/methods/m.md#alpha"\n'


def sample(functions: str = GOOD, gaps: str = "", first: str = "") -> Path:
    """Make a small repository in a new folder and return its path."""
    root = Path(tempfile.mkdtemp())
    files = {
        "src/complex.rs": SOURCE,
        "docs/bibliography/works.toml": WORKS,
        "docs/bibliography/functions.toml": functions,
        "docs/missing-citations.txt": gaps,
        "docs/bibliography/first-gaps.txt": first,
        "docs/methods/m.md": METHODS,
    }
    for rel, text in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return root


def faults(root: Path) -> list[str]:
    """Return the faults that the entry check gives."""
    errors: list[str] = []
    BIB.check_entries(root, errors)
    return errors


class BibliographyCheck(unittest.TestCase):
    """One test for each failure of `--check`."""

    def test_good_sample_passes(self) -> None:
        """A complete sample has no fault, and its written files match."""
        root = sample()
        assert faults(root) == []
        assert BIB.run(root, write=True) == []
        assert BIB.run(root, write=False) == []

    def test_function_without_entry_is_named(self) -> None:
        """A public function with no entry fails and the message names it."""
        found = faults(sample(functions=ALPHA))
        assert any(f.startswith("X::beta: public function has no entry") for f in found)

    def test_open_function_must_be_in_gap_list(self) -> None:
        """An entry with `read: none` and no derivation fails unless it is in the gap list."""
        funcs = OPEN_ALPHA + BETA
        assert any("alpha: not complete" in f for f in faults(sample(functions=funcs)))
        gaps = "alpha\treason\nX::beta\treason\n"
        assert faults(sample(functions=funcs, gaps=gaps, first=gaps)) == []

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        """A gap that is not in first-gaps.txt fails."""
        funcs = '["alpha"]\nkind = "algorithm"\n' + HEAD + BETA
        gaps = "alpha\treason\nX::beta\treason\n"
        found = faults(sample(functions=funcs, gaps=gaps, first="alpha\n"))
        assert any(f.startswith("X::beta: in docs/missing-citations.txt") for f in found)

    def test_complete_function_in_gap_list_fails(self) -> None:
        """A complete function in the gap list fails."""
        found = faults(sample(gaps="alpha\treason\n", first="alpha\n"))
        assert any(f.startswith("alpha: complete") for f in found)

    def test_name_not_in_src_fails(self) -> None:
        """An entry for a function that does not exist fails."""
        funcs = GOOD + '\n["ghost"]\nkind = "definition"\n' + HEAD
        assert "ghost: does not exist in src/" in faults(sample(functions=funcs))

    def test_ref_without_work_fails(self) -> None:
        """A ref that names no work of works.toml fails."""
        ref = 'refs = [{ work = "nobody", locator = "p1", read = "direct", role = "formula" }]\n'
        funcs = GOOD.replace(HEAD, HEAD + ref)
        assert any("work 'nobody'" in f for f in faults(sample(functions=funcs)))

    def test_via_without_work_fails(self) -> None:
        """A `via` ref with no `via` work fails."""
        ref = 'refs = [{ work = "a1999", locator = "p1", read = "via", role = "formula" }]\n'
        funcs = GOOD.replace(HEAD, HEAD + ref)
        assert any("`via` must name a work" in f for f in faults(sample(functions=funcs)))

    def test_missing_heading_fails(self) -> None:
        """A method heading that is not in the file fails."""
        funcs = GOOD.replace("#alpha", "#absent")
        assert any("absent" in f for f in faults(sample(functions=funcs)))

    def test_direct_ref_without_locator_fails(self) -> None:
        """A direct ref with no locator fails."""
        ref = 'refs = [{ work = "a1999", locator = "", read = "direct", role = "formula" }]\n'
        funcs = GOOD.replace(HEAD, HEAD + ref)
        assert any("needs a locator" in f for f in faults(sample(functions=funcs)))

    def test_spec_citation_cannot_say_more_than_register(self) -> None:
        """A spec citation with `read: direct` fails when the register says none."""
        root = sample(functions=OPEN_ALPHA)
        (root / "spec").mkdir()
        cite = {"source": "s", "work": "a1999", "locator": "p1", "read": "direct"}
        text = json.dumps({"functions": ["alpha"], "citations": [cite]})
        (root / "spec/x.yaml").write_text(text, encoding="utf-8")
        errors: list[str] = []
        BIB.check_specs(root, errors)
        assert len(errors) == 1

    def test_written_file_that_differs_fails(self) -> None:
        """A changed generated file fails the check."""
        root = sample()
        BIB.run(root, write=True)
        (root / "docs/bibliography/works.bib").write_text("changed", encoding="utf-8")
        assert any("works.bib: differs" in f for f in BIB.run(root, write=False))


if __name__ == "__main__":
    unittest.main()
