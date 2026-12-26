<!-- user-page -->
# pyrmathmachdesign

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#vb)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The package calls a C library with `ctypes`. It has no dependency (NumPy works with it but is not needed).
All units are SI (m, kg, s, N, Pa, rad, K); an argument in another unit has the unit in its name.
The same functions are in C# (`csharp/README.md`), in JavaScript (`wasm/js/README.md`) and in Excel (`excel/README.md`).

## Install

```
pip install pyrmathmachdesign
```

A wheel holds the C library for its platform. To use a build from the source tree, run
`cargo build --release -p ricemath-machdesign-capi` and set `PYRMATHMACHDESIGN_LIB` to the library file.
The package needs Python 3.10 or newer. For Java, see `java/README.md`.

## A first call

Shear stress (Pa) of a helical spring: a force of 100 N, a mean coil diameter of 0.02 m and a wire diameter of 0.002 m.

```python
from pyrmathmachdesign import helical_spring_stress

print(helical_spring_stress(100.0, 0.02, 0.002))
```

```text
668450760.9859604
```

## The same call with an uncertainty

Give an argument as `Measured(value, std_dev)` and the result is an `Uncertain` with its standard deviation.
A `correlation=` matrix states how the inputs vary together.

```python
from pyrmathmachdesign import Measured, helical_spring_stress

result = helical_spring_stress(Measured(100.0, 2.0), 0.02, 0.002)
print(result.value, result.std_dev)
```

```text
668450760.9859604 13369015.219719207
```

## Arrays

`<name>_batch` takes lists, `array.array` or any object with the buffer protocol (a NumPy array works) and gives an
`array.array('d')`. The arguments must have the same length. An invalid element is NaN in the result.

```python
from pyrmathmachdesign import tresca_stress_batch

print(list(tresca_stress_batch([3.0e8, 2.0e8], [1.0e8, 0.0], [0.0, 0.0])))
```

```text
[300000000.0, 200000000.0]
```

## Settings

At import the package reads the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_MACHDESIGN_*`; it never
searches a folder for a file. Order: defaults, file, environment, values that the program sets on `settings`, the
argument `settings=` of one call. A settings file (the section `machdesign`):

```yaml
machdesign:
  endurance_limit:
    ratio: 0.45
```

```python
from pyrmathmachdesign import Settings, endurance_limit_estimate

s = Settings.from_file("ricemath.yml")
print(endurance_limit_estimate(8.0e8, settings=s))
print(s.describe(as_dict=True)["endurance_limit.ratio"]["origin"])
```

```text
360000000.0
file ricemath.yml, line 3
```

`describe()` tells which numbers were used, for a paper: for each key the value, the standard deviation, the unit, the
citation and the origin (`default`, `file <path>, line <n>`, `.env file <path>, line <n>`,
`environment variable <name>` or `program`). `describe(as_dict=True)` gives a dictionary. The keys are listed in
`docs/pages/settings.md`.

## Errors

Each error is a `RicemathError` (a `ValueError`) with the fields `kind`, `line`, `key`, `reason` and `file`.
A settings error is a `SettingsError` with a class for each kind, for example `BadNumberError`; a function that
refuses its input raises `CalculationError`.

```python
from pyrmathmachdesign import RicemathError, Settings

try:
    Settings().apply_yaml("machdesign:\n  cone_half_angle: x\n", file="ricemath.yml")
except RicemathError as error:
    print(type(error).__name__, error.kind, error.line, error.key)
