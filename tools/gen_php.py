"""Write the PHP files that come from the C header, and the function table of php/README.md.

Usage: gen_php.py [--check]   (--check fails when a committed file differs)
The header capi/include/ricemath_machdesign.h is the only list of the functions.
Written files: php/src/declarations.h, php/src/Machdesign.php, php/src/Results.php,
php/src/ErrorKind.php, and the text between the markers of the function table in php/README.md.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_machdesign.h"
SRC = ROOT / "php" / "src"
PAGE = ROOT / "php" / "README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
NOTICE = "DO NOT EDIT: written by tools/gen_php.py from capi/include/ricemath_machdesign.h."
UNIT_RE = re.compile(
    r"_(n_per_m|kg_per_m3|n_m|pa_sqrt_m|sqrt_pa|pa2|pa3|mrev|m2|m3|m4|pa|rad|hz|m|n)$",
)
UNIT_TEXT = {
    "n_per_m": "N/m", "kg_per_m3": "kg/m3", "n_m": "N m", "pa_sqrt_m": "Pa sqrt(m)",
    "sqrt_pa": "Pa sqrt(m)", "pa2": "Pa2", "pa3": "Pa3", "mrev": "million revolutions",
    "m2": "m2", "m3": "m3", "m4": "m4", "pa": "Pa", "rad": "rad", "hz": "Hz", "m": "m", "n": "N",
}
NOT_KINDS = ("OK", "WARNING_", "END_", "HOLD_", "BEARING_")
OPTIONAL = {"kic_pa_sqrt_m"}
PROTO = re.compile(r"^(int32_t|size_t) (rm_machdesign_(\w+))\((.*)\);$")
SCALARS = {
    "double": "float", "int32_t": "int", "uint32_t": "int", "int64_t": "int", "size_t": "int",
}


@dataclass
class Fn:
    """One function of the header."""

    short: str
    doc: str
    params: list[tuple[str, str]]


@dataclass
class Plan:
    """The PHP code of one method."""

    sig: list[str] = field(default_factory=list)
    docs: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    call: list[str] = field(default_factory=list)
    outs: list[tuple[str, str, str]] = field(default_factory=list)
    ins: list[str] = field(default_factory=list)
    ret: str = ""
    result: str = ""
    body_end: list[str] = field(default_factory=list)


def camel(text: str, *, upper: bool = False) -> str:
    """Return a camelCase name from a snake_case name."""
    words = text.split("_")
    out = words[0] + "".join(w[:1].upper() + w[1:] for w in words[1:])
    return out[:1].upper() + out[1:] if upper else out


def base(raw: str) -> str:
    """Return a C argument name without `out_` and without the unit suffix."""
    raw = raw.removeprefix("out_")
    return UNIT_RE.sub("", raw) or raw


def unit(raw: str) -> str:
    """Return the unit text of a C argument name."""
    found = UNIT_RE.search(raw.removeprefix("out_"))
    return UNIT_TEXT[found.group(1)] if found else "no unit"


def read_header() -> tuple[str, list[Fn]]:
    """Return the header text and its functions."""
    text = HEADER.read_text(encoding="utf-8")
    lines = text.splitlines()
    funcs = []
    for number, line in enumerate(lines):
        found = PROTO.match(line)
        if not found:
            continue
        doc = lines[number - 1].removeprefix("/* ").removesuffix(" */")
        params = []
        for item in found.group(4).split(","):
            kind, _, name = item.strip().rpartition(" ")
            if name != "void":
                params.append((kind.strip(), name))
        funcs.append(Fn(found.group(3), doc, params))
    return text, funcs


def declarations(text: str) -> str:
    """Return the C declarations for FFI::cdef: types and prototypes, no preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    keep = []
    for line in text.splitlines():
        closes = line.startswith("}") and line.rstrip().endswith(";")
        if line.strip() and (closes or not line.startswith(("#", "extern", "}"))):
            keep.append(line.rstrip())
    return f"/* {NOTICE} */\n" + "\n".join(keep) + "\n"


def defines(text: str) -> list[tuple[str, int]]:
    """Return the names and values of the defines."""
    return [(m.group(1), int(m.group(2)))
            for m in re.finditer(r"^#define RM_MACHDESIGN_(\w+) (\d+)$", text, re.MULTILINE)]


def header_php(extra: str = "") -> str:
    """Return the first lines of a generated PHP file."""
    top = f"<?php\n// {NOTICE}\n\ndeclare(strict_types=1);\n\n"
    return f"{top}namespace RiceMath\\Machdesign;\n{extra}\n"


