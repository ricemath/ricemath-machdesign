"""Tests of the generated functions (unittest; the project has no pytest).

Reference files: tests/data/*.tsv (written by tools/oracle). Each row is: name+index, inputs, result, gradient.
"""

import ctypes
import glob
import inspect
import math
import re
import struct
import subprocess
import sys
import unittest
from pathlib import Path
from typing import cast

HERE = Path(__file__).resolve().parent
PYDIR = HERE.parent
ROOT = PYDIR.parent
sys.path.insert(0, str(PYDIR))

import pyrmathmachdesign as pm
from pyrmathmachdesign import _native as native

ALIASES = {
    "shaft_goodman": "shaft_diameter_de_goodman", "shaft_elliptic": "shaft_diameter_de_elliptic",
    "shaft_safety_goodman": "shaft_safety_factor_de_goodman", "shaft_safety_elliptic": "shaft_safety_factor_de_elliptic",
    "gear_bending": "gear_tooth_bending_stress", "gear_contact": "gear_tooth_contact_stress",
    "elastic": "elastic_coefficient", "bearing_life": "bearing_l10_life", "bearing_hours": "bearing_l10_hours",
    "bearing_load": "bearing_equivalent_radial_load", "spring_rate": "helical_spring_rate",
    "spring_stress": "helical_spring_stress", "spring_stress_k": "helical_spring_stress_k",
    "spring_direct_shear_factor": "helical_spring_direct_shear_factor", "intensity": "mode_i_stress_intensity",
    "critical": "critical_crack_length", "neuber": "notch_sensitivity_neuber", "peterson": "notch_sensitivity_peterson",
    "notch_factor": "fatigue_notch_factor", "c_si": "paris_c_to_si", "sines": "sines_criterion",
    "crossland": "crossland_criterion", "rect_rn": "neutral_radius_rectangle", "circle_rn": "neutral_radius_circle",
    "trap_rn": "neutral_radius_trapezoid", "t_rn": "neutral_radius_t_section", "rect_e": "curved_beam_eccentricity_rectangle",
    "circle_e": "curved_beam_eccentricity_circle", "screw_raise": "power_screw_raise_torque",
    "screw_lower": "power_screw_lower_torque", "screw_eff": "power_screw_efficiency", "fit_p": "interference_fit_pressure",
    "clutch_wear": "clutch_torque_uniform_wear", "clutch_pressure": "clutch_torque_uniform_pressure",
}


def bits(x):
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def raw_call(name, values):
    """The C function called with ctypes, without the code of the package (the reference bits)."""
    fn = getattr(native.lib, "rm_machdesign_" + name)
    fn.restype = ctypes.c_int32
    out = ctypes.c_double(0.0)
    flags = [ctypes.c_int32(0) for _ in range(_flags(name))]
    fn.argtypes = [ctypes.c_double] * len(values) + [ctypes.POINTER(ctypes.c_double)] * 1 + \
        [ctypes.POINTER(ctypes.c_int32)] * len(flags) + [ctypes.POINTER(native.Detail)]
    detail = native.Detail()
    status = fn(*values, ctypes.byref(out), *[ctypes.byref(f) for f in flags], ctypes.byref(detail))
    return status, out.value


def _flags(name):
    header = (ROOT / "capi" / "include" / "ricemath_machdesign.h").read_text()
    found = re.search(r"int32_t rm_machdesign_" + name + r"\(([^)]*)\);", header)
    assert found is not None
    return len(re.findall(r"int32_t\* out_", found.group(1)))


def replay_rows():
    for path in sorted(glob.glob(str(ROOT / "tests" / "data" / "*.tsv"))):
        for line in Path(path).read_text().splitlines():
            cols = line.rstrip("\n").split("\t")
            name = ALIASES.get(re.sub(r"\d+$", "", cols[0]), re.sub(r"\d+$", "", cols[0]))
            fn = getattr(pm, name, None)
            if fn is None or len(cols) < 3 or "," in cols[2]:
                continue
            params = [p for p in inspect.signature(fn).parameters.values()
                      if p.kind is p.POSITIONAL_OR_KEYWORD and p.annotation == "Number"]
            try:
                values = [float(v) for v in cols[1].split(",")]
            except ValueError:
                continue
            if len(params) != len(values) or len(params) != len(inspect.signature(fn).parameters) - len(
                    [p for p in inspect.signature(fn).parameters.values() if p.kind is p.KEYWORD_ONLY]):
                continue
            yield name, fn, values, float(cols[2])


