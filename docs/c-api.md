# C library

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

The C library has the plain calls, the calls with a settings block (`_with`), the calls with
uncertainty (`_u`, `_propagate`) and the batch calls (`_batch`). The header is
`capi/include/ricemath_machdesign.h`; it is written by `tools/gen_capi.py` and lists every function with its
arguments. The Rust functions are the reference: each C call gives the same bits.

## Other languages

The C# assembly `Ricemath.Machdesign` (`csharp/`) calls this library with `LibraryImport`. See `csharp/README.md`.

## Build and link

```sh
cargo build --release -p ricemath-machdesign-capi          # offline: add --offline --locked
cc -std=c99 -Icapi/include prog.c target/release/libricemath_machdesign_capi.a -lpthread -ldl -lm -o prog
```

The build gives a static library (`.a`) and a shared library (`.so`, `.dylib` or `.dll`) in `target/release/`.
The shared library does not name the build folder: on Linux its SONAME is `libricemath_machdesign_capi.so`, and on macOS its install name is `@rpath/libricemath_machdesign_capi.dylib`, so a program finds it through an rpath or a standard folder.
Add `--features simd` to the `cargo build` command to use the SIMD feature of the root crate; the
results have the same bits. No function allocates memory, keeps state between calls, or lets a panic cross
the boundary.

## Status and detail

Each call returns an `int32_t` status. 0 (`RM_MACHDESIGN_OK`) is success. After an error the output
arguments are unchanged. Each call also takes a `rm_machdesign_detail *detail`, which can be `NULL`. On an
error it gets the `kind` (the same number as the status), the `argument` name (`argument` and `argument_len`,
not NUL-terminated) and, for a settings text, the `line`, `start` and `end` of the fault.

| Status | Name | Meaning |
|---|---|---|
| 0 | `RM_MACHDESIGN_OK` | success |
| 1 | `RM_MACHDESIGN_NULL_POINTER` | a required pointer is null |
| 2 | `RM_MACHDESIGN_INTERNAL` | a panic was caught |
| 3 | `RM_MACHDESIGN_BAD_UTF8` | a text argument is not UTF-8 |
| 4 | `RM_MACHDESIGN_BAD_ARGUMENT` | misaligned pointer, index or enum value out of range |
| 5 | `RM_MACHDESIGN_LENGTH_MISMATCH` | a batch output buffer has another length than the inputs |
| 10, 11, 12 | `..._OUT_OF_RANGE`, `..._NOT_FINITE`, `..._BAD_SETTING` | the errors of the Rust call |
| 20, 21, 22 | `..._BAD_STD_DEV`, `..._BAD_CORRELATION`, `..._UNAVAILABLE` | the errors of the uncertainty forms |
| 30 to 39 | `RM_MACHDESIGN_CONFIG_...` | the errors of a settings text, in the order of the Rust enum |
| 99 | `RM_MACHDESIGN_UNKNOWN_ERROR` | an error kind that this library does not know |

## The settings block

A settings block is memory that the caller owns. Its size is `rm_machdesign_settings_size()` and its
alignment is `rm_machdesign_settings_align()` (at most 512 bytes and 16 in this version). Write the defaults
with `rm_machdesign_settings_default(block, &detail)`, then change the block:

- `rm_machdesign_settings_apply_yaml(block, text, text_len, &applied, &detail)` applies a `.yml` text.
- `rm_machdesign_settings_set`, `_set_fraction` and `_set_named` change one setting; `_get` reads one.
- `rm_machdesign_settings_apply_env_text` and `_apply_env_var` apply the environment form.
- `rm_machdesign_settings_yaml` writes the block as text; `_fingerprint` and `_validate` check it.

A text argument is a pointer and a byte length; no NUL byte is needed. Example of a `.yml` text:

```yaml
machdesign:
  constants.speed_of_light: 3e8
```

The keys are the keys of `spec/settings.tsv`. A block is not safe to share between threads that change it;
give each thread its own block. Calls that only read a block can share it.

## Calls

Each function name is `rm_machdesign_<name>`; the arguments are `double` in SI units (m, kg, s, N, Pa, K,
rad). An argument with another unit has the unit in its name. The results go to `out_...` pointers. The
inputs of the `_u` calls are `rm_machdesign_measured` records (value and standard deviation).
`docs/pages/functions.md` lists the formulas and the units of each function.

