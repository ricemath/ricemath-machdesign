"""Write tests/data/mach_joint.tsv: reference values and derivatives of the module `joint` (mpmath, 60 digits).

Written from the equations of the task text; it shares no code with the crate. The neutral radius of each section
is computed by numerical integration of dA/r, the eccentricity as the difference r_c - r_n at high precision, and
the weld group by integration along the lines. Derivatives are central differences with a step of 1e-20 of the
argument. Line: name+index, inputs (comma list), value, derivatives (comma list; empty for the weld group).
Run: python3 -I tools/oracle/mach_joint.py
"""
from pathlib import Path

import mpmath as mp

mp.mp.dps = 60
PI = mp.pi
q = mp.mpf


def rn_numeric(width, r1, r2, area_pts):
    """r_n = A / integral(dA/r) with width(r) over [r1, r2] (pieces given as list of (a, b, width fn))."""
    area = sum(mp.quad(w, [a, b]) for a, b, w in area_pts)
    integral = sum(mp.quad(lambda r, w=w: w(r) / r, [a, b]) for a, b, w in area_pts)
    return area / integral


def curved(i):
    def f(m, fo, a, rc, e, ri, ro):
        rn = rc - e
        r = ri if i == 0 else ro
        return m * (rn - r) / (a * e * r) + fo / a
    return f



def rect_rn_int(ri, h):
    return rn_numeric(None, ri, ri + h, [(ri, ri + h, lambda r: q(1))])


def circle_rn(rc, R):
    area = PI * R**2
    integral = mp.quad(lambda y: 2 * mp.sqrt(R**2 - y**2) / (rc + y), [-R, R])
    return area / integral


def trap_rn(ri, h, bi, bo):
    return rn_numeric(None, ri, ri + h, [(ri, ri + h, lambda r: bi + (bo - bi) * (r - ri) / h)])


def t_rn(ri, bf, tf, tw, hw):
    return rn_numeric(None, ri, ri + tf + hw,
                      [(ri, ri + tf, lambda r: bf), (ri + tf, ri + tf + hw, lambda r: tw)])


rect_e = lambda ri, h: ri + h / 2 - rect_rn_int(ri, h)
circle_e = lambda rc, R: rc - circle_rn(rc, R)


def fit_p(delta, r, ri, ro, ei, nui, eo, nuo):
    return delta / (r * (((ro**2 + r**2) / (ro**2 - r**2) + nuo) / eo + ((r**2 + ri**2) / (r**2 - ri**2) - nui) / ei))


def fit_s(i):
    def f(delta, r, ri, ro, ei, nui, eo, nuo):
        p = fit_p(delta, r, ri, ro, ei, nui, eo, nuo)
        return [p, p * (ro**2 + r**2) / (ro**2 - r**2), 2 * p * r**2 / (ro**2 - r**2),
                -p * (r**2 + ri**2) / (r**2 - ri**2),
                -p * (r**2 + ri**2) / (r**2 - ri**2) if ri == 0 else -2 * p * r**2 / (r**2 - ri**2)][i]
    return f


def cap(i):
    return lambda p, mu, r, L: [2 * PI * mu * p * r * L, 2 * PI * mu * p * r**2 * L][i]


def raise_t(F, d, l, mu, al, mc, dc):
    s = 1 / mp.cos(al)
    return F * d / 2 * (l + PI * mu * d * s) / (PI * d - mu * l * s) + F * mc * dc / 2


def lower_t(F, d, l, mu, al, mc, dc):
    s = 1 / mp.cos(al)
    return F * d / 2 * (PI * mu * d * s - l) / (PI * d + mu * l * s) + F * mc * dc / 2


def wear(n, mu, F, ri, ro):
    return n * mu * F * (ri + ro) / 2


def press(n, mu, F, ri, ro):
    return q(2) / 3 * n * mu * F * (ro**3 - ri**3) / (ro**2 - ri**2)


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


AL = q("14.5") * PI / 180
E = q("200e9")
FIT = [[q("20e-6"), q("0.025"), 0, q("0.05"), E, q("0.3"), E, q("0.3")],
       [q("35e-6"), q("0.04"), q("0.015"), q("0.09"), E, q("0.3"), q("70e9"), q("0.33")]]
SCREW = [[5000, q("0.023"), q("0.004"), q("0.12"), AL, 0, 0],
         [5000, q("0.023"), q("0.004"), q("0.12"), AL, q("0.1"), q("0.04")],
         [3000, q("0.03"), q("0.006"), q("0.05"), 0, 0, 0]]
