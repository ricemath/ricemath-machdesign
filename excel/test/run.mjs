// Node tests of the Excel package (run on the compiled files of `tsc -p excel`).
// Usage: node excel/test/run.mjs <file.wasm> [rust_bits.tsv]
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as x from "../dist/index.js";
import { show } from "./probe.mjs";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const root = (p) => here("../../" + p);
const [wasmPath = root("wasm/js/machdesign.wasm"), bitsPath] = process.argv.slice(2);
let passed = 0;
const test = (name, body) => {
  try { body(); passed++; } catch (e) { console.error("FAIL " + name); throw e; }
};
const bits = (v) => new BigUint64Array(new Float64Array([v]).buffer)[0].toString(16).padStart(16, "0");
const fails = (body, code, name) => assert.throws(body, (e) => e instanceof x.ExcelError && e.code === code &&
  (name === undefined || e.message.includes(name)), `${code} ${name ?? ""}`);

await x.init(readFileSync(wasmPath));

// ---- Coverage: the C header is the list of functions ----
const header = readFileSync(root("capi/include/ricemath_machdesign.h"), "utf8");
const names = [...header.matchAll(/^int32_t rm_machdesign_(\w+)\(/gm)].map((m) => m[1]);
const plain = names.filter((n) => !n.startsWith("settings_") && !/_(u|propagate|batch|with)$/.test(n) &&
  n !== "paris_cycles_with_geometry");
const ids = new Set(x.functionIds());

test("the header lists functions", () => {
  assert.ok(names.length > 0, "no function in the header");
  assert.ok(plain.length > 0, "no plain call in the header");
});

test("each plain call of the header has an Excel function, each _u form has an _U function", () => {
  assert.ok(plain.length > 0);
  for (const n of plain) {
    assert.ok(ids.has(n.toUpperCase()), "missing Excel function " + n);
    assert.equal(ids.has(n.toUpperCase() + "_U"), names.includes(n + "_u"), "_U form of " + n);
  }
});

test("each `_with` call is the optional settings argument of its plain call", () => {
  for (const n of names.filter((m) => m.endsWith("_with") && m !== "paris_cycles_with_geometry")) {
    const spec = x.FUNCTIONS.find((f) => f.name === n.slice(0, -5));
    assert.ok(spec && spec.with, n);
    assert.ok(!ids.has(n.toUpperCase()), n + " has an own function");
  }
});

test("functions.json lists each function with a name in the namespace", () => {
  const json = JSON.parse(readFileSync(root("excel/generated/functions.json"), "utf8"));
  const listed = new Set(json.functions.map((f) => f.id));
  assert.deepEqual([...listed].sort(), [...ids].sort());
  for (const f of json.functions) assert.ok(f.description.length > 0 && f.result.dimensionality, f.id);
  const manifest = readFileSync(root("excel/generated/manifest.xml"), "utf8");
  assert.ok(manifest.includes(`DefaultValue="${x.NAMESPACE}"`));
});

// ---- Reference data (read in place) ----
test("reference rows of tests/data have the bits of the Rust call", () => {
  if (!bitsPath) return;
  const rust = new Map(readFileSync(bitsPath, "utf8").split("\n").filter(Boolean).map((l) => l.split("\t")));
  let rows = 0;
  for (const line of readFileSync(root("tests/data/stress.tsv"), "utf8").split("\n")) {
    const f = line.split("\t");
    if (!f[0].startsWith("von_mises_stress")) continue;
    assert.equal(bits(x.invoke("VON_MISES_STRESS", f[1].split(",").map(Number))), rust.get(f[0]), f[0]);
    rows++;
  }
  assert.ok(rows > 0 && rows === rust.size);
});

test("a range gives an array, a cell gives a number", () => {
  const T = [-20e6, 30e6, 25e6, -10e6, 15e6];
  const one = x.invoke("VON_MISES_STRESS", [80e6, ...T]);
  const many = x.invoke("VON_MISES_STRESS", [[[80e6], [1e6]], ...T.map((v) => [[v]])]);
  assert.equal(many.length, 2);
  assert.equal(many[0][0], one);
  assert.equal(x.invoke("VON_MISES_STRESS", [80e6, ...T.map((v) => [[v]])]), one);
  const row = x.invoke("VON_MISES_SAFETY_FACTOR", [80e6, ...T, 350e6]);
  assert.deepEqual(row, [[3.440312310280933, false]]);
  assert.deepEqual(x.invoke("VON_MISES_SAFETY_FACTOR", [0, 0, 0, 0, 0, 0, 350e6]), [[Infinity, true]]);
});

// Batch C calls use the existing worksheet range interface rather than separate ids.
test("all seven batch aliases replay generated oracle rows as ranges", () => {
  const groups = [
    ["mach_cbs", "bolt_torque", "BOLT_TORQUE"],
    ["fatigue", "endurance_limit_estimate", "ENDURANCE_LIMIT_ESTIMATE"],
    ["mach_drive", "gear_bending", "GEAR_TOOTH_BENDING_STRESS"],
    ["mach_cbs", "spring_rate", "HELICAL_SPRING_RATE"],
    ["mach_cbs", "spring_stress", "HELICAL_SPRING_STRESS"],
    ["stress", "octahedral_shear_stress", "OCTAHEDRAL_SHEAR_STRESS"],
    ["stress", "tresca_stress", "TRESCA_STRESS"],
  ];
  let maxRelativeError = 0;
  let replayed = 0;
  for (const [file, prefix, id] of groups) {
    const rows = readFileSync(root(`tests/data/${file}.tsv`), "utf8").split("\n")
      .map((line) => line.split("\t")).filter(([name]) => new RegExp(`^${prefix}\\d+$`).test(name));
    assert.ok(rows.length > 0, id);
    rows.push(...rows);
    const inputs = rows.map((r) => r[1].split(",").map(Number));
    const expected = rows.map((r) => Number(r[2]));
    const columns = inputs[0].map((_, j) => inputs.map((r) => [r[j]]));
    const result = x.invoke(id, columns);
    assert.equal(result.length, rows.length, id);
    for (let i = 0; i < rows.length; i++) {
      assert.equal(result[i].length, 1, id);
      const relativeError = Math.abs((result[i][0] - expected[i]) / expected[i]);
      maxRelativeError = Math.max(maxRelativeError, relativeError);
      replayed++;
      assert.ok(relativeError <= 1e-12, rows[i][0]);
      assert.equal(result[i][0], x.invoke(id, inputs[i]), rows[i][0]);
    }
    const rowArgs = inputs[0].map((v) => [[v, v]]);
    const scalar = x.invoke(id, inputs[0]);
    assert.deepEqual(x.invoke(id, rowArgs), [[scalar, scalar]], id);
    assert.deepEqual(x.invoke(id, [rowArgs[0], ...inputs[0].slice(1)]), [[scalar, scalar]], id);
    assert.deepEqual(x.invoke(id, [[], ...inputs[0].slice(1)]), [], id);
    fails(() => x.invoke(id, [[[NaN]], ...inputs[0].slice(1)]), "#NUM!");
  }
  console.log(`Excel batch replay: ${replayed} values; max relative error ${maxRelativeError}`);
});

// ---- One invalid input for each function ----
test("each function names the argument of a bad input", () => {
  let count = 0;
  for (const f of x.FUNCTIONS) {
    const p = f.inputs.find((i) => ["d", "a", "L", "w"].includes(i.kind));
    assert.ok(p, f.id + " has no input to test");
    const args = f.inputs.map((i) => (i === p ? "text" : i.kind === "s" ? undefined : i.kind === "d" ? 1 : i.kind === "i" ? 0 : 1));
    if (p.kind === "d") fails(() => x.invoke(f.id, args), "#VALUE!", p.name);
    else fails(() => x.invoke(f.id, args), "#VALUE!", p.name);
    if (p.kind === "d") {
      const nan = args.map((v, i) => (f.inputs[i] === p ? NaN : v));
      fails(() => x.invoke(f.id, nan), "#NUM!", p.name);
    }
    count++;
  }
  assert.equal(count, x.FUNCTIONS.length);
});

test("a number that the formula refuses gives #NUM! with the argument name", () => {
  fails(() => x.invoke("VON_MISES_SAFETY_FACTOR", [1, 1, 1, 1, 1, 1, -5]), "#NUM!", "sy");
  fails(() => x.invoke("NO_SUCH_FUNCTION", [1]), "#VALUE!");
  fails(() => x.invoke("BOLT_TORQUE", [1, 2]), "#VALUE!");
});

// ---- Uncertain numbers ----
test("_U gives value, std_dev and note; correlation and bad standard deviations", () => {
  const r = x.invoke("BOLT_TORQUE_U", [0.2, 0.01, 1e4, 0, 0, 100]);
  assert.equal(r.length, 1);
  assert.equal(r[0][0], 20);
  assert.ok(Math.abs(r[0][1] - 0.2) < 1e-12);
  assert.equal(r[0][2], "");
  const c = x.invoke("BOLT_TORQUE_U", [0.2, 0.01, 1e4, 0, 0, 100, [[1, 0, 0], [0, 1, 0], [0, 0, 1]]]);
  assert.deepEqual(c, r);
  fails(() => x.invoke("BOLT_TORQUE_U", [0.2, 0.01, 1e4, 0, 0, -1]), "#NUM!");
  fails(() => x.invoke("BOLT_TORQUE_U", [0.2, 0.01, 1e4, 0, 0, 100, [[1]]]), "#VALUE!", "correlation");
  fails(() => x.invoke("BOLT_TORQUE_U", [0.2, 0.01, 1e4, 0, 0, 100, [[2, 0, 0], [0, 1, 0], [0, 0, 1]]]), "#NUM!");
  fails(() => x.invoke("BOLT_TORQUE_U", [0.2, "x", 1e4, 0, 0, 100]), "#VALUE!", "d");
  for (const f of x.FUNCTIONS.filter((g) => g.u)) {
    const n = f.inputs.filter((i) => i.kind === "d").length;
    assert.throws(() => x.invoke(f.id + "_U", [...Array(n).fill(1), ...Array(n).fill(-1)]), x.ExcelError, f.id);
  }
});

// ---- Settings ----
const unescape = (t) => t.replaceAll("\\n", "\n").replaceAll("\\r", "\r").replaceAll("\\t", "\t");
const cases = readFileSync(root("spec/config_cases.tsv"), "utf8").split("\n")
  .filter((l) => l && !l.startsWith("#")).map((l) => l.split("\t")).filter((c) => c[0] !== "id");

test("spec/config_cases.tsv: all cases give the expected result", () => {
  assert.ok(cases.length > 0);
  for (const [id, form, raw, expect, checks = ""] of cases) {
    const text = unescape(raw);
    const apply = () => (form === "yaml" ? x.settingsFromYaml(text) : x.settingsFromEnvText(text));
    const [word, kind] = expect.split(" ");
    if (word === "error") {
      assert.throws(apply, (e) => e instanceof x.ExcelError && e.message.includes("Config" + kind), `${id}: ${kind}`);
      continue;
    }
    const s = apply();
    for (const chk of checks.split(";").filter(Boolean)) {
      const [key, vals] = chk.split("=");
      const [v, sd] = vals.split(" ").map(Number);
      assert.deepEqual(s.get(key), { value: v, stdDev: sd }, `${id}: ${key}`);
    }
  }
});

test("settings from variables, set default, write as YAML, describe", () => {
  const env = x.settingsFromEnv({ RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT: "3e8", PATH: "/usr/bin" });
  assert.equal(env.get("constants.speed_of_light").value, 3e8);
  const text = x.invoke("SETTINGS_FROM_YAML", ["machdesign:\n  endurance_limit.ratio: 0.4\n"]);
  assert.deepEqual(x.invoke("SETTINGS_GET", ["endurance_limit.ratio", text]), [[0.4, 0]]);
  assert.equal(x.invoke("ENDURANCE_LIMIT_ESTIMATE", [600e6]), 300e6);
  assert.equal(x.invoke("ENDURANCE_LIMIT_ESTIMATE", [600e6, text]), 240e6);
  const fingerprint = x.invoke("SETTINGS_SET_DEFAULT", [text]);
  assert.match(fingerprint, /^[0-9a-f]{16}$/);
  try {
    assert.equal(x.invoke("ENDURANCE_LIMIT_ESTIMATE", [600e6]), 240e6);
  } finally {
    assert.equal(x.invoke("SETTINGS_SET_DEFAULT", [""]), "");
  }
  assert.equal(x.invoke("ENDURANCE_LIMIT_ESTIMATE", [600e6]), 300e6);
  const yaml = x.invoke("SETTINGS_YAML", [text]);
  assert.deepEqual(x.invoke("SETTINGS_GET", ["endurance_limit.ratio", yaml]), [[0.4, 0]]);
  assert.equal(x.invoke("SETTINGS_YAML", []), x.invoke("SETTINGS_DEFAULT", []));
  const table = x.invoke("SETTINGS_DESCRIBE", [text]);
  assert.deepEqual(table[0], ["key", "value", "std_dev", "unit", "source", "origin"]);
  const row = table.find((r) => r[0] === "endurance_limit.ratio");
  assert.deepEqual([row[1], row[5]], [0.4, "config text"]);
  fails(() => x.invoke("SETTINGS_FROM_YAML", ["machdesign:\n  no.such: 1\n"]), "#VALUE!", "ConfigUnknownKey");
  fails(() => x.invoke("SETTINGS_GET", ["no.such.key", text]), "#VALUE!");
});

test("exported Settings methods replay config values and preserve a failed mutation", () => {
  for (const [id, form, raw, expect, checks = ""] of cases) {
    if (form !== "yaml" || !expect.startsWith("ok")) continue;
    const source = x.settingsFromYaml(unescape(raw));
    const target = x.settingsDefault();
    for (const check of checks.split(";").filter(Boolean)) {
      const [key] = check.split("=");
      const value = source.get(key);
      target.set(key, value.value, value.stdDev);
      assert.deepEqual(target.get(key), value, id);
    }
    target.validate();
    assert.equal(target.fingerprint(), x.settingsFromYaml(target.yaml()).fingerprint(), id);
    const before = target.yaml();
    assert.throws(() => target.setFraction("cone_half_angle", 1, 0));
    assert.equal(target.yaml(), before, id);
  }
  const registry = readFileSync(root("spec/settings.tsv"), "utf8").trim().split("\n").slice(1)
    .map((line) => line.split("\t"));
  const target = x.settingsDefault();
  for (const [key, kind, value] of registry) {
    if (kind === "set") assert.equal(target.setNamed(key, value), target);
  }
  const fraction = registry.find(([key]) => key === "bearing_exponent_ball");
  target.setFraction(fraction[0], Number(fraction[2]), 1);
  assert.equal(target.get(fraction[0]).value, Number(fraction[2]));
  target.validate();
});

test("setting metadata and count match the C wasm exports", () => {
  const native = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(wasmPath)), {}).exports;
  const count = native.rm_machdesign_settings_info_count();
  assert.equal(x.invoke("SETTINGS_INFO_COUNT", []), count);
  assert.ok(count > 0);
  const out = native.rm_wasm_alloc(44);
  const detail = native.rm_wasm_alloc(32);
  const decoder = new TextDecoder();
  try {
    for (let i = 0; i < count; i++) {
      assert.equal(native.rm_machdesign_settings_info(i, out, detail), 0);
      const view = new DataView(native.memory.buffer);
      const strings = [];
      for (let j = 0; j < 5; j++) {
        const pointer = view.getUint32(out + j * 8, true);
        const length = view.getUint32(out + j * 8 + 4, true);
        strings.push(decoder.decode(new Uint8Array(native.memory.buffer, pointer, length)));
      }
      const exact = view.getInt32(out + 40, true) !== 0;
      assert.deepEqual(x.invoke("SETTINGS_INFO", [i]), [[...strings.slice(0, 4), exact, strings[4]]]);
    }
  } finally {
    native.rm_wasm_free(detail, 32);
    native.rm_wasm_free(out, 44);
  }
  for (const index of [-1, count, NaN, Infinity, 0.5])
    fails(() => x.invoke("SETTINGS_INFO", [index]), "#NUM!", "index");
  fails(() => x.invoke("SETTINGS_INFO", ["text"]), "#VALUE!", "index");
  fails(() => x.invoke("SETTINGS_INFO", []), "#VALUE!", "index");
  assert.deepEqual(x.invoke("SETTINGS_INFO", [[[0]]]), x.invoke("SETTINGS_INFO", [0]));
});

