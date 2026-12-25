// Replays spec/config_cases.tsv and the von Mises rows of tests/data/stress.tsv on the wasm file.
// Usage: node tools/wasm_replay.mjs <file.wasm> <rust_bits.tsv>
// The bits file is written by `cargo run --example rust_bits -p ricemath-machdesign-wasm`.
import { readFileSync } from "node:fs";

const [wasmPath, bitsPath] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const x = instance.exports;
const enc = new TextEncoder();
const dec = new TextDecoder();
let failures = 0;
const fail = (m) => { failures++; console.error("FAIL " + m); };
const mem = () => new DataView(x.memory.buffer);

function put(bytes) {
  const p = x.rm_wasm_alloc(bytes.length);
  if (p === 0) throw new Error("alloc");
  new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
  return p;
}
const KINDS = { UnknownKey: 30, UnknownSet: 31, BadNumber: 32, OutOfRange: 33, NegativeStdDev: 34,
  BadSyntax: 35, TooDeep: 36, DuplicateKey: 37, DuplicateSection: 38, NotSupported: 39 };

// Memory: a wrong length is an error, not a trap.
{
  const p = x.rm_wasm_alloc(40);
  if (x.rm_wasm_free(p, 41) !== 4) fail("free with a wrong length");
  if (x.rm_wasm_free(p, 40) !== 0) fail("free");
  if (x.rm_wasm_free(p, 40) !== 4) fail("second free");
  if (x.rm_wasm_free(0, 0) !== 1) fail("free of null");
  if (x.rm_wasm_free(0x7fff_fff0, 8) !== 4) fail("free outside the memory");
}

const size = x.rm_machdesign_settings_size();
const block = x.rm_wasm_alloc(size);
const detail = x.rm_wasm_alloc(32);
const applied = x.rm_wasm_alloc(16);
const measured = x.rm_wasm_alloc(16);

const cases = readFileSync("spec/config_cases.tsv", "utf8").split("\n")
  .filter((l) => l && !l.startsWith("#")).map((l) => l.split("\t")).filter((c) => c[0] !== "id");
for (const c of cases) {
  const [id, form, rawText, expect, checks = ""] = c;
  const text = enc.encode(rawText.replaceAll("\\n", "\n").replaceAll("\\r", "\r").replaceAll("\\t", "\t"));
  if (x.rm_machdesign_settings_default(block, detail) !== 0) fail(id + " default");
  const tp = put(text);
  const fn = form === "yaml" ? x.rm_machdesign_settings_apply_yaml : x.rm_machdesign_settings_apply_env_text;
  const status = fn(block, tp, text.length, applied, detail);
  const w = expect.split(" ");
  if (w[0] === "ok") {
    if (status !== 0) fail(`${id}: status ${status}`);
    else if (mem().getUint32(applied, true) !== Number(w[1])) fail(`${id}: applied`);
  } else {
    const d = mem();
    if (status !== KINDS[w[1]] || d.getInt32(detail, true) !== status) fail(`${id}: kind ${status}`);
    if (d.getUint32(detail + 20, true) !== Number(w[2])) fail(`${id}: line`);
    const s = d.getUint32(detail + 24, true), e = d.getUint32(detail + 28, true);
    if (!(s < e && e <= text.length)) fail(`${id}: range ${s}..${e}`);
  }
  for (const chk of checks.split(";").filter(Boolean)) {
    const [key, vals] = chk.split("=");
    const [v, sd] = vals.split(" ").map(Number);
    const kb = enc.encode(key), kp = put(kb);
    const st = x.rm_machdesign_settings_get(block, kp, kb.length, measured, detail);
    const d = mem();
    if (st !== 0 || d.getFloat64(measured, true) !== v || d.getFloat64(measured + 8, true) !== sd) fail(`${id}: ${key}`);
    x.rm_wasm_free(kp, kb.length);
  }
  x.rm_wasm_free(tp, text.length);
}

// Written text: the default settings come back as text and apply to the same block.
{
  x.rm_machdesign_settings_default(block, detail);
  const need = x.rm_wasm_alloc(16);
  x.rm_machdesign_settings_yaml(block, 0, 0, need, detail);
  const n = mem().getUint32(need, true);
  const buf = x.rm_wasm_alloc(n);
  if (x.rm_machdesign_settings_yaml(block, buf, n, need, detail) !== 0) fail("yaml out");
  const out = dec.decode(new Uint8Array(x.memory.buffer, buf, n));
  if (!out.includes("machdesign")) fail("yaml out text");
  if (x.rm_machdesign_settings_apply_yaml(block, buf, n, applied, detail) !== 0) fail("yaml round trip");
}

// Reference rows: von Mises bits equal the bits of the Rust call.
const rust = new Map(readFileSync(bitsPath, "utf8").split("\n").filter(Boolean).map((l) => l.split("\t")));
const out = x.rm_wasm_alloc(8);
let rows = 0;
for (const line of readFileSync("tests/data/stress.tsv", "utf8").split("\n")) {
  const f = line.split("\t");
  if (!f[0].startsWith("von_mises_stress")) continue;
  const v = f[1].split(",").map(Number);
  const st = x.rm_machdesign_von_mises_stress(...v, out, detail);
  const got = mem().getBigUint64(out, true).toString(16).padStart(16, "0");
  if (st !== 0 || got !== rust.get(f[0])) fail(`${f[0]}: bits ${got} vs ${rust.get(f[0])}`);
  const value = mem().getFloat64(out, true);
  if (Math.abs(value - Number(f[2])) > 1e-9 * Math.abs(Number(f[2]))) fail(`${f[0]}: reference value`);
  rows++;
}
if (rows === 0 || rust.size !== rows) fail("no reference rows");
console.log(`wasm replay: ${cases.length} config cases, ${rows} reference rows, ${failures} failures`);
process.exit(failures ? 1 : 0);
