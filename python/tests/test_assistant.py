"""The package holds assistant.json, equal to docs/assistant/functions.json, and it names each function."""

import importlib.resources
import json
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
PYDIR = HERE.parent
ROOT = PYDIR.parent
sys.path.insert(0, str(PYDIR))

import pyrmathmachdesign as pm


class Assistant(unittest.TestCase):  # noqa: V102
    def test_package_file_equals_the_source_and_names_each_function(self):
        text = importlib.resources.files("pyrmathmachdesign").joinpath("assistant.json").read_bytes()
        source = ROOT / "docs" / "assistant" / "functions.json"
        if source.is_file():
            self.assertEqual(text, source.read_bytes())
        names = [e["function"] for e in json.loads(text)["functions"]]
        self.assertEqual(names, sorted(set(names)))
        self.assertTrue(all(callable(getattr(pm, n, None)) for n in names))


if __name__ == "__main__":
    unittest.main()