def error_kind(items: list[tuple[str, int]]) -> str:
    """Return the source of the enum ErrorKind."""
    cases = ["    case Library = -1;"]
    for name, code in items:
        if name.startswith(NOT_KINDS) or code == 0:
            continue
        label = "Unknown" if name == "UNKNOWN_ERROR" else camel(name.lower(), upper=True)
        cases.append(f"    case {label} = {code};")
    intro = "/** The kind of an error: the status code of the C library. */\n"
    intro += "enum ErrorKind: int\n{\n"
    method_text = (
        "\n\n    /** Return the kind of a status code. */\n"
        "    public static function fromStatus(int $status): self\n    {\n"
        "        return self::tryFrom($status) ?? self::Unknown;\n    }\n}\n"
    )
    return header_php() + intro + "\n".join(cases) + method_text


def add_array(plan: Plan, kind: str, raw: str, count: str) -> None:
    """Add an array argument of doubles or of welds."""
    name = camel(base(raw))
    if kind == "weld":
        plan.sig.append(f"array ${name}")
        plan.docs.append(f"list<Weld> ${name}")
        plan.pre.append(f"${name}C = Native::welds(${name});")
    else:
        plan.sig.append(f"array ${name}")
        plan.docs.append(f"list<float> ${name}")
        plan.pre.append(f"${name}C = Native::doubles(${name});")
    plan.call.append(f"${name}C")
    plan.ins.append(f"{name} (list, {unit(raw)})" if kind != "weld" else f"{name} (list of welds)")
    plan.body_end.append(count)


def add_param(plan: Plan, kind: str, raw: str) -> None:
    """Add a scalar argument."""
    name = camel(base(raw))
    if kind == "const double*":
        plan.sig.append(f"?float ${name}")
        plan.pre.append(f"${name}C = Native::optional(${name});")
        plan.call.append(f"${name}C")
        plan.ins.append(f"{name} (or null, {unit(raw)})")
        return
    if kind == "rm_machdesign_geometry_fn":
        plan.sig.append(f"\\Closure ${name}")
        plan.call.append(f"${name}")
        plan.ins.append(f"{name} (function of a, no unit)")
        return
    plan.sig.append(f"{SCALARS[kind]} ${name}")
    plan.call.append(f"${name}")
    plan.ins.append(f"{name} ({unit(raw)})")


def add_text(plan: Plan, raw: str) -> None:
    """Add a text argument (pointer and length)."""
    name = camel(base(raw))
    plan.sig.append(f"string ${name}")
    plan.pre.append(f"${name}C = Native::bytes(${name});")
    plan.call += [f"${name}C", f"strlen(${name})"]
    plan.ins.append(f"{name} (text)")


def add_out(plan: Plan, kind: str, raw: str) -> None:
    """Add an output argument."""
    name = camel(base(raw))
    var = "out" + name[:1].upper() + name[1:]
    ctype = {"double*": "double", "int32_t*": "int32_t"}[kind]
    if raw == "out_used":
        plan.pre.append(f"${var} = Native::ffi()->new('int32_t[6]');")
        plan.outs.append((name, "array", f"Native::flags(${var}, 6)"))
    else:
        plan.pre.append(f"${var} = Native::ffi()->new('{ctype}[1]');")
        flag = kind == "int32_t*" and raw.startswith(("out_no_", "out_is_"))
        php = "bool" if flag else ("float" if ctype == "double" else "int")
        plan.outs.append((name, php, f"${var}[0] !== 0" if flag else f"${var}[0]"))
    plan.call.append(f"${var}")


def array_ahead(params: list[tuple[str, str]], index: int) -> bool:
    """Tell whether the pointers from `index` are followed by a size_t count."""
    pointers = ("const double*", "const rm_machdesign_weld*")
    while index < len(params) and params[index][0] in pointers:
        index += 1
    return index < len(params) and params[index][0] == "size_t" and index > 0


def plan_generic(fn: Fn, plan: Plan) -> None:
    """Plan a function whose arguments are scalars, arrays, text and outputs."""
    params = fn.params[:-1]
    pending: list[str] = []
    index = 0
    while index < len(params):
        kind, raw = params[index]
        name = camel(base(raw))
        if raw == "out":
            break
        if raw == "settings":
            plan.sig.append("Settings $settings")
            plan.call.append("$settings->block()")
        elif raw.startswith("out"):
            add_out(plan, kind, raw)
        elif kind == "size_t" and pending:
            names = ", ".join(f"'{n}' => ${n}" for n in pending)
            plan.pre.append(f"${name}C = Native::sameLength([{names}]);")
            plan.call.append(f"${name}C")
            pending = []
        elif kind in ("const double*", "const rm_machdesign_weld*") and raw not in OPTIONAL \
                and array_ahead(params, index):
            add_array(plan, "weld" if "weld" in kind else "double", raw, "")
            pending.append(camel(base(raw)))
        elif kind == "const uint8_t*":
            add_text(plan, raw)
            index += 1
        else:
            add_param(plan, kind, raw)
        index += 1
    if index < len(params):
        plan_batch(plan)


