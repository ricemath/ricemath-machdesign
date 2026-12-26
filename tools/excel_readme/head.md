<!-- user-page -->
# RICEMATH machdesign for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#vb)

Machine design formulas as Excel functions: failure criteria, fatigue, contact, bolts, springs, drives,
fracture and joints. Each function takes plain numbers and gives plain numbers. A function with the ending `_U`
takes a standard deviation for each input and gives an uncertain result. The mathematics is the Rust library
`ricemath-machdesign`, built to WebAssembly; the results have the same bits as the other languages.
Units are SI (Pa, m, N, rad, K).

## Install

You need Node.js 18 or newer, `tsc` (TypeScript 5) and the file `machdesign.wasm`.
Work in the source folder of the library.

1. Build the WebAssembly file: `sh wasm/build.sh`. The last line it prints is the path of the file.
2. Build the package: `tsc -p excel`. The result is the folder `excel/dist`.
3. Serve `excel/dist`, the file `excel/generated/functions.json` and `machdesign.wasm` from one address
   (for example `https://localhost:3000`).
4. In Excel, add the add-in with the file `excel/generated/manifest.xml`.
5. In the script of the page, call `start(fetch("machdesign.wasm"))` from `excel/dist/office.js`.

The functions are in the namespace `RICEMATH.MACHDESIGN`. Type `=RICEMATH.MACHDESIGN.` in a cell to see them.

## Example

The torque of a bolt is `T = K d F`. In the cells of a sheet:

```excel
=RICEMATH.MACHDESIGN.BOLT_TORQUE(0.2, 0.01, 10000)
-> 20
=RICEMATH.MACHDESIGN.BOLT_TORQUE_U(0.2, 0.01, 10000, 0, 0, 100)
-> 20, 0.19999999999999998, ""
=RICEMATH.MACHDESIGN.VON_MISES_STRESS(80e6, -20e6, 30e6, 25e6, -10e6, 15e6)
-> 101734949.74687903
```

The first result is a number of N m. The second is one row with three cells: value, std_dev and note.
The note is empty when the result has no warning.

## Ranges

Give a range in place of a number and the function gives an array of the same shape. A range for a list
input (for example the layers of a joint) is the data of the list.

## Errors

A bad input gives `#VALUE!` when the input is of the wrong kind (for example text in place of a number),
and `#NUM!` when the number is not allowed (for example a negative diameter or a value that is not finite).
The message has the name of the argument: `#NUM! OutOfRange (d_m)`.

## Uncertain numbers

`NAME_U(values..., standard deviations..., correlation)`: give the inputs, then one standard deviation for each
input (0 for an exact input), then an optional square matrix of correlations. The result is value, std_dev
and note. The note names a warning such as `NearLimit` or `OutsideCalibration`, or it is empty.
A negative standard deviation or a matrix that is not a correlation matrix gives `#NUM!`.
A matrix of the wrong size gives `#VALUE!`.

## Settings

A function that uses a constant of a paper takes a last optional argument `settings`: the config text.
Excel has no file and no environment, so you give text:

- `SETTINGS_DEFAULT()` gives the default settings as config text.
- `SETTINGS_FROM_YAML(text)`: the text of a `.yml` file with the section `machdesign`; gives config text.
- `SETTINGS_FROM_ENV(text)`: lines `NAME=value`, also the names `RICEMATH_MACHDESIGN_*`; gives config text.
- `SETTINGS_SET_DEFAULT(text)`: use this config text when a call has no `settings`; an empty text gives back the
  defaults. The result is the fingerprint of the settings.
- `SETTINGS_YAML(settings)`: the settings written as config text.
- `SETTINGS_GET(key, settings)`: the value and the standard deviation of a key.
- `SETTINGS_DESCRIBE(settings)`: a table with key, value, std_dev, unit, source and origin.

In TypeScript, `settingsFromEnv(process.env)` reads the variables `RICEMATH_MACHDESIGN_*` of an environment object.
The settings are checked by the same parser as the C library: a bad line gives `#VALUE!` with its reason.

