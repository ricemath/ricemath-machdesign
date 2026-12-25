"""Stop the gate on a rounded decimal literal in src/ (rules of spec/exact.md section 2).

Usage: python3 -I tools/check_exact_numbers.py [--root DIR] | --self-test
Standard library only.
"""
import math
import re
import sys
from contextlib import suppress
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

SOURCES = ("spec/constants.tsv", "spec/settings.tsv", "spec/calibrations/shipped.tsv")

# Strings, raw strings, comments, character literals and lifetimes (as `code_only` of
# tools/check_spec_functions.py does for the first three).
MASK = re.compile(
    r"""r(?P<h>\#*)".*?"(?P=h)|"(?:\\.|[^"\\])*"|//[^\n]*|/\*"""
    r"""|b?'(?:\\u\{[0-9a-fA-F_]+\}|\\x[0-9a-fA-F]{2}|\\.|[^\\'\n])'|'[A-Za-z_]\w*""",
    re.DOTALL,
)
NUMBER = re.compile(
    r"(?<!\w)(0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+"
    r"|\d[\d_]*(?:\.(?![.A-Za-z_])(?:\d[\d_]*)?)?(?:[eE][+-]?_*\d[\d_]*)?)([A-Za-z_]\w*)?"
)


def blank(chunk):
    return "".join(c if c == "\n" else " " for c in chunk)


def mask(text):
    """Source with comments, strings, character literals and lifetimes turned into spaces."""
    out, start = [], 0
    while m := MASK.search(text, start):
        out.append(text[start:m.start()])
        end = m.end()
        if m.group() == "/*":
            depth = 1
            while depth and end < len(text):
                if text[end:end + 2] == "/*":
                    depth, end = depth + 1, end + 2
                elif text[end:end + 2] == "*/":
                    depth, end = depth - 1, end + 2
                else:
                    end += 1
        out.append(blank(text[m.start():end]))
        start = end
    out.append(text[start:])
    return "".join(out)


def decimal_literals(code):
    """Yield (offset, text, value text) of each decimal literal of masked code."""
    for m in NUMBER.finditer(code):
        body, suffix = m.group(1), m.group(2) or ""
        if body[:2].lower() in ("0x", "0o", "0b"):
            continue
        before = code[max(0, m.start() - 2):m.start()]
        if before.endswith(".") and before != "..":
            continue  # tuple index
        if suffix and suffix not in ("f32", "f64") and not re.fullmatch(r"[iu](8|16|32|64|128|size)", suffix):
            continue
        is_float = suffix in ("f32", "f64") or any(c in body for c in ".eE")
        if is_float:
            yield m.start(), body + suffix, body.replace("_", "")


def number_cells(root):
    values = set()
    for name in SOURCES:
        path = Path(root, name)
        if not path.is_file():
            continue
        for line in path.read_text().splitlines():
            if line.startswith("#"):
                continue
            for cell in line.split("\t"):
                cell = cell.strip()
                with suppress(ValueError, ZeroDivisionError):
                    if re.fullmatch(r"[+-]?\d+/\d+", cell):
                        p, q = cell.split("/")
                        values.add(float(Fraction(int(p), int(q))))
                    else:
                        v = float(cell)
                        if math.isfinite(v):
                            values.add(v)
    return values


def exact_in_binary(text):
    try:
        v = float(text)
        return math.isfinite(v) and Fraction(Decimal(text)) == Fraction(v)
    except (ValueError, OverflowError):
        return False


def check_source(text, name, cells):
    """List of (line, literal) refused in one file."""
    lines = text.split("\n")
    stop = next((i for i, l in enumerate(lines) if l.strip() == "#[cfg(test)]"), len(lines))
    text = "\n".join(lines[:stop])
    lines = lines[:stop]
    allowed, inside = set(), False
    for i, line in enumerate(lines, 1):
        if re.search(r"//\s*exact-ok-end\b", line):
            inside = False
        if inside or re.search(r"//\s*exact-ok:\s*\S[^\n]*$", line):
            allowed.add(i)
        if re.search(r"//\s*exact-ok-begin:\s*\S", line):
            inside = True
            allowed.add(i)
    code = mask(text)
    found = [(code.count("\n", 0, off) + 1, literal, value) for off, literal, value in decimal_literals(code)]
    return [
        (line, literal)
        for line, literal, value in found
        if not (line in allowed or exact_in_binary(value) or re.fullmatch(r"1e\d+", value) or _in_cells(value, cells))
    ]


