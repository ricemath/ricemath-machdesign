# Settings

A function of this library holds only the form of a formula. A number that a paper measured, fitted or chose is a
setting with a citation. You can change each setting in three ways. The built-in defaults are in `Settings::DEFAULT`.

## 1. In code

```rust
use ricemath_machdesign::{Measured, Settings};

let mut settings = Settings::DEFAULT;
// Replace one number (it becomes exact unless you give a standard deviation):
settings.set("constants.speed_of_light", Measured::exact(3.0e8)).unwrap();
// Select a named set (it replaces the whole set):
settings.set_named("constants", "codata2022").unwrap();
// Or change the public field:
settings.constants.planck_constant = Measured::exact(6.626e-34);
settings.validate().unwrap();
```

`Settings::get(key)` reads a setting. The key of a number is `field.coefficient` (for example
`constants.gravitational_constant`). The key with `_sd` at the end is its standard deviation.

## 2. In a `.yml` file

The library reads text; the program reads the file (see `examples/read_config.rs`) and calls `apply_yaml`.

```yaml
machdesign:
  constants: codata2022                  # a named set
  constants.gravitational_constant: 6.7e-11
  constants.gravitational_constant_sd: 1e-14   # without this line the number is exact
  constants:                             # the same with a block (at most two levels)
    set: codata2022
    speed_of_light: 3e8
```

Rules: a `#` after a space starts a comment; indentation is spaces only; one optional `---` line at the top;
sections of other libraries are ignored; a value is a finite number or a word, in quotes or not. Lists, `{}`,
anchors, tags and multi-line strings are not accepted. A named set is applied first, then the single numbers, in any
order of the lines. A number without `_sd` gets the standard deviation 0.

## 3. In a `.env` file or the environment

```sh
RICEMATH_MACHDESIGN_CONSTANTS=codata2022
RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT=3e8
RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT_SD=1
```

A `.` of a key is written as two underscores. `export ` before a name, quotes around a value and spaces around it
are accepted. Lines of other programs are ignored. `apply_env_text` reads the text of a file; `apply_env_var` takes
one name and value and gives `false` for a name that is not for this library.

## Written text and fingerprint

`settings.yaml()` writes all settings as the text of section 2, each line with its citation key.
`Settings::from_yaml(text)` reads it back to equal settings. `settings.fingerprint()` is FNV-1a (64 bit) of that
text; it names a set of settings in a paper or a log. It is not a security hash.

## Errors

An `apply` call that gives an error changes nothing. The `ConfigError` has the kind, the line (first line 1; 0 for
`set`) and the byte range `start..end` of the key or value that is wrong.

| Kind | Meaning |
|---|---|
| `UnknownKey` | The key is not a setting (a spelling mistake never changes a result silently). |
| `UnknownSet` | The set name is not a named set of that field. |
| `BadNumber` | The value is not a finite number (`nan`, `inf` and words are refused). |
| `OutOfRange` | The value is outside its range (the constants are above 0). |
| `NegativeStdDev` | A standard deviation is negative. |
| `BadSyntax` | The text is not in the accepted form (tab in the indentation, bad quote, no value). |
| `TooDeep` | A block is deeper than two levels below the section name. |
| `DuplicateKey` | A key occurs two times in the `.yml` text. |
| `DuplicateSection` | The section `machdesign` occurs two times. |
| `NotSupported` | Correct YAML outside the accepted subset (a list, an anchor). |

## The constants

The default set is `codata2022`: the CODATA 2022 recommended values (Mohr, Newell, Taylor, Tiesinga 2024,
arXiv:2409.03787, Table XXXII). It is a choice of this library; you can select another named set when the library
has one. Only the gravitational constant has a standard deviation; the other five are exact.

## Fractions

A number in config text can be a fraction `p/q`: an optional sign, digits, `/`, digits. There is no space, no
decimal point and no exponent. `q` is 1 or more, and `p` and `q` are at most 2^53 in size. The value is the
`f64` nearest to the fraction, rounded one time. Each other text with a `/` is `BadNumber`. A `_sd` line can be
a fraction too.

In the `.yml` form:

```yaml
machdesign:
  constants.gravitational_constant: 1/3
```

In the `.env` form:

```
RICEMATH_MACHDESIGN_CONSTANTS__GRAVITATIONAL_CONSTANT=1/3
```

In code, `Settings::set_fraction` sets an exact value (standard deviation 0):

```rust
use ricemath_machdesign::Settings;
let mut s = Settings::DEFAULT;
s.set_fraction("constants.gravitational_constant", 1, 3).unwrap();
```

