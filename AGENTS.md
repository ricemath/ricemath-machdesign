# Repository rules

Read README.md and PLAN.md first. CLAUDE.md points here.
Keep the crate `no_std`. Licence: MIT OR Apache-2.0.
Copyright (c) 2026 Kevin J. Rice. Do not change the licence text.
Read only sources recorded in PROVENANCE.md; record each new source before using it.
Do not read, download, run or copy Numerical Recipes, GSL or other GPL/LGPL code.
Write Rust code from the mathematics; never port upstream code.
Never type fixture values: generate them with tools/oracle/ generators.
A citation has a source, locator and read value (direct, via or none).
Write `missing` for any locator that was not read.
A row names its files and starts with a failing Rust test; keep changes scoped.
New files belong in folders. Use Rust tests; this crate has no pytest tests.
Generated reports go in docs/ (for example docs/validation-report.json), never the root.
Code and comments contain no private paths, hosts, secrets or development branches.
Do not publish or push. Keep tools/gate.sh green; its final line is GATE GREEN.
Run builds with nice -n 10 and cargo -j 2, --offline and --locked.
Run no other project's tests. Pin every CI action by its full commit hash.

## Rules of this library

These rules go before the rules above when the two differ.

Read spec/settings.md, spec/uncertainty.md and spec/exact.md before the first change. Do not change these three files.
An exact number is a fraction of two integers (`exact::ratio`) and never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal in src/.
`f64` only. All transcendental mathematics goes through `libm`. No other dependency.
No memory allocation: the caller gives the work memory. No file, network, clock or environment access.
The line `#![forbid(unsafe_code)]` of src/lib.rs stays; only a SIMD task changes it, as its text says.
A function holds the form of a formula. A number that a paper measured, fitted or chose is never in the
code of a function: it is a field of `Settings` or a coefficient of a calibration set, with its citation.
Units: SI everywhere (m, kg, s, N, Pa, rad, K). Another unit is in the name of the argument. Angles are in radians.
`log_` before a quantity in a name means log10 of it.
Each function has the forms of spec/uncertainty.md section 2. A doc comment shows the plain call first.
Calibration sets: follow spec/calibrations/README.md. Ship a set only when your reading of its source is
equal to the planner record. Never write a constant of a paper from memory.
Write neutral words about sources. Never write that a paper has an error; write the two readings.
Each field of `Settings` has a line in spec/settings.tsv. Each coefficient of a shipped calibration set has
a line in spec/calibrations/shipped.tsv. tests/settings_data.rs compares these files with the code.
A function specification is spec/functions/<name>.yaml with the keys name, signature, formula, units, range,
errors, settings, derivatives and citation. Other data files in spec/ end in .tsv or .md, never in .yaml.
A fetched document goes to docs/sources/ and is never in the package. Copy no sentence and no whole table.
User documentation: docs/pages/functions.md, docs/pages/settings.md and docs/pages/calibrations.md.
A task writes docs/expansion/<topic>-rs.md: its new signatures, the measured accuracy, what it left out.
README.md is for users of the library: plain words, examples that run, nothing about the development work.

## Lint

The crate has lint standard v1 (tools/lint/: clippy.toml, ruff.toml, check_lints.py, baseline.txt, ruff-baseline.toml).
New code in src/ has no `[i]` index, unwrap, panic or `#[allow]`.
An exception is an `expect` with a reason and its line in tools/lint/baseline.txt (`python3 tools/lint/check_lints.py --write` makes it).
A new Python file has no ruff finding.

