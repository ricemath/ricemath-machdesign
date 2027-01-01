"""Tests of the Python settings loader (unittest; the project has no pytest)."""

import os
import subprocess
import sys
import tempfile
import threading
import unittest
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
PYDIR = HERE.parent
ROOT = PYDIR.parent
sys.path.insert(0, str(PYDIR))

import pyrmathmachdesign as pm
from pyrmathmachdesign import Settings


def unescape(text):
    return text.replace("\\n", "\n").replace("\\r", "\r").replace("\\t", "\t")


def cases():
    for raw in (ROOT / "spec" / "config_cases.tsv").read_text().splitlines():
        if raw.startswith("#") or not raw.strip():
            continue
        cols = raw.split("\t")
        cols += [""] * (5 - len(cols))
        yield cols[:5]


class ConfigCasesTest(unittest.TestCase):
    def test_each_case_of_config_cases_tsv(self):
        seen = 0
        for cid, form, text, expect, checks in cases():
            with self.subTest(case=cid):
                s = Settings()
                text = unescape(text)
                apply = s.apply_yaml if form == "yaml" else s.apply_env_text
                words = expect.split()
                if words[0] == "ok":
                    self.assertEqual(apply(text), int(words[1]))
                    self.assertIsNone(s.validate())
                else:
                    with self.assertRaises(pm.SettingsError) as ctx:
                        apply(text)
                    self.assertIsInstance(ctx.exception, ValueError)
                    self.assertEqual(ctx.exception.kind, words[1])
                    self.assertEqual(ctx.exception.line, int(words[2]))
                for pair in filter(None, checks.split(";")):
                    key, rest = pair.split("=")
                    value, sd = rest.split()
                    got = s.get(key)
                    self.assertEqual((got.value, got.std_dev), (float(value), float(sd)), key)
                seen += 1
        self.assertGreaterEqual(seen, 40)


