"""Write tests/data/fatigue.tsv: reference values and derivatives of the module `fatigue` (mpmath, 60 digits).

Written from the equations of the task text; it shares no code with the crate. The derivatives are central
differences of the oracle formulas with a step of 1e-20 of the argument at 60 digits (error below 1e-39).
Line: name+index, inputs (comma list), value, derivatives (comma list).
Run: python3 -I tools/oracle/fatigue.py
"""
from pathlib import Path

import mpmath as mp

mp.mp.dps = 60
MPA = mp.mpf(10) ** 6


def endurance(sut):
    return sut / 2 if sut <= 1400 * MPA else 700 * MPA


def size(d):
    if d <= mp.mpf("0.05"):
        return (d / mp.mpf("0.0076")) ** mp.mpf("-0.068")
    return mp.mpf("1.85") * (d * 1000) ** mp.mpf("-0.19")


def surface(sut, a, b):
    return min(mp.mpf(1), a * (sut / MPA) ** b)


def marin(se, ka, kb, kc, kd, ke, kf):
    return se * ka * kb * kc * kd * ke * kf


def ab(sut, se, f):
    a = (f * sut) ** 2 / se
    return a, -mp.log10(f * sut / se) / 3


def strength(n, sut, se, f):
    a, b = ab(sut, se, f)
    return a * n ** b


def cycles(sa, sut, se, f):
    a, b = ab(sut, se, f)
    return (sa / a) ** (1 / b)


def goodman(sa, sm, se, sut):
    return 1 / (sa / se + max(sm, 0) / sut)


def soderberg(sa, sm, se, sy):
    return 1 / (sa / se + max(sm, 0) / sy)


def gerber(sa, sm, se, sut):
    # positive root of (sm/sut)^2 n^2 + (sa/se) n - 1 = 0, in the plain quadratic form
    sm = max(sm, 0)
    A, B = sa / se, (sm / sut) ** 2
    if B == 0:
        return 1 / A
    return (-A + mp.sqrt(A * A + 4 * B)) / (2 * B)


def elliptic(sa, sm, se, sy):
    return 1 / mp.sqrt((sa / se) ** 2 + (max(sm, 0) / sy) ** 2)


def langer(sa, sm, sy):
    return sy / (sa + abs(sm))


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


M = MPA
CASES = [
    ("endurance_limit_estimate", endurance, [[600 * M], [1000 * M], [1300 * M], [1800 * M]]),
    ("size_factor", size, [[mp.mpf("0.0076")], [mp.mpf("0.02")], [mp.mpf("0.04")], [mp.mpf("0.1")], [mp.mpf("0.2")]]),
    ("surface_factor", surface, [[600 * M, mp.mpf("1.58"), mp.mpf("-0.085")], [300 * M, mp.mpf("1.58"), mp.mpf("-0.085")],
                                 [100 * M, mp.mpf("1.58"), mp.mpf("-0.085")]]),
    ("marin_endurance_limit", marin, [[300 * M] + [mp.mpf(x) for x in ("0.8", "0.9", "1.0", "0.95", "0.897", "1.1")]]),
    ("basquin_strength", strength, [[mp.mpf(1000), 600 * M, 200 * M, mp.mpf("0.9")],
                                    [mp.mpf(10) ** 6, 600 * M, 200 * M, mp.mpf("0.9")],
                                    [mp.mpf(50000), 600 * M, 200 * M, mp.mpf("0.9")],
                                    [mp.mpf(200000), 800 * M, 250 * M, mp.mpf("0.85")]]),
    ("basquin_cycles", cycles, [[300 * M, 600 * M, 200 * M, mp.mpf("0.9")], [500 * M, 600 * M, 200 * M, mp.mpf("0.9")],
                                [250 * M, 800 * M, 250 * M, mp.mpf("0.85")]]),
    ("modified_goodman", goodman, [[100 * M, 150 * M, 200 * M, 600 * M], [100 * M, 0, 200 * M, 600 * M], [50 * M, 300 * M, 180 * M, 700 * M]]),
    ("soderberg", soderberg, [[100 * M, 150 * M, 200 * M, 450 * M], [100 * M, 0, 200 * M, 450 * M]]),
    ("gerber", gerber, [[100 * M, 150 * M, 200 * M, 600 * M], [100 * M, mp.mpf("1e-6") * M, 200 * M, 600 * M], [50 * M, 300 * M, 180 * M, 700 * M]]),
    ("elliptic", elliptic, [[100 * M, 150 * M, 200 * M, 450 * M], [100 * M, 0, 200 * M, 450 * M]]),
    ("langer_first_cycle", langer, [[100 * M, 150 * M, 450 * M], [100 * M, -150 * M, 450 * M]]),
]


def main():
    lines = []
    for name, f, inputs in CASES:
        for k, xs in enumerate(inputs):
            xs = [mp.mpf(x) for x in xs]
            d = grad(f, xs)
            ins = ",".join(str(mp.nstr(x, 30, strip_zeros=False)) for x in xs)
            ders = ",".join(str(mp.nstr(x, 30)) for x in d)
            lines.append("\t".join([f"{name}{k}", ins, str(mp.nstr(f(*xs), 30)), ders]))
    Path(__file__).resolve().parents[2].joinpath("tests/data/fatigue.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
