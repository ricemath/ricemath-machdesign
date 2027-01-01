# ricemath-machdesign

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: failure criteria, fatigue, contact, bolts, springs, shafts and joints with uncertainty.

This library holds the short formulas of machine design: stress states and failure criteria, fatigue life, Hertz contact, bolted joints, springs, shafts, gears, bearings, cracks, press fits, welds, power screws and clutches.

## Install

There is no release yet, so `cargo add ricemath-machdesign` does not work yet. Until the first release, use the source folder: add a `path` dependency on it.

```toml
[dependencies]
ricemath-machdesign = { path = "../ricemath-machdesign" }
```

For a target without the standard library, disable the default `std` feature:

```toml
[dependencies]
ricemath-machdesign = { path = "../ricemath-machdesign", default-features = false }
```

The `std` feature implements `std::error::Error` for the error types; without it, the crate uses `no_std`. The optional `simd` feature enables SIMD kernels for batch calls.

## Quick start

This program gives the first natural frequency of a helical spring (surge), with the standard deviation of the result.
Each input of 1 % standard deviation is a `Measured` number. An exact input has no standard deviation.

```rust
use ricemath_machdesign::Measured;
use ricemath_machdesign::spring::{EndHold, helical_spring_surge_frequency_u};

fn main() {
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let f = helical_spring_surge_frequency_u(
        EndHold::BothHeld,
        Measured::exact(80e9),
        m(0.002),
        m(0.016),
        Measured::exact(10.0),
        Measured::exact(7850.0),
    )
    .unwrap();
    println!("surge = {f} Hz");
}
```

It prints:

```text
surge = 280.6760327332779 +/- 6.276106888465654 Hz
```

## Functions

The list of the functions, with their units, is in [docs/pages/functions.md](docs/pages/functions.md).

Worked examples from daily design work, with the Rust and Python programs and their results, are in [docs/pages/examples.md](docs/pages/examples.md).

Find a calculation by task in the [how-to guides](docs/guide/index.md).

To carry a standard deviation through a call, read [numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md).

## Why

Reports and student projects write these formulas again, with the constants typed by hand. Then two results from
"the same" relation can differ, and a reader cannot see why. This library does three things about that:

1. **You can see and change each constant.** A function holds only the form of a formula. Each number that a
   paper measured, fitted or chose is a setting with its citation. You change it as an attribute in your program,
   in a section `machdesign:` of a `.yml` file, or with a `RICEMATH_MACHDESIGN_*` line of a `.env` file.
2. **Each result can have its uncertainty.** Each number is measured (a value and a standard deviation) or
   exact. The simple call uses plain numbers. One more call gives the standard deviation of the result, and for an
   estimate from a fitted relation you get the parts apart: from your inputs, from the coefficients of the
   relation, and the intrinsic scatter.
3. **It is small.** Rust, `no_std`, no memory allocation, one dependency (`libm`). Packages for Python and other
   languages use the same core, so each language gives the same numbers.

A C library (`capi/`) has the same functions, including batch calls for arrays; see `docs/c-api.md`. A WebAssembly build (`wasm/`) exports the same calls; see `docs/wasm.md`. The C# assembly `Ricemath.Machdesign` (folder `csharp/`) calls the C library; see `csharp/README.md`. The Java package `com.ricemath.machdesign` (`java/`) calls the C library with the Foreign Function and Memory API (Java 22 or later); see `java/README.md`. A Perl package `Math::RiceMath::Machdesign` (`perl/`) calls the C library with `FFI::Platypus`; see `perl/README.md`. A MATLAB and GNU Octave package (`matlab/`) calls the C library through one MEX file; see `matlab/README.md`. An add-in for Excel (`excel-xll/`) has the same functions as worksheet functions; see `excel-xll/README.md`. Excel (Office.js) has the same functions in the namespace `RICEMATH.MACHDESIGN`; see `excel/README.md`. An Ada library (`ada/`, spring, contact, bolt, joint, stress, drive, fracture and fatigue functions, the settings, and the forms with a standard deviation for the spring, bolt, stress, fatigue, fracture, drive and joint functions) is described in `ada/README.md`. A Go library (`go/`, the modules spring, contact, bolt, stress, fatigue, drive, fracture and joint so far; standard library only) is described in `go/README.md`.

The library also runs on small processors without an operating system (tested build: ARM Cortex-M4F and M7, Rust target `thumbv7em-none-eabihf`).

The library can write its full settings as text, with the citation of each value, and a short fingerprint of
them. You can print the fingerprint in a paper or attach the text, so that a reader can repeat the calculation.

The Python package `pyrmathmachdesign` (folder `python/`) reads the settings from `ricemath.yml`, `.env` and the
environment variables `RICEMATH_CONFIG` and `RICEMATH_MACHDESIGN_*`; see `python/README.md`. The Fortran package (folder `fortran/`, built with `fpm`) has a subroutine for each call; see `fortran/README.md`. The C# `Settings` class does the same from a file, `.env` text and variables; see `csharp/README.md`. The COBOL package (folder `cobol/`, GnuCOBOL) calls each function of the C library with `CALL "rm_machdesign_..."`; see `cobol/README.md`.

## When not to use this library

These are calculation aids. They do not replace the governing standard, tests or the review of a licensed engineer. Do not use
these results as the only basis for the safety of people.

## Release notes

No version is published yet. The first release will have the stress, fatigue, contact, bolt, spring, shaft, gear,
bearing, fracture, drive and joint functions, with settings and uncertain numbers, and packages for other languages.
The full list of changes is in [CHANGELOG.d](CHANGELOG.d/).

## Licence

MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.
Copyright (c) 2026 Kevin J. Rice.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
