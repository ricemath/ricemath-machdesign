// The bridge between a cell value of Excel and a call of the package of wasm/js. One code path serves
// every function: the table in functions.generated.ts says what each function takes and gives.
import * as md from "../../wasm/js/index.js";
import { badInput, ExcelError, toExcelError } from "./errors.js";
import { FUNCTIONS } from "./functions.generated.js";
import { hasDefault, settingsOf } from "./settings.js";
import type { FunctionSpec, InputSpec } from "./spec.js";

export type Cell = number | string | boolean | null | undefined;
/** An argument of Excel: a cell value or a range (list of rows). */
export type Arg = Cell | Cell[][];
/** A result: a cell value, a range, or (inside a range) the error of one cell. */
export type Result = Cell | ExcelError | (Cell | ExcelError)[][];

type Fn = (...args: unknown[]) => unknown;
const calls = md as unknown as Record<string, Fn>;
const isRange = (a: Arg): a is Cell[][] => Array.isArray(a);
const first = (a: Arg | undefined): Cell => (isRange(a as Arg) ? (a as Cell[][])[0]?.[0] : (a as Cell));
const blank = (c: unknown) => c === null || c === undefined || c === "";

/** The functions of the table by Excel id (also the ids with the ending `_U`). */
export const BY_ID: ReadonlyMap<string, FunctionSpec> = new Map(FUNCTIONS.map((f) => [f.id, f]));

function number(name: string, v: unknown): number {
  if (typeof v !== "number") throw badInput("#VALUE!", name, "not a number");
  if (!Number.isFinite(v)) throw badInput("#NUM!", name, "not a finite number");
  return v;
}

/** The cells of a range, row by row. */
function cells(a: Arg): Cell[] {
  return isRange(a) ? a.flat() : [a];
}

function rows(name: string, a: Arg, width: number): Cell[][] {
  const r = isRange(a) ? a : [[a]];
  if (r.length === 0 || r.some((row) => row.length !== width)) throw badInput("#VALUE!", name, `needs ${width} columns`);
  return r;
}

/** Convert one scalar input (kinds d i l o t). */
function scalar(p: InputSpec, v: unknown): unknown {
  switch (p.kind) {
    case "d": return number(p.name, v);
    case "o": return blank(v) ? null : number(p.name, v);
    case "i":
      if (typeof v === "string") return v;
      return number(p.name, v);
    case "l": return number(p.name, v);
    case "t": return typeof v === "string" ? v : String(v ?? "");
    default: throw badInput("#VALUE!", p.name, "unknown kind");
  }
}

/** Convert an input that is a whole range (kinds a L w) or the settings (kind s). */
function whole(p: InputSpec, a: Arg): unknown {
  switch (p.kind) {
    case "a": return cells(a).map((c) => number(p.name, c));
    case "L": return rows(p.name, a, 2).map((r) => [number(p.name, r[0]), number(p.name, r[1])]);
    case "w": return rows(p.name, a, 5).map((r) => ({
      x1: number(p.name, r[0]), y1: number(p.name, r[1]), x2: number(p.name, r[2]), y2: number(p.name, r[3]),
      leg: number(p.name, r[4]) }));
    default: return settingsOf(isRange(a) ? a[0]?.[0] : a);
  }
}

const isWhole = (p: InputSpec) => "aLws".includes(p.kind);

/** The value of the output list of a call, as cells. */
function outputCells(spec: FunctionSpec, r: unknown): Cell[] {
  if (typeof r === "number") return [r];
  const o = r as Record<string, unknown>;
  return spec.outputs.map((p) => {
    const v = o[p.key];
    return Array.isArray(v) ? v.join(", ") : (v as Cell);
  });
}

function check(spec: FunctionSpec, args: Arg[], max: number): void {
  const need = spec.inputs.findLastIndex((p) => p.kind !== "o" && p.kind !== "s") + 1;
  if (args.length < need || args.length > max) {
    throw new ExcelError("#VALUE!", `${spec.id}: expects ${need} to ${max} arguments, got ${args.length}`);
  }
}

