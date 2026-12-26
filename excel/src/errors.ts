// Errors of the Excel functions: `#VALUE!` (a wrong kind of input) or `#NUM!` (a number that the formula refuses).
import { MachDesignError } from "../../wasm/js/index.js";

export type ErrorCode = "#VALUE!" | "#NUM!";

/** An Excel error with the argument name in the message. */
export class ExcelError extends Error {
  readonly code: ErrorCode;
  constructor(code: ErrorCode, message: string) {
    super(`${code} ${message}`);
    this.name = "ExcelError";
    this.code = code;
  }
}

const VALUE_KINDS = new Set(["NullPointer", "BadUtf8", "BadArgument", "LengthMismatch", "ConfigBadSyntax",
  "ConfigBadNumber", "ConfigUnknownKey", "ConfigUnknownSet", "ConfigDuplicateKey", "ConfigDuplicateSection",
  "ConfigTooDeep", "ConfigNotSupported"]);

/** Turn an error of the package into an `ExcelError`; another error is not changed. */
export function toExcelError(e: unknown): Error {
  if (e instanceof ExcelError) return e;
  if (e instanceof MachDesignError) {
    const detail = [e.argument, e.reason].filter((x) => x !== null && x !== "").join(": ");
    return new ExcelError(VALUE_KINDS.has(e.kind) ? "#VALUE!" : "#NUM!", `${e.kind}${detail ? ` (${detail})` : ""}`);
  }
  return e instanceof Error ? e : new Error(String(e));
}

/** The error of an input: the name of the argument and the reason. */
export function badInput(code: ErrorCode, name: string, reason: string): ExcelError {
  return new ExcelError(code, `${name}: ${reason}`);
}
