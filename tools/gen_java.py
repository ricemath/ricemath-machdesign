"""Write java/generated/com/ricemath/machdesign/Machdesign.java and the function list of java/README.md.

Usage: gen_java.py [--check]   (--check fails when a committed file differs)
The header capi/include/ricemath_machdesign.h is the only list of the functions. The way to read it is the one of
tools/gen_js.py (the same inputs, outputs and flags). The README text is in java/README.head.md; this script adds the
list of functions after it.
"""
import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("gen_js", ROOT / "tools" / "gen_js.py")
assert spec is not None and spec.loader is not None
js = importlib.util.module_from_spec(spec)
spec.loader.exec_module(js)

OUT = ROOT / "java" / "generated" / "com" / "ricemath" / "machdesign" / "Machdesign.java"
PAGE = ROOT / "java" / "README.md"
HEAD = ROOT / "java" / "README.head.md"
FUNCTIONS = ROOT / "docs" / "pages" / "functions.md"
KEYWORDS = {"default", "int", "long", "double", "class", "new", "final", "package", "do", "if", "for", "case", "switch",
            "try", "this", "void", "short", "byte", "char", "float", "boolean", "abstract", "assert", "const", "goto"}
UNIT_TEXT = {"n_per_m": "N/m", "kg_per_m3": "kg/m3", "n_m": "N m", "sqrt_pa": "Pa sqrt(m)", "pa2": "Pa2", "pa3": "Pa3",
             "mrev": "million revolutions", "m2": "m2", "m3": "m3", "m4": "m4", "pa": "Pa", "rad": "rad", "hz": "Hz",
             "m": "m", "n": "N"}
JAVA = {"d": "double", "i": "int", "l": "long", "o": "Double", "t": "String", "s": "Settings", "a": "double[]",
        "q": "double[]", "L": "Layer[]", "w": "Weld[]"}
OUT_JAVA = {"D": "double", "F": "boolean", "I": "int", "U": "List<String>"}
ENUM_CONSTANTS = {"end_type": [("END_PLAIN", 0), ("END_PLAIN_GROUND", 1), ("END_SQUARED", 2), ("END_SQUARED_GROUND", 3)],
                  "hold": [("HOLD_BOTH_HELD", 0), ("HOLD_ONE_FREE", 1)],
                  "kind": [("BEARING_BALL", 0), ("BEARING_ROLLER", 1)]}


def unit(cname):
    m = js.UNITS.search(cname)
    return UNIT_TEXT[m.group(1)] if m else "no unit"


def jname(kind, cname):
    n = js.key(kind, cname)
    return n + "_" if n in KEYWORDS else n


def cap(s):
    return s[:1].upper() + s[1:]


def descriptions():
    """The text of docs/pages/functions.md for each function name."""
    found = {}
    for line in FUNCTIONS.read_text().splitlines():
        m = re.match(r"^- ((?:`\w+`(?:, )?)+): (.*)$", line)
        if m:
            for name in re.findall(r"`(\w+)`", m.group(1)):
                found[name] = m.group(2)
    return found


def record_lines(ret, jn, outs):
    comps = ", ".join(f"{OUT_JAVA[k]} {js.camel(js.strip(n))}" for k, n in outs)
    o = [f"    /** The result of {{@link #{jn}}}."]
    for _, n in outs:
        o.append(f"     * @param {js.camel(js.strip(n))} {n.replace('_', ' ')} ({unit(n)})")
    o += ["     */", f"    public record {ret}({comps}) {{", "    }\n"]
    return o


def return_lines(ret, outs, batch):
    if batch:
        return ["        return (BatchResult) r_[0];"]
    if ret == "double":
        return ["        return (double) r_[0];"]
    items = ", ".join(f"({OUT_JAVA[k]}) r_[{i}]" if k != "U" else f"castList(r_[{i}])" for i, (k, _) in enumerate(outs))
    return [f"        return new {ret}({items});"]


