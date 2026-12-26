// Registration of the functions in Excel. Excel loads functions.json and this script; `start` loads the
// WebAssembly file and connects each id to `invoke`.
import { functionIds, init, invoke } from "./index.js";
import { ExcelError } from "./errors.js";
const CODES = { "#VALUE!": "#VALUE!", "#NUM!": "#NUM!" };
/** Load the wasm file (for example `fetch(url)`) and register all functions. */
export async function start(wasm, api) {
    const cf = api !== null && api !== void 0 ? api : globalThis.CustomFunctions;
    if (!cf)
        throw new Error("machdesign: CustomFunctions is not available (run this inside Excel)");
    await init(wasm);
    const fail = (e) => new cf.Error(CODES[e.code], e.message);
    const wrap = (r) => Array.isArray(r) ? r.map((row) => row.map((c) => (c instanceof ExcelError ? fail(c) : c))) : r instanceof ExcelError ? fail(r) : r;
    for (const id of functionIds()) {
        cf.associate(id, (...args) => {
            try {
                return wrap(invoke(id, args));
            }
            catch (e) {
                if (e instanceof ExcelError)
                    return fail(e);
                throw e;
            }
        });
    }
}
