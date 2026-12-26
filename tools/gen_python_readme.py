"""Write python/README.md (the user page) and check it.

Usage: gen_python_readme.py [--check]

The page has the mark `<!-- user-page -->`. The text is in this file; the list of functions with their units comes
from python/pyrmathmachdesign/_functions.py and _batch.py. With --check the script fails when the file differs,
then runs each ```python block in a temporary folder (the file `ricemath.yml` is the ```yaml block of the page)
and compares what it prints with the ```text block that follows it.
"""

from __future__ import annotations

import ast
import contextlib
import io
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PKG = ROOT / "python" / "pyrmathmachdesign"
OUT = ROOT / "python" / "README.md"

FOOT = '''---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
'''

HEAD = '''<!-- user-page -->
# pyrmathmachdesign

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#vb)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The package calls a C library with `ctypes`. It has no dependency (NumPy works with it but is not needed).
All units are SI (m, kg, s, N, Pa, rad, K); an argument in another unit has the unit in its name.
The same functions are in C# (`csharp/README.md`), in JavaScript (`wasm/js/README.md`) and in Excel (`excel/README.md`).

## Install

```
pip install pyrmathmachdesign
```

A wheel holds the C library for its platform. To use a build from the source tree, run
`cargo build --release -p ricemath-machdesign-capi` and set `PYRMATHMACHDESIGN_LIB` to the library file.
The package needs Python 3.10 or newer. For Java, see `java/README.md`.

## A first call

Shear stress (Pa) of a helical spring: a force of 100 N, a mean coil diameter of 0.02 m and a wire diameter of 0.002 m.

```python
from pyrmathmachdesign import helical_spring_stress

print(helical_spring_stress(100.0, 0.02, 0.002))
```

```text
668450760.9859604
```

## The same call with an uncertainty

Give an argument as `Measured(value, std_dev)` and the result is an `Uncertain` with its standard deviation.
A `correlation=` matrix states how the inputs vary together.

```python
from pyrmathmachdesign import Measured, helical_spring_stress

result = helical_spring_stress(Measured(100.0, 2.0), 0.02, 0.002)
print(result.value, result.std_dev)
```

```text
668450760.9859604 13369015.219719207
```

## Arrays

`<name>_batch` takes lists, `array.array` or any object with the buffer protocol (a NumPy array works) and gives an
`array.array('d')`. The arguments must have the same length. An invalid element is NaN in the result.

```python
from pyrmathmachdesign import tresca_stress_batch

print(list(tresca_stress_batch([3.0e8, 2.0e8], [1.0e8, 0.0], [0.0, 0.0])))
```

```text
[300000000.0, 200000000.0]
```

## Settings

At import the package reads the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_MACHDESIGN_*`; it never
searches a folder for a file. Order: defaults, file, environment, values that the program sets on `settings`, the
argument `settings=` of one call. A settings file (the section `machdesign`):

```yaml
machdesign:
  endurance_limit:
    ratio: 0.45
```

```python
from pyrmathmachdesign import Settings, endurance_limit_estimate

s = Settings.from_file("ricemath.yml")
print(endurance_limit_estimate(8.0e8, settings=s))
print(s.describe(as_dict=True)["endurance_limit.ratio"]["origin"])
```

```text
360000000.0
file ricemath.yml, line 3
```

`describe()` tells which numbers were used, for a paper: for each key the value, the standard deviation, the unit, the
citation and the origin (`default`, `file <path>, line <n>`, `.env file <path>, line <n>`,
`environment variable <name>` or `program`). `describe(as_dict=True)` gives a dictionary. The keys are listed in
`docs/pages/settings.md`.

## Errors

Each error is a `RicemathError` (a `ValueError`) with the fields `kind`, `line`, `key`, `reason` and `file`.
A settings error is a `SettingsError` with a class for each kind, for example `BadNumberError`; a function that
refuses its input raises `CalculationError`.

```python
from pyrmathmachdesign import RicemathError, Settings

try:
    Settings().apply_yaml("machdesign:\\n  cone_half_angle: x\\n", file="ricemath.yml")
except RicemathError as error:
    print(type(error).__name__, error.kind, error.line, error.key)
```

```text
BadNumberError BadNumber 2 x
```

Nothing changes in the settings when an error is raised.

## Functions

Each function has the plain form, the form with `Measured` arguments and, when it reads a setting, the argument
`settings=`. The unit of each argument follows its name.

'''


def functions() -> list[str]:
    lines = []
    for name in ("_functions.py", "_batch.py"):
        tree = ast.parse((PKG / name).read_text())
        for node in tree.body:
            if not isinstance(node, ast.FunctionDef) or node.name.startswith("_") or node.name == "calibrations":
                continue
            doc = ast.get_docstring(node) or ""
            first = doc.splitlines()[0].rstrip(".") if doc else ""
            units = re.search(r"Arguments \(units\): (.*)\.", doc)
            args = units.group(1) if units else ""
            if not units and name == "_batch.py":
                args = "units as in the plain function"
            lines.append(f"- `{node.name}`: {first}. {('Units: ' + args + '.') if args else ''}".rstrip())
    return lines


def generate() -> str:
    return HEAD + "\n".join(functions()) + "\n\n`calibrations()` lists the named calibration sets with their citations.\n\nThe same library is also available for Fortran (`fortran/README.md`), COBOL (`cobol/README.md`), C (`docs/c-api.md`), JavaScript (`wasm/js/README.md`), Perl (`perl/README.md`) and Go (`go/README.md`, spring and contact functions so far).\n\nThe same functions are in an Excel add-in (folder `excel-xll/`, see `excel-xll/README.md`).\n\nAn Ada library with the same function names is in `ada/` (see `ada/README.md`).\n\n## Release notes\n\n- Unreleased: the first version of the Python package. No version is published yet.\n\n" + FOOT


def examples(text: str):
    blocks = re.findall(r"```(\w+)\n(.*?)```\n", text, re.DOTALL)
    index = 0
    while index < len(blocks):
        kind, body = blocks[index]
        if kind == "python":
            want = blocks[index + 1][1] if index + 1 < len(blocks) and blocks[index + 1][0] == "text" else None
            yield body, want
        index += 1


def run_examples(text: str) -> int:
    sys.path.insert(0, str(ROOT / "python"))
    failures = 0
    yaml = re.search(r"```yaml\n(.*?)```", text, re.DOTALL)
    with tempfile.TemporaryDirectory() as tmp:
        old = Path.cwd()
        os.chdir(tmp)
        try:
            if yaml:
                Path("ricemath.yml").write_text(yaml.group(1))
            for code, want in examples(text):
                out = io.StringIO()
                with contextlib.redirect_stdout(out):
                    exec(compile(code, "python/README.md", "exec"), {"__name__": "__readme__"})  # noqa: S102 - runs the repo own README examples
                if want is None or out.getvalue() != want:
                    print("python/README.md: example output differs\n--- code\n" + code + "--- got\n" + out.getvalue()
                          + "--- want\n" + str(want), file=sys.stderr)
                    failures += 1
        finally:
            os.chdir(old)
    return failures


def main() -> int:
    text = generate()
    if "--check" not in sys.argv:
        OUT.write_text(text)
        return 0
    if not OUT.is_file() or OUT.read_text() != text:
        print("python/README.md differs from tools/gen_python_readme.py; run it without --check", file=sys.stderr)
        return 1
    return 1 if run_examples(text) else 0


if __name__ == "__main__":
    sys.exit(main())
