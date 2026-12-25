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

## Module `stress`

This module turns a stress state into principal stresses and checks it against a static failure criterion. Design
engineers and students use it to find the safety factor of a part under a steady load. Units are SI (Pa, rad); a
tension is positive.

Functions (each has the plain call first, then `_u` with a standard deviation; a function with one output also
has `_propagate` with correlation and the gradient):

- `stress_transform_2d`, `mohr_circle_2d`: plane stress. Result types `Transform2D` and `MohrCircle2D`.
- `stress_invariants_3d`, `principal_stresses_3d`: from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.
- `octahedral_shear_stress`, `von_mises_stress`, `tresca_stress` (the three stresses in any order).
- `von_mises_safety_factor`, `tresca_safety_factor`, `max_normal_stress_safety_factor`, `coulomb_mohr_safety_factor`,
  `modified_mohr_safety_factor` (the last needs `suc >= sut`). A stress of 0 gives `SafetyFactor::NoLoad`; the `_u` form gives `Unavailable` ("no load").

At a place where two parts of a criterion meet, a `_propagate` form uses the derivative of the part that the
function used, and the result has the warning `near_limit` when the place is within 2 standard deviations.

Worked example (a bracket with sx = 80 MPa, sy = -20 MPa, sz = 30 MPa, txy = 25 MPa, tyz = -10 MPa, tzx = 15 MPa,
each with 1 % standard deviation, and Sy = 350 MPa):

```rust
use ricemath_machdesign::stress::*;
use ricemath_machdesign::Measured;
let m = |x: f64| Measured::new(x * 1e6, 0.01 * x.abs() * 1e6).unwrap();
let t = StressTensor3D { xx: m(80.0), yy: m(-20.0), zz: m(30.0), xy: m(25.0), yz: m(-10.0), zx: m(15.0) };
let n = von_mises_safety_factor_u(&t, Measured::exact(350e6)).unwrap();
assert!((n.value - 3.44).abs() < 0.01);
println!("n = {n}");
```

The safety factor is about 3.44 with a standard deviation of about 0.03.

When not to use this: a part with a notch or crack, a material that creeps, or a load that changes with time (see the modules fatigue and fracture).
