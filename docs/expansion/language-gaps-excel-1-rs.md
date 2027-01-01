# Office.js language coverage

`SETTINGS_INFO_COUNT() -> number` returns the number of C setting metadata records.
`SETTINGS_INFO(index: number) -> (string | boolean)[][]` returns one metadata row,
with a zero-based index: key, unit, citation, locator, exact, text.
The generator reads the same settings registry checked against Rust by `tests/settings_data.rs`.

The seven batch operations use the existing scalar worksheet names with ranges.
The existing exported TypeScript `Settings` methods cover setting numeric values,
fractions and named sets, validation, and the bigint fingerprint.
`SETTINGS_FROM_YAML` applies YAML to the library defaults.

The replay suite checks every generated oracle row for the seven batch aliases to
relative tolerance 1e-12, and checks exact equality with the scalar calls. The
measured maximum relative error over 24 replayed values was 2.2029825193670169e-16. Metadata
is compared field for field with the C wasm exports. No Rust formula changed.

`paris_cycles_with_geometry` is excluded because a worksheet cell cannot supply
the C callback for a geometry factor. Other propagation gaps remain outside this task.
