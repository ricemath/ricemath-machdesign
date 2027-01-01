"""Write the generated files of excel/ from capi/include/ricemath_machdesign.h, in the way of gen_js.py.

Usage: gen_excel.py [--check]   (--check fails when a committed file differs)
Files: excel/src/functions.generated.ts (the function table),
excel/src/settings.generated.ts (the setting metadata), excel/generated/functions.json,
excel/generated/manifest.xml and excel/README.md (the user page). The header is the only list of
functions: a header with no function stops the run. The settings functions are fixed (SETTINGS).
"""
import csv
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_machdesign.h"
FUNCTIONS_MD = ROOT / "docs" / "pages" / "functions.md"
OUT_TS = ROOT / "excel" / "src" / "functions.generated.ts"
OUT_JSON = ROOT / "excel" / "generated" / "functions.json"
OUT_MANIFEST = ROOT / "excel" / "generated" / "manifest.xml"
OUT_README = ROOT / "excel" / "README.md"
NAMESPACE = "RICEMATH.MACHDESIGN"

sys.path.insert(0, str(ROOT / "tools"))
import gen_js

# The settings functions of Excel: id, description, parameters (name, description, optional), result shape.
SETTINGS = [
    ("SETTINGS_INFO", "Metadata of a setting: key, unit, citation, locator, exact and text.",
     [("index", "Zero-based index of the setting.", False)], "matrix"),
    ("SETTINGS_INFO_COUNT", "Number of setting metadata records.", [], "scalar"),
    ("SETTINGS_DEFAULT", "The default settings as config text.", [], "scalar"),
    ("SETTINGS_FROM_YAML", "Apply the text of a .yml file (section machdesign) to the settings; gives config text.",
     [("text", "The text of the file.", False)], "scalar"),
    ("SETTINGS_FROM_ENV", "Apply the lines NAME=value of an .env file or of RICEMATH_MACHDESIGN_* variables; gives config text.",
     [("text", "The text of the lines.", False)], "scalar"),
    ("SETTINGS_SET_DEFAULT", "Use this config text as the default settings of all calls; gives its fingerprint.",
     [("text", "Config text; empty gives back the library defaults.", False)], "scalar"),
    ("SETTINGS_YAML", "Write settings as config text (a check and a normal form).",
     [("settings", "Config text; the default settings when empty.", True)], "scalar"),
    ("SETTINGS_GET", "A value and its standard deviation.",
     [("key", "A key such as constants.gravitational_constant.", False), ("settings", "Config text.", True)], "matrix"),
    ("SETTINGS_DESCRIBE", "A table with key, value, standard deviation, source and origin of each setting.",
     [("settings", "Config text; the default settings when empty.", True)], "matrix"),
]


def doc_comments():
    """The header comment before each call."""
    text = HEADER.read_text()
    found = {}
    for m in re.finditer(r"/\*\s*(.*?)\s*\*/\s*\nint32_t rm_machdesign_(\w+)\(", text, re.DOTALL):
        found[m.group(2)] = " ".join(m.group(1).split())
    return found


def doc_bullets():
    """The line of docs/pages/functions.md that starts with each function name."""
    found = {}
    for line in FUNCTIONS_MD.read_text().splitlines():
        m = re.match(r"- `(\w+)(?:\(.*?\))?`(?:, `\w+`)*:? ?(.*)$", line)
        if m:
            found[m.group(1)] = line[2:]
    return found


def unit_of(cname):
    m = gen_js.UNITS.search(cname)
    return m.group(1) if m else "-"


def build_rows():
    rows = []
    comments = doc_comments()
    for name, ins, outs, flags in gen_js.build():
        if "B" in flags:
            continue
        inputs = [{"kind": k, "name": gen_js.strip(c), "c": c, "key": gen_js.key(k, c), "unit": unit_of(c)}
                  for k, c in ins]
        outputs = [{"kind": k, "key": gen_js.camel(gen_js.strip(c)), "unit": unit_of(c)} for k, c in outs]
        rows.append({"id": name.upper(), "name": name, "js": gen_js.camel(name), "u": "u" in flags,
                     "inputs": inputs, "outputs": outputs,
                     "doc": comments.get(name, "").replace(" (plain call)", "")})
    if not rows:
        sys.exit("gen_excel: no function found in the header")
    # `name_with` (settings first) becomes the optional last argument `settings` of `name`.
    withs = {r["name"]: r for r in rows if r["name"].endswith("_with")}
    rows = [r for r in rows if r["name"] not in withs]
    for r in rows:
        w = withs.get(r["name"] + "_with")
        if w:
            r["with"] = w["js"]
            r["inputs"] = r["inputs"] + [i for i in w["inputs"] if i["kind"] == "s"]
    orphans = [n for n, w in withs.items() if n[:-5] not in {r["name"] for r in rows}]
    if orphans:
        sys.exit("gen_excel: no plain call for " + ", ".join(orphans))
    return rows


