"""Write tests/data/mach_drive.tsv: reference values and derivatives of the module drive (mpmath, 50 digits).

Written from the equations of the task text; it shares no code with the crate.
The derivatives are central differences with a step of 1e-20 of the argument at 50 digits.
Line: name+index, inputs (comma list), value, derivatives (comma list).
Run: python3 -I tools/oracle/mach_drive.py
"""
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50
PI = mp.pi
q = mp.mpf


def goodman_sum(ma, mm, ta, tm, se, sut, kf, kfs):
    return (mp.sqrt(4 * (kf * ma) ** 2 + 3 * (kfs * ta) ** 2) / se
            + mp.sqrt(4 * (kf * mm) ** 2 + 3 * (kfs * tm) ** 2) / sut)


def elliptic_sum(ma, mm, ta, tm, se, sy, kf, kfs):
    return mp.sqrt(4 * (kf * ma / se) ** 2 + 3 * (kfs * ta / se) ** 2
                   + 4 * (kf * mm / sy) ** 2 + 3 * (kfs * tm / sy) ** 2)


def diam(sumf):
    return lambda *a: (16 * a[8] / PI * sumf(*a[:8])) ** (q(1) / 3)


def safe(sumf):
    return lambda d, *a: PI * d**3 / 16 / sumf(*a)


def contact(wt, b, d1, d2, pa, ze, k):
    return ze * mp.sqrt(2 * k * wt * (1 / d1 + 1 / d2) / (b * mp.sin(pa) * mp.cos(pa)))


def elastic(e1, nu1, e2, nu2):
    return mp.sqrt(1 / (PI * ((1 - nu1**2) / e1 + (1 - nu2**2) / e2)))


def grad(f, xs):
    out = []
    for i, x in enumerate(xs):
        h = abs(x) * mp.mpf(10) ** -20 if x != 0 else mp.mpf(10) ** -20

        def g(t, i=i):
            ys = list(xs)
            ys[i] = t
            return f(*ys)

        out.append((g(x + h) - g(x - h)) / (2 * h))
    return out


M = q(10) ** 6
LOADS_G = [100, 40, 60, 150, 200 * M, 600 * M, q("1.8"), q("1.4"), 2]
LOADS_E = [100, 40, 60, 150, 200 * M, 450 * M, q("1.8"), q("1.4"), 2]
BASE_G = [100, 0, 0, 150, 200 * M, 600 * M, q("1.8"), q("1.4"), 2]
BASE_E = [100, 0, 0, 150, 200 * M, 450 * M, q("1.8"), q("1.4"), 2]
E = 200 * q(10) ** 9
PA = 20 * PI / 180
CASES = [
    ("shaft_goodman", diam(goodman_sum), [BASE_G, LOADS_G]),
    ("shaft_elliptic", diam(elliptic_sum), [BASE_E, LOADS_E]),
    ("shaft_safety_goodman", safe(goodman_sum), [[q("0.03")] + LOADS_G[:8], [q("0.0290476952254")] + BASE_G[:8]]),
    ("shaft_safety_elliptic", safe(elliptic_sum), [[q("0.03")] + LOADS_E[:8], [q("0.0271886075847")] + BASE_E[:8]]),
    ("gear_bending", lambda wt, b, m, y, k: k * wt / (b * m * y),
     [[1000, q("0.02"), q("0.004"), q("0.3"), q("1.2")]]),
    ("gear_contact", contact, [[1000, q("0.02"), q("0.05"), q("0.1"), PA, elastic(E, q("0.3"), E, q("0.3")), 1],
                               [1500, q("0.03"), q("0.05"), q("-0.2"), PA, elastic(E, q("0.3"), E, q("0.3")), q("1.3")]]),
    ("elastic", elastic, [[E, q("0.3"), E, q("0.3")], [E, q("0.3"), 70 * q(10) ** 9, q("0.33")]]),
    ("bearing_load", lambda fr, fa, x, y, v: x * v * fr + y * fa, [[1000, 500, q("0.56"), q("1.5"), q("1.2")]]),
    ("bearing_life", lambda c, p, a: (c / p) ** a, [[5000, 1000, 3], [5000, 1000, q(10) / 3], [31500, 4200, q("3.2")]]),
    ("bearing_hours", lambda c, p, a, n: (c / p) ** a * M / (3600 * n),
     [[5000, 1000, 3, 25], [31500, 4200, q(10) / 3, q("16.7")]]),
]
lines = []
for name, f, inputs in CASES:
    for k, xs in enumerate(inputs):
        xs = [mp.mpf(x) for x in xs]
        d = grad(f, xs)
        ins = ",".join(str(mp.nstr(x, 30, strip_zeros=False)) for x in xs)
        ders = ",".join(str(mp.nstr(x, 30)) for x in d)
        lines.append("\t".join([f"{name}{k}", ins, str(mp.nstr(f(*xs), 30)), ders]))
Path(__file__).resolve().parents[2].joinpath("tests/data/mach_drive.tsv").write_text("\n".join(lines) + "\n")
