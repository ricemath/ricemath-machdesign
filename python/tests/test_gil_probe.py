"""The import of the package does not switch the GIL on (unittest; the project has no pytest)."""

import os
import subprocess
import sys
import sysconfig
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import gil_probe

FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


class GilProbeTest(unittest.TestCase):
    def test_import_keeps_the_gil_state(self):
        env = os.environ.copy()
        done = subprocess.run(
            [sys.executable, "-I", str(HERE / "gil_probe.py")],
            capture_output=True, text=True, env=env, check=False,
        )
        self.assertEqual(done.returncode, 0, done.stderr)
        before, after = (word == "True" for word in done.stdout.split())
        self.assertTrue(gil_probe.compare((before, after), free_threaded=FREE_THREADED))
        if FREE_THREADED:
            self.assertEqual((before, after), (False, False))
        else:
            self.assertEqual(before, after)

    def test_compare_rejects_a_wrong_pair(self):
        self.assertFalse(gil_probe.compare((False, True), free_threaded=False))
        self.assertFalse(gil_probe.compare((True, False), free_threaded=False))
        self.assertFalse(gil_probe.compare((False, True), free_threaded=True))
        self.assertFalse(gil_probe.compare((True, True), free_threaded=True))
        self.assertTrue(gil_probe.compare((True, True), free_threaded=False))
        self.assertTrue(gil_probe.compare((False, False), free_threaded=True))


if __name__ == "__main__":
    unittest.main()
