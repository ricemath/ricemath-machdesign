// @ricemath/machdesign: machine design functions for JavaScript and TypeScript.
// Load the adjacent wasm file by default, or accept caller-provided bytes.
// Each call copies its arguments into the module memory and gives the memory back, also after an error.
import { CALLS, ENUMS } from "./calls.js";

let X = null;
const enc = new TextEncoder();
const dec = new TextDecoder();
const KINDS = {
  1: "NullPointer", 2: "Internal", 3: "BadUtf8", 4: "BadArgument", 5: "LengthMismatch",
  10: "OutOfRange", 11: "NotFinite", 12: "BadSetting", 20: "BadStdDev", 21: "BadCorrelation",
  22: "Unavailable", 30: "ConfigUnknownKey", 31: "ConfigUnknownSet", 32: "ConfigBadNumber",
  33: "ConfigOutOfRange", 34: "ConfigNegativeStdDev", 35: "ConfigBadSyntax", 36: "ConfigTooDeep",
  37: "ConfigDuplicateKey", 38: "ConfigDuplicateSection", 39: "ConfigNotSupported", 99: "UnknownError",
};
const WARNINGS = { 1: "NearLimit", 2: "OutsideCalibration" };
const UNITS = /_(n_per_m|kg_per_m3|n_m|sqrt_pa|pa2|pa3|mrev|m2|m3|m4|pa|rad|hz|m|n)$/;

/** An error of a call: kind, argument name and reason. */
export class MachDesignError extends Error {
  constructor(code, argument = null, reason = null) {
    const kind = KINDS[code] ?? "UnknownError";
    super([kind, argument, reason].filter((x) => x).join(": "));
    this.name = "MachDesignError";
    this.code = code;
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

/** An error of a config text, with the line and the byte range of the fault. */
export class ConfigError extends MachDesignError {
  constructor(code, argument, reason, line, start, end) {
    super(code, argument, reason);
    this.name = "ConfigError";
    this.line = line;
    this.start = start;
    this.end = end;
  }
}

const camel = (n) => n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const strip = (n) => n.replace(UNITS, "");
const bad = (argument, reason) => new MachDesignError(4, argument, reason);

export function initSync(source) {
  const module = source instanceof WebAssembly.Module ? source : new WebAssembly.Module(source);
  setExports(new WebAssembly.Instance(module, {}).exports);
}

export async function init(source) {
  let s = await source;
  if (s === undefined) {
    const url = new URL("./machdesign.wasm", import.meta.url);
    if (typeof process !== "undefined" && process.versions?.node) {
      const { readFile } = await import("node:fs/promises");
      s = await readFile(url);
    } else {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`machdesign: wasm fetch failed: ${response.status}`);
      s = await response.arrayBuffer();
    }
  }
  if (typeof Response !== "undefined" && s instanceof Response) {
    setExports((await WebAssembly.instantiateStreaming(s, {})).instance.exports);
  } else if (s instanceof WebAssembly.Module) {
    setExports((await WebAssembly.instantiate(s, {})).exports);
  } else {
    setExports((await WebAssembly.instantiate(s, {})).instance.exports);
  }
}

/** Load the adjacent WebAssembly file, or use an explicit source. */
export const load = init;

function setExports(exports) {
  if (exports.rm_machdesign_settings_align() > 16) throw new Error("settings block alignment above 16");
  X = exports;
}

// Memory of one call: each block is given back in `finally`.
function withFrame(body) {
  if (!X) throw new Error("machdesign: call init(bytes) first");
  const blocks = [];
  const alloc = (n) => {
    const len = Math.max(n, 1);
    const p = X.rm_wasm_alloc(len);
    if (!p) throw new MachDesignError(2, null, "out of memory");
    blocks.push([p, len]);
    return p;
  };
  try {
    return body(alloc, alloc(32));
  } finally {
    for (const [p, len] of blocks) X.rm_wasm_free(p, len);
  }
}

const view = () => new DataView(X.memory.buffer);
const text = (p, n) => (p ? dec.decode(new Uint8Array(X.memory.buffer, p, n)) : null);

function check(status, detail) {
  if (status === 0) return;
  const d = view();
  const argument = text(d.getUint32(detail + 4, true), d.getUint32(detail + 8, true));
  const reason = text(d.getUint32(detail + 12, true), d.getUint32(detail + 16, true));
  if (status >= 30 && status < 99) {
    throw new ConfigError(status, argument, reason, d.getUint32(detail + 20, true),
      d.getUint32(detail + 24, true), d.getUint32(detail + 28, true));
  }
  throw new MachDesignError(status, argument, reason);
}

function putText(alloc, s) {
  const b = enc.encode(s);
  const p = alloc(b.length);
  new Uint8Array(X.memory.buffer, p, b.length).set(b);
  return [p, b.length];
}

function putDoubles(alloc, list, name) {
  const v = Float64Array.from(list ?? [], (x) => {
    if (typeof x !== "number") throw bad(name, "not a number");
    return x;
  });
  const p = alloc(v.length * 8);
  new Float64Array(X.memory.buffer, p, v.length).set(v);
  return [p, v.length];
}

// ---- Settings -------------------------------------------------------------------------------

/** The settings of the library. The block lives in a JavaScript array between the calls. */
export class Settings {
  #bytes;

