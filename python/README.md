# pyrmathmachdesign

Python package of `ricemath-machdesign`. It calls the C library with `ctypes` and has no dependency.
The settings come from `ricemath.yml`, `.env` and the environment; the C library parses the text.

```python
from pyrmathmachdesign import Settings, settings, endurance_limit_estimate

s = Settings.from_file("ricemath.yml")
s.endurance_limit.ratio = 0.45
print(endurance_limit_estimate(8.0e8, settings=s))
```

At import the package reads the file that `RICEMATH_CONFIG` names, then the variables
`RICEMATH_MACHDESIGN_*`. It never searches a folder for a file. Order: defaults, file, environment,
values that the program sets on `settings`, the argument `settings=` of one call.
