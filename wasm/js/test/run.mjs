// Node tests of the package. Usage: node run.mjs <file.wasm> [rust_bits.tsv]
// The bits file is written by `cargo run --example rust_bits -p ricemath-machdesign-wasm`.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import * as md from "../index.js";
import { memoryBytes } from "../runtime.js";

const [wasmPath, bitsPath] = process.argv.slice(2);
const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const wasm = readFileSync(wasmPath);
let passed = 0;
const test = (name, body) => {
  try { body(); passed++; } catch (e) { console.error("FAIL " + name); throw e; }
};
const bits = (x) => new BigUint64Array(new Float64Array([x]).buffer)[0].toString(16).padStart(16, "0");

assert.throws(() => md.vonMisesStress(1, 2, 3, 4, 5, 6), /init/);
await md.init(wasm);
const T = [80e6, -20e6, 30e6, 25e6, -10e6, 15e6];

const { instance: rawSettings } = await WebAssembly.instantiate(wasm, {});
test("raw settings metadata exports replay spec/settings.tsv", () => {
  const x = rawSettings.exports;
  const rows = readFileSync(here("../../../spec/settings.tsv"), "utf8").trim().split("\n")
    .slice(1).filter((line) => line && !line.startsWith("#")).map((line) => line.split("\t"));
  assert.ok(rows.length > 0);
  assert.equal(x.rm_machdesign_settings_info_count(), rows.length);
  const info = x.rm_wasm_alloc(44), detail = x.rm_wasm_alloc(32);
  try {
    for (const [index, row] of rows.entries()) {
      assert.equal(x.rm_machdesign_settings_info(index, info, detail), 0);
      const view = new DataView(x.memory.buffer);
      const texts = [0, 8, 16, 24, 32].map((offset) => new TextDecoder().decode(
        new Uint8Array(x.memory.buffer, view.getUint32(info + offset, true),
          view.getUint32(info + offset + 4, true))));
      assert.deepEqual(texts, [row[0], ["-", "1"].includes(row[4]) ? "" : row[4], row[7], row[8] === "-" ? "" : row[8], row[9]]);
      assert.equal(view.getInt32(info + 40, true), Number(row[3] === "0"));
    }
    const before = new Uint8Array(x.memory.buffer, info, 44).slice();
    assert.notEqual(x.rm_machdesign_settings_info(rows.length, info, detail), 0);
    assert.deepEqual(new Uint8Array(x.memory.buffer, info, 44), before);
  } finally {
    assert.equal(x.rm_wasm_free(info, 44), 0);
    assert.equal(x.rm_wasm_free(detail, 32), 0);
  }
});

test("reference rows have the bits of the Rust call", () => {
  if (!bitsPath) return;
  const rust = new Map(readFileSync(bitsPath, "utf8").split("\n").filter(Boolean).map((l) => l.split("\t")));
  let rows = 0;
  for (const line of readFileSync(here("../../../tests/data/stress.tsv"), "utf8").split("\n")) {
    const f = line.split("\t");
    if (!f[0].startsWith("von_mises_stress")) continue;
    assert.equal(bits(md.vonMisesStress(...f[1].split(",").map(Number))), rust.get(f[0]), f[0]);
    rows++;
  }
  assert.ok(rows > 0 && rows === rust.size);
});

test("named and positional arguments give the same result", () => {
  const named = { sigmaXx: T[0], sigmaYy: T[1], sigmaZz: T[2], sigmaXy: T[3], sigmaYz: T[4], sigmaZx: T[5] };
  assert.equal(md.vonMisesStress(named), md.vonMisesStress(...T));
  // The C names are also accepted.
  assert.equal(md.vonMisesStress({ ...named, sigmaXx: undefined, sigma_xx_pa: T[0] }), md.vonMisesStress(...T));
  assert.deepEqual(md.vonMisesSafetyFactor(...T, 350e6), { safetyFactor: 3.440312310280933, noLoad: false });
  assert.deepEqual(md.vonMisesSafetyFactor(0, 0, 0, 0, 0, 0, 350e6), { safetyFactor: Infinity, noLoad: true });
});