  constructor() {
    this.#bytes = withFrame((alloc, detail) => {
      const size = X.rm_machdesign_settings_size();
      const block = alloc(size);
      check(X.rm_machdesign_settings_default(block, detail), detail);
      return new Uint8Array(X.memory.buffer, block, size).slice();
    });
  }

  static fromYaml(source) {
    return new Settings().#apply("apply_yaml", source);
  }

  static fromEnvText(source) {
    return new Settings().#apply("apply_env_text", source);
  }

  // Run `body(alloc, detail, block)` on a copy of the block; keep the changes when `change` is true.
  #run(change, body) {
    const size = this.#bytes.length;
    const [result, next] = withFrame((alloc, detail) => {
      const block = alloc(size);
      new Uint8Array(X.memory.buffer, block, size).set(this.#bytes);
      const r = body(alloc, detail, block);
      return [r, change ? new Uint8Array(X.memory.buffer, block, size).slice() : null];
    });
    if (next) this.#bytes = next;
    return result;
  }

  #apply(call, source) {
    this.#run(true, (alloc, detail, block) => {
      const [p, n] = putText(alloc, source);
      check(X[`rm_machdesign_settings_${call}`](block, p, n, alloc(4), detail), detail);
    });
    return this;
  }

  get(key) {
    return this.#run(false, (alloc, detail, block) => {
      const [p, n] = putText(alloc, key);
      const out = alloc(16);
      check(X.rm_machdesign_settings_get(block, p, n, out, detail), detail);
      return { value: view().getFloat64(out, true), stdDev: view().getFloat64(out + 8, true) };
    });
  }

  set(key, value, stdDev = 0) {
    this.#run(true, (alloc, detail, block) => {
      const [p, n] = putText(alloc, key);
      check(X.rm_machdesign_settings_set(block, p, n, value, stdDev, detail), detail);
    });
    return this;
  }

  setFraction(key, num, den) {
    this.#run(true, (alloc, detail, block) => {
      const [p, n] = putText(alloc, key);
      check(X.rm_machdesign_settings_set_fraction(block, p, n, BigInt(num), BigInt(den), detail), detail);
    });
    return this;
  }

  setNamed(key, setKey) {
    this.#run(true, (alloc, detail, block) => {
      const [p, n] = putText(alloc, key);
      const [q, m] = putText(alloc, setKey);
      check(X.rm_machdesign_settings_set_named(block, p, n, q, m, detail), detail);
    });
    return this;
  }

  applyEnv(env) {
    return this.#run(true, (alloc, detail, block) => {
      let used = 0;
      for (const [name, value] of Object.entries(env)) {
        if (typeof value !== "string") continue;
        const [p, n] = putText(alloc, name);
        const [q, m] = putText(alloc, value);
        const flag = alloc(4);
        check(X.rm_machdesign_settings_apply_env_var(block, p, n, q, m, flag, detail), detail);
        used += view().getInt32(flag, true);
      }
      return used;
    });
  }

  validate() {
    this.#run(false, (alloc, detail, block) => check(X.rm_machdesign_settings_validate(block, detail), detail));
  }

  yaml() {
    return this.#run(false, (alloc, detail, block) => {
      const need = alloc(4);
      X.rm_machdesign_settings_yaml(block, 0, 0, need, detail);
      const n = view().getUint32(need, true);
      const buf = alloc(n);
      check(X.rm_machdesign_settings_yaml(block, buf, n, need, detail), detail);
      return text(buf, n) ?? "";
    });
  }

  fingerprint() {
    return this.#run(false, (alloc, detail, block) => {
      const out = alloc(8);
      check(X.rm_machdesign_settings_fingerprint(block, out, detail), detail);
      return view().getBigUint64(out, true);
    });
  }

  // For the calls with a settings block: copy the block into the memory of the call.
  _put(alloc) {
    const p = alloc(this.#bytes.length);
    new Uint8Array(X.memory.buffer, p, this.#bytes.length).set(this.#bytes);
    return p;
  }
}

// ---- The calls ------------------------------------------------------------------------------

// Read a row of CALLS once: the kinds, the names and the names that a caller may use.
function describe(name) {
  const [ins, outs, flags] = CALLS[name];
  const parse = (s) => (s ? s.split(" ").map((t) => ({ kind: t[0], c: t.slice(2) })) : []);
  const inputs = parse(ins).map((p) => {
    const key = camel(p.kind === "L" || p.kind === "w" ? p.c : strip(p.c));
    return { ...p, key, names: [key, camel(p.c), p.c, strip(p.c)] };
  });
  return { name, inputs, outputs: parse(outs).map((p) => ({ ...p, key: camel(strip(p.c)) })),
    uncertain: flags.includes("u"), batch: flags.includes("B") };
}

const isMeasured = (x) => typeof x === "object" && x !== null && "value" in x;
const isNamed = (x) => {
  const proto = x === null || typeof x !== "object" ? undefined : Object.getPrototypeOf(x);
  return (proto === Object.prototype || proto === null) && !("value" in x);
};

// The values of the inputs in the order of the call, from named or positional arguments.
function gather(fn, args) {
  const named = args.length > 0 && isNamed(args[0]);
  const list = fn.inputs;
  if (named) {
    const [object] = args;
    const known = new Set(list.flatMap((p) => p.names));
    for (const k of Object.keys(object)) if (!known.has(k)) throw bad(k, "unknown argument");
    return list.map((p) => {
      const found = p.names.find((n) => object[n] !== undefined);
      if (found === undefined && p.kind !== "o") throw bad(p.key, "missing argument");
      return object[found] ?? null;
    });
  }
  const need = list.findLastIndex((p) => p.kind !== "o") + 1;
  if (args.length < need || args.length > list.length) throw bad(null, `expected ${list.length} arguments`);
  return list.map((p, i) => args[i] ?? null);
}

function number(p, v) {
  if (typeof v !== "number") throw bad(p.key, "not a number");
  return v;
}

function layers(alloc, p, v) {
  if (!Array.isArray(v)) throw bad(p.key, "not a list");
  const pair = (l) => (Array.isArray(l) ? l : [l?.thickness, l?.modulus]);
  const [t, n] = putDoubles(alloc, v.map((l) => number(p, pair(l)[0])), p.key);
  const [e] = putDoubles(alloc, v.map((l) => number(p, pair(l)[1])), p.key);
  return [t, e, n];
}

function welds(alloc, p, v) {
  if (!Array.isArray(v)) throw bad(p.key, "not a list");
  const keys = ["x1", "y1", "x2", "y2", "leg"];
  const flat = v.flatMap((w) => keys.map((k) => number(p, w?.[k] ?? w?.[`${k}_m`] ?? w?.[`${k}M`])));
  return [putDoubles(alloc, flat, p.key)[0], v.length];
}

// The wasm arguments for the inputs of one call, and the batch length (or null).
function marshal(fn, values, alloc) {
  const out = [];
  let batch = null;
  fn.inputs.forEach((p, i) => {
    const v = values[i];
    switch (p.kind) {
      case "d": out.push(number(p, v)); break;
      case "i": {
        const n = typeof v === "string" ? (ENUMS[p.c] ?? []).indexOf(v) : v;
        if (!Number.isInteger(n) || n < 0) throw bad(p.key, "not an integer or a known name");
        out.push(n);
        break;
      }
      case "l": out.push(BigInt(v)); break;
      case "t": out.push(...putText(alloc, String(v))); break;
      case "s":
        if (!(v instanceof Settings)) throw bad(p.key, "not a Settings");
        out.push(v._put(alloc));
        break;
      case "o": out.push(v === null ? 0 : putDoubles(alloc, [number(p, v)], p.key)[0]); break;
      case "a": out.push(...putDoubles(alloc, v, p.key)); break;
      case "q": {
        const [ptr, n] = putDoubles(alloc, v, p.key);
        if (batch !== null && batch !== n) throw new MachDesignError(5, p.key, "lists differ in length");
        batch = n;
        out.push(ptr);
        break;
      }
      case "L": out.push(...layers(alloc, p, v)); break;
      case "w": out.push(...welds(alloc, p, v)); break;
      default: throw new Error(`machdesign: input kind ${p.kind}`);
    }
  });
  return [out, batch];
}

function readUncertain(p) {
  const d = view();
  const kind = d.getInt32(p + 16, true);
  return { value: d.getFloat64(p, true), stdDev: d.getFloat64(p + 8, true),
    warning: kind === 0 ? null : { kind: WARNINGS[kind] ?? "Unknown",
      input: text(d.getUint32(p + 20, true), d.getUint32(p + 24, true)) } };
}

// A call with an uncertain argument: the `_u` form, or the `_propagate` form with `options`.
function callUncertain(fn, values, options) {
  const n = values.length;
  return withFrame((alloc, detail) => {
    const m = values.map((v, i) => {
      if (!isMeasured(v)) return { value: number(fn.inputs[i], v), stdDev: 0 };
      return { value: number(fn.inputs[i], v.value), stdDev: number(fn.inputs[i], v.stdDev ?? 0) };
    });
    const out = alloc(32);
    if (!options) {
      const [p] = putDoubles(alloc, m.flatMap((x) => [x.value, x.stdDev]), fn.name);
      check(X[`rm_machdesign_${fn.name}_u`](p, out, detail), detail);
      return readUncertain(out);
    }
    const corr = options.correlation?.flat?.() ?? options.correlation
      ?? Array.from({ length: n * n }, (_, k) => (k % (n + 1) === 0 ? 1 : 0));
    if (corr.length !== n * n) throw bad("correlation", `expected ${n * n} entries`);
    const [v] = putDoubles(alloc, m.map((x) => x.value), fn.name);
    const [s] = putDoubles(alloc, m.map((x) => x.stdDev), fn.name);
    const [c] = putDoubles(alloc, corr, "correlation");
    const grad = alloc(n * 8);
    check(X[`rm_machdesign_${fn.name}_propagate`](v, s, c, out, grad, detail), detail);
    return { ...readUncertain(out), gradient: Array.from(new Float64Array(X.memory.buffer, grad, n)) };
  });
}

function callPlain(fn, values) {
  return withFrame((alloc, detail) => {
    const [args, batch] = marshal(fn, values, alloc);
    const outs = fn.outputs.map((o) => alloc(o.kind === "U" ? 24 : 8));
    const call = X[`rm_machdesign_${fn.name}`];
    if (fn.batch) {
      const len = batch ?? 0;
      const [data, index, status] = [alloc(len * 8), alloc(4), alloc(4)];
      check(call(...args, len, data, len, index, status, detail), detail);
      const code = view().getInt32(status, true);
      return { values: new Float64Array(X.memory.buffer, data, len).slice(),
        firstBad: code === 0 ? null : { index: view().getUint32(index, true), kind: KINDS[code] ?? "UnknownError" } };
    }
    check(call(...args, ...outs, detail), detail);
    const d = view();
    const result = {};
    fn.outputs.forEach((o, i) => {
      if (o.kind === "D") result[o.key] = d.getFloat64(outs[i], true);
      else if (o.kind === "F") result[o.key] = d.getInt32(outs[i], true) !== 0;
      else if (o.kind === "I") result[o.key] = d.getInt32(outs[i], true);
      else {
        const names = fn.inputs.filter((p) => p.kind === "o").map((p) => p.key);
        result[o.key] = names.filter((_, k) => d.getInt32(outs[i] + 4 * k, true) !== 0);
      }
    });
    return fn.outputs.length === 1 && fn.outputs[0].kind === "D" ? result[fn.outputs[0].key] : result;
  });
}

export function make(name) {
  const fn = describe(name);
  return (...args) => {
    const named = args.length > 0 && isNamed(args[0]);
    const options = named && args.length === 2 ? args[1] : null;
    const values = gather(fn, named ? [args[0]] : args);
    if (fn.uncertain && (options || values.some(isMeasured))) return callUncertain(fn, values, options);
    if (values.some(isMeasured) || options) throw bad(null, "this call has no uncertain form");
    return callPlain(fn, values);
  };
}
export const memoryBytes = () => X.memory.buffer.byteLength;