## Sources

Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard or code (ISO, IEC, ASTM, ASME, AGMA and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.

## C library (capi/)

`capi/` is a workspace member (`ricemath-machdesign-capi`, `publish = false`). Its only dependency is the root crate.
`unsafe` code is allowed only in `capi/` at the C boundary, each time with a `// SAFETY:` comment. The root crate keeps `#![forbid(unsafe_code)]`.
Each export is `rm_machdesign_<name>`, returns an `i32` status and never allocates, keeps state, or lets a panic cross the boundary.
After an error the outputs stay as they were. `capi/include/ricemath_machdesign.h` is written by `tools/gen_capi.py`; the gate fails when it differs.

## WebAssembly (wasm/)

`wasm/` is a workspace member (`ricemath-machdesign-wasm`, `publish = false`) for `wasm32-unknown-unknown`. It re-exports the
`rm_machdesign_<name>` calls of `capi/` as named exports (no wasm-bindgen) and adds `rm_wasm_alloc` and `rm_wasm_free`.
`unsafe` code is allowed in `wasm/` for the memory exports, each time with a `// SAFETY:` comment.
`wasm/build.sh` builds the file; the file is not in git. `tools/gate.sh` builds it, replays spec/config_cases.tsv and the
reference rows in Node (`tools/wasm_replay.mjs`) and fails when the target is missing.

## JavaScript package (wasm/js/)

`wasm/js/` is the npm package `@ricemath/machdesign` (version of Cargo.toml, MIT OR Apache-2.0; never published from here).
`tools/gen_js.py` writes `calls.js`, `functions.js` and `index.d.ts` from `capi/include/ricemath_machdesign.h`; the gate fails when
they differ. `runtime.js` is the only hand-written code that calls the wasm file, and it has no code for a single function.
The package reads its adjacent wasm file only for default initialization and reads no environment. Every call gives its memory back, also after an error. The gate runs
`tsc -p wasm/js` (strict) and `node wasm/js/test/run.mjs`, which also runs the example of `wasm/js/README.md`
(the page has the mark `<!-- user-page -->`) and compares its output with the page.

## C# assembly (csharp/)

`csharp/` holds the assembly `Ricemath.Machdesign` (net10.0, nullable on, warnings as errors, no package source, `LibraryImport` over the
C library; version of Cargo.toml; never published from here). `tools/gen_csharp.py` writes `csharp/generated/*.g.cs` and the function list
of `csharp/README.md` from `capi/include/ricemath_machdesign.h`; the gate fails when they differ. The hand-written code is `Types.cs`,
`Settings.cs` and `Loader.cs`; it parses no text (the C library does). The gate runs `dotnet format --verify-no-changes` and the test
program `csharp/tests/Ricemath.Machdesign.Tests`, which also runs the example of `csharp/README.md` (the page has the mark
`<!-- user-page -->`) and compares its output with the page. A missing `dotnet` is an error.

## Fortran package (fortran/)

`fortran/` is an fpm package `ricemath_machdesign` (module in `fortran/src/ricemath_machdesign.f90`; never published). It calls the
C library through `iso_c_binding`. `tools/gen_fortran.py` writes `fortran/src/ricemath_machdesign_codes.f90`,
`fortran/src/ricemath_machdesign_calls.f90`, `fortran/test/generated_cases.f90` and the function list of `fortran/README.md`
(the page has the mark `<!-- user-page -->`) from `capi/include/ricemath_machdesign.h`; the gate fails when they differ.
Hand-written code is `ricemath_machdesign_base.f90` (types, errors, settings). The settings parser is the one of the C library.
The gate runs `fpm test` with `-std=f2018 -Wall -Wextra -Werror` and the example of the page (`fortran/example/readme.f90`,
output `readme.expected`); a missing `gfortran` or `fpm` is an error.

## Excel add-in (excel-xll/)

`excel-xll/` is the Excel XLL add-in over the static C library (not published). `tools/gen_excel_xll.py` writes `excel-xll/src/udf_list.h`,
`udf_u_list.h`, `excel-xll/generated/` and the user page `excel-xll/README.md` from `capi/include/ricemath_machdesign.h`; the gate fails
when they differ. `excel-xll/src/engine.c` is portable and has no call to Excel; `addin_win.c` is the only Windows code. The gate replays the
reference data and `spec/config_cases.tsv` with `excel-xll/test/host.c`, builds the file with the mingw cross compiler (`excel-xll/build.sh`) and
checks its exports and registration text with `tools/check_excel_xll.py`. A missing tool is an error. `tests/excel_xll_coverage.rs` reads the header.

## COBOL package (cobol/)

`cobol/` has GnuCOBOL code over the C library (not published). A program calls the C functions directly with
`CALL "rm_machdesign_..."` (`cobc -x -free -fstatic-call -Wall`); no wrapper is written for a call that COBOL can make.
`tools/gen_cobol.py` writes `cobol/copy/RMCODES.cpy`, `cobol/generated/rmreplay.cob`, `cobol/generated/test_invalid.cob` and the
function list of `cobol/README.md` (the page has the mark `<!-- user-page -->`) from `capi/include/ricemath_machdesign.h`; the gate
fails when they differ. Hand-written code is `cobol/copy/RMSTRUCT.cpy`, `cobol/copy/RMARGS.cpy`, `cobol/src/` (settings and error text;
the settings parser is the one of the C library) and `cobol/tests/`. The gate replays `tests/data` and `spec/config_cases.tsv`, runs one
invalid call for each function and the example of the page (`cobol/example/readme.cob`, output `readme.expected`); a missing `cobc`
is an error. `tests/cobol_coverage.rs` reads the header. Open: `rm_machdesign_paris_cycles_with_geometry` (it needs a C function pointer).

## Perl package (perl/)

`perl/` is the distribution `Math::RiceMath::Machdesign` (Makefile.PL, MANIFEST, `lib/`, `t/`; never published). It calls the C library
with `FFI::Platypus`; `lib/Math/RiceMath/Machdesign/Native.pm` is the only code that calls the library, and it has no code for a single
function. `tools/gen_perl.py` writes `lib/Math/RiceMath/Machdesign/Generated.pm` (the call table, the functions and the error names) and the
function list of `perl/README.md` (the page has the mark `<!-- user-page -->`) from `capi/include/ricemath_machdesign.h`; the gate fails when
they differ. The settings parser is the one of the C library. The gate runs perlcritic and perltidy with `perl/.perlcriticrc` and
`perl/.perltidyrc`, then `prove perl/t` (reference data, `spec/config_cases.tsv`, one invalid input for each function, a coverage test of
the header, and the example of the page). A missing tool or Perl module (`FFI::Platypus`, `FFI::CheckLib`) is an error.

## Kotlin, PHP, Swift and Visual Basic packages (kotlin/, php/, swift/, vb/)

Each folder has its package, its tests, its page (`README.md`) and its own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`. `tools/gate.sh` runs the `gate.sh` of a folder when it exists.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| the functions a language does not have yet | `tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with `python3 -I tools/check_language_functions.py --write` |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge conflict in tools/language_gaps.txt or in tools/language_gaps/: take the version of the base (when the base does not have the file, `git rm` it), then run `python3 -I tools/check_language_functions.py --write`. Never join both sides: this brings back lines of finished functions.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); it never uses `include_str!` or `read_to_string` on a joined file, so `cargo test --offline` passes in a fresh clone where `tools/parts.py --write` never ran.