class ReplayTest(unittest.TestCase):
    def test_reference_rows_have_the_bits_of_the_c_call(self):
        count = 0
        for name, fn, values, expected in replay_rows():
            with self.subTest(name=name, values=values):
                got = fn(*values)
                status, raw = raw_call(name, values)
                self.assertEqual(status, 0)
                self.assertEqual(bits(got), bits(raw))
                if math.isfinite(expected) and expected != 0.0:
                    self.assertLess(abs(got - expected) / abs(expected), 1e-9)
                count += 1
        self.assertGreater(count, 60)

    def test_exact_input_gives_the_plain_value(self):
        for name, fn, values, _ in replay_rows():
            if not hasattr(pm._functions, name) or "correlation" not in inspect.signature(fn).parameters:
                continue
            with self.subTest(name=name):
                plain = fn(*values)
                unc = fn(*[pm.Measured(v, 0.0) for v in values])
                self.assertIsInstance(unc, pm.Uncertain)
                self.assertEqual(bits(unc.value), bits(plain))
                self.assertEqual(unc.std_dev, 0.0)

    def test_uncertain_number_and_correlation(self):
        a = cast(pm.Uncertain, pm.bolt_torque(pm.Measured(0.2, 0.02), 0.01, 1000.0))
        self.assertAlmostEqual(a.value, 2.0)
        self.assertAlmostEqual(a.std_dev, 0.2)
        self.assertIsNone(a.warning)
        eye = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
        b = cast(pm.Uncertain, pm.bolt_torque(pm.Measured(0.2, 0.02), pm.Measured(0.01, 0.001), 1000.0, correlation=eye))
        c = cast(pm.Uncertain, pm.bolt_torque(pm.Measured(0.2, 0.02), pm.Measured(0.01, 0.001), 1000.0))
        self.assertEqual(bits(b.std_dev), bits(c.std_dev))
        full = [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        d = cast(pm.Uncertain, pm.bolt_torque(pm.Measured(0.2, 0.02), pm.Measured(0.01, 0.001), 1000.0, correlation=full))
        self.assertGreater(d.std_dev, c.std_dev)
        with self.assertRaises(ValueError):
            pm.bolt_torque(1.0, 1.0, 1.0, correlation=[[1.0]])


class FormTest(unittest.TestCase):
    def test_float_result_and_settings_argument(self):
        self.assertIsInstance(pm.endurance_limit_estimate(600e6), float)
        s = pm.Settings()
        self.assertEqual(pm.endurance_limit_estimate(600e6, settings=s), pm.endurance_limit_estimate(600e6))

    def test_enums_keys_and_calibrations(self):
        self.assertEqual(pm.SpringEnd.SQUARED, 2)
        self.assertEqual(pm.helical_spring_active_coils(pm.SpringEnd.SQUARED, 10.0), 8.0)
        self.assertGreater(pm.bearing_l10_life_with(pm.BearingKind.BALL, 1e4, 2e3), 0.0)
        cal = pm.calibrations()
        self.assertIn("nasa_rp1123", cal)
        self.assertTrue(cal["nasa_rp1123"])
        self.assertGreater(pm.size_factor("nasa_rp1123", 0.02), 0.0)
        with self.assertRaises(pm.RicemathError):
            pm.size_factor("no_such_set", 0.02)

    def test_multiple_outputs_are_a_named_tuple(self):
        r = pm.mohr_circle_2d(1e8, 0.0, 2e7)
        self.assertGreater(r.sigma_1_pa, r.sigma_2_pa)

    def test_each_function_refuses_a_number_that_is_not_finite(self):
        count = 0
        for name in pm._functions.__all__:
            fn = getattr(pm, name, None)
            if not inspect.isfunction(fn) or name == "calibrations":
                continue
            args = []
            for p in inspect.signature(fn).parameters.values():
                if p.kind is p.KEYWORD_ONLY:
                    continue
                if p.annotation in ("SpringEnd", "SpringHold", "BearingKind"):
                    args.append(0)
                elif p.annotation == "str":
                    args.append("nasa_rp1123")
                else:
                    args.append(1.0)
            args[-1] = float("nan")
            with self.subTest(name=name), self.assertRaises(pm.CalculationError):
                fn(*args)
            count += 1
        self.assertGreater(count, 60)


class GeneratorTest(unittest.TestCase):
    def test_generated_file_is_current(self):
        run = subprocess.run([sys.executable, "-I", str(ROOT / "tools" / "gen_python.py"), "--check"],
                             capture_output=True, text=True, check=False)
        self.assertEqual(run.returncode, 0, run.stderr)


if __name__ == "__main__":
    unittest.main()
