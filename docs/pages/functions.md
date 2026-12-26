# Functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#vb)

This page lists the types of the library. Later tasks add the functions of machine design here.

The same functions are in C#: `csharp/README.md` lists each one with its inputs and units (the name is the Rust name in PascalCase).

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

The units are SI. The C library and the packages for Python, JavaScript, Java and Perl have these functions with the same names (in `camelCase` for Java and JavaScript; see `java/README.md`). The Excel add-in (`excel-xll/`) gives these functions as `MACHDESIGN_<NAME>` and `MACHDESIGN_<NAME>_U`; see `excel-xll/README.md`. A function has the forms `name`, `name_with`, `name_u`, `name_propagate` and, for a calibrated estimate, `name_budget`.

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

## Module `fracture`

The module `fracture` computes notch factors, the growth of a crack under cyclic load, and safety factors of two multiaxial
fatigue criteria. A designer uses it to size a part with a notch or to judge how many cycles a known crack may grow. Units are SI
(Pa, m, Pa sqrt(m)); angles are in radians. Each function has the plain call, then `_u` (standard deviations) and `_propagate`
(correlated inputs and the gradient). `paris_cycles_with_geometry` has the plain call only.

- `fatigue_notch_factor(kt, q)`: `1 + q (Kt - 1)`. `notch_sensitivity_peterson(r, a)` and `notch_sensitivity_neuber(r, rho)`: `a` and `rho` are lengths of the material that the caller gives; the module stores no fit of them.
- `mode_i_stress_intensity(sigma, a, y)`: `Y sigma sqrt(pi a)`. `critical_crack_length(kic, sigma, y)`: `(KIc/(Y sigma))^2/pi`.
- `paris_cycles(a0, af, delta_sigma, y, c, m)`: cycles from `a0` to `af` for `da/dN = C dK^m` with constant `Y`; `C` is for `dK` in Pa sqrt(m) and `da/dN` in m, so `paris_c_to_si(c, m)` converts a `C` in mm per cycle and MPa sqrt(m). The form is stable near `m = 2`.
- `paris_cycles_with_geometry(a0, af, delta_sigma, c, m, kic, intervals, y)`: `y` is a closure of `a`; with `kic` set, an `af` at or above the critical length is refused (stress ratio 0).
- `sines_criterion(tau_oct_a, sigma_h_mean, alpha, beta)` and `crossland_criterion(sqrt_j2_a, sigma_h_max, alpha, beta)`: `n = beta/(first + alpha k second)`, `k` = 3 for Sines and 1 for Crossland. `beta` is a coefficient of the criterion and not the endurance limit; `sines_beta(f)` and `crossland_alpha(t, f)` (with `beta = t`) give the coefficients from the bending limit `f` and the torsion limit `t`.

Worked example (see `examples/mach_fracture.rs`; each input has 0.1 % standard deviation): a crack grows from 1 mm to 10 mm under
100 MPa, `Y` = 1.12, `C` = 1e-8 mm per cycle, `m` = 3.

```rust
use ricemath_machdesign::fracture::{paris_c_to_si, paris_cycles_u};
use ricemath_machdesign::Measured;
let c = paris_c_to_si(1e-8, 3.0).unwrap();
let m = |v: f64| Measured::new(v, 0.001 * v).unwrap();
let n = paris_cycles_u(m(1e-3), m(1e-2), m(100e6), m(1.12), m(c), m(3.0)).unwrap();
// n = 552 793 cycles with a standard deviation of 26 800 cycles (the result is steep in m)
```

When not to use this: short cracks, cracks with load history effects (overloads, closure), and any part where a crack can hurt people: use a fracture control plan with inspection.

## Module `joint`

This module computes the stress in a curved beam, the pressure and stresses of a press fit, the stress in a group of fillet welds, the torque of a power screw and the torque of a friction clutch. A designer of hooks, shaft hubs, welded brackets, jacks and clutches needs these numbers. All units are SI and angles are in radians. No function uses a setting, so there is no `_with` form.