```

```text
BadNumberError BadNumber 2 x
```

Nothing changes in the settings when an error is raised.

## Functions

Each function has the plain form, the form with `Measured` arguments and, when it reads a setting, the argument
`settings=`. The unit of each argument follows its name.

- `basquin_cycles`: Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity). Units: sa_reversed_pa: Pa; sut_pa: Pa; se_pa: Pa; f: 1.
- `basquin_strength`: Fatigue strength at `cycles` (plain call). Units: cycles: 1; sut_pa: Pa; se_pa: Pa; f: 1.
- `bearing_equivalent_radial_load`: Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n` (plain call). Units: fr_n: N; fa_n: N; x: 1; y: 1; v: 1.
- `bearing_l10_hours`: Rating life in hours (plain call). Units: c10_n: N; p_n: N; exponent: 1; speed_rev_per_s: rev/s.
- `bearing_l10_hours_with`: Rating life in hours, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*). Units: kind: kind of rolling bearing; c10_n: N; p_n: N; speed_rev_per_s: rev/s.
- `bearing_l10_life`: Rating life in 10^6 revolutions (plain call). Units: c10_n: N; p_n: N; exponent: 1.
- `bearing_l10_life_with`: Rating life in 10^6 revolutions, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*). Units: kind: kind of rolling bearing; c10_n: N; p_n: N.
- `bolt_stiffness`: Stiffness of the bolt in N/m (plain call). Units: ad_m2: m^2; at_m2: m^2; e_pa: Pa; l_t_m: m; l_d_m: m.
- `bolt_torque`: Tightening torque in N m (plain call). Units: k: 1; d_m: m; force_n: N.
- `clutch_torque_uniform_pressure`: Torque of a clutch in N m, uniform pressure (plain call). Units: faces: 1; mu: 1; force_n: N; r_i_m: m; r_o_m: m.
- `clutch_torque_uniform_wear`: Torque of a clutch in N m, uniform wear (plain call). Units: faces: 1; mu: 1; force_n: N; r_i_m: m; r_o_m: m.
- `coulomb_mohr_safety_factor`: Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0. Units: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa.
- `critical_crack_length`: Critical crack length in m (plain call). Units: kic_pa_sqrt_m: Pa m^0.5; sigma_pa: Pa; y: 1.
- `crossland_alpha`: Coefficient `alpha` of the Crossland criterion from the torsion and bending limits. Units: t_pa: Pa; f_pa: Pa.
- `crossland_criterion`: Safety factor of the Crossland criterion (plain call). Units: sqrt_j2_a_pa: Pa; sigma_h_max_pa: Pa; alpha: 1; beta_pa: Pa.
- `curved_beam_eccentricity_circle`: Eccentricity of a circle in m. Units: r_c_m: m; radius_m: m.
- `curved_beam_eccentricity_rectangle`: Eccentricity of a rectangle in m. Units: r_i_m: m; h_m: m.
- `curved_beam_stress`: Stresses at the inner and outer fibre of a curved beam in Pa (plain call). Units: moment_n_m: N m; force_n: N; area_m2: m^2; r_c_m: m; e_m: m; r_i_m: m; r_o_m: m.
- `elastic_coefficient`: Elastic coefficient of a gear pair in sqrt(Pa) (plain call). Units: e1_pa: Pa; nu1: 1; e2_pa: Pa; nu2: 1.
- `elliptic`: Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sy_pa: Pa.
- `endurance_limit_estimate`: Estimate of the endurance limit of a test bar (plain call). Units: sut_pa: Pa.
- `fatigue_notch_factor`: Fatigue notch factor (plain call). Units: kt: 1; q: 1.
- `gear_tooth_bending_stress`: Bending stress of a gear tooth in Pa (plain call). Units: wt_n: N; b_m: m; m_m: m; y: 1; k: 1.
- `gear_tooth_contact_stress`: Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m` (plain call). Units: wt_n: N; b_m: m; d1_m: m; d2_m: m; pressure_angle_rad: rad; ze_sqrt_pa: Pa^0.5; k: 1.
- `gerber`: Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sut_pa: Pa.
- `helical_spring_active_coils`: Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*). Units: end_type: end type of a helical spring; nt: 1.
- `helical_spring_direct_shear_factor`: Direct shear factor of a helical spring (plain call). Units: c: 1.
- `helical_spring_rate`: Spring rate in N/m (plain call). Units: g_pa: Pa; d_m: m; d_mean_m: m; na: 1.
- `helical_spring_solid_length`: Solid length in m (`end_type`: RM_MACHDESIGN_END_*). Units: end_type: end type of a helical spring; d_m: m; nt: 1.
- `helical_spring_stress`: Shear stress of a helical spring (plain call). Units: force_n: N; d_mean_m: m; d_m: m.
- `helical_spring_stress_k`: Shear stress of a helical spring with the factor `k` (plain call). Units: force_n: N; d_mean_m: m; d_m: m; k: 1.
- `helical_spring_surge_frequency`: Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*). Units: hold: how the ends of a spring are held; g_pa: Pa; d_m: m; d_mean_m: m; na: 1; rho_kg_per_m3: kg/m^3.
- `interference_fit_capacity`: Axial force in N and torque in N m that a press fit holds (plain call). Units: pressure_pa: Pa; mu: 1; r_m: m; length_m: m.
- `interference_fit_pressure`: Pressure of a press fit in Pa (plain call). Units: delta_m: m; r_m: m; r_i_m: m; r_o_m: m; e_i_pa: Pa; nu_i: 1; e_o_pa: Pa; nu_o: 1.
- `interference_fit_stresses`: Pressure and hoop stresses of a press fit in Pa (plain call). Units: delta_m: m; r_m: m; r_i_m: m; r_o_m: m; e_i_pa: Pa; nu_i: 1; e_o_pa: Pa; nu_o: 1.
- `langer_first_cycle`: Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; sy_pa: Pa.
- `max_normal_stress_safety_factor`: Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0. Units: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa.
- `mode_i_stress_intensity`: Mode I stress intensity in Pa sqrt(m) (plain call). Units: sigma_pa: Pa; a_m: m; y: 1.
- `modified_goodman`: Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sut_pa: Pa.
- `modified_mohr_safety_factor`: Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0. Units: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa.
- `mohr_circle_2d`: Mohr circle of a plane stress state (plain call). Units: sigma_x_pa: Pa; sigma_y_pa: Pa; tau_xy_pa: Pa.
- `neutral_radius_circle`: Neutral radius of a circle in m. Units: r_c_m: m; radius_m: m.
- `neutral_radius_rectangle`: Neutral radius of a rectangle in m. Units: r_i_m: m; h_m: m.
- `neutral_radius_t_section`: Neutral radius of a T section in m. Units: r_i_m: m; flange_width_m: m; flange_thickness_m: m; web_thickness_m: m; web_height_m: m.
- `neutral_radius_trapezoid`: Neutral radius of a trapezoid in m. Units: r_i_m: m; h_m: m; b_i_m: m; b_o_m: m.
- `notch_sensitivity_neuber`: Notch sensitivity of Neuber (plain call). Units: r_m: m; rho_m: m.
- `notch_sensitivity_peterson`: Notch sensitivity of Peterson (plain call). Units: r_m: m; a_m: m.
- `octahedral_shear_stress`: Octahedral shear stress (plain call). Units: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa.
- `paris_c_to_si`: Paris coefficient in SI units from mm per cycle and MPa sqrt(m). Units: c: 1; m: 1.
- `paris_cycles`: Cycles of crack growth from `a0_m` to `af_m` with a constant `y` (plain call). Units: a0_m: m; af_m: m; delta_sigma_pa: Pa; y: 1; c: 1; m: 1.
- `power_screw_efficiency`: Efficiency of a power screw. Units: force_n: N; lead_m: m; torque_n_m: N m.
- `power_screw_lower_torque`: Torque to lower the load in N m (plain call). Units: force_n: N; d_m: m; lead_m: m; mu: 1; alpha_rad: rad; collar_mu: 1; collar_d_m: m.
- `power_screw_raise_torque`: Torque to raise the load in N m (plain call). Units: force_n: N; d_m: m; lead_m: m; mu: 1; alpha_rad: rad; collar_mu: 1; collar_d_m: m.
- `power_screw_self_locking`: `out_is_self_locking` is 1 when the screw is self locking. Units: d_m: m; lead_m: m; mu: 1; alpha_rad: rad.
- `principal_stresses_3d`: Principal stresses, largest first (plain call). Units: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa.
- `shaft_diameter_de_elliptic`: Diameter of a solid round shaft in m, distortion energy and elliptic line (plain call). Units: ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sy_pa: Pa; kf: 1; kfs: 1; n: 1.
- `shaft_diameter_de_goodman`: Diameter of a solid round shaft in m, distortion energy and Goodman line (plain call). Units: ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sut_pa: Pa; kf: 1; kfs: 1; n: 1.
- `shaft_safety_factor_de_elliptic`: Safety factor of a given shaft diameter, elliptic line (plain call). Units: d_m: m; ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sy_pa: Pa; kf: 1; kfs: 1.
- `shaft_safety_factor_de_goodman`: Safety factor of a given shaft diameter, Goodman line (plain call). Units: d_m: m; ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sut_pa: Pa; kf: 1; kfs: 1.
- `sines_beta`: Coefficient `beta` of the Sines criterion from the bending limit. Units: f_pa: Pa.
- `sines_criterion`: Safety factor of the Sines criterion (plain call). Units: tau_oct_a_pa: Pa; sigma_h_mean_pa: Pa; alpha: 1; beta_pa: Pa.
- `size_factor`: Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET. Units: set_key: key of the calibration set (see `calibrations()`); diameter_m: m.
- `soderberg`: Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sy_pa: Pa.
- `stress_invariants_3d`: The three invariants of a stress tensor (plain call). Units: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa.
- `stress_transform_2d`: Stresses on axes turned by `theta_rad` (plain call). Units: sigma_x_pa: Pa; sigma_y_pa: Pa; tau_xy_pa: Pa; theta_rad: rad.
- `surface_factor`: Surface factor with the coefficients `a` and `b` (plain call). Units: sut_pa: Pa; a: 1; b: 1.
- `tresca_safety_factor`: Tresca safety factor; `out_no_load` is 1 when the stress is 0. Units: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa; sy_pa: Pa.
- `tresca_stress`: Tresca stress (plain call). Units: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa.
- `von_mises_safety_factor`: Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity). Units: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa; sy_pa: Pa.
- `von_mises_stress`: Von Mises stress (plain call). Units: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa.
- `octahedral_shear_stress_batch`: Octahedral shear stress (Pa) of each element; the arguments are principal stresses in Pa. Units: units as in the plain function.
- `tresca_stress_batch`: Tresca stress (Pa) of each element; the arguments are principal stresses in Pa. Units: units as in the plain function.
- `helical_spring_stress_batch`: Shear stress (Pa) of a helical spring for each element; force in N, diameters in m. Units: units as in the plain function.
- `helical_spring_rate_batch`: Spring rate (N/m) for each element; shear modulus in Pa, diameters in m, `na` active coils. Units: units as in the plain function.
- `bolt_torque_batch`: Bolt tightening torque (N m) for each element; `k` is the nut factor, `d_m` in m, force in N. Units: units as in the plain function.
- `gear_tooth_bending_stress_batch`: Gear tooth bending stress (Pa) for each element; load in N, width and module in m, `y` and `k` plain numbers. Units: units as in the plain function.
- `endurance_limit_estimate_batch`: Endurance limit estimate (Pa) of a test bar for each element; `sut_pa` in Pa. Uses `settings=` or the module settings. Units: units as in the plain function.

`calibrations()` lists the named calibration sets with their citations.

The same library is also available for Fortran (`fortran/README.md`), COBOL (`cobol/README.md`), C (`docs/c-api.md`), JavaScript (`wasm/js/README.md`), Perl (`perl/README.md`) and Go (`go/README.md`, spring and contact functions so far).

The same functions are in an Excel add-in (folder `excel-xll/`, see `excel-xll/README.md`).

An Ada library with the same function names is in `ada/` (see `ada/README.md`).

## Release notes

- Unreleased: the first version of the Python package. No version is published yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
