"""Tests of `Settings.describe()` and the array calls."""

import array
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import pyrmathmachdesign as pm
from pyrmathmachdesign import Settings


class Describe(unittest.TestCase):  # noqa: V102
    def test_defaults(self):
        rows = Settings().describe(as_dict=True)
        row = rows["cone_half_angle"]
        self.assertEqual(row["unit"], "rad")
        self.assertEqual(row["origin"], "default")
        self.assertEqual(row["std_dev"], 0.0)
        self.assertTrue(row["citation"])
        self.assertIn("size_factor.exponent", rows)

    def test_origins(self):
        s = Settings()
        s.apply_yaml("machdesign:\n  cone_half_angle: 0.6\n", file="a.yml")
        s.apply_env_text("RICEMATH_MACHDESIGN_ENDURANCE_LIMIT__RATIO=0.45\n", file=".env")
        s.apply_environ({"RICEMATH_MACHDESIGN_BEARING_EXPONENT_BALL": "3.5"})
        s.endurance_limit.cap = (6.0e8, 1.0e7)  # noqa: V101
        rows = s.describe(as_dict=True)
        self.assertEqual(rows["cone_half_angle"]["origin"], "file a.yml, line 2")
        self.assertEqual(rows["endurance_limit.ratio"]["origin"], ".env file .env, line 1")
        self.assertEqual(rows["bearing_exponent_ball"]["origin"], "environment variable RICEMATH_MACHDESIGN_BEARING_EXPONENT_BALL")
        self.assertEqual(rows["endurance_limit.cap"]["origin"], "program")
        self.assertEqual(rows["endurance_limit.cap"]["std_dev"], 1.0e7)
        self.assertEqual(s.copy().describe(as_dict=True), rows)

    def test_text(self):
        text = Settings().describe()
        self.assertIn("cone_half_angle = 0.5235987755982989 +- 0.0 rad", text)
        self.assertIn("origin: default", text)

    def test_failed_apply_changes_no_origin(self):
        s = Settings()
        with self.assertRaises(pm.RicemathError):
            s.apply_yaml("machdesign:\n  cone_half_angle: x\n")
        self.assertEqual(s.describe(as_dict=True)["cone_half_angle"]["origin"], "default")


class Batch(unittest.TestCase):  # noqa: V102
    def test_list_array_buffer(self):
        want = [pm.tresca_stress(3e8, 1e8, 0.0), pm.tresca_stress(2e8, 0.0, 0.0)]
        a, b, c = [3e8, 2e8], array.array("d", [1e8, 0.0]), memoryview(array.array("d", [0.0, 0.0]))
        out = pm.tresca_stress_batch(a, b, c)
        self.assertIsInstance(out, array.array)
        self.assertEqual(list(out), want)

    def test_numpy_optional(self):
        try:
            import numpy
        except ImportError:
            self.skipTest("NumPy is not installed")
        out = pm.tresca_stress_batch(numpy.array([3e8]), numpy.array([1e8]), numpy.array([0.0], dtype=numpy.float32))  # type: ignore[arg-type]  # pyright: ignore[reportArgumentType]
        self.assertEqual(list(out), [pm.tresca_stress(3e8, 1e8, 0.0)])

    def test_empty_and_length_mismatch(self):
        self.assertEqual(len(pm.tresca_stress_batch([], [], [])), 0)
        with self.assertRaises(ValueError):
            pm.tresca_stress_batch([1.0], [1.0, 2.0], [1.0])

    def test_settings_and_bad_element(self):
        s = Settings()
        s.endurance_limit.ratio = 0.4  # noqa: V101
        self.assertEqual(list(pm.endurance_limit_estimate_batch([8e8], settings=s)), [pm.endurance_limit_estimate(8e8, settings=s)])
        out = pm.helical_spring_rate_batch([1e9, 1e9], [0.0, 0.001], [0.01, 0.01], [5.0, 5.0])
        self.assertNotEqual(out[0], out[0])  # NaN marks an invalid element
        self.assertEqual(out[1], pm.helical_spring_rate(1e9, 0.001, 0.01, 5.0))


if __name__ == "__main__":
    unittest.main()