- Curved beams: `curved_beam_stress(moment, force, area, r_c, e, r_i, r_o)` (a moment that makes the beam straighter is positive); `neutral_radius_rectangle`, `neutral_radius_circle`, `neutral_radius_trapezoid`, `neutral_radius_t_section`; `curved_beam_eccentricity_rectangle` and `curved_beam_eccentricity_circle` give `e = r_c - r_n` without loss of digits for a large radius.
- Press fits: `interference_fit_pressure(delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o)` (`delta` is the radial interference; half of the diametral one; `r_i = 0` for a solid shaft), `interference_fit_stresses`, `interference_fit_capacity(pressure, mu, r, length)`.
- Welds: `fillet_weld_group_stress(&welds, [fx, fy, fz], [mx, my], torsion)` with the throat `h/sqrt(2)`; it gives the centroid, the second moments, the largest stress and its end point. It has no `_u` form.
- Screws: `power_screw_raise_torque` and `power_screw_lower_torque` (`force, d, lead, mu, alpha, collar_mu, collar_d`; 0 for no collar), `power_screw_efficiency(force, lead, torque)`, `power_screw_self_locking(d, lead, mu, alpha)`.
- Clutches: `clutch_torque_uniform_wear` and `clutch_torque_uniform_pressure` (`faces, mu, force, r_i, r_o`).

Each function except `fillet_weld_group_stress` and `power_screw_self_locking` has the forms `name_u` and `name_propagate`.

Worked example: a solid steel shaft of radius 25 mm in a steel hub of outer radius 50 mm, radial interference 20 micrometre, 1 % standard deviation on each measured input (see `examples/mach_joint.rs`).

```rust
use ricemath_machdesign::joint::interference_fit_pressure_u;
use ricemath_machdesign::Measured;
let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
let x = Measured::exact;
let p = interference_fit_pressure_u(m(20e-6), m(0.025), x(0.0), m(0.05), m(200e9), x(0.3), m(200e9), x(0.3)).unwrap();
// p = 60 MPa with a standard deviation of 1.32 MPa
```

When not to use this: a weld with fatigue load or poor access, a fit that heats up or runs near yield, a thick curved beam with a large shear load, and a clutch with a thermal load: use the applicable code.

## Module `batch`

A batch call takes one slice for each input and writes the results into a slice of the caller. Each element has the same bits as the plain function. The call does not allocate memory. Slices of different lengths give `BatchError::LengthMismatch` and nothing is written. An invalid element gets NaN, and the call returns `Ok(Some((index, error)))` for the first one; otherwise `Ok(None)`. `batch_kernel()` returns `"scalar"`.

```rust
use ricemath_machdesign::batch::tresca_stress_batch;
let mut out = [0.0; 2];
let r = tresca_stress_batch(&[-10.0, 5.0], &[30.0, 1.0], &[5.0, 2.0], &mut out);
assert_eq!(r, Ok(None));
assert_eq!(out, [40.0, 4.0]);
```

Functions: `octahedral_shear_stress_batch`, `tresca_stress_batch`, `helical_spring_stress_batch`, `helical_spring_rate_batch`, `bolt_torque_batch`, `gear_tooth_bending_stress_batch`, `endurance_limit_estimate_batch` (takes `&Settings`).

## Perl

The Perl package in `perl/` has each function of this page with the same name and the same SI units. A function with one number as its result returns the number; another returns a hash reference. The option `std_dev` gives an uncertain result. See `perl/README.md` for the list of the inputs and results.

## Excel

The Excel functions (`excel/README.md`) have the same names in capital letters, for example `RICEMATH.MACHDESIGN.BOLT_TORQUE`, and the form `_U` with a standard deviation for each input.

## Fortran

The Fortran package in `fortran/` has each function of this page as a subroutine with the same name and the same SI units; see `fortran/README.md` for the list of the inputs and results.

## COBOL

The COBOL package in `cobol/` calls each function of this page as `CALL "rm_machdesign_<name>"` with the same SI units; see `cobol/README.md` for the list of the inputs and results.

## In MATLAB and GNU Octave

The package `ricemath.machdesign` (folder `matlab/`) has each function of this page that takes numbers, with the same name and argument names. Arrays work element by element. With two outputs, or with a `measured` input, a function that has the `_u` form gives the uncertain result. See `matlab/README.md`.

Ada: the spring, contact, bolt, joint, stress, drive, fracture and fatigue functions (plain forms, and the `_with` forms of the bearing exponent) are in `ada/` (see `ada/README.md`). Calibrations and uncertain numbers are not in the Ada library yet.

## Go

The Go library in `go/` has the functions of the modules `spring`, `contact`, `bolt`, `stress`, `fatigue`, `drive`, `fracture` and `joint` as PascalCase functions with the same SI units (for example `HelicalSpringStress`, `BoltTorque`, `VonMisesStress`, `ShaftDiameterDeGoodman`, `ParisCycles`). Each gives a value and an error. The forms with a standard deviation are the `U` and `Propagate` functions. The `_with` form of a function with settings is the `With` function. A diameter that is `nil` means a flat surface. The array calls (`_batch`) are not in Go: use a loop. See `go/README.md`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
