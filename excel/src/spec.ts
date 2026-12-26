// Types of the function table (the table itself is generated: functions.generated.ts).

/** Input kinds: d number, i integer or enum name, l 64-bit integer, t text, s settings, o optional number,
 * a list of numbers, L layers (2 columns), w welds (5 columns). */
export interface InputSpec { kind: string; name: string; c: string; key: string; unit: string }
/** Output kinds: D number, F flag, I integer, U list of used factors. */
export interface OutputSpec { kind: string; key: string; unit: string }
/** One library call that has an Excel function (`id`) and, when `u` is true, the function `id_U`. */
export interface FunctionSpec {
  id: string;
  name: string;
  js: string;
  /** The call with a settings block (settings first), when the function has an optional `settings` argument. */
  with?: string;
  u: boolean;
  inputs: InputSpec[];
  outputs: OutputSpec[];
}
