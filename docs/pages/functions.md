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

## Module `fatigue`

This module estimates the endurance limit of a steel part, the life on the Basquin line between 10^3 and 10^6 cycles,
and the safety factor against fatigue for a load with an alternating and a mean stress. Machine designers use it for
shafts and other parts under repeated load. Units are SI (Pa, m); `sa` is the alternating stress, `sm` the mean stress,
`se` the corrected endurance limit.

Each function has the plain call first, then `_u` (standard deviation) and `_propagate` (correlation and gradient).
`endurance_limit_estimate` also has `_with` (settings). `size_factor` takes its calibration set as the first argument of
the `_u` and `_propagate` forms and has no `_with` form. Each page of the source is cited in `spec/functions/*.yaml`.

- `endurance_limit_estimate(sut)`: `Se'` = 0.5 Sut up to 1400 MPa, else 700 MPa (set `nasa_rp1123_endurance`).
- `size_factor(&set, diameter)`: `kb` for 0 to 250 mm (set `nasa_rp1123`).
- `surface_factor(sut, a, b)`: `a (Sut in MPa)^b`, at most 1. `a` and `b` have no default.
- `marin_endurance_limit(se_prime, &MarinFactors)`: the product of the factors that are `Some`; the result lists them in `used` (names in `MARIN_NAMES`). Each factor is above 0 and at most 1.5.
- `basquin_strength(cycles, sut, se, f)` and `basquin_cycles(sa_reversed, sut, se, f)`: the line `S = a N^b` for 10^3 to 10^6 cycles; `f` (0.5 to 1) has no default. A stress below `se` gives `Life::NoFailureExpected` (the `_u` form gives `Unavailable`).
- `modified_goodman`, `soderberg`, `gerber`, `elliptic` (`sa, sm, se, sut or sy`) and `langer_first_cycle(sa, sm, sy)`. A mean stress below 0 gets no credit (`sm` is taken as 0); Langer uses `|sm|`. No stress gives `SafetyFactor::NoLoad`.
- `palmgren_miner_damage(applied, to_failure)` (and `_u`): `sum n_i/N_i`; the limit on the damage is the choice of the caller.

Worked example (a shaft of 20 mm, Sut = 600 MPa with 2 % standard deviation, sa = 100 MPa, sm = 150 MPa, Sy = 450 MPa):

```rust
use ricemath_machdesign::fatigue::*;
use ricemath_machdesign::settings::SizeFactor;
use ricemath_machdesign::{Measured, Settings};
let sut = Measured::new(600e6, 12e6).unwrap();
let se_prime = endurance_limit_estimate_u(&Settings::DEFAULT, sut).unwrap();
let kb = size_factor_u(&SizeFactor::NASA_RP1123, Measured::exact(0.02)).unwrap();
let se = se_prime.value * kb.value;
let n = gerber_u(Measured::exact(100e6), Measured::exact(150e6), Measured::exact(se), sut).unwrap();
assert!((n.value - 2.06).abs() < 0.01 && (n.std_dev - 0.017).abs() < 0.002);
println!("Gerber n = {n}");
```

The Gerber safety factor is about 2.06 and its standard deviation is about 0.017 (the endurance limit is treated as exact in the last step).

When not to use this: aluminium and other metals with no endurance limit, corrosion, or a part whose failure can hurt a person and that has no tests.

## Contact, bolts and springs

These modules compute the contact pressure of two curved bodies (Hertz), the stiffness and the loads of a bolted joint, and the
stress, rate, solid length and surge frequency of a helical spring. They are for a designer who needs a first check before a
finite element model. Units are SI and angles are in radians. Each function has the plain call, then `_u` (standard deviations) and
`_propagate` (correlated inputs and the gradient).

Module `contact`:
- `hertz_sphere_contact(force, e1, nu1, d1, e2, nu2, d2)`: `a`, `p_max` and `approach`. A diameter is `Some(d)`, `None` (flat) or negative (socket).
- `hertz_cylinder_contact(force, e1, nu1, d1, e2, nu2, d2, length)`: `b` and `p_max`.

