Continue the existing per-language gap implementation without changing its plan.
Reproduce the unpacked-package failure in the Rust parity tests.
Keep strict checker behavior and fix test prerequisites within task scope.
Run focused checks through mw-test; leave the whole gate to merge tests.
Found the package failure: tree() copies a checker that Cargo intentionally omits. Existing repository tests skip absent tool files; apply that same boundary here.
Initial mw-test selection passed pytest collection flags to Cargo; retry focused Rust tests with --full to disable affected-file selection.