class BehaviourTest(unittest.TestCase):
    def test_validate_preserves_settings_and_reports_invalid_memory(self):
        # Exercise validation independently of setters, which reject invalid values before storage.
        import ctypes

        s = Settings()
        before = s.yaml()
        self.assertIsNone(s.validate())
        self.assertEqual(s.yaml(), before)
        ctypes.memset(s._addr, 0xff, s._size)
        raw = ctypes.string_at(s._addr, s._size)
        with self.assertRaises(pm.SettingsError):
            s.validate()
        self.assertEqual(ctypes.string_at(s._addr, s._size), raw)

    def test_defaults_and_attributes(self):
        s = Settings()
        self.assertEqual(s.cone_half_angle.std_dev, 0.0)
        self.assertEqual(s.constants.key, "codata2022")
        self.assertEqual(s.constants.speed_of_light.value, 299792458.0)
        s.constants = "codata2022"
        s.cone_half_angle = (0.5, 0.01)
        self.assertEqual(tuple(s.cone_half_angle), (0.5, 0.01))
        s.set("size_factor.exponent", -0.07)
        self.assertEqual(s.get("size_factor.exponent").value, -0.07)

    def test_fraction_stays_exact(self):
        s = Settings()
        s.set("bearing_exponent_roller", Fraction(10, 3))
        self.assertEqual(s.get("bearing_exponent_roller").value, 10 / 3)
        s.constants.speed_of_light = Fraction(600000000, 2)
        self.assertEqual(s.get("constants.speed_of_light").value, 3e8)
        with self.assertRaises(pm.BadNumberError):
            s.set("bearing_exponent_roller", Fraction(1, 2**70))

    def test_wrong_key(self):
        s = Settings()
        before = s.yaml()
        with self.assertRaises(pm.UnknownKeyError) as ctx:
            s.nope = 1
        self.assertIsInstance(ctx.exception, ValueError)
        self.assertEqual((ctx.exception.kind, ctx.exception.key), ("UnknownKey", "nope"))
        with self.assertRaises(pm.UnknownSetError):
            s.constants = "codata1900"
        with self.assertRaises(AttributeError):
            _ = s.nope
        with self.assertRaises(pm.SettingsError) as ctx:
            s.apply_yaml("machdesign:\n  cone_half_angle: 0.5\n  nope: 1\n")
        self.assertEqual((ctx.exception.line, ctx.exception.key), (3, "nope"))
        self.assertEqual(s.yaml(), before)

    def test_text_roundtrip_copy_fingerprint(self):
        s = Settings()
        fp = s.fingerprint()
        c = s.copy()
        self.assertEqual(c, s)
        c.cone_half_angle = 0.4
        self.assertNotEqual(c.fingerprint(), fp)
        self.assertEqual(s.fingerprint(), fp)
        again = Settings()
        again.apply_yaml(c.yaml())
        self.assertEqual(again, c)

    def test_order_of_the_sources(self):
        with tempfile.TemporaryDirectory() as tmp:
            yml = Path(tmp) / "ricemath.yml"
            yml.write_text("machdesign:\n  cone_half_angle: 0.4\n  bearing_exponent_ball: 4\n")
            s = Settings.from_file(yml)
            self.assertEqual(s.cone_half_angle.value, 0.4)
            s = Settings.from_env({"RICEMATH_MACHDESIGN_CONE_HALF_ANGLE": "0.45", "OTHER": "x"}, base=s)
            self.assertEqual((s.cone_half_angle.value, s.bearing_exponent_ball.value), (0.45, 4.0))
            env = Path(tmp) / ".env"
            env.write_text("RICEMATH_MACHDESIGN_CONE_HALF_ANGLE=0.5\nHOME=/x\n")
            before = os.environ.copy()
            s2 = pm.load_env_file(env, base=s)
            self.assertEqual(os.environ.copy(), before)
            self.assertEqual(s2.cone_half_angle.value, 0.5)
            s2.cone_half_angle = 0.35  # the program
            self.assertEqual(s2.get("cone_half_angle").value, 0.35)
            self.assertEqual(pm.endurance_limit_estimate(8e8, settings=s2), 4e8)
            with self.assertRaises(pm.SettingsFileError):
                Settings.from_file(Path(tmp) / "missing.yml")

    def test_call_argument_beats_module_settings(self):
        own = Settings()
        own.set("endurance_limit.ratio", 0.4)
        self.assertEqual(pm.endurance_limit_estimate(8e8, settings=own), 3.2e8)
        self.assertEqual(pm.endurance_limit_estimate(8e8), 4e8)
        with self.assertRaises(pm.CalculationError):
            pm.endurance_limit_estimate(-1.0)

    def test_threads_with_own_settings(self):
        results = {}

        def work(i):
            s = Settings()
            s.set("endurance_limit.ratio", 0.1 * (i + 1))
            results[i] = [pm.endurance_limit_estimate(1e8, settings=s) for _ in range(200)]

        threads = [threading.Thread(target=work, args=(i,)) for i in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        for i in range(4):
            self.assertEqual(len(set(results[i])), 1)
            self.assertAlmostEqual(results[i][0] / 1e7, i + 1, places=9)

    def test_version_of_cargo_toml(self):
        cargo = (ROOT / "Cargo.toml").read_text()
        version = next(l for l in cargo.splitlines() if l.startswith("version")).split('"')[1]
        self.assertIn(f'version = "{version}"', (PYDIR / "pyproject.toml").read_text())
        self.assertEqual(pm.__version__, version)


def run_new_process(env_extra, code="import pyrmathmachdesign as p; print(p.settings.cone_half_angle.value)"):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RICEMATH_", "PYRMATH"))}
    env.update(env_extra)
    prog = f"import sys; sys.path.insert(0, {str(PYDIR)!r}); {code}"
    return subprocess.run([sys.executable, "-c", prog], env=env, capture_output=True, text=True, check=False, cwd=tempfile.gettempdir())


class NewProcessTest(unittest.TestCase):
    def test_config_variable_then_environment(self):
        with tempfile.TemporaryDirectory() as tmp:
            yml = Path(tmp) / "c.yml"
            yml.write_text("machdesign:\n  cone_half_angle: 0.4\n")
            run = run_new_process({"RICEMATH_CONFIG": str(yml)})
            self.assertEqual(run.stdout.strip(), "0.4", run.stderr)
            run = run_new_process({"RICEMATH_CONFIG": str(yml), "RICEMATH_MACHDESIGN_CONE_HALF_ANGLE": "0.45"})
            self.assertEqual(run.stdout.strip(), "0.45", run.stderr)

    def test_no_search_for_a_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "ricemath.yml").write_text("machdesign:\n  cone_half_angle: 0.4\n")
            env = {k: v for k, v in os.environ.items() if not k.startswith(("RICEMATH_", "PYRMATH"))}
            prog = f"import sys; sys.path.insert(0, {str(PYDIR)!r}); import pyrmathmachdesign as p; print(p.settings.cone_half_angle.value)"
            run = subprocess.run([sys.executable, "-c", prog], env=env, capture_output=True, text=True, check=False, cwd=tmp)
            self.assertEqual(float(run.stdout), Settings().cone_half_angle.value, run.stderr)

    def test_wrong_file_at_import_names_file_and_line(self):
        with tempfile.TemporaryDirectory() as tmp:
            yml = Path(tmp) / "bad.yml"
            yml.write_text("machdesign:\n  cone_half_angle: 0.4\n  nope: 1\n")
            run = run_new_process({"RICEMATH_CONFIG": str(yml)})
            self.assertNotEqual(run.returncode, 0)
            self.assertIn(str(yml), run.stderr)
            self.assertIn("line 3", run.stderr)
            self.assertIn("UnknownKeyError", run.stderr)

    def test_wrong_environment_name_at_import(self):
        run = run_new_process({"RICEMATH_MACHDESIGN_NOPE": "1"})
        self.assertNotEqual(run.returncode, 0)
        self.assertIn("UnknownKey", run.stderr)


if __name__ == "__main__":
    unittest.main()
