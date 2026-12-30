"""Write the Kotlin wrappers, the list of open calls and the function table of kotlin/README.md.

The inputs are the Java sources of the package (the wrapper copies each public method with named
and default arguments) and the C header (for the list of calls that the Java package has not).
Use ``--check`` to fail when a written file differs.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/generated/com/ricemath/machdesign/Machdesign.java"
JAVA_PAGE = ROOT / "java/README.md"
HEADER = ROOT / "capi/include/ricemath_machdesign.h"
KDIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/machdesign/kotlin"
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
START = "<!-- functions: start -->"
END = "<!-- functions: end -->"
NOTICE = "// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources of the package."
KEYWORDS = frozenset((
     "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
     "interface", "is", "null", "object", "package", "return", "super", "this", "throw", "true",
     "try", "typealias", "typeof", "val", "var", "when", "while",
))
SCALARS = {"double": "Double", "Double": "Double?", "int": "Int", "String": "String"}
ALIASES = {
    "MachdesignException": "com.ricemath.machdesign.MachdesignException",
    "Settings": "com.ricemath.machdesign.Settings",
    "Measured": "com.ricemath.machdesign.Types.Measured",
    "Warning": "com.ricemath.machdesign.Types.Warning",
    "Uncertain": "com.ricemath.machdesign.Types.Uncertain",
    "Propagated": "com.ricemath.machdesign.Types.Propagated",
    "Layer": "com.ricemath.machdesign.Types.Layer",
    "Weld": "com.ricemath.machdesign.Types.Weld",
    "BatchResult": "com.ricemath.machdesign.Types.BatchResult",
    "SettingInfo": "com.ricemath.machdesign.Types.SettingInfo",
}
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*public static (?P<ret>[\w.<>\[\]]+) (?P<name>\w+)"
    r"\((?P<args>[^)]*)\) \{",
    re.DOTALL,
)
CONSTANT = re.compile(r"public static final int (?P<name>[A-Z0-9_]+) = (?P<value>\d+);")
BULLET = re.compile(
    r"^- `(?P<name>\w+)`: inputs (?P<ins>.*?)\. Result: (?P<outs>.*?)\."
    r"(?P<also> Also `U` and `Propagate`\.)?",
)


def camel(name: str) -> str:
    """Return the lower camel case form of a snake case name."""
    first, *rest = name.split("_")
    return first + "".join(part[:1].upper() + part[1:] for part in rest)


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type name."""
    if java in SCALARS:
        return SCALARS[java]
    if java == "double[]":
        return "DoubleArray"
    if java == "double[][]":
        return "Array<DoubleArray>"
    if java.endswith("[]"):
        return f"Array<{java[:-2]}>"
    if java.endswith("Result") and java != "BatchResult":
        return f"J.{java}"
    return java


def clean(text: str) -> str:
    """Return a doc text with the Java link marks removed."""
    text = re.sub(r"\{@(?:link|code)\s+#?([^}]*)\}", r"\1", text)
    return re.sub(r"\s+", " ", text).strip()


def parse_doc(doc: str) -> tuple[str, dict[str, str]]:
    """Return the summary and the parameter texts of a Java doc comment."""
    lines = [re.sub(r"^\s*\* ?", "", line) for line in doc.splitlines()]
    body = "\n".join(lines)
    head, *tags = re.split(r"\n@", body)
    params: dict[str, str] = {}
    for tag in tags:
        if tag.startswith("param "):
            _, name, *text = tag.split(None, 2)
            params[name] = clean(" ".join(text))
    return clean(head), params


def parse_args(args: str) -> list[tuple[str, str]]:
    """Return the (name, Java type) pairs of an argument list."""
    pairs = []
    for item in args.split(","):
        if item.strip():
            java, name = item.split()
            pairs.append((name, java))
    return pairs


def parameter(name: str, java: str) -> str:
    """Return one Kotlin parameter with its default value."""
    escaped = f"`{name}`" if name in KEYWORDS else name
    kind = kotlin_type(java)
    if name == "correlation":
        return f"{escaped}: {kind}? = null"
    default = " = null" if kind.endswith("?") else ""
    return f"{escaped}: {kind}{default}"


