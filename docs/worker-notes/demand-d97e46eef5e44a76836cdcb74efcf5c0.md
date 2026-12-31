Continue the existing per-language gap implementation without changing its plan.
Reproduce the unpacked-package failure in the Rust parity tests.
Keep strict checker behavior and fix test prerequisites within task scope.
Run focused checks through mw-test; leave the whole gate to merge tests.
Found the package failure: tree() copies a checker that Cargo intentionally omits. Existing repository tests skip absent tool files; apply that same boundary here.
Initial mw-test selection passed pytest collection flags to Cargo; retry focused Rust tests with --full to disable affected-file selection.
Checkout parity tests: 4 passed in 0.92 seconds. Checker and self-test pass for 208 functions across 13 languages.
Package extraction under target needs an isolated workspace marker; prepare that test-only manifest and reproduce the missing-file failure before validating the guard.
Without the missing-file guard, all four extracted-package parity tests fail at the checker copy, matching review findings. Migration comparison confirms 665 identical gap pairs.
Fixed extracted-package parity tests pass with python3, node and git replaced by unavailable-tool stubs; all four skip only because the checker is excluded from the crate.
Final: checkout parity tests pass (4), checker and self-test pass, 665 migration pairs match, rustfmt and diff checks pass. Whole gate was not run, per worker instructions; merge tests must verify GATE GREEN.
