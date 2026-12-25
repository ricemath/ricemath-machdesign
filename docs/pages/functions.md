# Functions

This page lists the types of the library. Later tasks add the functions of machine design here.

## Types

- `Error`: the plain error of a function. `OutOfRange { argument }`, `NotFinite { argument }`, `BadSetting { key }`.
- `Measured<f64>`: a value and a standard deviation (`new`, `exact`, `value`, `std_dev`). A standard deviation of 0 is an exact number.
- `Uncertain<f64>`: a result with `value`, `std_dev` and an optional `Warning`.
- `Warning`, `WarningKind` (`NearLimit`, `OutsideCalibration`).
- `Unavailable` and `Field<T>`: one output of a function that cannot be given at this point.
- `UncertainError`: `BadStdDev`, `BadCorrelation`, `Unavailable`, `Plain`.
- `Propagated<f64, N>`: the result of a `_propagate` form with its gradient.
- `Budget<f64>`: the parts `from_inputs`, `from_settings`, `scatter` and their `total`.
- `linear_from_log10` and `log10_from_linear`: change between a value in log10 (with a standard deviation in dex) and a linear value.
- `Settings`, `Constants`, `SettingInfo`, `named_set_value`, `ConfigError`, `ConfigErrorKind`: see `settings.md`.

```rust
use ricemath_machdesign::{linear_from_log10, Measured};
let (value, lower, upper) = linear_from_log10(Measured::new(2.0, 0.30103).unwrap());
assert!((value - 100.0).abs() < 1e-9 && lower < value && value < upper);
```

The units are SI. A function has the forms `name`, `name_with`, `name_u`, `name_propagate` and, for a calibrated estimate, `name_budget`.

## Module `exact`

- `exact::fraction(num, den) -> Option<f64>`: the `f64` nearest to `num/den`; `None` when `den` is below 1 or a part is above 2^53 in size.
