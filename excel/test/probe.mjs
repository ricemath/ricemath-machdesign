// Helpers of run.mjs: format a result as the user page shows it.
export function show(r) {
  const cell = (c) => (typeof c === "string" ? JSON.stringify(c) : String(c));
  return Array.isArray(r) ? r.map((row) => row.map(cell).join(", ")).join("; ") : cell(r);
}
