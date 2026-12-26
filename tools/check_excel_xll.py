"""Checks of the Excel XLL add-in that need the Windows file: its exports and its registration text.

Usage: check_excel_xll.py <file.xll>
Reads excel-xll/src/udf_list.h and udf_u_list.h, runs x86_64-w64-mingw32-objdump -p on the file and fails when an
export is missing or extra, when a registration row is wrong, or when the user page does not name a function.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "excel-xll" / "src"


def read_exports(path):
    try:
        dump = subprocess.run(["x86_64-w64-mingw32-objdump", "-p", path], capture_output=True, text=True, check=False)
    except OSError as error:
        sys.exit(f"check_excel_xll: missing tool x86_64-w64-mingw32-objdump: {error}")
    if dump.returncode != 0:
        sys.exit("check_excel_xll: objdump failed:\n" + dump.stderr)
    table = dump.stdout.split("[Ordinal/Name Pointer] Table", 1)
    if len(table) != 2:
        sys.exit("check_excel_xll: no export name table in the objdump output")
    return set(re.findall(r"^\s*\[\s*\d+\]\s+(?:\+base\[\s*\d+\]\s+[0-9a-fA-F]+\s+)?(\w+)\s*$", table[1], re.MULTILINE))


def read_rows():
    """Rows are (proc, excel name, n args, arg text, help)."""
    plain = re.finditer(r'^RM_(?:UDF|SET)\((\w+), "(\w+)", (\d+), (\d+), "([^"]*)", "([^"]*)"\)$', (SRC / "udf_list.h").read_text(), re.MULTILINE)
    rows = [("mmd_" + m.group(1), m.group(2), int(m.group(3)), m.group(5), m.group(6)) for m in plain]
    uncertain = re.finditer(r'^RM_UDF_U\((\w+), "(\w+)", (\d+), "([^"]*)", "([^"]*)"\)$', (SRC / "udf_u_list.h").read_text(), re.MULTILINE)
    rows += [("mmd_" + m.group(1) + "_u", m.group(2), 3, "values,std_devs,correlation", m.group(5)) for m in uncertain]
    if len(rows) < 100:
        sys.exit(f"check_excel_xll: only {len(rows)} rows in the lists")
    return rows


def check_row(row, exports):
    proc, excel, n, args, help_ = row
    errors = []
    if proc not in exports:
        errors.append("export missing: " + proc)
    if not excel.startswith("MACHDESIGN_") or len(excel) > 255:
        errors.append("bad Excel name: " + excel)
    if (len(args.split(",")) if args else 0) != n and not excel.endswith("_DESCRIBE"):
        errors.append(f"{excel}: {n} arguments but the argument text has {len(args.split(','))}")
    if len(args) > 255 or len(help_) > 255 or not help_:
        errors.append("bad text length: " + excel)
    if n > 255:
        errors.append("too many arguments: " + excel)
    return errors


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: check_excel_xll.py <file.xll>")
    exports = read_exports(sys.argv[1])
    rows = read_rows()
    errors = []
    for row in rows:
        errors += check_row(row, exports)
    wanted = {r[0] for r in rows} | {"xlAutoOpen", "xlAutoClose", "xlAutoRemove", "xlAutoFree12"}
    for extra in sorted(e for e in exports if e.startswith(("mmd_", "xl")) and e not in wanted):
        errors.append("export not in the lists: " + extra)
    page = (ROOT / "excel-xll" / "README.md").read_text()
    for _, excel, *_ in rows:
        if excel not in page:
            errors.append("user page does not name " + excel)
    if errors:
        sys.exit("check_excel_xll:\n  " + "\n  ".join(errors[:40]))
    print(f"check_excel_xll: {len(rows)} registered functions, {len(exports)} exports: ok")


if __name__ == "__main__":
    main()
