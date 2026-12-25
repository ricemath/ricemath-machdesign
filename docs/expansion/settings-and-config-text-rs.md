# Settings and config text (Rust)

## Public signatures

```text
error:     enum Error { OutOfRange{argument}, NotFinite{argument}, BadSetting{key} }   (non_exhaustive, Display, std::error::Error with `std`)
uncertain: struct Measured<T>; Measured<f64>::{new(value, std_dev) -> Result<Self, UncertainError>, const exact(value), value(), std_dev()}
           enum WarningKind {NearLimit, OutsideCalibration}; struct Warning {kind, input}
           struct Uncertain<T> {value, std_dev, warning}; struct Unavailable {reason}; type Field<T>
           enum UncertainError {BadStdDev{input}, BadCorrelation{reason}, Unavailable(Unavailable), Plain(Error)}
           struct Propagated<T, N> {output, gradient}; struct Budget<T> {value, from_inputs, from_settings, scatter, total, warning}
           fn linear_from_log10(Measured<f64>) -> (f64, f64, f64)
           fn log10_from_linear(Measured<f64>) -> Result<Measured<f64>, Error>
settings:  struct Constants {gravitational_constant, speed_of_light, planck_constant, boltzmann_constant, elementary_charge,
                             stefan_boltzmann_constant: Measured<f64>, key, citation}; Constants::{CODATA2022, KEYS, by_key}
           struct Settings {constants}; Settings::DEFAULT; impl Default
           struct SettingInfo {key, unit, citation, locator, exact, text}; Settings::info() -> &'static [SettingInfo]
           Settings::{get(&str) -> Option<Measured<f64>>, set(&str, Measured<f64>) -> Result<(), ConfigError>,
                      set_named(&str, &str) -> Result<(), ConfigError>, validate() -> Result<(), ConfigError>}
           fn named_set_value(set_key, coefficient) -> Option<Measured<f64>>
config:    Settings::{apply_yaml(&str) -> Result<usize, ConfigError>, apply_env_text(&str) -> Result<usize, ConfigError>,
                      apply_env_var(&str, &str) -> Result<bool, ConfigError>, from_yaml(&str) -> Result<Settings, ConfigError>,
                      yaml() -> impl Display, fingerprint() -> u64}
           struct ConfigError {kind, line, start, end}; enum ConfigErrorKind {UnknownKey, UnknownSet, BadNumber, OutOfRange,
                      NegativeStdDev, BadSyntax, TooDeep, DuplicateKey, DuplicateSection, NotSupported}
```

The crate-private helpers `budget_total`, `scatter_part_log10`, `scatter_part_linear` and `make_budget` (module
`uncertain`) combine the parts of a budget for later tasks.

## Design notes

- One table (`COEFS`, `SETS` in `src/settings.rs`) holds the keys. The parser of `src/config.rs` only looks keys up.
  A new setting is a field, one entry of the table and one line of `spec/settings.tsv`. The duplicate check holds
  up to 128 entries (a compile-time assertion).
- The text is read in three passes (check and select sets, values, standard deviations). The apply functions work on
  a copy and store it on success. No memory is allocated.
- Choices where the spec leaves room: `BadSetting` is a third variant of `Error` (the spec asks for a plain error for a
  bad setting); `log10_from_linear` takes a `Measured<f64>` and gives first-order dex; a changed coefficient keeps the key
  of its set; the written text of a set with a user key cannot be read back (the key is not a named set).
- `Display` of an `f64` is the written number form, so the written text has no exponent.

## Sources: reading of the constants

Source: arXiv:2409.03787, Table XXXII (read directly in the fetched PDF, `read: direct`). Each of the six numbers
equals its line in `spec/constants.tsv`: G 6.674 30(15) x 10^-11; c 299 792 458; h 6.626 070 15 x 10^-34;
k 1.380 649 x 10^-23; e 1.602 176 634 x 10^-19. The table prints sigma as 5.670 374 419 ... x 10^-8; the file holds
5.6703744191844294e-08, computed from the formula, and the code uses the value of the file. No difference was found
between the two readings.

## Measured accuracy and left out

The data test compares each value bit for bit with its line. Nothing of the task list is left out. No calibration set
is shipped (`docs/pages/calibrations.md`).