def build_metadata() -> str:
    """Generate the C setting metadata from the registry checked by tests/settings_data.rs."""
    with (ROOT / "spec" / "settings.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    records = [
        [r["key"], "" if r["unit"] == "-" else r["unit"], r["citation"],
         "" if r["locator"] == "-" else r["locator"],
         r["kind"] == "numeric" and r["sd"] == "0", r["text"]]
        for r in rows
    ]
    return ("// Generated by tools/gen_excel.py from spec/settings.tsv. Do not edit.\n"
            "export const SETTING_METADATA: readonly (readonly (string | boolean)[])[] = "
            + json.dumps(records, indent=2) + ";\n")


def build_ts(rows):
    o = ["// Generated by tools/gen_excel.py from capi/include/ricemath_machdesign.h. Do not edit.",
         'import type { FunctionSpec } from "./spec.js";',
         "export const FUNCTIONS: readonly FunctionSpec[] = ["]
    for r in rows:
        o.append("  " + json.dumps({k: r[k] for k in ("id", "name", "js", "with", "u", "inputs", "outputs") if k in r},
                                    separators=(", ", ": ")) + ",")
    o.append("];")
    return "\n".join(o) + "\n"


def param(name, kind, optional, text):
    dim = "scalar" if kind in ("t", "s") else "matrix"
    p = {"name": name, "description": text, "dimensionality": dim}
    if optional:
        p["optional"] = True
    return p


def build_json(rows):
    fns = []
    for r in rows:
        params = []
        for p in r["inputs"]:
            text = f"{p['name']} ({p['unit']})" if p["unit"] != "-" else p["name"]
            params.append(param(p["name"], p["kind"], p["kind"] in ("o", "s"), text))
        multi = len(r["outputs"]) != 1
        fns.append({"id": r["id"], "name": r["id"], "description": r["doc"], "parameters": params,
                    "result": {"dimensionality": "matrix" if multi else "scalar"}})
        if r["u"]:
            nums = [p for p in r["inputs"] if p["kind"] == "d"]
            sds = [param(p["name"] + "_sd", "d", False, f"standard deviation of {p['name']}") for p in nums]
            fns.append({"id": r["id"] + "_U", "name": r["id"] + "_U",
                        "description": r["doc"] + " Gives value, std_dev and note.",
                        "parameters": [param(p["name"], "d", False, p["name"]) for p in nums] + sds
                        + [param("correlation", "a", True, "square matrix of correlations")],
                        "result": {"dimensionality": "matrix"}})
    for sid, text, params, dim in SETTINGS:
        fns.append({"id": sid, "name": sid, "description": text,
                    "parameters": [param(n, "t", opt, d) for n, d, opt in params],
                    "result": {"dimensionality": dim}})
    return json.dumps({"allowCustomDataForDataTypeAny": True, "functions": fns}, indent=2) + "\n"