test("a {value, stdDev} argument gives an uncertain result", () => {
  const m = (x) => ({ value: x, stdDev: 0.01 * Math.abs(x) });
  const r = md.vonMisesSafetyFactor(m(T[0]), m(T[1]), m(T[2]), m(T[3]), m(T[4]), m(T[5]), 350e6);
  assert.ok(Math.abs(r.value - 3.44) < 0.01 && r.stdDev > 0 && r.warning === null);
  const exact = md.vonMisesStress({ value: T[0], stdDev: 0 }, T[1], T[2], T[3], T[4], T[5]);
  assert.equal(exact.value, md.vonMisesStress(...T));
  assert.equal(exact.stdDev, 0);
  const p = md.boltTorque({ k: 0.2, d: 0.01, force: { value: 1e4, stdDev: 100 } }, { correlation: [[1, 0, 0], [0, 1, 0], [0, 0, 1]] });
  assert.deepEqual(p.gradient.length, 3);
  assert.ok(Math.abs(p.stdDev - 0.2) < 1e-9);
  assert.throws(() => md.boltTorque({ k: 0.2, d: 0.01, force: 1 }, { correlation: [1] }), (e) => e.argument === "correlation");
  assert.throws(() => md.helicalSpringSolidLength({ value: 1, stdDev: 0 }, 1, 1), (e) => e.kind === "BadArgument");
});

test("an error has kind, argument and reason, and is a MachDesignError", () => {
  assert.throws(() => md.vonMisesStress(NaN, 0, 0, 0, 0, 0), (e) =>
    e instanceof md.MachDesignError && e.kind === "NotFinite" && e.argument === "xx" && e.code === 11);
  assert.throws(() => md.boltTorque(0.2, 0.01, -1), (e) => e.kind === "OutOfRange" && e.argument === "force");
  assert.throws(() => md.vonMisesStress({ sigmaXx: 1, nope: 2 }), (e) => e.kind === "BadArgument" && e.argument === "nope");
  assert.throws(() => md.vonMisesStress(1, 2), (e) => e.kind === "BadArgument");
  assert.throws(() => md.vonMisesStress("1", 2, 3, 4, 5, 6), (e) => e.argument === "sigmaXx");
});

test("memory goes back after each call and after each error", () => {
  const s = new md.Settings();
  const long = "x".repeat(60000);
  const list = (x) => new Array(5000).fill(x);
  const round = () => {
    assert.throws(() => s.get(long));
    assert.throws(() => md.boltTorque(0.2, 0.01, -1));
    md.boltTorque(0.2, 0.01, 1);
    s.yaml();
    md.boltTorqueBatch({ k: list(0.2), d: list(0.01), force: list(1) });
  };
  round(); // the first round grows the memory to the size of the largest call
  const before = memoryBytes();
  for (let i = 0; i < 300; i++) round();
  assert.equal(memoryBytes(), before);
});

test("optional numbers, lists, enum names, layers, welds and batches", () => {
  const r = md.marinEnduranceLimit({ sePrime: 3e8, surface: 0.8, load: 1 });
  assert.deepEqual(r, { se: 240000000, used: ["surface", "load"] });
  const h = md.hertzSphereContact(100, 200e9, 0.3, 0.02, 200e9, 0.3, null);
  assert.ok(h.a > 0 && h.pMax > 0 && h.approach > 0);
  assert.equal(md.helicalSpringSolidLength("squared", 0.002, 10), md.helicalSpringSolidLength(2, 0.002, 10));
  assert.throws(() => md.helicalSpringSolidLength("round", 0.002, 10), (e) => e.argument === "endType");
  assert.equal(md.clampedMemberStiffness(0.01, 0.015, [[0.01, 2e11]]),
    md.clampedMemberStiffness(0.01, 0.015, [{ thickness: 0.01, modulus: 2e11 }]));
  const w = md.filletWeldGroupStress([{ x1: 0, y1: 0, x2: 0.1, y2: 0, leg: 0.005 }], 0, 1000, 0, 0, 0, 0);
  assert.equal(w.weld, 0);
  const b = md.boltTorqueBatch({ k: [0.2, 0.2], d: [0.01, -1], force: [1e3, 1e3] });
  assert.equal(b.values[0], md.boltTorque(0.2, 0.01, 1e3));
  assert.ok(Number.isNaN(b.values[1]));
  assert.deepEqual(b.firstBad, { index: 1, kind: "OutOfRange" });
  assert.equal(md.boltTorqueBatch({ k: [], d: [], force: [] }).firstBad, null);
  assert.throws(() => md.boltTorqueBatch({ k: [1], d: [1, 2], force: [1] }), (e) => e.kind === "LengthMismatch");
  const s = new md.Settings();
  assert.equal(md.enduranceLimitEstimateBatch(s, [6e8]).values[0], md.enduranceLimitEstimateWith(s, 6e8));
});