Module `bolt`:
- `bolt_stiffness(ad, at, e, l_t, l_d)`: `Ad At E / (Ad l_t + At l_d)`.
- `clamped_member_stiffness(d, d_w, &[(t, e)])` and `_with(&settings, ...)`: cones that start at both ends and meet in the middle; set `cone_half_angle`. 1 to 8 layers.
- `bolted_joint(kb, km, fi, p, at, sp, n_bolts)`: joint constant, separation factor, bolt stress, proof factor and load factor. `p` is the total outside load; each bolt takes `p / n_bolts`.
- `bolt_torque(k, d, force)`: `T = K d F`; `k` has no default.

Module `spring`:
- `helical_spring_direct_shear_factor(c)`, `helical_spring_stress(force, d_mean, d)` (direct shear) and `helical_spring_stress_k(force, d_mean, d, k)` (a factor of the caller; the fitted curvature factors are a gap, see the expansion note).
- `helical_spring_rate(g, d, d_mean, na)`; `helical_spring_active_coils(end, nt)` and `helical_spring_solid_length(end, d, nt)` for `EndType`; `helical_spring_surge_frequency(hold, g, d, d_mean, na, rho)` for `EndHold`.

Worked example (steel balls of 20 mm, F = 1000 N with 1 % standard deviation; see `examples/mach_cbs.rs`):

```rust
use ricemath_machdesign::contact::hertz_sphere_contact_u;
use ricemath_machdesign::Measured;
let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
let (e, nu) = (Measured::exact(200e9), Measured::exact(0.3));
let h = hertz_sphere_contact_u(m(1000.0), e, nu, Some(m(0.02)), e, nu, Some(m(0.02))).unwrap();
// p_max = 4538 MPa with a standard deviation of 26 MPa
```

When not to use this: a joint with a soft gasket or a joint that slips, plastic contact, and springs that buckle or work hot.

## Shafts, gears and bearings

The module `drive` computes the diameter of a solid round shaft under bending and torsion, the stresses of a spur gear tooth and the
rating life of a rolling bearing. It is for a designer who needs a first size before a detailed design. Units are SI, angles are
in radians and a speed is in 1/s. Each function has the plain call, then `_u` (standard deviations) and `_propagate` (correlated
inputs and the gradient).

- `shaft_diameter_de_goodman(ma, mm, ta, tm, se, sut, kf, kfs, n)` and `shaft_diameter_de_elliptic(ma, mm, ta, tm, se, sy, kf, kfs, n)`: the diameter in m (distortion energy; Goodman line or elliptic line).
- `shaft_safety_factor_de_goodman(d, ...)` and `shaft_safety_factor_de_elliptic(d, ...)`: the safety factor of a given diameter.
- `gear_tooth_bending_stress(wt, b, m, y, k)`: `k Wt/(b m Y)`; `y` and `k` are arguments.
- `gear_tooth_contact_stress(wt, b, d1, d2, pressure_angle, ze, k)` and `elastic_coefficient(e1, nu1, e2, nu2)`; an internal gear has a negative `d2`.
- `bearing_equivalent_radial_load(fr, fa, x, y, v)`: `X V Fr + Y Fa`, not below `V Fr`; the result has the flag `floored`.
- `bearing_l10_life(c10, p, exponent)` (10^6 revolutions), `bearing_l10_hours(c10, p, exponent, speed)`, and the `_with(&settings, BearingKind, ...)` forms that read `bearing_exponent_ball` (3) and `bearing_exponent_roller` (10/3).

Worked example (see `examples/mach_drive.rs`; each input has 1 % standard deviation): a shaft with `Ma` = 100 N m, `Tm` = 150 N m,
`Se` = 200 MPa, `Sut` = 600 MPa, `Kf` = 1.8, `Kfs` = 1.4 and `n` = 2.

```rust
use ricemath_machdesign::drive::shaft_diameter_de_goodman_u;
use ricemath_machdesign::Measured;
let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
let z = Measured::exact(0.0);
let d = shaft_diameter_de_goodman_u(m(100.0), z, z, m(150.0), m(200e6), m(600e6), m(1.8), m(1.4), Measured::exact(2.0)).unwrap();
// d = 29.05 mm with a standard deviation of 0.13 mm
```

When not to use this: a gear or bearing choice for a product: use the full standard and the data of the maker; critical speeds are in ricemath-dynamics.