CLUTCH = [[2, q("0.3"), 1000, q("0.05"), q("0.1")], [1, q("0.25"), 400, 0, q("0.15")], [2, q("0.3"), 1000, q("0.1"), q("0.1")]]
CASES = [
    ("curved_inner", curved(0), [[100, 20, q("4e-4"), q("0.06"), q("0.0005597317602"), q("0.05"), q("0.07")]]),
    ("curved_outer", curved(1), [[100, 20, q("4e-4"), q("0.06"), q("0.0005597317602"), q("0.05"), q("0.07")]]),
    ("rect_rn", rect_rn_int, [[q("0.05"), q("0.02")], [q("1"), q("0.5")]]),
    ("circle_rn", circle_rn, [[q("0.05"), q("0.02")], [q("0.3"), q("0.01")]]),
    ("trap_rn", trap_rn, [[q("0.05"), q("0.02"), q("0.03"), q("0.01")], [q("0.05"), q("0.02"), 0, q("0.02")]]),
    ("t_rn", t_rn, [[q("0.05"), q("0.03"), q("0.005"), q("0.006"), q("0.02")]]),
    ("rect_e", rect_e, [[q("0.05"), q("0.02")], [100, q("0.02")], [q("1e4"), q("0.1")], [q("0.01"), q("0.04")]]),
    ("circle_e", circle_e, [[q("0.05"), q("0.02")], [q("1000"), q("0.01")]]),
]
CASES += [(f"fit_s{i}", fit_s(i), FIT) for i in range(5)]
CASES += [("fit_p", fit_p, FIT)]
CASES += [(f"cap{i}", cap(i), [[q("60e6"), q("0.15"), q("0.025"), q("0.04")]]) for i in range(2)]
CASES += [("screw_raise", raise_t, SCREW), ("screw_lower", lower_t, SCREW)]
CASES += [("screw_eff", lambda F, l, T: F * l / (2 * PI * T), [[5000, q("0.004"), q("10.3813430722")]])]
CASES += [("clutch_wear", wear, CLUTCH), ("clutch_pressure", press, CLUTCH[:2])]
CASES += [("clutch_pressure_equal", lambda n, mu, F, ri, ro: q(2) / 3 * n * mu * F * ro, [[2, q("0.3"), 1000, q("0.1"), q("0.1")]])]

# Weld groups: integration along each line. Row inputs: fx, fy, fz, mx, my, torsion, then x1, y1, x2, y2, leg for each weld.
K = 1 / mp.sqrt(2)


def weld_max(*a):
    fx, fy, fz, mx, my, T = a[:6]
    ws = [a[6 + 5 * k: 11 + 5 * k] for k in range(len(a[6:]) // 5)]
    def line(w, g):
        x1, y1, x2, y2, h = w
        L = mp.sqrt((x2 - x1) ** 2 + (y2 - y1) ** 2)
        return mp.quad(lambda s: g(x1 + (x2 - x1) * s, y1 + (y2 - y1) * s) * h * K * L, [0, 1])
    A = sum(line(w, lambda x, y: 1) for w in ws)
    cx = sum(line(w, lambda x, y: x) for w in ws) / A
    cy = sum(line(w, lambda x, y: y) for w in ws) / A
    Ixx = sum(line(w, lambda x, y: (y - cy) ** 2) for w in ws)
    Iyy = sum(line(w, lambda x, y: (x - cx) ** 2) for w in ws)
    Ixy = sum(line(w, lambda x, y: (x - cx) * (y - cy)) for w in ws)
    J = Ixx + Iyy
    det = Ixx * Iyy - Ixy**2
    # Solve for the bending stress a x + b y from Mx = int s y dA, My = -int s x dA.
    sol = [0, 0] if mx == 0 and my == 0 else mp.lu_solve(mp.matrix([[Ixy, Ixx], [-Iyy, -Ixy]]), mp.matrix([mx, my]))
    best = 0
    for w in ws:
        for (x, y) in [(w[0], w[1]), (w[2], w[3])]:
            dx, dy = x - cx, y - cy
            tx, ty = fx / A - T * dy / J, fy / A + T * dx / J
            tz = fz / A + sol[0] * dx + sol[1] * dy
            best = max(best, mp.sqrt(tx**2 + ty**2 + tz**2))
    return best


SQ = [0, 0, q("0.1"), 0, q("0.006"), q("0.1"), 0, q("0.1"), q("0.1"), q("0.006"),
      q("0.1"), q("0.1"), 0, q("0.1"), q("0.006"), 0, q("0.1"), 0, 0, q("0.006")]
L3 = [0, 0, q("0.08"), 0, q("0.006"), q("0.08"), 0, q("0.08"), q("0.12"), q("0.006"),
      q("0.08"), q("0.12"), 0, q("0.12"), q("0.006")]
WELDS = [[0, 0, 0, 0, 0, 500] + SQ,
         [3000, -2000, 500, 200, -150, 400] + L3,
         [0, 1000, 0, 0, 0, 0, 0, 0, q("0.1"), 0, q("0.006")]]

lines = []
for name, f, inputs in CASES:
    for k, xs in enumerate(inputs):
        xs = [mp.mpf(x) for x in xs]
        d = grad(f, xs)
        lines.append("\t".join([f"{name}{k}", ",".join(str(mp.nstr(x, 30, strip_zeros=False)) for x in xs),
                                str(mp.nstr(f(*xs), 30)), ",".join(str(mp.nstr(x, 30)) for x in d)]))
for k, xs in enumerate(WELDS):
    xs = [mp.mpf(x) for x in xs]
    lines.append("\t".join([f"weld{k}", ",".join(str(mp.nstr(x, 30, strip_zeros=False)) for x in xs),
                            str(mp.nstr(weld_max(*xs), 30)), "0"]))
Path(__file__).resolve().parents[2].joinpath("tests/data/mach_joint.tsv").write_text("\n".join(lines) + "\n")
