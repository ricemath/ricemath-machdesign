"""Write tests/data/mach_fracture.tsv: reference values and derivatives of the module fracture (mpmath, 50 digits).

Written from the equations of the task text; it shares no code with the crate.
The derivatives are central differences with a step of 1e-20 of the argument at 50 digits.
Line: name+index, inputs (comma list), value, derivatives (comma list).
Run: python3 tools/oracle/mach_fracture.py
"""
from pathlib import Path

import mpmath as mp
from fatigue import grad

PI = mp.pi
q = mp.mpf


def paris(a0, af, ds, y, c, m):
    """Closed form of the integral of da / (C (Y ds sqrt(pi a))^m), at 50 digits (m = 2 as a logarithm)."""
    if m == 2:
        return mp.log(af / a0) / (c * (y * ds) ** 2 * PI)
    e = 1 - m / 2
    return (af**e - a0**e) / (e * c * (y * ds) ** m * PI ** (m / 2))


M = q(10) ** 6
CASES = [
    ("notch_factor", lambda kt, qq: 1 + qq * (kt - 1), [[q("2.5"), q("0.8")], [q(3), q("0.35")]]),
    ("peterson", lambda r, a: 1 / (1 + a / r), [[q("0.002"), q("0.0005")], [q("0.01"), q("0.0003")]]),
    ("neuber", lambda r, rho: 1 / (1 + mp.sqrt(rho / r)), [[q("0.004"), q("0.001")], [q("0.0005"), q("0.0002")]]),
    ("intensity", lambda s, a, y: y * s * mp.sqrt(PI * a), [[100 * M, q("0.001"), q("1.12")], [q(250) * M, q("0.02"), q("0.95")]]),
    ("critical", lambda k, s, y: (k / (y * s)) ** 2 / PI,
     [[50 * M, 100 * M, q("1.12")], [q(30) * M, q(200) * M, q("1.0")]]),
    ("c_si", lambda c, m: c * q("1e-3") * q("1e-6") ** m, [[q("1e-11"), q(3)], [q("2e-12"), q("3.5")]]),
    ("paris", paris,
     [[q("0.001"), q("0.01"), 100 * M, q("1.12"), q("1e-29"), q(3)],
      [q("0.001"), q("0.01"), 100 * M, q("1.12"), q("1e-23"), q("2.0000001")],
      [q("0.001"), q("0.01"), 100 * M, q("1.12"), q("1e-23"), q(2)],
      [q("0.0005"), q("0.02"), 80 * M, q("1.0"), q("1e-33"), q("3.4")],
      [q("0.001"), q("0.01"), 100 * M, q("1.12"), q("1e-20"), q("1.5")]]),
    ("sines", lambda t, s, al, be: be / (t + 3 * al * s),
     [[q(100) * M, q(50) * M, q("0.4"), q(150) * M], [q(80) * M, q(-30) * M, q("0.25"), q(120) * M]]),
    ("crossland", lambda j, s, al, be: be / (j + al * s),
     [[q(100) * M, q(80) * M, q("0.5"), q(150) * M], [q(60) * M, q(-40) * M, q("0.7"), q(110) * M]]),
    ("sines_beta", lambda f: mp.sqrt(2) * f / 3, [[q(300) * M]]),
    ("crossland_alpha", lambda t, f: (t - f / mp.sqrt(3)) / (f / 3), [[q(200) * M, q(300) * M], [q(180) * M, q(250) * M]]),
]
with mp.workdps(50):
    lines = []
    for name, f, inputs in CASES:
        for k, xs in enumerate(inputs):
            xs = [mp.mpf(x) for x in xs]
            d = grad(f, xs)
            ins = ",".join(str(mp.nstr(x, 30, strip_zeros=False)) for x in xs)
            ders = ",".join(str(mp.nstr(x, 30)) for x in d)
            lines.append("\t".join([f"{name}{k}", ins, str(mp.nstr(f(*xs), 30)), ders]))
    Path(__file__).resolve().parents[2].joinpath("tests/data/mach_fracture.tsv").write_text("\n".join(lines) + "\n")
