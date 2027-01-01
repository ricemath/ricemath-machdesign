// Custom functions of Excel (Office.js) in the namespace RICEMATH.MACHDESIGN, over @ricemath/machdesign.
import { init, initSync, Settings, type WasmSource } from "../../wasm/js/index.js";
import { BY_ID, call, callUncertain, type Arg, type Cell, type Result } from "./bridge.js";
import { badInput, ExcelError, toExcelError } from "./errors.js";
import { SETTING_METADATA } from "./settings.generated.js";
import { FUNCTIONS } from "./functions.generated.js";
import { describe, settingsDefault, settingsFromEnv, settingsFromEnvText, settingsFromYaml, settingsOf, setDefault,
  yamlOf } from "./settings.js";

export { init, initSync, Settings, type WasmSource };
export { ExcelError, FUNCTIONS };
export { describe, setDefault, settingsDefault, settingsFromEnv, settingsFromEnvText, settingsFromYaml, yamlOf };
export type { Arg, Cell, Result };

/** The namespace of the functions in Excel. */
export const NAMESPACE = "RICEMATH.MACHDESIGN";

const first = (a: Arg | undefined): Cell => (Array.isArray(a) ? a[0]?.[0] : a);
const text = (name: string, a: Arg | undefined): string => {
  const v = first(a);
  if (typeof v !== "string") throw badInput("#VALUE!", name, "not text");
  return v;
};

type Handler = (args: Arg[]) => Result;
const SETTINGS_FUNCTIONS: Record<string, Handler> = {
  SETTINGS_INFO_COUNT: () => SETTING_METADATA.length,
  SETTINGS_INFO: (a) => {
    const index = first(a[0]);
    if (typeof index !== "number") throw badInput("#VALUE!", "index", "not a number");
    if (!Number.isSafeInteger(index) || index < 0 || index >= SETTING_METADATA.length)
      throw badInput("#NUM!", "index", "out of range");
    return [[...SETTING_METADATA[index]]];
  },
  SETTINGS_DEFAULT: () => yamlOf(settingsDefault()),
  SETTINGS_FROM_YAML: (a) => yamlOf(settingsFromYaml(text("text", a[0]))),
  SETTINGS_FROM_ENV: (a) => yamlOf(settingsFromEnvText(text("text", a[0]))),
  SETTINGS_SET_DEFAULT: (a) => {
    const t = first(a[0]);
    const fingerprint = setDefault(t === undefined || t === null || t === "" ? null : settingsOf(t));
    return fingerprint === null ? "" : fingerprint.toString(16).padStart(16, "0");
  },
  SETTINGS_YAML: (a) => yamlOf(settingsOf(first(a[0]))),
  SETTINGS_GET: (a) => {
    try {
      const m = settingsOf(first(a[1])).get(text("key", a[0]));
      return [[m.value, m.stdDev]];
    } catch (e) {
      throw toExcelError(e);
    }
  },
  SETTINGS_DESCRIBE: (a) => {
    const rows = describe(settingsOf(first(a[0])));
    const table: Cell[][] = [["key", "value", "std_dev", "unit", "source", "origin"]];
    for (const [key, r] of Object.entries(rows)) table.push([key, r.value, r.stdDev, r.unit, r.citation, r.origin]);
    return table;
  },
};

/** The ids of all functions of the namespace, with the `_U` forms and the settings functions. */
export function functionIds(): string[] {
  return [...FUNCTIONS.flatMap((f) => (f.u ? [f.id, `${f.id}_U`] : [f.id])), ...Object.keys(SETTINGS_FUNCTIONS)];
}

/** Call a function by its Excel id (the name without the namespace) with the arguments of Excel. */
export function invoke(id: string, args: Arg[]): Result {
  const name = id.toUpperCase().replace(/^RICEMATH\.MACHDESIGN\./, "");
  const settings = SETTINGS_FUNCTIONS[name];
  if (settings) return settings(args);
  const spec = BY_ID.get(name);
  if (spec) return call(spec, args);
  if (name.endsWith("_U")) {
    const base = BY_ID.get(name.slice(0, -2));
    if (base?.u) return callUncertain(base, args);
  }
  throw new ExcelError("#VALUE!", `unknown function ${id}`);
}
