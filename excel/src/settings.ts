// Settings of the Excel functions. The config text is parsed by the C library (through the package of
// wasm/js); this file has no parser. Excel has no file and no environment: the text of a file or
// the lines NAME=value are given as text, and Node code may give `process.env`.
import { Settings } from "../../wasm/js/index.js";
import { ExcelError, toExcelError } from "./errors.js";

let current: Settings | null = null;
const cache = new Map<string, Settings>();
const origins = new WeakMap<Settings, string>();

/** Run a library call and turn its error into an Excel error. */
function guard<T>(body: () => T): T {
  try {
    return body();
  } catch (e) {
    throw toExcelError(e);
  }
}

/** The settings that a function uses: the config text, or the default settings when the text is empty. */
export function settingsOf(text: unknown): Settings {
  if (text === null || text === undefined || text === "") return current ?? guard(() => new Settings());
  if (typeof text !== "string") throw new ExcelError("#VALUE!", "settings: not text");
  let found = cache.get(text);
  if (!found) {
    const parsed = guard(() => Settings.fromYaml(text));
    origins.set(parsed, "config text");
    if (cache.size > 64) cache.clear();
    cache.set(text, parsed);
    found = parsed;
  }
  return found;
}

/** True when `setDefault` gave settings. */
export const hasDefault = (): boolean => current !== null;

/** The settings as config text. */
export function yamlOf(settings: Settings): string {
  return guard(() => settings.yaml());
}

/** The default settings. */
export function settingsDefault(): Settings {
  return guard(() => new Settings());
}

/** Settings from the text of a `.yml` file. */
export function settingsFromYaml(text: string): Settings {
  const s = guard(() => Settings.fromYaml(text));
  origins.set(s, "yml text");
  return s;
}

/** Settings from the text of an `.env` file (lines NAME=value, also RICEMATH_MACHDESIGN_*). */
export function settingsFromEnvText(text: string): Settings {
  const s = guard(() => Settings.fromEnvText(text));
  origins.set(s, "env text");
  return s;
}

/** Settings from the variables `RICEMATH_MACHDESIGN_*` of an environment object (for example `process.env`). */
export function settingsFromEnv(env: Record<string, string | undefined>): Settings {
  const s = settingsDefault();
  guard(() => s.applyEnv(env));
  origins.set(s, "environment variable");
  return s;
}

/** Use these settings for each call that has no settings argument; null gives back the library defaults. */
export function setDefault(settings: Settings | null): bigint | null {
  current = settings;
  return settings ? guard(() => settings.fingerprint()) : null;
}

/** One row of `describe`: value, standard deviation, unit, source and origin of a key. */
export interface Described { value: number; stdDev: number; unit: string; citation: string; origin: string }

/** Say which numbers are in use. The unit is `-` when the config text has none. */
export function describe(settings: Settings): Record<string, Described> {
  const label = origins.get(settings) ?? "program";
  const base = new Settings();
  const rows: Record<string, Described> = {};
  let field = "";
  for (const line of yamlOf(settings).split("\n").slice(1)) {
    const hash = line.indexOf("#");
    const code = hash < 0 ? line : line.slice(0, hash);
    const comment = hash < 0 ? "" : line.slice(hash + 1).trim();
    const colon = code.indexOf(":");
    const name = (colon < 0 ? code : code.slice(0, colon)).trim();
    const value = colon < 0 ? "" : code.slice(colon + 1).trim();
    const nested = code.startsWith("    ");
    if (!nested && value === "") {
      field = name;
      continue;
    }
    const key = nested ? `${field}.${name}` : name;
    if (name === "" || key.endsWith("_sd") || name === "set") continue;
    const m = guard(() => settings.get(key));
    const d = guard(() => base.get(key));
    const same = m.value === d.value && m.stdDev === d.stdDev;
    rows[key] = { value: m.value, stdDev: m.stdDev, unit: "-", citation: comment, origin: same ? "default" : label };
  }
  return rows;
}
