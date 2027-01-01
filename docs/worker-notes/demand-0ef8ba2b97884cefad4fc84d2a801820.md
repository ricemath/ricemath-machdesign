I will inspect the ten language settings gaps and their existing tests before changing bindings.
I will use existing language forms and generators, and document alternate public names when they exist.
I will regenerate the gap lists and run focused tests; the full gate is reserved for merge tests.
Inspection found existing Java and raw WebAssembly exports; adding name mappings, COBOL call arguments, Fortran metadata and Python validation.
All ten names now leave the generated lists; the regression went from red to green. mw-test failed while passing pytest collection flags to cargo, so focused native commands are used.
Focused Rust regression passes and native library builds. Python, Fortran, COBOL, Java and WebAssembly focused checks are running; generated files still match their generators.
Python 14 tests, COBOL settings replay and Java 41 config cases pass. Metadata tests identified TSV empty-field notation; comparisons now map it to the API empty string.
Fortran replays all six metadata rows and WebAssembly passes 11 tests. Final focused language suites, generator consistency and unchanged-gap checks are underway.
Final validation passes: Python 34 tests, full Fortran package tests, COBOL settings replay, Java 41 config cases, JavaScript 11 tests, Rust gap regression and COBOL coverage. Gap comparison confirms exactly ten removals and zero additions.
Finished: focused clippy, Rust formatting, lint standard, generator checks and diff whitespace checks pass. All task work is written; tools/gate.sh was not run because the packet reserves it for merge tests.
