"""Generate guide examples from the existing oracle rows, without new fixture values."""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def example(table: str, row: str, module: str, function: str, unit: str) -> str:
    """Return complete Rust and Python calls with an oracle result rounded for display."""
    rows = (ROOT / "tests/data" / table).read_text().splitlines()
    fields = next(line.split("\t") for line in rows if line.startswith(row + "\t"))
    args = [repr(float(v)) for v in fields[1].split(",")]
    rust_args = ", ".join(args)
    imports = f"use ricemath_machdesign::{module}::{function};"
    setup = ""
    if function == "von_mises_stress":
        imports = "use ricemath_machdesign::stress::{von_mises_stress, StressTensor3D};"
        components = ", ".join(
            f"{k}: {v}" for k, v in zip(("xx", "yy", "zz", "xy", "yz", "zx"), args, strict=True)
        )
        setup = f"    let stress = StressTensor3D {{ {components} }}; // Pa\n"
        rust_args = "&stress"
    call = f"    let result = {function}({rust_args}).map_err(|e| e.to_string())?;\n"
    if function == "modified_goodman":
        imports += "\nuse ricemath_machdesign::stress::SafetyFactor;"
        call += (
            "    let SafetyFactor::Finite(result) = result else {\n"
            '        return Err("no finite load".into());\n    };\n'
        )
    output = f"{float(fields[2]):.6f} {unit}".rstrip() + "\n"
    suffix = f" {unit}" if unit else ""
    rust = (
        f"{imports}\n\nfn main() -> Result<(), String> {{\n"
        f"{setup}{call}" + '    println!("{result:.6}' + suffix + '");\n    Ok(())\n}\n'
    )
    python = (
        f"from pyrmathmachdesign import {function}\n\n"
        f"result = {function}({', '.join(args)})\n"
        'print(f"{result:.6f}' + suffix + '")\n'
    )
    return (
        f"```rust\n{rust}```\n\n```text\n{output}```\n\n"
        f"```python\n{python}```\n\n```text\n{output}```\n"
    )


def main() -> None:
    """Replace only the generated example region in each guide."""
    cases = (
        (
            "check-combined-stress",
            "stress.tsv",
            "von_mises_stress0",
            "stress",
            "von_mises_stress",
            "Pa",
        ),
        (
            "check-fatigue-safety",
            "fatigue.tsv",
            "modified_goodman0",
            "fatigue",
            "modified_goodman",
            "",
        ),
        (
            "find-a-spring-rate",
            "mach_cbs.tsv",
            "spring_rate0",
            "spring",
            "helical_spring_rate",
            "N/m",
        ),
        ("find-a-bolt-torque", "mach_cbs.tsv", "bolt_torque0", "bolt", "bolt_torque", "N m"),
    )
    for slug, *case in cases:
        path = ROOT / "docs/guide" / f"{slug}.md"
        before, rest = path.read_text().split("<!-- examples -->\n")
        _, after = rest.split("<!-- /examples -->")
        path.write_text(
            before + "<!-- examples -->\n" + example(*case) + "<!-- /examples -->" + after
        )


if __name__ == "__main__":
    main()
