"""Check that the package carries the description of its functions for assistants."""

import importlib.resources
import json
import unittest
from pathlib import Path

import pyrmathsht

ROOT = Path(__file__).resolve().parents[2]


class AssistantTests(unittest.TestCase):
    """Check the copy of docs/assistant/functions.json in the package."""

    def test_package_copy(self) -> None:
        """Given the installed package, it has assistant.json equal to the docs file."""
        copy = importlib.resources.files("pyrmathsht") / "assistant.json"
        text = copy.read_text(encoding="utf-8")
        assert text.encode() == (ROOT / "docs/assistant/functions.json").read_bytes()
        data = json.loads(text)
        assert data["library"] == "pyrmathsht"
        assert pyrmathsht.__name__ == "pyrmathsht"
        assert data["functions"]


if __name__ == "__main__":
    unittest.main()
