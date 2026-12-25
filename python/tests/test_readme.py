"""Run each Python example of the README and compare its output."""

import contextlib
import io
import re
import runpy
import tempfile
import unittest
from pathlib import Path

README = Path(__file__).resolve().parents[1] / "README.md"
PAIR = re.compile(r"```python\n((?:(?!```).)*?)```\n\nOutput:\n\n```text\n(.*?)```", re.S)


class ReadmeTests(unittest.TestCase):
    """Check the examples of the page."""

    def test_examples_print_the_shown_output(self) -> None:
        """Given each README example, when it runs, then it prints the output shown."""
        pairs = PAIR.findall(README.read_text(encoding="utf-8"))
        self.assertGreaterEqual(len(pairs), 5)
        for code, shown in pairs:
            buffer = io.StringIO()
            with tempfile.TemporaryDirectory() as folder:
                script = Path(folder) / "example.py"
                script.write_text(code, encoding="utf-8")
                with contextlib.redirect_stdout(buffer):
                    runpy.run_path(str(script))
            self.assertEqual(buffer.getvalue(), shown, code)


if __name__ == "__main__":
    unittest.main()
