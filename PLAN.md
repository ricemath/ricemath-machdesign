# ricemath-machdesign plan

## Purpose

This library holds the short formulas of machine design: stress states and failure criteria, fatigue life, Hertz contact, bolted joints, springs, shafts, gears, bearings, cracks, press fits, welds, power screws and clutches.

Users: design engineers and students who check a part by hand or in a spreadsheet, and teachers.

## The rule of the design

A function holds only the form of a formula. Each number that a paper measured, fitted or chose is data: a physical constant, a choice, or a calibration set (the fitted coefficients of one relation from one paper, with a key). The user sets a number in one of three ways: an attribute of the `Settings` record, a section `machdesign:` of a `.yml` file, or a `RICEMATH_MACHDESIGN_*` line of a `.env` file or the environment. `spec/settings.md` is the full rule.

Each number is measured (a value and a standard deviation) or exact. Each function has a plain call for a novice and calls that give the standard deviation of the result. An estimate from a calibration gives its uncertainty in three parts: from the inputs, from the coefficients, and the intrinsic scatter of the relation. `spec/uncertainty.md` is the full rule.

Where two papers give different forms or numbers for one quantity, both are named sets. The documentation says which paper each set follows. The library does not say which one is right.

## Units

SI everywhere: m, kg, s, N, Pa, rad, K. Another unit is in the name of the argument.

## Modules

| Module | Contents |
|---|---|
| `error, uncertain, settings, config` | the error type, the types of `spec/uncertainty.md`, `Settings`, `Constants` and the config text of `spec/settings.md` |
| `stress` | stress transformation, principal stresses and static failure criteria |
| `fatigue` | endurance limit, finite life and fatigue safety factors |
| `contact, bolt, spring` | Hertz contact, bolted joints and helical springs |
| `drive` | shaft diameter, spur gear stresses and rolling bearing life |
| `fracture` | notch factors, crack growth and multiaxial fatigue |
| `joint` | curved beams, press fits, fillet welds, power screws and clutches |

## Tasks (a chain, in this order)

| Task | Work |
|---|---|
| `MACH-SETTINGS-AND-CONFIG-TEXT-RS` (done) | settings, cited constants and the config text forms |
| `MACH-EXACT-NUMBERS-STAY-EXACT-RS` | exact numbers: fractions in code and config text, and the gate check |
| `MACH-STRESS-STATES-AND-STATIC-FAILURE-RS` (done) | stress transformation, principal stresses and static failure criteria |
| `MACH-FATIGUE-LIFE-AND-SAFETY-FACTORS-RS` (done) | endurance limit, finite life and fatigue safety factors |
| `MACH-CONTACT-BOLTS-AND-SPRINGS-RS` (done) | Hertz contact, bolted joints and helical springs |
| `MACH-SHAFTS-GEARS-AND-BEARINGS-RS` (done) | shaft diameter, spur gear stresses and rolling bearing life |
| `MACH-NOTCHES-CRACKS-AND-MULTIAXIAL-FATIGUE-RS` (done) | notch factors, crack growth and multiaxial fatigue |
| `MACH-CURVED-BEAMS-FITS-WELDS-AND-SCREWS-RS` (done) | curved beams, press fits, fillet welds, power screws and clutches |

After the chain: the batch calls, then the other languages (C, Python and JavaScript first) and the user pages with worked examples.

## Batch calls and SIMD

A batch call takes one slice for each input and writes the results into a slice of the caller. Its results have the same bits as the plain function. The batch task writes these calls after the chain above. Candidates:

- each function that a user calls for a table of loads or sizes, or for a Monte Carlo sample.

A SIMD kernel (feature `simd`, off by default) is written only where a measurement shows a gain. A formula that is one or two `libm` calls for each element gives no gain; the benchmark page states the measured numbers in both cases.

## Not in this library

- Beam reactions, shear, moment and deflection: ricemath-beams. Section properties: ricemath-sections. Buckling: ricemath-stability. Vibration: ricemath-dynamics.
- Tables of materials, AGMA factor charts and stress concentration charts: the caller gives the factor.
- Finite element analysis.
- Any formula that could not be read with certainty in its source. The expansion note of each task names them.

## Later

Search of 2026-12-25 for a function or calibration set whose only named source is a paid standard: none found (spec/calibrations/shipped.tsv has no rows; no function cites ISO, IEC, ASTM, ASME or AGMA). A later one is named here with the reason "only a paid standard; closed by the owner's decision of 2026-12-25".
- Fitted coefficients that a task left out, when a source that can be read has them.
- The Python package: the settings loader, the function wrappers, `describe()`, the batch calls, the wheel contract test and the user page are done (`python/`); recipe pages are open.
- The R package (`r/`): settings, scalar functions with `std_dev`, errors, tests in the gate and the user page are done; arrays, callbacks, structs, correlation and batch calls are open.
- JavaScript package: `wasm/js/` is done (calls, `Settings`, errors, types, user page). Not done: publishing, a bundler build, and `parisCyclesWithGeometry`.