MANIFEST = """<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by tools/gen_excel.py. Do not edit. -->
<OfficeApp xmlns="http://schemas.microsoft.com/office/appforoffice/1.1"
           xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
           xmlns:bt="http://schemas.microsoft.com/office/officeappbasictypes/1.0"
           xmlns:ov="http://schemas.microsoft.com/office/taskpaneappversionoverrides"
           xsi:type="TaskPaneApp">
  <Id>6f1d2f0e-8a4e-4c0b-9d1e-52a1c0de5a11</Id>
  <Version>{version}</Version>
  <ProviderName>ricemath</ProviderName>
  <DefaultLocale>en-US</DefaultLocale>
  <DisplayName DefaultValue="RICEMATH machdesign"/>
  <Description DefaultValue="Machine design functions in the namespace {namespace}."/>
  <Hosts><Host Name="Workbook"/></Hosts>
  <DefaultSettings><SourceLocation DefaultValue="https://localhost:3000/taskpane.html"/></DefaultSettings>
  <Permissions>ReadWriteDocument</Permissions>
  <VersionOverrides xmlns="http://schemas.microsoft.com/office/taskpaneappversionoverrides" xsi:type="VersionOverridesV1_0">
    <Hosts>
      <Host xsi:type="Workbook">
        <AllFormFactors>
          <ExtensionPoint xsi:type="CustomFunctions">
            <Script><SourceLocation resid="Functions.Script.Url"/></Script>
            <Page><SourceLocation resid="Functions.Page.Url"/></Page>
            <Metadata><SourceLocation resid="Functions.Metadata.Url"/></Metadata>
            <Namespace resid="Functions.Namespace"/>
          </ExtensionPoint>
        </AllFormFactors>
      </Host>
    </Hosts>
    <Resources>
      <bt:Urls>
        <bt:Url id="Functions.Script.Url" DefaultValue="https://localhost:3000/functions.js"/>
        <bt:Url id="Functions.Page.Url" DefaultValue="https://localhost:3000/taskpane.html"/>
        <bt:Url id="Functions.Metadata.Url" DefaultValue="https://localhost:3000/functions.json"/>
      </bt:Urls>
      <bt:ShortStrings>
        <bt:String id="Functions.Namespace" DefaultValue="{namespace}"/>
      </bt:ShortStrings>
    </Resources>
  </VersionOverrides>
</OfficeApp>
"""


def version():
    found = re.search(r'^version = "(.+)"$', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    if found is None:
        sys.exit("gen_excel: no version in Cargo.toml")
    return found.group(1)


def build_manifest():
    return MANIFEST.format(version=version(), namespace=NAMESPACE)


def build_readme(rows):
    bullets = doc_bullets()
    head = (ROOT / "tools" / "excel_readme" / "head.md").read_text()
    tail = (ROOT / "tools" / "excel_readme" / "tail.md").read_text()
    head += ("\n### Setting metadata and TypeScript methods\n\n"
             "`SETTINGS_INFO_COUNT()` counts the C setting records. "
             "`SETTINGS_INFO(index)` returns one row: "
             "key, unit, citation, locator, exact, text. The index starts at zero. "
             "These records describe top-level fields; `SETTINGS_DESCRIBE` expands their coefficients.\n\n"
             "The exported TypeScript `Settings` class provides `set(key, value, stdDev)`, "
             "`setFraction(key, numerator, denominator)`, `setNamed(key, setKey)`, `fingerprint()` "
             "and `validate()`. Setters change that object and return it. Call `yaml()` to pass its "
             "config text to a worksheet function. The fingerprint is a bigint; validation throws "
             "on invalid settings. These methods do not change the worksheet default.\n\n"
             "`SETTINGS_FROM_YAML(text)` applies YAML to the library defaults. "
             "It does not patch an existing settings object. "
             "A worksheet cannot provide the C function pointer required by "
             "`paris_cycles_with_geometry`.\n")
    o = [head.rstrip("\n"), "", "## Functions", "",
         "Each function name starts with `RICEMATH.MACHDESIGN.`. A name with the ending `_U` is the form with",
         "standard deviations. Units are SI; the unit of an input is the last word of its name in the list.", ""]
    for r in rows:
        ins = ", ".join(p["name"] + (f" [{p['unit']}]" if p["unit"] != "-" else "") + ("?" if p["kind"] in ("o", "s") else "")
                        for p in r["inputs"])
        outs = ", ".join(p["key"] + (f" [{p['unit']}]" if p["unit"] != "-" else "") for p in r["outputs"])
        o.append(f"### {r['id']}")
        o.append("")
        o.append(r["doc"])
        if r["name"] in bullets:
            o.append("")
            o.append("Notes: " + bullets[r["name"]])
        o.append("")
        o.append(f"- Inputs: {ins or 'none'}")
        o.append(f"- Result: {outs or 'none'}" + ("; a range gives an array" if len(r["outputs"]) == 1 else "; one row"))
        if r["u"]:
            o.append(f"- `{r['id']}_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.")
        o.append("")
    o.append(tail.lstrip("\n"))
    return "\n".join(o)


def main():
    rows = build_rows()
    files = {
        ROOT / "excel/src/settings.generated.ts": build_metadata(),
        OUT_TS: build_ts(rows), OUT_JSON: build_json(rows),
        OUT_MANIFEST: build_manifest(), OUT_README: build_readme(rows),
    }
    check = "--check" in sys.argv
    bad = False
    for path, text in files.items():
        if check:
            if not path.exists() or path.read_text() != text:
                print(f"gen_excel: {path.relative_to(ROOT)} differs from the generator output", file=sys.stderr)
                bad = True
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