// ---- User page ----
test("the example of excel/README.md gives the output of the page", () => {
  const page = readFileSync(root("excel/README.md"), "utf8");
  assert.ok(page.startsWith("<!-- user-page -->"));
  const block = /```excel\n([\s\S]*?)```/.exec(page)[1].split("\n").filter(Boolean);
  assert.ok(block.length >= 2 && block.length % 2 === 0);
  for (let i = 0; i < block.length; i += 2) {
    const m = /^=RICEMATH\.MACHDESIGN\.(\w+)\((.*)\)$/.exec(block[i]);
    assert.equal(show(x.invoke(m[1], JSON.parse(`[${m[2]}]`))), block[i + 1].slice(3), block[i]);
  }
  for (const f of x.FUNCTIONS) assert.ok(page.includes(`### ${f.id}`), f.id);
  assert.ok(!/registry|npm install|pip install/i.test(page));
});

test("package version of the page and the manifest is the version of Cargo.toml", () => {
  const version = /^version = "(.+)"$/m.exec(readFileSync(root("Cargo.toml"), "utf8"))[1];
  assert.ok(readFileSync(root("excel/generated/manifest.xml"), "utf8").includes(`<Version>${version}</Version>`));
  assert.equal(JSON.parse(readFileSync(root("excel/package.json"), "utf8")).version, version);
});

console.log(`machdesign excel: ${passed} tests passed`);
