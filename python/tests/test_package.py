"""Acceptance checks for the Python interface."""
import inspect
import re
import unittest
from pathlib import Path

import pyrmathsht as sht

ROOT = Path(__file__).resolve().parents[2]


class PackageTests(unittest.TestCase):
    """Check the public interface and errors."""

    def test_public_coverage(self):
        """Given Rust functions, each has a documented, typed Python entry."""
        names = set()
        for source in (ROOT / 'src').glob('*.rs'):
            names.update(re.findall(r'^pub (?:const )?fn (\w+)', source.read_text(), re.M))
        names.discard('new')
        names.discard('scratch_len')
        for name in names:
            with self.subTest(name=name):
                function = getattr(sht, name)
                self.assertTrue(inspect.getdoc(function))
                signature = inspect.signature(function)
                self.assertIsNot(signature.return_annotation, inspect.Signature.empty)
                for parameter in signature.parameters.values():
                    self.assertIsNot(parameter.annotation, inspect.Parameter.empty)

    def test_errors(self):
        """Given rejected inputs, errors retain Rust details."""
        for call, name in [
            (lambda: sht.legendre_value(5, 3, 0.5), 'degree'),
            (lambda: sht.spin_column(7, 0, 0.5, 4), 'spin'),
            (lambda: sht.polar(0j, [0.1, 0.1, 0]), 'value'),
        ]:
            with self.assertRaises(sht.ShtError) as caught:
                call()
            error = caught.exception
            self.assertIsInstance(error, ValueError)
            self.assertEqual(error.name, name)
            self.assertTrue(error.kind)
            self.assertTrue(error.reason)


if __name__ == '__main__':
    unittest.main()
