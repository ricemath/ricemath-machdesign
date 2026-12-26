"""Wheel contract: a wheel built from a copy of python/ holds one C library and works when unpacked.

Each step that needs a tool that is missing does not run and prints the reason; the other steps run.
"""

import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PYDIR = HERE.parent
ROOT = PYDIR.parent
LIB_SUFFIXES = (".so", ".dll", ".dylib")


def built_library():
    """The C library of the build tree (the gate builds it before the Python tests)."""
    names = {"win32": "ricemath_machdesign_capi.dll", "darwin": "libricemath_machdesign_capi.dylib"}
    name = names.get(sys.platform, "libricemath_machdesign_capi.so")
    roots = [Path(os.environ["CARGO_TARGET_DIR"])] if os.environ.get("CARGO_TARGET_DIR") else []
    roots.append(ROOT / "target")
    found = [r / p / name for r in roots for p in ("release", "debug") if (r / p / name).is_file()]
    return max(found, key=lambda p: p.stat().st_mtime) if found else None


class WheelContract(unittest.TestCase):  # noqa: V102
    def test_wheel_holds_one_library_and_works_unpacked(self):
        skipped = []
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            copy = tmp / "python"
            shutil.copytree(PYDIR, copy, ignore=shutil.ignore_patterns("__pycache__", "*.egg-info", "build", "dist", "tests"))
            lib_dir = copy / "pyrmathmachdesign" / "_lib"
            for old in lib_dir.glob("*"):
                if old.suffix in LIB_SUFFIXES:
                    old.unlink()
            library = built_library()
            assert library is not None, ("the C library is not built: run cargo build -p ricemath-machdesign-capi")
            shutil.copy2(library, lib_dir / library.name)

            wheel_dir = tmp / "wheels"
            missing = [m for m in ("setuptools", "wheel") if importlib.util.find_spec(m) is None]
            if missing:
                skipped.append("build wheel: missing " + ", ".join(missing))
            else:
                env = os.environ | {"PIP_NO_INDEX": "1", "PIP_DISABLE_PIP_VERSION_CHECK": "1"}
                run = subprocess.run([sys.executable, "-m", "pip", "wheel", "--no-deps", "--no-build-isolation",
                                      "--no-index", "-w", str(wheel_dir), str(copy)],
                                     capture_output=True, text=True, env=env, cwd=tmp, check=False)
                if run.returncode != 0 and "No module named pip" in run.stderr:
                    skipped.append("build wheel: pip is missing")
                else:
                    self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
                    wheels = list(wheel_dir.glob("*.whl"))
                    self.assertEqual(len(wheels), 1)
                    with zipfile.ZipFile(wheels[0]) as archive:
                        libs = [n for n in archive.namelist() if n.endswith(LIB_SUFFIXES)]
                        self.assertEqual(len(libs), 1, libs)
                        self.assertTrue(libs[0].startswith("pyrmathmachdesign/_lib/"), libs)
                        target = tmp / "unpacked"
                        target.mkdir()
                        archive.extractall(target)
                    elsewhere = tmp / "elsewhere"
                    elsewhere.mkdir()
                    code = ("import sys; sys.path.insert(0, sys.argv[1]); import pyrmathmachdesign as p; "
                            "assert p.__file__.startswith(sys.argv[1]), p.__file__; "
                            "print(p.endurance_limit_estimate(8.0e8))")
                    env = {k: v for k, v in os.environ.items()
                           if k not in ("CARGO_TARGET_DIR", "PYRMATHMACHDESIGN_LIB", "PYTHONPATH")
                           and not k.startswith("RICEMATH")}
                    run = subprocess.run([sys.executable, "-c", code, str(target)], capture_output=True, text=True,
                                         env=env, cwd=elsewhere, check=False)
                    self.assertEqual(run.returncode, 0, run.stderr)
                    self.assertEqual(run.stdout.strip(), "400000000.0")
        for reason in skipped:
            print("wheel contract: step not run:", reason, file=sys.stderr)


if __name__ == "__main__":
    unittest.main()