def plan_batch(plan: Plan) -> None:
    """Plan the end of a batch function: the output buffer and the first bad element."""
    plan.pre += ["$out = Native::ffi()->new('double[' . max($lenC, 1) . ']');",
                 "$badIndex = Native::ffi()->new('size_t[1]');",
                 "$badStatus = Native::ffi()->new('int32_t[1]');"]
    plan.call += ["$out", "$lenC", "$badIndex", "$badStatus"]
    plan.ret = "BatchResult"
    plan.result = "batch"
    plan.outs = [("values", "list<float>", "")]


def plan_u(plain: Fn) -> Plan:
    """Plan the `_u` form of a plain function."""
    plan = Plan()
    count = sum(1 for kind, _ in plain.params if kind == "double")
    plan.sig = ["array $inputs"]
    plan.docs = ["list<Measured> $inputs the arguments in the order of the plain call"]
    plan.pre = [f"$inputsC = Native::measured($inputs, {count});",
                "$result = Native::ffi()->new('rm_machdesign_uncertain');"]
    plan.call = ["$inputsC", "FFI::addr($result)"]
    plan.ins = [camel(base(r)) + f" ({unit(r)})" for k, r in plain.params if k == "double"]
    plan.ret = "Uncertain"
    plan.result = "uncertain"
    return plan


def plan_propagate(plain: Fn) -> Plan:
    """Plan the `_propagate` form of a plain function."""
    plan = plan_u(plain)
    count = sum(1 for kind, _ in plain.params if kind == "double")
    plan.sig = ["array $inputs", "?array $correlation = null"]
    plan.docs = ["list<Measured> $inputs the arguments in the order of the plain call",
                 "list<list<float>>|null $correlation a square matrix, or null for no correlation"]
    plan.pre = [f"$n = {count};",
                ("$values = Native::doubles(array_map("
                 "static fn (Measured $m): float => $m->value, $inputs));"),
                ("$sds = Native::doubles(array_map("
                 "static fn (Measured $m): float => $m->stdDev, $inputs));"),
                "$corr = Native::correlation($correlation, $n);",
                "$result = Native::ffi()->new('rm_machdesign_uncertain');",
                "$gradient = Native::ffi()->new('double[' . $n . ']');"]
    plan.call = ["$values", "$sds", "$corr", "FFI::addr($result)", "$gradient"]
    plan.ret = "Propagated"
    plan.result = "propagated"
    return plan


def method(fn: Fn, plain: dict[str, Fn]) -> tuple[Plan, str]:
    """Return the plan and the source of the method of one function."""
    stem = fn.short.rsplit("_", 1)[0]
    if fn.short.endswith("_u") and stem in plain:
        plan = plan_u(plain[stem])
    elif fn.short.endswith("_propagate") and stem in plain:
        plan = plan_propagate(plain[stem])
    else:
        plan = Plan()
        plan_generic(fn, plan)
        finish_outs(fn, plan)
    return plan, render(fn, plan)


def finish_outs(fn: Fn, plan: Plan) -> None:
    """Choose the return type of a generic method."""
    if plan.result == "batch":
        return
    if len(plan.outs) == 1:
        plan.ret = plan.outs[0][1]
    else:
        plan.ret = camel(fn.short, upper=True) + "Result"
        plan.result = "record"


def render(fn: Fn, plan: Plan) -> str:
    """Return the PHP source of one method."""
    name = camel(fn.short)
    doc = fn.doc.replace("*/", "* /")
    lines = [f"    /**\n     * {doc}", "     *"]
    lines += [f"     * @param {d}" for d in plan.docs]
    refuse = "     * @throws MachdesignException when the library refuses an argument"
    lines += [f"     * @return {plan.ret}", refuse, "     */"]
    head = f"    public static function {name}({', '.join(plan.sig)}): {plan.ret}\n    {{"
    lines.extend((head, "        $detail = Native::detail();"))
    lines += [f"        {p}" for p in plan.pre]
    call = ", ".join([*plan.call, "FFI::addr($detail)"])
    status = f"        $status = Native::ffi()->rm_machdesign_{fn.short}({call});"
    lines.extend((status, "        Native::check($status, $detail);"))
    lines += [f"        {x}" for x in finish(plan)]
    lines.append("    }\n")
    return "\n".join(lines)


def finish(plan: Plan) -> list[str]:
    """Return the lines that build the result."""
    if plan.result == "uncertain":
        return ["return Native::uncertain($result);"]
    if plan.result == "propagated":
        return ["return new Propagated(Native::uncertain($result), Native::list($gradient, $n));"]
    if plan.result == "batch":
        return ["return Native::batch($out, $lenC, $badIndex[0], $badStatus[0]);"]
    if len(plan.outs) == 1:
        return [f"return {plan.outs[0][2]};"]
    args = ", ".join(f"{n}: {e}" for n, _, e in plan.outs)
    return [f"return new {plan.ret}({args});"]


