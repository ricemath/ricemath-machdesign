"""Write tests/fixtures/exact_numbers.tsv: the f64 bits of exact fractions.

Columns: id, numerator, denominator, the 16 hexadecimal digits of the f64.
The line `stefan_boltzmann_constant` has `-` for numerator and denominator: its value is
2 pi^5 k^4 / (15 h^3 c^2) from the exact values of spec/constants.tsv (mpmath, 60 digits).
Run: python3 -I tools/oracle/exact_numbers.py
"""
import struct
from fractions import Fraction
from pathlib import Path

import mpmath

FRACTIONS = [
    (1, 3), (2, 3), (-1, 5), (1, 10), (4, 405), (743, 336), (46, 25515),
    (9007199254740992, 1), (1, 9007199254740992), (9007199254740991, 9007199254740992),
    (123456789012345, 987654321), (9007199254740991, 3),
    (4503599627370497, 9007199254740989), (-8589934591, 4398046511103),
]


def bits(x):
    return struct.pack(">d", x).hex()


def constants_value(root):
    cells = {}
    for line in (root / "spec/constants.tsv").read_text().splitlines()[1:]:
        c = line.split("\t")
        cells[c[1]] = c[2]
    with mpmath.workdps(60):
        return _sb(cells)


def _sb(cells):
    k, h, c = (mpmath.mpf(cells[n]) for n in ("boltzmann_constant", "planck_constant", "speed_of_light"))
    return 2 * mpmath.pi ** 5 * k ** 4 / (15 * h ** 3 * c ** 2)


def main():
    root = Path(__file__).resolve().parent.parent.parent
    rows = [(f"{p}/{q}", str(p), str(q), bits(float(Fraction(p, q)))) for p, q in FRACTIONS]
    rows.append(("stefan_boltzmann_constant", "-", "-", bits(float(constants_value(root)))))
    out = root / "tests/fixtures/exact_numbers.tsv"
    out.write_text("id\tnumerator\tdenominator\tbits\n" + "".join("\t".join(r) + "\n" for r in rows))


main()