def _in_cells(value, cells):
    with suppress(ValueError):
        return float(value) in cells
    return False


def run(root):
    cells = number_cells(root)
    failed = False
    for path in sorted(Path(root, "src").rglob("*.rs")):
        shown = path.relative_to(root).as_posix()
        for line, literal in check_source(path.read_text(), shown, cells):
            print(f"{shown}:{line}: decimal literal `{literal}` is not exact (spec/exact.md section 2)")
            failed = True
    return 1 if failed else 0


def self_test():
    cells = {6.6743e-11, 2.0 / 3.0}
    passing = {
        "binary exact": "let a = 0.5 + 2.0 + 1.5 + 0.125 + 1e3;",
        "power of ten": "let a = 1e44 * 1e7;",
        "source number": "let a = 6.6743e-11; let b = 6.67430e-11;",
        "mark": "let a = 0.1; // exact-ok: tolerance of the loop",
        "block": "// exact-ok-begin: tools/oracle/x.py\nconst T: [f64; 1] = [0.1];\n// exact-ok-end\n",
        "integers": "let a = 1_000 + 0xff + 0o7 + 0b1 + 5u8 + 3usize;",
        "tuple index": "let a = pair.0 + pair.0.1;",
        "range": "for i in 1..2 {} let b = 1.max(2);",
        "string and comment": 'let s = "0.1"; // 0.3\n/* 0.7 */ let c = \'a\';',
        "raw string": 'let s = r#"0.1 "x" 0.2"#;',
        "lifetime": "fn f<'a>(x: &'a str) {}",
        "cfg test": "fn a() {}\n#[cfg(test)]\nmod t { fn b() { 0.1; } }",
        "trailing dot": "let a = 1. / 2.;",
        "identifier digits": "let x1 = 1; let f64x = 2;",
    }
    failing = {
        "plain": ("let a = 0.3333333333333333;", "0.3333333333333333"),
        "exponent": ("let a = 1.1e3 * 2.5e-3;", "2.5e-3"),
        "underscore": ("let a = 1_000.1;", "1_000.1"),
        "float suffix": ("let a = 0.1f64;", "0.1f64"),
        "int float suffix": ("let a = 3f64 / 7f64 * 0.7;", "0.7"),
        "negative power": ("let a = x * 1e-7;", "1e-7"),
        "wrong mark": ("let a = 0.1; // exact-ok:\n", "0.1"),
        "after block": ("// exact-ok-begin: g\nlet a = 0.1;\n// exact-ok-end\nlet b = 0.2;", "0.2"),
    }
    errors = []
    for name, src in passing.items():
        if check_source(src, "t.rs", cells):
            errors.append("must pass: " + name)
    for name, (src, lit) in failing.items():
        found = [l for _, l in check_source(src, "t.rs", cells)]
        if lit not in found:
            errors.append(f"must fail on {lit}: {name} (found {found})")
    for line, src in (("2", "let a = 1;\nlet b = 0.1;"), ("3", "\n\nlet b = 0.1;")):
        got = check_source(src, "t.rs", cells)
        if not got or str(got[0][0]) != line:
            errors.append("line number " + line)
    if errors:
        print("\n".join(errors))
        return 1
    print(f"check_exact_numbers self-test: {len(passing)} passing and {len(failing) + 2} failing cases ok")
    return 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    if sys.argv[1:2] == ["--root"] and len(sys.argv) == 3:
        sys.exit(run(sys.argv[2]))
    if len(sys.argv) == 1:
        sys.exit(run(Path(__file__).resolve().parent.parent))
    sys.exit("usage: check_exact_numbers.py [--root DIR | --self-test]")
