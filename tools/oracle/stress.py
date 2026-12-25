"""Write tests/data/stress.tsv: reference values and derivatives of the module `stress` (mpmath, 50 digits).

Written from the equations of the task text; it shares no code with the crate.
Line: name, inputs (comma list), outputs (comma list), derivatives of output 0 (comma list or -).
Run: python3 -I tools/oracle/stress.py
"""
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50
M = mp.mpf(10) ** 6


def vm(xx, yy, zz, xy, yz, zx):
    return mp.sqrt(((xx - yy) ** 2 + (yy - zz) ** 2 + (zz - xx) ** 2) / 2 + 3 * (xy ** 2 + yz ** 2 + zx ** 2))


def octa(a, b, c):
    return mp.sqrt((a - b) ** 2 + (b - c) ** 2 + (c - a) ** 2) / 3


def tresca(a, b, c):
    return max(a, b, c) - min(a, b, c)


def vm_sf(xx, yy, zz, xy, yz, zx, sy):
    return sy / vm(xx, yy, zz, xy, yz, zx)


def tresca_sf(a, b, c, sy):
    return sy / tresca(a, b, c)


def max_normal(s1, s3, sut, suc):
    c = []
    if s1 > 0:
        c.append(sut / s1)
    if s3 < 0:
        c.append(suc / -s3)
    return min(c)


def coulomb(s1, s3, sut, suc):
    if s3 >= 0:
        return sut / s1
    if s1 <= 0:
        return suc / -s3
    return 1 / (s1 / sut - s3 / suc)


def modified(s1, s3, sut, suc):
    if s3 >= 0 or (s1 > 0 and -s3 <= s1):
        return sut / s1
    if s1 <= 0:
        return suc / -s3
    return 1 / ((suc - sut) * s1 / (suc * sut) - s3 / suc)


def transform(sx, sy, txy, t):
    a = (sx + sy) / 2 + (sx - sy) / 2 * mp.cos(2 * t) + txy * mp.sin(2 * t)
    return a


def tau_t(sx, sy, txy, t):
    return -(sx - sy) / 2 * mp.sin(2 * t) + txy * mp.cos(2 * t)


def grad(f, x):
    n = len(x)
    return [mp.diff(f, tuple(x), tuple(1 if i == j else 0 for j in range(n))) for i in range(n)]


def fmt(v):
    return mp.nstr(v, 30)


def row(name, f, x, extra=None):
    g = grad(f, x)
    outs = [f(*x)] if extra is None else extra
    return "\t".join([name, ",".join(fmt(v) for v in x), ",".join(fmt(v) for v in outs), ",".join(fmt(v) for v in g)])


def eig(t):
    xx, yy, zz, xy, yz, zx = t
    a = mp.matrix([[xx, xy, zx], [xy, yy, yz], [zx, yz, zz]])
    w = sorted(mp.eigsy(a)[0], reverse=True)
    return list(w)


def inv(t):
    xx, yy, zz, xy, yz, zx = t
    return [xx + yy + zz, xx * yy + yy * zz + zz * xx - xy ** 2 - yz ** 2 - zx ** 2,
            mp.det(mp.matrix([[xx, xy, zx], [xy, yy, yz], [zx, yz, zz]]))]


def main():
    rows = []
    tens = [mp.mpf(v) * M for v in (80, -20, 30, 25, -10, 15)]
    tens2 = [mp.mpf(v) * M for v in (50, 10, -30, -12, 7, 20)]
    close = [mp.mpf(v) for v in ("100000000", "100000001", "99999999.5", "3", "-2", "1")]
    for k, t in enumerate((tens, tens2, close)):
        rows.append(row(f"von_mises_stress{k}", vm, t))
        rows.append("\t".join([f"principal_stresses_3d{k}", ",".join(fmt(v) for v in t),
                               ",".join(fmt(v) for v in eig(t)), "-"]))
        rows.append("\t".join([f"stress_invariants_3d{k}", ",".join(fmt(v) for v in t),
                               ",".join(fmt(v) for v in inv(t)), "-"]))
        rows.append(row(f"von_mises_safety_factor{k}", vm_sf, t + [mp.mpf(350) * M]))
    for k, s in enumerate(([mp.mpf(v) * M for v in (120, 40, -60)], [mp.mpf(v) * M for v in (-10, 90, 25)])):
        rows.append(row(f"octahedral_shear_stress{k}", octa, s))
        rows.append(row(f"tresca_stress{k}", tresca, s))
        rows.append(row(f"tresca_safety_factor{k}", tresca_sf, s + [mp.mpf(300) * M]))
    sut, suc = mp.mpf(200) * M, mp.mpf(800) * M
    cases = [(100, -100), (150, -60), (60, -150), (100, 30), (-30, -100), (100, -400)]
    for k, (a, b) in enumerate(cases):
        x = [mp.mpf(a) * M, mp.mpf(b) * M, sut, suc]
        for name, f in (("max_normal_stress_safety_factor", max_normal), ("coulomb_mohr_safety_factor", coulomb),
                        ("modified_mohr_safety_factor", modified)):
            rows.append(row(f"{name}{k}", f, x))
    for k, x in enumerate(([mp.mpf(v) * M for v in (80, -20, 25)] + [mp.pi / 6],
                           [mp.mpf(v) * M for v in (-40, 70, -35)] + [mp.mpf("-0.7")])):
        outs = [transform(*x), x[0] + x[1] - transform(*x), tau_t(*x)]
        rows.append(row(f"stress_transform_2d{k}", lambda a, b, c, d: transform(a, b, c, d), x, outs))
        sx, sy, txy = x[:3]
        r = mp.hypot((sx - sy) / 2, txy)
        c = (sx + sy) / 2
        th = mp.atan2(2 * txy, sx - sy) / 2
        rows.append("\t".join([f"mohr_circle_2d{k}", ",".join(fmt(v) for v in x[:3]),
                               ",".join(fmt(v) for v in (c, r, c + r, c - r, r, th)), "-"]))
    Path("tests/data").mkdir(exist_ok=True)
    Path("tests/data/stress.tsv").write_text("\n".join(rows) + "\n")


main()
