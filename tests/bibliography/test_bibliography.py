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

SOURCE = "/// Alpha.\npub fn alpha() {}\n\npub struct X;\nimpl X {\n    /// Beta.\n    pub fn beta() {}\n}\n"
WORKS = '[a1999]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 1999\nchecked = "no"\n'
METHODS = "# Methods\n\n## alpha\n\nText.\n\n## Xbeta\n\nText.\n"
GOOD_FUNCTIONS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["X::beta"]\nkind = "same-as"\nof = "alpha"\n'
)


def sample(functions=GOOD_FUNCTIONS, gaps="", first="", works=WORKS, methods=METHODS):
    """Make a small repository in a new folder and return its path."""
    root = Path(tempfile.mkdtemp())
    for rel, text in {
        "src/complex.rs": SOURCE, "docs/bibliography/works.toml": works,
        "docs/bibliography/functions.toml": functions, "docs/missing-citations.txt": gaps,
        "docs/bibliography/first-gaps.txt": first, "docs/methods/m.md": methods,
    }.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return root


def faults(root):
    """The faults that the entry check gives."""
    errors = []
    BIB.check_entries(root, errors)
    return errors


class BibliographyCheck(unittest.TestCase):
    """One test for each failure of `--check`."""

    def test_good_sample_passes(self):
        """A complete sample has no fault, and its written files match."""
        root = sample()
        self.assertEqual(faults(root), [])
        self.assertEqual(BIB.run(root, True), [])
        self.assertEqual(BIB.run(root, False), [])

    def test_function_without_entry_is_named(self):
        """A public function with no entry fails and the message names it."""
        root = sample(functions='["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n')
        self.assertTrue(any(f.startswith("X::beta: public function has no entry") for f in faults(root)))

    def test_open_function_must_be_in_gap_list(self):
        """An entry with `read: none` and no derivation fails unless it is in the gap list."""
        funcs = ('["alpha"]\nkind = "published"\nmethod = "docs/methods/m.md#alpha"\n'
                 'refs = [{ work = "a1999", locator = "missing", read = "none", role = "formula" }]\n'
                 '["X::beta"]\nkind = "same-as"\nof = "alpha"\n')
        self.assertTrue(any("alpha: not complete" in f for f in faults(sample(functions=funcs))))
        gaps = "alpha\treason\nX::beta\treason\n"
        self.assertEqual(faults(sample(functions=funcs, gaps=gaps, first=gaps)), [])

    def test_gap_name_not_in_first_gaps_fails(self):
        """A gap that is not in first-gaps.txt fails."""
        funcs = '["alpha"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#alpha"\n["X::beta"]\nkind = "same-as"\nof = "alpha"\n'
        gaps = "alpha\treason\nX::beta\treason\n"
        found = faults(sample(functions=funcs, gaps=gaps, first="alpha\n"))
        self.assertTrue(any(f.startswith("X::beta: in docs/missing-citations.txt but not in first") for f in found))

    def test_complete_function_in_gap_list_fails(self):
        """A complete function in the gap list fails."""
        found = faults(sample(gaps="alpha\treason\n", first="alpha\n"))
        self.assertTrue(any(f.startswith("alpha: complete") for f in found))

    def test_name_not_in_src_fails(self):
        """An entry for a function that does not exist fails."""
        funcs = GOOD_FUNCTIONS + '["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
        self.assertTrue(any(f == "ghost: does not exist in src/" for f in faults(sample(functions=funcs))))

    def test_ref_without_work_fails(self):
        """A ref that names no work of works.toml fails."""
        funcs = GOOD_FUNCTIONS.replace('method = "docs/methods/m.md#alpha"\n', 'method = "docs/methods/m.md#alpha"\nrefs = [{ work = "nobody", locator = "p1", read = "direct", role = "formula" }]\n')
        self.assertTrue(any("work 'nobody'" in f for f in faults(sample(functions=funcs))))

    def test_via_and_heading_and_locator(self):
        """A missing `via`, a missing heading and a missing locator each fail."""
        ref = 'refs = [{ work = "a1999", locator = "p1", read = "via", role = "formula" }]\n'
        funcs = GOOD_FUNCTIONS.replace('method = "docs/methods/m.md#alpha"\n', 'method = "docs/methods/m.md#alpha"\n' + ref)
        self.assertTrue(any("`via` must name a work" in f for f in faults(sample(functions=funcs))))
        no_head = GOOD_FUNCTIONS.replace("#alpha", "#absent")
        self.assertTrue(any("absent" in f for f in faults(sample(functions=no_head))))
        ref = 'refs = [{ work = "a1999", locator = "", read = "direct", role = "formula" }]\n'
        funcs = GOOD_FUNCTIONS.replace('method = "docs/methods/m.md#alpha"\n', 'method = "docs/methods/m.md#alpha"\n' + ref)
        self.assertTrue(any("needs a locator" in f for f in faults(sample(functions=funcs))))

    def test_spec_citation_cannot_say_more_than_register(self):
        """A spec citation with `read: direct` fails when the register says none."""
        funcs = ('["alpha"]\nkind = "published"\nmethod = "docs/methods/m.md#alpha"\n'
                 'refs = [{ work = "a1999", locator = "missing", read = "none", role = "formula" }]\n')
        root = sample(functions=funcs)
        (root / "spec").mkdir()
        cite = {"source": "s", "work": "a1999", "locator": "p1", "read": "direct"}
        (root / "spec/x.yaml").write_text(json.dumps({"functions": ["alpha"], "citations": [cite]}))
        errors = []
        BIB.check_specs(root, errors)
        self.assertEqual(len(errors), 1)

    def test_written_file_that_differs_fails(self):
        """A changed generated file fails the check."""
        root = sample()
        BIB.run(root, True)
        (root / "docs/bibliography/works.bib").write_text("changed", encoding="utf-8")
        self.assertTrue(any("works.bib: differs" in f for f in BIB.run(root, False)))


if __name__ == "__main__":
    unittest.main()