`yaml()` writes an exact value as `p/q` when its decimal text has more than 15 significant digits and a fraction
with `q` of at most 100000 gives the same `f64`. Other values are written as decimals.

## In Python

The package `pyrmathmachdesign` has the same settings as the class `Settings`. Each key is an attribute; the C library
parses the text.

```python
from pyrmathmachdesign import Settings, endurance_limit_estimate

s = Settings.from_file("ricemath.yml")        # defaults, then the section `machdesign` of the file
s.apply_environ({"RICEMATH_MACHDESIGN_CONE_HALF_ANGLE": "0.6"})
s.endurance_limit.cap = (6.0e8, 1.0e7)        # a number, or (value, standard deviation), or a Fraction
s.size_factor = "nasa_rp1123"                 # select a named set
print(endurance_limit_estimate(8.0e8, settings=s))
print(s.describe())                           # value, standard deviation, unit, citation, origin of each key
rows = s.describe(as_dict=True)               # the same as a dictionary
```

The origin of a value is `default`, `file <path>, line <n>`, `.env file <path>, line <n>`,
`environment variable <name>` or `program`. At import the module object `settings` reads the file of `RICEMATH_CONFIG`
and then the variables `RICEMATH_MACHDESIGN_*`; a call without `settings=` uses it. See `python/README.md`.

## In C#

The class `Settings` of the assembly `Ricemath.Machdesign` has the same keys: `Settings.FromFile(path)`, `FromYaml(text)`,
`FromEnvText(text)`, `FromEnvironment(variables)`, `Get`, `Set`, `SetFraction`, `SetNamed`, `Yaml()`, `Describe()` and
`Machdesign.SetDefaultSettings(settings)`. A call takes an optional last argument `Settings? settings`. The C library
parses the text. See `csharp/README.md`.

## In Java

The package `com.ricemath.machdesign` has the class `Settings`; the C library parses the text. `new Settings()` has the
defaults; `Settings.fromYaml(text)`, `Settings.fromFile(path)`, `Settings.fromEnvText(text)` and
`Settings.fromEnvironment(System.getenv())` read config text and the variables `RICEMATH_MACHDESIGN_*`. The methods are
`get`, `set`, `setFraction`, `setNamed`, `yaml`, `describe` and `fingerprint`. A function with a `_with` form takes the
settings as its first argument (`enduranceLimitEstimateWith(settings, sut)`); `Settings.setDefault(settings)` sets the
settings of the calls without that argument. See `java/README.md`.

## In Perl

The package `Math::RiceMath::Machdesign` has the class `Math::RiceMath::Machdesign::Settings`; the C library parses the
text. `new` has the defaults; `from_yaml($text)`, `from_file($path)`, `from_env_text($text)` and `from_environment(\%ENV)` read
config text and the variables `RICEMATH_MACHDESIGN_*`. The methods are `get`, `set`, `set_fraction`, `set_named`, `yaml`,
`describe`, `validate` and `fingerprint`. A function takes the option `settings` (`endurance_limit_estimate($sut, { settings => $s })`),
and `Settings->set_default($settings)` sets the settings of the calls without it. See `perl/README.md`.

## In Excel

The add-in in `excel-xll/` takes the settings as YAML text in an optional last argument. The functions
`MACHDESIGN_SETTINGS_YAML`, `_FROM_FILE`, `_FROM_ENV`, `_FROM_ENV_TEXT`, `_SET_DEFAULT`, `_GET` and `_DESCRIBE` write, read and
show the settings. The C library parses the text. See `excel-xll/README.md`.

## Fatigue settings

- `size_factor` (set field, default `nasa_rp1123`): the size factor relations of a shaft. Keys: `size_factor.reference_diameter`,
  `size_factor.exponent`, `size_factor.boundary`, `size_factor.large_coefficient`, `size_factor.large_exponent`.
  Source: NASA RP-1123 equations 21 and 22. `size_factor(&settings.size_factor, d)` uses the field.
- `endurance_limit` (set field, default `nasa_rp1123_endurance`): the rule of thumb for the endurance limit of steel.
  Keys: `endurance_limit.ratio`, `endurance_limit.sut_limit` (Pa), `endurance_limit.cap` (Pa). Source: NASA RP-1123 equation 20.

## Bolted joint settings

- `cone_half_angle` (numeric field, default 30 degrees = pi/6 rad, exact; range 20 to 45 degrees): the half angle of the pressure
  cones of the clamped members. It is a choice of the cone method, not a measurement. `clamped_member_stiffness_with(&settings, ...)`
  and the `_u` and `_propagate` forms use it; `cone_half_angle_sd` adds its standard deviation to the result.

