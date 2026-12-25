// Registration of the functions in Excel. Excel loads functions.json and this script; `start` loads the
// WebAssembly file and connects each id to `invoke`.
import { functionIds, init, invoke, type Arg, type Result, type WasmSource } from "./index.js";
import { ExcelError } from "./errors.js";

interface CustomFunctionsApi {
  associate(id: string, fn: (...args: Arg[]) => unknown): void;
  Error: new (code: string, message?: string) => unknown;
}

const CODES: Record<string, string> = { "#VALUE!": "#VALUE!", "#NUM!": "#NUM!" };

/** Load the wasm file (for example `fetch(url)`) and register all functions. */
export async function start(wasm: WasmSource, api?: CustomFunctionsApi): Promise<void> {
  const cf = api ?? (globalThis as unknown as { CustomFunctions?: CustomFunctionsApi }).CustomFunctions;
  if (!cf) throw new Error("machdesign: CustomFunctions is not available (run this inside Excel)");
  await init(wasm);
  const fail = (e: ExcelError) => new cf.Error(CODES[e.code], e.message);
  const wrap = (r: Result): unknown =>
    Array.isArray(r) ? r.map((row) => row.map((c) => (c instanceof ExcelError ? fail(c) : c))) : r instanceof ExcelError ? fail(r) : r;
  for (const id of functionIds()) {
    cf.associate(id, (...args: Arg[]) => {
      try {
        return wrap(invoke(id, args));
      } catch (e) {
        if (e instanceof ExcelError) return fail(e);
        throw e;
      }
    });
  }
}
