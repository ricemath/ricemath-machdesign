"""Write tests/data/mach_cbs.tsv: reference values and derivatives of contact, bolt and spring (mpmath, 50 digits).

Written from the equations of the task text; it shares no code with the crate. The clamped member stiffness is
computed by numerical integration of the compliance of the cone (not by the closed form of the crate).
The derivatives are central differences with a step of 1e-20 of the argument at 50 digits.
Line: name+index, inputs (comma list), value, derivatives (comma list).
Run: python3 -I tools/oracle/mach_cbs.py
"""
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50
INF = mp.inf
PI = mp.pi
M = mp.mpf(10) ** 6
G = mp.mpf(10) ** 9


def inv(d):
    return mp.mpf(0) if d == INF else 1 / d


def pair(e1, nu1, d1, e2, nu2, d2):
    return (1 - nu1**2) / e1 + (1 - nu2**2) / e2, inv(d1) + inv(d2)


def sph(i):
    def f(F, e1, nu1, d1, e2, nu2, d2):
        u, w = pair(e1, nu1, d1, e2, nu2, d2)
        a = (3 * F * u / (8 * w)) ** (mp.mpf(1) / 3)
        return [a, 3 * F / (2 * PI * a**2), 2 * a**2 * w][i]
    return f


def cyl(i):
    def f(F, e1, nu1, d1, e2, nu2, d2, L):
        u, w = pair(e1, nu1, d1, e2, nu2, d2)
        b = mp.sqrt(2 * F * u / (PI * L * w))
        return [b, 2 * F / (PI * b * L)][i]
    return f


def bolt_k(ad, at, e, lt, ld):
    return ad * at * e / (ad * lt + at * ld)


def clamped(d, dw, ts, es, alpha):
    T = mp.tan(alpha)
    L = sum(ts)
    half = L / 2
    comp = mp.mpf(0)

    def seg(a, b, e):
        if b <= a:
            return mp.mpf(0)
        return mp.quad(lambda z: 1 / (PI * e * ((dw / 2 + z * T) ** 2 - (d / 2) ** 2)), [a, b])

    z0 = mp.mpf(0)
    for t, e in zip(ts, es):
        z1 = z0 + t
        comp += seg(z0, min(z1, half), e)
        comp += seg(L - z1, min(L - z0, half), e)
        z0 = z1
    return 1 / comp


def joint(i, n):
    def f(kb, km, fi, p, at, sp):
        c = kb / (kb + km)
        P = p / n
        return [c, fi / (P * (1 - c)), (c * P + fi) / at, sp * at / (c * P + fi), (sp * at - fi) / (c * P)][i]
    return f


def spring_stress(F, D, d):
    C = D / d
    return (2 * C + 1) / (2 * C) * 8 * F * D / (PI * d**3)


def rate(g, d, D, na):
    return d**4 * g / (8 * D**3 * na)


def surge(div):
    def f(g, d, D, na, rho):
        return mp.sqrt(rate(g, d, D, na) / (PI**2 * d**2 * D * na * rho / 4)) / div
    return f


def grad(f, xs):
    out = []
    for i, x in enumerate(xs):
        if x == INF:
            out.append(mp.mpf(0))
            continue
        h = abs(x) * mp.mpf(10) ** -20 if x != 0 else mp.mpf(10) ** -20

        def g(t, i=i):
            ys = list(xs)
            ys[i] = t
            return f(*ys)

        out.append((g(x + h) - g(x - h)) / (2 * h))
    return out


def q(s):
    return mp.mpf(s)


E = 200 * G
SPH = [[1000, E, q("0.3"), q("0.02"), E, q("0.3"), q("0.02")],
       [1000, E, q("0.3"), q("0.02"), 70 * G, q("0.33"), INF],
       [1000, E, q("0.3"), q("0.02"), E, q("0.3"), q("-0.03")]]
CYL = [[5000, E, q("0.3"), q("0.04"), E, q("0.3"), q("0.04"), q("0.05")],
       [5000, E, q("0.3"), q("0.04"), 70 * G, q("0.33"), INF, q("0.05")]]
ALPHA = mp.pi / 6
CASES = []
for i, nm in enumerate(["hertz_sphere_a", "hertz_sphere_p", "hertz_sphere_approach"]):
    CASES.append((nm, sph(i), SPH))
for i, nm in enumerate(["hertz_cylinder_b", "hertz_cylinder_p"]):
    CASES.append((nm, cyl(i), CYL))
CASES.append(("bolt_stiffness", bolt_k, [[q("1e-4"), q("0.8e-4"), E, q("0.012"), q("0.018")], [q("1e-4"), q("0.8e-4"), E, q("0.03"), q("0")]]))
for i, nm in enumerate(["bolted_joint_c", "bolted_joint_sep", "bolted_joint_stress", "bolted_joint_proof", "bolted_joint_load"]):
    CASES.append((nm, joint(i, 2), [[q("1.2e9"), q("3.5e9"), 20000, 12000, q("0.8e-4"), 600 * M]]))
CASES.append(("bolt_torque", lambda k, d, f: k * d * f, [[q("0.2"), q("0.01"), 20000]]))
CASES.append(("spring_direct_shear_factor", lambda c: (2 * c + 1) / (2 * c), [[8], [q("5.5")]]))
CASES.append(("spring_stress", spring_stress, [[100, q("0.016"), q("0.002")]]))
CASES.append(("spring_stress_k", lambda F, D, d, k: k * 8 * F * D / (PI * d**3), [[100, q("0.016"), q("0.002"), q("1.1")]]))
CASES.append(("spring_rate", rate, [[80 * G, q("0.002"), q("0.016"), 10]]))
CASES.append(("spring_surge_both", surge(2), [[80 * G, q("0.002"), q("0.016"), 10, 7850]]))
CASES.append(("spring_surge_one", surge(4), [[80 * G, q("0.002"), q("0.016"), 10, 7850]]))

# Clamped members: inputs d, dw, then the layers (t, e). The line holds d, dw, t0, t1, ..., e0, e1, ...
LAYERS = [([q("0.02")], [E]),
          ([q("0.01"), q("0.015"), q("0.012")], [E, 70 * G, E]),
          ([q("0.008"), q("0.012")], [70 * G, 100 * G])]
lines = []
for name, f, inputs in CASES:
    for k, xs in enumerate(inputs):
        xs = [mp.mpf(x) for x in xs]
        d = grad(f, xs)
        ins = ",".join("inf" if x == INF else str(mp.nstr(x, 30, strip_zeros=False)) for x in xs)
        ders = ",".join(str(mp.nstr(x, 30)) for x in d)
        lines.append("\t".join([f"{name}{k}", ins, str(mp.nstr(f(*xs), 30)), ders]))
for k, (ts, es) in enumerate(LAYERS):
    n = len(ts)
    xs = [q("0.01"), q("0.015")] + ts + es

    def f(*a, n=n):
        return clamped(a[0], a[1], list(a[2:2 + n]), list(a[2 + n:]), ALPHA)

    d = grad(f, xs)
    lines.append("\t".join([f"clamped{k}", ",".join(str(mp.nstr(x, 30, strip_zeros=False)) for x in xs),
                            str(mp.nstr(f(*xs), 30)), ",".join(str(mp.nstr(x, 30)) for x in d)]))
Path(__file__).resolve().parents[2].joinpath("tests/data/mach_cbs.tsv").write_text("\n".join(lines) + "\n")