### Complete program

This program sets one setting from `.yml` text, makes a batch call and checks the status. The output is
after it.

```c
/* Complete example: a settings block from .yml text, a batch call and a status check.
   Built and run by tools/gate.sh; the output is compared with capi/examples/batch.expected. */
#include <stdio.h>
#include "ricemath_machdesign.h"

int main(void)
{
    static const char yml[] = "machdesign:\n  constants.speed_of_light: 3e8\n";
    uint8_t block[512] __attribute__((aligned(16)));
    rm_machdesign_detail d;
    size_t applied = 0, bad_index = 0, i;
    int32_t bad_status = 0, st;
    double sut[4] = {600e6, 1000e6, -1.0, 2000e6};
    double se[4] = {0, 0, 0, 0};
    double short_out[3] = {0, 0, 0};

    if (rm_machdesign_settings_size() > sizeof block) return 1;
    st = rm_machdesign_settings_default(block, &d);
    if (st != RM_MACHDESIGN_OK) return 1;
    st = rm_machdesign_settings_apply_yaml(block, (const uint8_t *)yml, sizeof yml - 1, &applied, &d);
    printf("apply_yaml status %d, %zu setting(s)\n", st, applied);

    st = rm_machdesign_endurance_limit_estimate_batch(block, sut, 4, se, 4, &bad_index, &bad_status, &d);
    printf("batch status %d, first bad index %zu, its status %d\n", st, bad_index, bad_status);
    for (i = 0; i < 4; i++) {
        if (se[i] != se[i]) printf("se[%zu] = invalid\n", i);
        else printf("se[%zu] = %.1f MPa\n", i, se[i] / 1e6);
    }

    st = rm_machdesign_endurance_limit_estimate_batch(block, sut, 4, short_out, 3, NULL, NULL, &d);
    printf("length error status %d (argument %.*s), output unchanged: %s\n", st, (int)d.argument_len,
           (const char *)d.argument, short_out[0] == 0 ? "yes" : "no");
    return 0;
}
```

```text
apply_yaml status 0, 1 setting(s)
batch status 0, first bad index 2, its status 10
se[0] = 300.0 MPa
se[1] = 500.0 MPa
se[2] = invalid
se[3] = 700.0 MPa
length error status 5 (argument out), output unchanged: yes
```

### Batch calls

A batch call takes one pointer for each input, one length `len`, and a result buffer `out` with its length
`out_len`:

```c
int32_t rm_machdesign_tresca_stress_batch(const double *s1_pa, const double *s2_pa, const double *s3_pa,
    size_t len, double *out, size_t out_len,
    size_t *out_first_bad_index, int32_t *out_first_bad_status, rm_machdesign_detail *detail);
```

| Function | Inputs (all `const double *`, each `len` values) | Result for each element |
|---|---|---|
| `rm_machdesign_octahedral_shear_stress_batch` | `s1_pa, s2_pa, s3_pa` | octahedral shear stress, Pa |
| `rm_machdesign_tresca_stress_batch` | `s1_pa, s2_pa, s3_pa` | Tresca stress, Pa |
| `rm_machdesign_helical_spring_stress_batch` | `force_n, d_mean_m, d_m` | spring shear stress, Pa |
| `rm_machdesign_helical_spring_rate_batch` | `g_pa, d_m, d_mean_m, na` | spring rate, N/m |
| `rm_machdesign_bolt_torque_batch` | `k, d_m, force_n` | torque, N m |
| `rm_machdesign_gear_tooth_bending_stress_batch` | `wt_n, b_m, m_m, y, k` | bending stress, Pa |
| `rm_machdesign_endurance_limit_estimate_batch` | `settings` block first, then `sut_pa` | endurance limit of a test bar, Pa |

Rules:

- `out_len` must equal `len`. When it does not, the status is `RM_MACHDESIGN_LENGTH_MISMATCH`, `detail`
  names the argument, and `out` is unchanged. A null pointer gives `RM_MACHDESIGN_NULL_POINTER` (null is
  allowed when `len` is 0).
