<!-- user-page -->
# ricemathmachdesign (R)

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The package calls a C library; the calculations are the ones of the Rust crate. All units are SI.

## Install

The package is not on CRAN. Build the C library first, then install from the folder `r/`
(`RM_R_CAPI_LIB` is the path of the static library):

```sh
cargo build --release -p ricemath-machdesign-capi
RM_R_CAPI_LIB=$PWD/target/release/libricemath_machdesign_capi.a R CMD INSTALL r
```

## A call

Each function takes vectors (they are recycled) and the arguments `settings` and `std_dev`.

```r
library(ricemathmachdesign)
von_mises_stress(c(100e6, 200e6), 0, 0, 0, 0, 0)
bolt_torque(0.2, c(0.01, 0.02), 1000)
```

A function with more than one result gives a data frame:

```r
mohr_circle_2d(100e6, 0, 20e6)
```

## An uncertain result

`std_dev` is a named vector or list (the names are the arguments), or an unnamed list in the order of the inputs.
The result is a list with `value`, `std_dev` and `warning` (`NA` when there is none).

```r
r <- bolt_torque(0.2, 0.01, 1000, std_dev = c(k = 0.02))
r$value
r$std_dev
```

## Settings

`settings()` gives the defaults. When the package is loaded it reads the file of the variable `RICEMATH_CONFIG`
and the variables `RICEMATH_MACHDESIGN_*`, and no other file. A settings object is never changed in place.

```r
s <- settings_from_env(c(RICEMATH_MACHDESIGN_CONE_HALF_ANGLE = "0.6"))
endurance_limit_estimate(600e6, settings = s)
head(describe_settings(s), 3)
cat(substr(settings_yaml(s), 1, 40))
set_default_settings(s)
```

`settings_from_file(path, base)`, `settings_from_env(environ, base)`, `set_default_settings(settings)`,
`settings_yaml(settings)` and `describe_settings(settings)` work as the methods of the Python package. The text
parser is the one of the C library.

## Errors

An error is a condition of class `ricemath_machdesign_error` with the fields `kind`, `argument` and `reason`
(a settings text adds `line`, a file adds `file`).

```r
e <- tryCatch(von_mises_stress(NaN, 0, 0, 0, 0, 0), ricemath_machdesign_error = function(e) e)
e$kind
e$reason
```

## Open

The functions that take arrays, a callback, a struct or optional pointers (`bolted_joint`, `clamped_member_stiffness`,
`hertz_*_contact`, `marin_endurance_limit`, `palmgren_miner_damage`, `paris_cycles_with_geometry`,
`fillet_weld_group_stress`) and the correlation-matrix calls are not in this package: the table of
docs/language-coverage.md gives the reason of each. The batch calls are the plain functions, which take vectors.
The functions `settings_validate(settings)`, `settings_fingerprint(settings)` (16 hex digits),
`settings_set_fraction(key, num, den, settings)` and `settings_set_named(key, set_key, settings)` work on a copy.

## Release notes

- Unreleased: vector calls, uncertain results, settings validation, exact-fraction and named-set updates, and settings fingerprints.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