def method(row, with_names, text):
    name, ins, outs, flags = row
    jn = js.camel(name)
    params = [(k, n, jname(k, n)) for k, n in ins]
    sig = ", ".join(f"{JAVA[k]} {p}" for k, _, p in params)
    batch = "B" in flags
    if batch:
        ret = "BatchResult"
    elif len(outs) == 1 and outs[0][0] == "D":
        ret = "double"
    else:
        ret = cap(jn) + "Result"
    o = [] if batch or ret == "double" else record_lines(ret, jn, outs)
    o.append(f"    /**\n     * {text or '`' + name + '` (SI units).'}".replace("*/", "* /"))
    o.append("     *")
    for k, n, p in params:
        extra = " (null for none)" if k == "o" else ""
        o.append(f"     * @param {p} {n.replace('_', ' ')} ({unit(n)}){extra}")
    o.append("     * @return " + ("the values and the first error of the batch" if batch else
                                  "the result" if ret != "double" else f"{outs[0][1].replace('_', ' ')} ({unit(outs[0][1])})"))
    o.append("     * @throws MachdesignException when an argument is not valid\n     */")
    row_in = " ".join(f"{k}:{p}" for k, _, p in params)
    row_out = " ".join(f"{k}:{js.camel(js.strip(n))}" for k, n in outs)
    args = ", ".join(p for _, _, p in params)
    o.append(f"    public static {ret} {jn}({sig}) {{")
    if with_names and name in with_names:
        rest = args
        o.append("        Settings current = Settings.getDefault();")
        o.append("        if (current != null) {")
        o.append(f"            return {jn}With(current{', ' if rest else ''}{rest});")
        o.append("        }")
    o.append(f'        Object[] r_ = Native.call("{name}", "{row_in}", "{row_out}"{", " if args else ""}{args});')
    o += return_lines(ret, outs, batch)
    o.append("    }\n")
    if "u" in flags:
        names = ", ".join(f"Measured {p}" for _, _, p in params)
        o.append(f"    /**\n     * The `{name}` call with uncertain arguments.\n     *")
        for k, n, p in params:
            o.append(f"     * @param {p} {n.replace('_', ' ')} ({unit(n)}) with a standard deviation")
        o.append("     * @return the value, the standard deviation and a warning or null")
        o.append("     * @throws MachdesignException when an argument is not valid\n     */")
        o.append(f"    public static Uncertain {jn}U({names}) {{")
        o.append(f'        return Native.uncertain("{name}", new Measured[] {{{args}}});')
        o.append("    }\n")
        o.append(f"    /**\n     * The `{name}` call with uncertain arguments and a correlation.\n     *")
        o.append("     * @param inputs the arguments in the order of the call, each with a standard deviation")
        o.append("     * @param correlation a square matrix, or null for no correlation")
        o.append("     * @return the value, the standard deviation, a warning or null, and the gradient")
        o.append("     * @throws MachdesignException when an argument is not valid\n     */")
        o.append(f"    public static Propagated {jn}Propagate(Measured[] inputs, double[][] correlation) {{")
        o.append(f'        return Native.propagate("{name}", inputs, correlation);')
        o.append("    }\n")
    return "\n".join(o)


def build_java(rows):
    by_name = {r[0]: r for r in rows}
    withs = {r[0].removesuffix("_with") for r in rows if r[0].endswith("_with")
             and r[0].removesuffix("_with") in by_name
             and by_name[r[0].removesuffix("_with")][1:3] == (r[1][1:], r[2])}
    texts = descriptions()
    o = ["// Generated by tools/gen_java.py from capi/include/ricemath_machdesign.h. Do not edit.",
         "package com.ricemath.machdesign;", "",
         "import com.ricemath.machdesign.Types.BatchResult;", "import com.ricemath.machdesign.Types.Layer;",
         "import com.ricemath.machdesign.Types.Measured;", "import com.ricemath.machdesign.Types.Propagated;",
         "import com.ricemath.machdesign.Types.Uncertain;", "import com.ricemath.machdesign.Types.Weld;",
         "import java.util.List;", "",
         "/** The functions of machine design: one static method for each function of the C header. Units are SI. */",
         "public final class Machdesign {"]
    for names in ENUM_CONSTANTS.values():
        for n, v in names:
            o.append(f"    /** Value {v} of an enumerated argument. */\n    public static final int {n} = {v};")
    o += ["", "    private Machdesign() {", "    }", "",
          "    @SuppressWarnings(\"unchecked\")",
          "    private static List<String> castList(Object value) {", "        return (List<String>) value;", "    }", ""]
    for row in rows:
        stem = row[0].removesuffix("_with")
        o.append(method(row, withs, texts.get(row[0]) or texts.get(stem)))
    o.append("    /** The names of the calls that this class does not have, each with its reason. */")
    o.append("    public static final java.util.Map<String, String> OPEN = java.util.Map.of(")
    o.append(",\n".join(f'        "{k}", "{v}"' for k, v in js.OPEN.items()) + ");")
    o.append("}")
    return "\n".join(o) + "\n"


FOOT = ['---', '**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.', '', 'Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.', '', '<!-- user-page -->']


def build_page(rows):
    texts = descriptions()
    o = [HEAD.read_text().rstrip("\n"), "", "## Functions", "",
         ("Each function is a static method of `Machdesign`. A function with a `_with` form takes a `Settings` first. "
          "A function with the form for uncertain numbers also has `...U(Measured, ...)` and "
          "`...Propagate(Measured[], double[][])`. Units are SI; the unit of an argument is in the list. "
          "An argument of type `Double` can be null."), ""]
    for name, ins, outs, flags in rows:
        jn = js.camel(name)
        a = ", ".join(f"{jname(k, n)} ({unit(n)})" for k, n in ins) or "no input"
        r = "a list of values" if "B" in flags else ", ".join(f"{js.camel(js.strip(n))} ({unit(n)})" for k, n in outs)
        stem = name.removesuffix("_with")
        t = texts.get(name) or texts.get(stem) or ""
        u = " Also `U` and `Propagate`." if "u" in flags else ""
        o.append(f"- `{jn}`: inputs {a}. Result: {r}.{u} {t}".rstrip())
    o += ["", "## Release notes", "", "- 0.1.0: the first version. It has the calls of the C library, settings and uncertain numbers.",
          "- Not in this version: `parisCyclesWithGeometry` (it needs a function pointer).", "", *FOOT, ""]
    return "\n".join(o)


def main():
    rows = js.build()
    files = {OUT: build_java(rows), PAGE: build_page(rows)}
    if "--check" in sys.argv:
        for path, text in files.items():
            if not path.exists() or path.read_text() != text:
                sys.exit(f"gen_java: {path.relative_to(ROOT)} differs; run tools/gen_java.py")
        print(f"gen_java: {len(rows)} calls, files are current")
        return
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    print(f"gen_java: {len(rows)} calls written")


if __name__ == "__main__":
    main()