- An element with an invalid input gets NaN in `out`. The call goes on and returns 0. The index of the first
  such element goes to `*out_first_bad_index` and its status to `*out_first_bad_status`; when all elements
  are valid they are `SIZE_MAX` and 0. Both pointers can be `NULL`.
- Each result has the same bits as the plain call (`rm_machdesign_tresca_stress` and so on).
- The call is thread-safe; each thread uses its own settings block.

## Other languages

The Java package in `java/` (`com.ricemath.machdesign`) calls this library with the Foreign Function and Memory API.
`tools/gen_java.py` writes its calls from the header. The Python package in `python/` and the JavaScript package in
`wasm/js/` use the same header. A call that needs a function pointer (`paris_cycles_with_geometry`) is not in the Java package.

## Example

`capi/examples/batch.c` builds a block, applies a `.yml` text, runs a batch call with one invalid element,
and shows the length error. It prints:

```
apply_yaml status 0, 1 setting(s)
batch status 0, first bad index 2, its status 10
se[0] = 300.0 MPa
se[1] = 500.0 MPa
se[2] = invalid
se[3] = 700.0 MPa
length error status 5 (argument out), output unchanged: yes
```

The Perl package in `perl/` (`Math::RiceMath::Machdesign`) calls this library with `FFI::Platypus`; `tools/gen_perl.py` writes its
call table from this header, and a call that needs a function pointer (`paris_cycles_with_geometry`) is not in it. See `perl/README.md`.

## Excel (Office.js)

The Excel (Office.js) package in `excel/` has the same calls, one function for each call, in the namespace `RICEMATH.MACHDESIGN`. It uses the C header as the list of functions and the C parser for settings. See `excel/README.md`.

The Fortran package (`fortran/`) calls these functions through `iso_c_binding`; `tools/gen_fortran.py` writes its calls from this header. See `fortran/README.md`.

The COBOL package (`cobol/`) calls these functions directly with `CALL "rm_machdesign_..."` (GnuCOBOL, `cobc -x -fstatic-call`); `tools/gen_cobol.py` writes its copybook of codes, its replay programs and its function list from this header. See `cobol/README.md`.

The Go library (`go/`) is a pure Go port and does not call this library. It has the same function names in PascalCase and the same error kinds. See `go/README.md`.

## MATLAB and GNU Octave

The folder `matlab/` has a package `ricemath.machdesign` over this library. One MEX file (`matlab/src/ricemath_mex.c`) calls the functions; `tools/gen_matlab.py` reads this header and writes the table of the MEX file and one .m file for each scalar function. See `matlab/README.md`.

## C archives

A tag `v*` builds one archive for each platform (workflow `c-release.yml`); only a tag publishes it. To use one:

```sh
tar xzf ricemath-machdesign-capi-<version>-<target>.tar.gz     # .zip on Windows
cc -std=c99 -I ricemath-machdesign-capi-<version>-<target>/include prog.c \
   -L ricemath-machdesign-capi-<version>-<target>/lib -lricemath_machdesign_capi -lpthread -ldl -lm -o prog
```

The `include/` folder holds `ricemath_machdesign.h`; `lib/` holds the static and the shared library. On
Windows link `ricemath_machdesign_capi.dll.lib` and keep the `.dll` next to the program.

## Excel add-in

The folder `excel-xll/` has an Excel add-in (an XLL file) over the static C library. Each plain call that takes numbers
is a worksheet function `MACHDESIGN_<NAME>`; each `_propagate` form is `MACHDESIGN_<NAME>_U`. The list of calls that
are not in the add-in is `excel-xll/generated/open.tsv`. See `excel-xll/README.md`.

Ada: the spring functions are in `ada/` (see `ada/README.md`). Settings and calibrations are not in the Ada library yet.

## Release notes

- Unreleased: the C library is not published yet. It has the plain calls, the `_with` calls, the `_u` and `_propagate` calls and the batch calls.

## Technical notes

`tools/gen_csharp.py` reads the
header and writes its calls (`csharp/generated/`); the gate fails when a file differs.

The C example is `capi/examples/batch.c`. The gate builds it and compares its output with `capi/examples/batch.expected`.

`go/coverage_test.go` reads this header to find the functions that a ported module must have.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