def result_class(fn: Fn, plan: Plan) -> str:
    """Return the source of the result class of a function with several outputs."""
    props = ",\n".join(f"        public {t} ${n}" for n, t, _ in plan.outs)
    return (f"/** The results of `{fn.short}`. */\nfinal readonly class {plan.ret}\n{{\n"
            f"    public function __construct(\n{props},\n    ) {{\n    }}\n}}\n")


STATIC_RESULTS = """/** A number with its standard deviation (an input of `U` and `Propagate`). */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}

/** The kind of a warning. */
enum WarningKind: int
{
    case NearLimit = 1;
    case OutsideCalibration = 2;
}

/** A warning of a result: its kind and the name of the input. */
final readonly class Warning
{
    public function __construct(public WarningKind $kind, public string $input)
    {
    }
}

/** A result with a standard deviation and a note (null when there is none). */
final readonly class Uncertain
{
    public function __construct(public float $value, public float $stdDev, public ?Warning $warning)
    {
    }
}

/** An uncertain result and its gradient (the derivative for each argument). */
final readonly class Propagated
{
    /** @param list<float> $gradient */
    public function __construct(public Uncertain $result, public array $gradient)
    {
    }
}

/** The result of a batch call: one value for each element. */
final readonly class BatchResult
{
    /**
     * @param list<float> $values NaN for an element that the library refused
     * @param int|null $firstBadIndex the index of the first refused element, or null
     * @param ErrorKind|null $firstBadKind the kind of its error, or null
     */
    public function __construct(
        public array $values,
        public ?int $firstBadIndex,
        public ?ErrorKind $firstBadKind,
    ) {
    }
}

/** One fillet weld: end points in m and the leg in m. */
final readonly class Weld
{
    public function __construct(
        public float $x1,
        public float $y1,
        public float $x2,
        public float $y2,
        public float $leg,
    ) {
    }
}
"""


def table_row(fn: Fn, plan: Plan, extra: list[str]) -> str:
    """Return one line of the function table."""
    names = f"`{camel(fn.short)}`" + "".join(f", `{x}`" for x in extra)
    if plan.result == "batch":
        outs = "a list of values, the first refused element"
    else:
        units = [unit(r) for _, r in fn.params if r.startswith("out") and r != "out"]
        outs = ", ".join(f"{n} ({u})" for (n, _, _), u in zip(plan.outs, units, strict=True))
    return f"| {names} | {', '.join(plan.ins)} | {outs} |"


def build() -> dict[Path, str]:
    """Return the text of each generated file."""
    text, funcs = read_header()
    plain = {f.short: f for f in funcs}
    methods, classes, rows = [], [], []
    for fn in funcs:
        if fn.short.startswith("settings_"):
            continue
        plan, source = method(fn, plain)
        methods.append(source)
        if plan.result == "record":
            classes.append(result_class(fn, plan))
        if fn.short.endswith(("_u", "_propagate")) and fn.short.rsplit("_", 1)[0] in plain:
            continue
        forms = (fn.short + "_u", fn.short + "_propagate")
        extra = [camel(f.short) for f in funcs if f.short in forms]
        rows.append(table_row(fn, plan, extra))
    consts = "\n".join(
        f"    public const {n} = {v};" for n, v in defines(text) if n.startswith(NOT_KINDS[2:])
    )
    intro = "/** The functions of machine design: one static method for each C function. */\n"
    machdesign = (header_php("\nuse FFI;\n") + intro + "final class Machdesign\n{\n" + consts
                  + "\n\n" + "\n".join(methods).rstrip() + "\n}\n")
    results = header_php() + STATIC_RESULTS + "\n" + "\n".join(classes)
    return {
        SRC / "declarations.h": declarations(text),
        SRC / "Machdesign.php": machdesign,
        SRC / "Results.php": results,
        SRC / "ErrorKind.php": error_kind(defines(text)),
        PAGE: with_table(PAGE.read_text(encoding="utf-8"), rows),
    }


def with_table(page: str, rows: list[str]) -> str:
    """Return the page with the function table between the markers."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    table = "| Method | Inputs | Result |\n| --- | --- | --- |\n" + "\n".join(rows)
    return f"{head}{BEGIN}\n{table}\n{END}{tail}"


def main() -> None:
    """Write the files, or check them."""
    files = build()
    if "--check" in sys.argv[1:]:
        bad = [
            str(p.relative_to(ROOT)) for p, t in files.items()
            if not p.is_file() or p.read_text(encoding="utf-8") != t
        ]
        if bad:
            message = "gen_php: differs from the generator: " + ", ".join(bad)
            sys.exit(message)
        return
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")


main()