/** Call a function of the table with the arguments of Excel. A range in an input gives a range. */
export function call(spec: FunctionSpec, args: Arg[]): Result {
  check(spec, args, spec.inputs.length);
  const settingsArg = spec.inputs.some((p) => p.kind === "s") ? args[spec.inputs.length - 1] : undefined;
  const useWith = spec.with !== undefined && (!blank(first(settingsArg)) || hasDefault());
  const shaped = spec.inputs.filter((p) => p.kind !== "s" || spec.with === undefined).map((p, i) => ({ p, a: i < args.length ? args[i] : undefined }));
  let size = 1;
  let shape: [number, number] = [1, 1];
  for (const { p, a } of shaped) {
    if (isWhole(p) || !isRange(a)) continue;
    const n = a.flat().length;
    if (n === 1) continue;
    const next: [number, number] = [a.length, a[0]?.length ?? 0];
    if (size > 1 && (next[0] !== shape[0] || next[1] !== shape[1])) {
      throw badInput("#VALUE!", p.name, "ranges differ in shape");
    }
    size = n;
    shape = next;
  }
  const one = (k: number): Cell[] => {
    const values = shaped.map(({ p, a }) => {
      if (isWhole(p)) return whole(p, a);
      const cell = isRange(a) ? (a.flat().length === 1 ? a[0][0] : a.flat()[k]) : a;
      return scalar(p, cell);
    });
    try {
      const fn = useWith ? calls[spec.with as string] : calls[spec.js];
      return outputCells(spec, useWith ? fn(settingsOf(first(settingsArg)), ...values) : fn(...values));
    } catch (e) {
      throw toExcelError(e);
    }
  };
  if (size === 1) {
    const r = one(0);
    return r.length === 1 ? r[0] : [r];
  }
  const out: (Cell | ExcelError)[][] = [];
  for (let k = 0; k < size; k++) {
    try {
      out.push(one(k));
    } catch (e) {
      if (!(e instanceof ExcelError)) throw e;
      out.push(spec.outputs.map(() => e));
    }
  }
  if (spec.outputs.length > 1) return out;
  const flat = out.map((r) => r[0]);
  return Array.from({ length: shape[0] }, (_, i) => flat.slice(i * shape[1], (i + 1) * shape[1]));
}

function one(name: string, a: Arg | undefined): Cell {
  if (a === undefined) throw badInput("#VALUE!", name, "missing argument");
  if (!isRange(a)) return a;
  if (a.length !== 1 || a[0].length !== 1) throw badInput("#VALUE!", name, "needs one cell");
  return a[0][0];
}

function note(w: { kind: string; input: string | null } | null): string {
  return w ? w.kind + (w.input ? ` (${w.input})` : "") : "";
}

/** The function `id_U`: values, then a standard deviation for each input, then an optional correlation. */
export function callUncertain(spec: FunctionSpec, args: Arg[]): Result {
  const inputs = spec.inputs.filter((p) => p.kind === "d");
  const n = inputs.length;
  check({ ...spec, inputs: [...inputs, ...inputs] }, args, 2 * n + 1);
  const named: Record<string, unknown> = {};
  inputs.forEach((p, i) => {
    const value = number(p.name, one(p.name, args[i]));
    const sd = number(p.name + "_sd", one(p.name + "_sd", args[n + i]));
    named[p.key] = { value, stdDev: sd };
  });
  const corr = args[2 * n];
  let options: { correlation: number[][] } | undefined;
  if (corr !== undefined && !(isRange(corr) ? corr.flat().every(blank) : blank(corr))) {
    const m = isRange(corr) ? corr : [[corr]];
    options = { correlation: m.map((r) => r.map((c) => number("correlation", c))) };
  }
  try {
    const r = (options ? calls[spec.js](named, options) : calls[spec.js](named)) as
      { value: number; stdDev: number; warning: { kind: string; input: string | null } | null };
    return [[r.value, r.stdDev, note(r.warning)]];
  } catch (e) {
    throw toExcelError(e);
  }
}