## Bearing settings

- `bearing_exponent_ball` (numeric field, default 3, exact; range 3 to 4): the load-life exponent of a ball bearing in `L10 = (C/P)^a`.
  Source: NASA TP-2013-215305 REV1 equation 8. `bearing_l10_life_with(&settings, BearingKind::Ball, ...)` uses it.
- `bearing_exponent_roller` (numeric field, default 10/3, exact; range 3 to 4): the exponent for a roller bearing. The source reports
  10/3 (Lundberg and Palmgren, 1952) and says that computer codes use 4. It is a choice, not a measurement. `_sd` adds its standard deviation.

## In Excel

A function that uses a constant of a paper takes an optional last argument `settings` (config text). `SETTINGS_DEFAULT`, `SETTINGS_FROM_YAML`, `SETTINGS_FROM_ENV`, `SETTINGS_SET_DEFAULT`, `SETTINGS_YAML`, `SETTINGS_GET` and `SETTINGS_DESCRIBE` are the same calls as in Python. See `excel/README.md`.

## In Fortran

The Fortran package has the same calls as the Python package: `settings_init` (the defaults), `settings_from_file`, `settings_from_env` (the variables `RICEMATH_MACHDESIGN_*`), `settings_set_default`, `settings_to_yaml` and `settings_describe`. The parser is the one of the C library. See `fortran/README.md`.

## In MATLAB and GNU Octave

`settings_set_fraction(block, key, num, den)` sets an exact fraction using scalar `int64` integers.
`settings_fingerprint(block)` returns the settings identifier as a scalar `uint64`.

The calls `settings`, `settings_from_file`, `settings_from_env`, `settings_apply_yaml`, `settings_set`, `settings_get`, `settings_yaml`, `describe`, `default_settings` and `set_default_settings` of the package `ricemath.machdesign` use the same config text, the same keys and the same order of the sources as the Python package. A call takes `'settings', block`. See `matlab/README.md`.

## R

The R package `ricemathmachdesign` (`r/`) reads the file of `RICEMATH_CONFIG` and the variables `RICEMATH_MACHDESIGN_*` when it is loaded, and no other file. `settings()`, `settings_from_file()`, `settings_from_env()`, `set_default_settings()`, `settings_yaml()` and `describe_settings()` work as in Python; a settings object is never changed in place. The parser is the one of the C library. An error is a condition of class `ricemath_machdesign_error` with `kind`, `argument` and `reason`.

Ada: the spring, contact, bolt, joint, stress, drive, fracture and fatigue functions (plain forms, and the `_with` forms that take a `Settings_Record`) are in `ada/` (see `ada/README.md`). The Ada package `Ricemath_Machdesign.Settings` reads settings from a text, a file and the variables `RICEMATH_MACHDESIGN_*`, and writes them as YAML. Uncertain numbers: the `_u` and `_propagate` forms of the spring, bolt, stress, fatigue, fracture, drive and joint functions are in the Ada package `Ricemath_Machdesign.Forms`.

## In Go

`DefaultSettings()` gives a `Settings` value. Its methods are `Get`, `Set`, `SetFraction`, `SetNamed`, `ApplyYaml`, `Validate`, `Yaml` and `Fingerprint`. `DescribeSettings()` returns all metadata records, and `len(DescribeSettings())` gives their count. Numeric access includes coefficients such as `endurance_limit.ratio` and standard deviations with the suffix `_sd`. YAML application is transactional; configuration errors include a line and byte span. The YAML text and fingerprint follow the Rust core.

The functions `ClampedMemberStiffnessWith`, `EnduranceLimitEstimateWith` and the bearing `With` forms take settings explicitly. The program supplies text; it handles files and environment variables itself. See [the Go page](../../go/README.md#settings).

## In COBOL

The COBOL package has the same calls as the Python package: `RMSET-INIT` (the defaults), `RMSET-FROM-FILE`, `RMSET-FROM-ENV` (the variables `RICEMATH_MACHDESIGN_*`), `RMSET-SET-DEFAULT` and `RMSET-DEFAULT-GET`, `RMSET-TO-YAML` and `RMSET-DESCRIBE`. The calls `rm_machdesign_settings_apply_yaml`, `_apply_env_text`, `_set`, `_set_fraction`, `_set_named` and `_get` are called directly. The parser is the one of the C library. See `cobol/README.md`.