def wrapper(match: re.Match[str]) -> str:
    """Return the Kotlin function for one Java method."""
    summary, params = parse_doc(match.group(1))
    pairs = parse_args(match.group("args"))
    name = match.group("name")
    out = ["    /**", f"     * {summary}"]
    if pairs:
        out.append("     *")
    for arg, _ in pairs:
        out.append(f"     * @param {arg} {params.get(arg, arg)}")
    out += ["     * @return the result", "     */"]
    signature = ", ".join(parameter(arg, java) for arg, java in pairs)
    call = ", ".join(f"`{a}`" if a in KEYWORDS else a for a, _ in pairs)
    ret = kotlin_type(match.group("ret"))
    out.append(f"    fun {name}({signature}): {ret} =")
    out.append(f"        J.{name}({call})")
    return "\n".join(out)


def build_object(text: str) -> str:
    """Return the text of Machdesign.kt."""
    doc = "/** The functions of machine design, one for each call of the Java package. SI units. */"
    out = [NOTICE, "package com.ricemath.machdesign.kotlin", "",
           "import com.ricemath.machdesign.Machdesign as J", "", doc, "object Machdesign {"]
    for const in CONSTANT.finditer(text):
        out += [f"    /** Value {const.group('value')} of an enumerated argument. */",
                f"    const val {const.group('name')}: Int = {const.group('value')}", ""]
    out += [wrapper(m) + "\n" for m in METHOD.finditer(text)]
    out.append("}")
    return "\n".join(out) + "\n"


def build_aliases() -> str:
    """Return the text of Types.kt."""
    out = [NOTICE, "package com.ricemath.machdesign.kotlin", ""]
    for name, target in ALIASES.items():
        out += [f"/** The Java type `{name}` of the package. */"]
        out += [f"typealias {name} = {target}", ""]
    return "\n".join(out)


def header_names() -> list[str]:
    """Return the names of the C calls without the prefix."""
    pattern = re.compile(r"^int32_t rm_machdesign_(\w+)\(", re.MULTILINE)
    return pattern.findall(HEADER.read_text(encoding="utf-8"))


def open_reasons(text: str) -> dict[str, str]:
    """Return the Java table of calls that have no method, with the reasons."""
    block = text.split("OPEN = ", 1)[-1]
    return dict(re.findall(r'"(\w+)", "([^"]*)"', block))


def build_tsv(text: str) -> str:
    """Return the lines of calls with no wrapper, each with its reason."""
    methods = {m.group("name") for m in METHOD.finditer(text)}
    reasons = open_reasons(text)
    rows = []
    for name in header_names():
        if name.endswith(("_u", "_propagate")) or camel(name) in methods:
            continue
        if name.startswith("settings_"):
            reason = "the class Settings has it as a method"
        elif name in reasons:
            reason = reasons[name]
        else:
            message = f"gen_kotlin: no Java method and no reason for {name}"
            raise SystemExit(message)
        rows.append(f"{name}\t{reason}")
    return "\n".join(rows) + "\n"


def build_table() -> str:
    """Return the function table, from the function list of the Java page."""
    page = JAVA_PAGE.read_text(encoding="utf-8").split("\n## Functions", 1)[1]
    rows = ["| Function | Inputs | Result | Forms |", "| --- | --- | --- | --- |"]
    for line in page.split("\n## Release notes", 1)[0].splitlines():
        found = BULLET.match(line)
        if found:
            name = found.group("name")
            forms = f"`{name}U`, `{name}Propagate`" if found.group("also") else ""
            ins = found.group("ins")
            rows.append(f"| `{name}` | {ins} | {found.group('outs')} | {forms} |")
    return "\n".join(rows)


def build_page() -> str:
    """Return the page with the function table between the two marks."""
    page = PAGE.read_text(encoding="utf-8")
    if START not in page or END not in page:
        message = "gen_kotlin: kotlin/README.md has no function table marks"
        raise SystemExit(message)
    head, rest = page.split(START, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{START}\n\n{build_table()}\n\n{END}{tail}"


def main() -> None:
    """Write the files, or with ``--check`` compare them."""
    text = JAVA.read_text(encoding="utf-8")
    files = {
        KDIR / "Machdesign.kt": build_object(text),
        KDIR / "Types.kt": build_aliases(),
        TSV: build_tsv(text),
        PAGE: build_page(),
    }
    for path, content in files.items():
        if "--check" in sys.argv[1:]:
            if not path.is_file() or path.read_text(encoding="utf-8") != content:
                message = f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py"
                raise SystemExit(message)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
    state = "are current" if "--check" in sys.argv[1:] else "written"
    print(f"gen_kotlin: {len(files)} files {state}")


if __name__ == "__main__":
    main()