test("Settings: get, set, setNamed, fromYaml, fromEnvText, yaml, fingerprint", () => {
  const s = new md.Settings();
  const g0 = s.get("constants.gravitational_constant");
  assert.deepEqual(g0, { value: 6.6743e-11, stdDev: 1.5e-15 });
  const before = s.fingerprint();
  assert.equal(s.set("constants.gravitational_constant", 6.7e-11, 1e-14), s);
  assert.deepEqual(s.get("constants.gravitational_constant"), { value: 6.7e-11, stdDev: 1e-14 });
  assert.notEqual(s.fingerprint(), before);
  s.setNamed("constants", "codata2022");
  assert.deepEqual(s.get("constants.gravitational_constant"), g0);
  assert.equal(s.fingerprint(), before);
  assert.throws(() => s.get("nope"), (e) => e instanceof md.ConfigError && e.kind === "ConfigUnknownKey");
  const back = md.Settings.fromYaml(new md.Settings().set("constants.gravitational_constant", 6.7e-11).yaml());
  assert.equal(back.get("constants.gravitational_constant").value, 6.7e-11);
  const env = md.Settings.fromEnvText("RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT=3e8\n");
  assert.equal(env.get("constants.speed_of_light").value, 3e8);
  const e2 = new md.Settings();
  assert.equal(e2.applyEnv({ PATH: "/bin", UNRELATED: undefined, RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT: "3e8" }), 1);
  assert.equal(e2.get("constants.speed_of_light").value, 3e8);
  assert.equal(typeof s.fingerprint(), "bigint");
  s.validate();
});

test("config cases of spec/config_cases.tsv", () => {
  const rows = readFileSync(here("../../../spec/config_cases.tsv"), "utf8").split("\n")
    .filter((l) => l && !l.startsWith("#")).map((l) => l.split("\t")).filter((c) => c[0] !== "id");
  for (const [id, form, raw, expect, checks = ""] of rows) {
    const src = raw.replaceAll("\\n", "\n").replaceAll("\\r", "\r").replaceAll("\\t", "\t");
    const make = () => (form === "yaml" ? md.Settings.fromYaml(src) : md.Settings.fromEnvText(src));
    const w = expect.split(" ");
    if (w[0] === "ok") {
      const s = make();
      for (const chk of checks.split(";").filter(Boolean)) {
        const [key, vals] = chk.split("=");
        const [v, sd] = vals.split(" ").map(Number);
        assert.deepEqual(s.get(key), { value: v, stdDev: sd }, `${id}: ${key}`);
      }
    } else {
      assert.throws(make, (e) => e instanceof md.ConfigError && e.kind === "Config" + w[1] && e.line === Number(w[2])
        && e.start < e.end, id);
    }
  }
});

test("the example of the user page runs and prints its output", () => {
  const page = readFileSync(here("../README.md"), "utf8");
  assert.ok(page.includes("<!-- user-page -->"));
  const blocks = [...page.matchAll(/```(\w+)\n([\s\S]*?)```/g)];
  const code = blocks.find((b) => b[1] === "js" && b[2].includes("// example"))[2];
  const expected = blocks.find((b) => b[1] === "text")[2];
  const dir = mkdtempSync(join(tmpdir(), "machdesign-example-"));
  const file = join(dir, "example.mjs");
  writeFileSync(file, code
    .replace('"@ricemath/machdesign"', JSON.stringify(pathToFileURL(here("../index.js")).href))
    .replace('new URL("./machdesign.wasm", import.meta.url)', JSON.stringify(wasmPath)));
  assert.equal(execFileSync("node", [file], { encoding: "utf8" }), expected);
});

test("package.json has the name, the version of Cargo.toml and both licences", () => {
  const pkg = JSON.parse(readFileSync(here("../package.json"), "utf8"));
  const version = /^version = "(.+)"$/m.exec(readFileSync(here("../../../Cargo.toml"), "utf8"))[1];
  assert.equal(pkg.name, "@ricemath/machdesign");
  assert.equal(pkg.version, version);
  assert.equal(pkg.license, "MIT OR Apache-2.0");
  for (const f of pkg.files.filter((x) => x !== "machdesign.wasm")) readFileSync(here("../" + f));
});

console.log(`machdesign js: ${passed} tests passed`);
