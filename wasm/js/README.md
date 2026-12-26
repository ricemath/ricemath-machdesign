<!-- user-page -->
# @ricemath/machdesign

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#vb)

Machine design formulas for JavaScript and TypeScript: failure criteria, fatigue, contact, bolts, springs,
shafts, gears, bearings, fracture and joints. Each call takes plain numbers and gives plain numbers, or an
uncertain result when you give a number with a standard deviation. The mathematics is the Rust crate
`ricemath-machdesign`, built to WebAssembly; the results have the same bits. Units are SI (Pa, m, N, rad).
The same functions are in C# (`csharp/README.md`), in Excel (Office.js) as custom functions (`excel/README.md`), in Java (`java/README.md`) and in Python (`python/README.md`).

## Start

The package reads no file and no environment. Give it the bytes of `machdesign.wasm`:

```js
// example
import { readFileSync } from "node:fs";
import { init, vonMisesSafetyFactor, boltTorque, Settings, MachDesignError } from "@ricemath/machdesign";

await init(readFileSync(new URL("./machdesign.wasm", import.meta.url)));

// Named arguments (the Rust argument names, in camelCase) or plain arguments.
const n = vonMisesSafetyFactor({ sigmaXx: 80e6, sigmaYy: -20e6, sigmaZz: 30e6, sigmaXy: 25e6, sigmaYz: -10e6, sigmaZx: 15e6, sy: 350e6 });
console.log(n.safetyFactor.toFixed(3), n.noLoad);

// A { value, stdDev } argument gives an uncertain result.
const t = boltTorque({ k: 0.2, d: 0.01, force: { value: 1e4, stdDev: 100 } });
console.log(t.value.toFixed(1), t.stdDev.toFixed(2));

// Settings: a value and a standard deviation for each key.
const settings = new Settings().set("constants.gravitational_constant", 6.7e-11, 1e-14);
console.log(settings.get("constants.gravitational_constant"));

// An error has kind, argument and reason.
try {
  boltTorque(0.2, 0.01, -1);
} catch (e) {
  if (e instanceof MachDesignError) console.log(e.kind, e.argument);
}
```

The example prints:

```text
3.440 false
20.0 0.20
{ value: 6.7e-11, stdDev: 1e-14 }
OutOfRange force
```

## Settings

`Settings` has `get(key)`, `set(key, value, stdDev)`, `setFraction`, `setNamed(key, setKey)`,
`Settings.fromYaml(text)`, `Settings.fromEnvText(text)`, `applyEnv(object)`, `yaml()`, `validate()` and
`fingerprint()` (a `bigint`). The package does not read a config file or `process.env`. In Node, these two lines do it:

```js
const settings = Settings.fromYaml(readFileSync("machdesign.yml", "utf8"));
settings.applyEnv(process.env);
```

Give a `Settings` to the calls that end in `With` (for example `enduranceLimitEstimateWith(settings, sut)`) and to the batch calls.

## Calls

- A call that has one result gives a number; a call with several results gives an object (`{ safetyFactor, noLoad }`).
- A `{ value, stdDev }` in any argument gives `{ value, stdDev, warning }`. A second argument `{ correlation }` gives the gradient too.
- A batch call (`boltTorqueBatch({ k, d, force })`) gives `{ values, firstBad }`; an invalid element is NaN.
- Optional numbers are `null` (a flat plane in `hertzSphereContact`). Enum arguments take a number or a name
  (`"squared"`, `"oneFree"`, `"ball"`).
- An error is a `MachDesignError` with `kind`, `argument` and `reason`; a config text error is a `ConfigError` with the line.
- The module memory goes back after each call, also after an error.
- Open: `parisCyclesWithGeometry` (it needs a function pointer) is not in this package.

The types are in `index.d.ts` (strict mode).

An add-in for Excel with the same functions is in `excel-xll/` (see `excel-xll/README.md`).

When not to use this: a design that can hurt a person and has no tests, a part with a crack or notch that is not in the
formulas, or a load that changes with time and is not in the fatigue formulas.

Licence: MIT OR Apache-2.0.

The same library is also available for Python (`python/README.md`), Fortran (`fortran/README.md`), COBOL (`cobol/README.md`), Perl (`perl/README.md`), MATLAB and GNU Octave (`matlab/README.md`) and Go (`go/README.md`, spring and contact functions so far).

An Ada library with the same function names is in `ada/` (see `ada/README.md`).

## Release notes

- Unreleased: the first version of the JavaScript and TypeScript package. No version is published yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
