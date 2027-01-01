<!-- user-page -->
# ricemath.machdesign for MATLAB and GNU Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue, fracture and joints. Each number that
a paper measured or a designer chose is a setting with a citation. Each function can also give the standard deviation
of its result. The package calls a C library through one MEX file. It works with arrays: a call with arrays gives an
array. All units are SI (m, kg, s, N, Pa, rad, K). An argument in another unit has the unit in its name.

## Install

Build the MEX file from the source folder. You need a C compiler, Rust (to build the C library) and MATLAB or GNU Octave.

```
cargo build --release -p ricemath-machdesign-capi
```

Then start MATLAB or Octave in the folder `matlab/` and run:

```matlab
build('../target/release')
addpath(pwd)
```

The command `build` makes the file `ricemath_machdesign_mex` in this folder. The command `addpath` lets MATLAB find the
package `+ricemath/+machdesign/`. In Octave you can also run `sh build.sh <output folder> <library folder>` in a shell.

## Example

```matlab
% example
t = ricemath.machdesign.bolt_torque(0.2, 0.01, [1000 2000 3000]);
printf('%.1f ', t); printf('\n');
[v, sd] = ricemath.machdesign.bolt_torque(ricemath.machdesign.measured(0.2, 0.02), 0.01, 1000);
printf('%.2f %.2f\n', v, sd);
s = ricemath.machdesign.settings_set(ricemath.machdesign.settings(), 'bearing_exponent_ball', 4);
printf('%.1f\n', ricemath.machdesign.bearing_l10_life_with('ball', 1e4, 2e3, 'settings', s));
try
  ricemath.machdesign.bolt_torque(0.2, 0.01, -1);
catch err
  disp(err.identifier);
end
```

The example prints:

```text
2.0 4.0 6.0 
2.00 0.20
625.0
ricemath:machdesign:out_of_range
```

## Arrays

The vector and record calls below perform one calculation. Optional scalar inputs use `[]` for absence.
Weld groups take an N-by-5 matrix (`x1_m`, `y1_m`, `x2_m`, `y2_m`, `leg_m`); the returned weld index is zero-based.
`settings_set_fraction` requires `int64` numerator and denominator; `settings_fingerprint` returns `uint64`.

Each argument of an elementwise function is a number or an array. Arrays must have the same size; a single number is used for each
element. The result has the size of the arrays. A function with several results gives them in several outputs, in the
order of the list below.

## Errors

An error has the identifier `ricemath:machdesign:<kind>`. The message names the argument (and the element of an array,
and the line of a config text). The kinds are:

- `bad_argument`
- `out_of_range`
- `not_finite`
- `bad_setting`
- `bad_std_dev`
- `bad_correlation`
- `unavailable`
- `config_unknown_key`
- `config_unknown_set`
- `config_bad_number`
- `config_out_of_range`
- `config_negative_std_dev`
- `config_bad_syntax`
- `config_too_deep`
- `config_duplicate_key`
- `config_duplicate_section`
- `config_not_supported`
- `unknown_error`
- `length_mismatch`

Use `try` and `catch err`, and read `err.identifier` and `err.message`.

## Uncertain numbers

Give a number with a standard deviation as `ricemath.machdesign.measured(value, std_dev)`. A function that has an
uncertain form (marked "uncertain" below) then gives the uncertain result. With two or three outputs it gives
`[value, std_dev, warning]`; `warning` is empty, or has the text `near_limit: <input>` or `outside_calibration: <input>`.
An exact number has a standard deviation of 0. The inputs are independent. To give a correlation, add the name-value
argument `'correlation', C`, where `C` is a symmetric matrix with one row for each input (in the order of the inputs,
numbers that are not measured included). A wrong matrix gives the error `bad_correlation`. A function that reads
settings has no uncertain form.

## Settings

A function that uses a constant of a paper has the optional argument `'settings', block`. A settings block is a `uint8`
row vector; do not change its bytes by hand. These calls make and read blocks:

- `settings()`: the default values.
- `settings_from_file(path)`: the defaults, then the `machdesign` section of a YAML file.
- `settings_from_env()`: the defaults, then each variable `RICEMATH_MACHDESIGN_*` (for example
  `RICEMATH_MACHDESIGN_BEARING_EXPONENT_BALL=4`).
- `settings_apply_yaml(block, text)` and `settings_apply_env_text(block, text)`: apply config text. They give the new
  block and the number of lines used. After an error nothing changes.
- `settings_set(block, key, value, std_dev)` and `settings_set(block, key, 'set_key')` (a calibration set).
- `settings_get(block, key)`: `[value, std_dev]`.
- `settings_yaml(block)`: the settings as YAML text.
- `describe()` or `describe(block)`: a struct array with the key, value, standard deviation, unit, citation, locator and
  text of each setting. The key of a calibration set has the value NaN.
- `calibrations()`: the keys of the calibration sets with their citations.
- `default_settings()` and `set_default_settings(block)`: the settings that a call uses without the argument. At the
  first use they are the defaults, then the file that the variable `RICEMATH_CONFIG` names, then the variables
  `RICEMATH_MACHDESIGN_*`. `set_default_settings([])` reads these sources again.

The order of the sources is: defaults, file, environment, values that you set, the argument `'settings'` of one call.
The page `docs/pages/settings.md` of the source folder lists the keys and the sources of their values.

## Functions

Each function is `ricemath.machdesign.<name>`. The unit of each argument is in its name; "1" means no unit. Arguments
that give a kind or a calibration set come first: a kind is a number or a name. The names are: `end_type`: `'plain'`, `'plain_ground'`, `'squared'`, `'squared_ground'`; `hold`: `'both_held'`, `'one_free'`; `kind`: `'ball'`, `'roller'`.

- `basquin_cycles(sa_reversed_pa, sut_pa, se_pa, f)`: Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity). Units: sa_reversed_pa: Pa; sut_pa: Pa; se_pa: Pa; f: 1. Result: cycles. Uncertain form.
- `basquin_strength(cycles, sut_pa, se_pa, f)`: Fatigue strength at `cycles` (plain call). Units: cycles: 1; sut_pa: Pa; se_pa: Pa; f: 1. Result: strength_pa. Uncertain form.
- `bearing_equivalent_radial_load(fr_n, fa_n, x, y, v)`: Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n` (plain call). Units: fr_n: N; fa_n: N; x: 1; y: 1; v: 1. Result: load_n. Uncertain form.
- `bearing_l10_hours(c10_n, p_n, exponent, speed_rev_per_s)`: Rating life in hours (plain call). Units: c10_n: N; p_n: N; exponent: 1; speed_rev_per_s: rev/s. Result: hours. Uncertain form.
- `bearing_l10_hours_with(kind, c10_n, p_n, speed_rev_per_s)`: Rating life in hours, with a settings block. Units: kind: kind of rolling bearing; c10_n: N; p_n: N; speed_rev_per_s: rev/s. Result: hours. Optional argument `'settings'`.
- `bearing_l10_life(c10_n, p_n, exponent)`: Rating life in 10^6 revolutions (plain call). Units: c10_n: N; p_n: N; exponent: 1. Result: life_mrev. Uncertain form.
- `bearing_l10_life_with(kind, c10_n, p_n)`: Rating life in 10^6 revolutions, with a settings block. Units: kind: kind of rolling bearing; c10_n: N; p_n: N. Result: life_mrev. Optional argument `'settings'`.
- `bolt_stiffness(ad_m2, at_m2, e_pa, l_t_m, l_d_m)`: Stiffness of the bolt in N/m (plain call). Units: ad_m2: m^2; at_m2: m^2; e_pa: Pa; l_t_m: m; l_d_m: m. Result: kb_n_per_m. Uncertain form.
- `bolt_torque(k, d_m, force_n)`: Tightening torque in N m (plain call). Units: k: 1; d_m: m; force_n: N. Result: torque_n_m. Uncertain form.
- `clutch_torque_uniform_pressure(faces, mu, force_n, r_i_m, r_o_m)`: Torque of a clutch in N m, uniform pressure (plain call). Units: faces: 1; mu: 1; force_n: N; r_i_m: m; r_o_m: m. Result: torque_n_m. Uncertain form.
- `clutch_torque_uniform_wear(faces, mu, force_n, r_i_m, r_o_m)`: Torque of a clutch in N m, uniform wear (plain call). Units: faces: 1; mu: 1; force_n: N; r_i_m: m; r_o_m: m. Result: torque_n_m. Uncertain form.
- `coulomb_mohr_safety_factor(s1_pa, s3_pa, sut_pa, suc_pa)`: Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0. Units: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa. Result: safety_factor. Uncertain form.
- `critical_crack_length(kic_pa_sqrt_m, sigma_pa, y)`: Critical crack length in m (plain call). Units: kic_pa_sqrt_m: Pa m^0.5; sigma_pa: Pa; y: 1. Result: a_m. Uncertain form.
- `crossland_alpha(t_pa, f_pa)`: Coefficient `alpha` of the Crossland criterion from the torsion and bending limits. Units: t_pa: Pa; f_pa: Pa. Result: alpha. Uncertain form.
- `crossland_criterion(sqrt_j2_a_pa, sigma_h_max_pa, alpha, beta_pa)`: Safety factor of the Crossland criterion (plain call). Units: sqrt_j2_a_pa: Pa; sigma_h_max_pa: Pa; alpha: 1; beta_pa: Pa. Result: n. Uncertain form.
- `curved_beam_eccentricity_circle(r_c_m, radius_m)`: Eccentricity of a circle in m. Units: r_c_m: m; radius_m: m. Result: e_m. Uncertain form.
- `curved_beam_eccentricity_rectangle(r_i_m, h_m)`: Eccentricity of a rectangle in m. Units: r_i_m: m; h_m: m. Result: e_m. Uncertain form.
- `curved_beam_stress(moment_n_m, force_n, area_m2, r_c_m, e_m, r_i_m, r_o_m)`: Stresses at the inner and outer fibre of a curved beam in Pa (plain call). Units: moment_n_m: N m; force_n: N; area_m2: m^2; r_c_m: m; e_m: m; r_i_m: m; r_o_m: m. Result: inner_pa, outer_pa.
- `elastic_coefficient(e1_pa, nu1, e2_pa, nu2)`: Elastic coefficient of a gear pair in sqrt(Pa) (plain call). Units: e1_pa: Pa; nu1: 1; e2_pa: Pa; nu2: 1. Result: ze_sqrt_pa. Uncertain form.
- `elliptic(sa_pa, sm_pa, se_pa, sy_pa)`: Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sy_pa: Pa. Result: safety_factor. Uncertain form.
- `endurance_limit_estimate(sut_pa)`: Estimate of the endurance limit of a test bar (plain call). Units: sut_pa: Pa. Result: se_prime_pa. Optional argument `'settings'`.
- `fatigue_notch_factor(kt, q)`: Fatigue notch factor (plain call). Units: kt: 1; q: 1. Result: kf. Uncertain form.
- `gear_tooth_bending_stress(wt_n, b_m, m_m, y, k)`: Bending stress of a gear tooth in Pa (plain call). Units: wt_n: N; b_m: m; m_m: m; y: 1; k: 1. Result: sigma_pa. Uncertain form.
- `gear_tooth_contact_stress(wt_n, b_m, d1_m, d2_m, pressure_angle_rad, ze_sqrt_pa, k)`: Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m` (plain call). Units: wt_n: N; b_m: m; d1_m: m; d2_m: m; pressure_angle_rad: rad; ze_sqrt_pa: Pa^0.5; k: 1. Result: sigma_pa. Uncertain form.
- `gerber(sa_pa, sm_pa, se_pa, sut_pa)`: Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sut_pa: Pa. Result: safety_factor. Uncertain form.
- `helical_spring_active_coils(end_type, nt)`: Active coils from the total coils. Units: end_type: end type of a helical spring; nt: 1. Result: na.
- `helical_spring_direct_shear_factor(c)`: Direct shear factor of a helical spring (plain call). Units: c: 1. Result: ks. Uncertain form.
- `helical_spring_rate(g_pa, d_m, d_mean_m, na)`: Spring rate in N/m (plain call). Units: g_pa: Pa; d_m: m; d_mean_m: m; na: 1. Result: rate_n_per_m. Uncertain form.
- `helical_spring_solid_length(end_type, d_m, nt)`: Solid length in m. Units: end_type: end type of a helical spring; d_m: m; nt: 1. Result: length_m.
- `helical_spring_stress(force_n, d_mean_m, d_m)`: Shear stress of a helical spring (plain call). Units: force_n: N; d_mean_m: m; d_m: m. Result: tau_pa. Uncertain form.
- `helical_spring_stress_k(force_n, d_mean_m, d_m, k)`: Shear stress of a helical spring with the factor `k` (plain call). Units: force_n: N; d_mean_m: m; d_m: m; k: 1. Result: tau_pa. Uncertain form.
- `helical_spring_surge_frequency(hold, g_pa, d_m, d_mean_m, na, rho_kg_per_m3)`: Surge frequency in Hz. Units: hold: how the ends of a spring are held; g_pa: Pa; d_m: m; d_mean_m: m; na: 1; rho_kg_per_m3: kg/m^3. Result: frequency_hz.
- `interference_fit_capacity(pressure_pa, mu, r_m, length_m)`: Axial force in N and torque in N m that a press fit holds (plain call). Units: pressure_pa: Pa; mu: 1; r_m: m; length_m: m. Result: axial_force_n, torque_n_m.
- `interference_fit_pressure(delta_m, r_m, r_i_m, r_o_m, e_i_pa, nu_i, e_o_pa, nu_o)`: Pressure of a press fit in Pa (plain call). Units: delta_m: m; r_m: m; r_i_m: m; r_o_m: m; e_i_pa: Pa; nu_i: 1; e_o_pa: Pa; nu_o: 1. Result: pressure_pa. Uncertain form.
- `interference_fit_stresses(delta_m, r_m, r_i_m, r_o_m, e_i_pa, nu_i, e_o_pa, nu_o)`: Pressure and hoop stresses of a press fit in Pa (plain call). Units: delta_m: m; r_m: m; r_i_m: m; r_o_m: m; e_i_pa: Pa; nu_i: 1; e_o_pa: Pa; nu_o: 1. Result: pressure_pa, hub_contact_hoop_pa, hub_outer_hoop_pa, shaft_contact_hoop_pa, shaft_bore_hoop_pa.
- `langer_first_cycle(sa_pa, sm_pa, sy_pa)`: Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; sy_pa: Pa. Result: safety_factor. Uncertain form.
- `max_normal_stress_safety_factor(s1_pa, s3_pa, sut_pa, suc_pa)`: Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0. Units: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa. Result: safety_factor. Uncertain form.
- `mode_i_stress_intensity(sigma_pa, a_m, y)`: Mode I stress intensity in Pa sqrt(m) (plain call). Units: sigma_pa: Pa; a_m: m; y: 1. Result: k_pa_sqrt_m. Uncertain form.
- `modified_goodman(sa_pa, sm_pa, se_pa, sut_pa)`: Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sut_pa: Pa. Result: safety_factor. Uncertain form.
- `modified_mohr_safety_factor(s1_pa, s3_pa, sut_pa, suc_pa)`: Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0. Units: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa. Result: safety_factor. Uncertain form.
- `mohr_circle_2d(sigma_x_pa, sigma_y_pa, tau_xy_pa)`: Mohr circle of a plane stress state (plain call). Units: sigma_x_pa: Pa; sigma_y_pa: Pa; tau_xy_pa: Pa. Result: centre_pa, radius_pa, sigma_1_pa, sigma_2_pa, tau_max_pa, theta_p_rad.
- `neutral_radius_circle(r_c_m, radius_m)`: Neutral radius of a circle in m. Units: r_c_m: m; radius_m: m. Result: r_n_m. Uncertain form.
- `neutral_radius_rectangle(r_i_m, h_m)`: Neutral radius of a rectangle in m. Units: r_i_m: m; h_m: m. Result: r_n_m. Uncertain form.
- `neutral_radius_t_section(r_i_m, flange_width_m, flange_thickness_m, web_thickness_m, web_height_m)`: Neutral radius of a T section in m. Units: r_i_m: m; flange_width_m: m; flange_thickness_m: m; web_thickness_m: m; web_height_m: m. Result: r_n_m. Uncertain form.
- `neutral_radius_trapezoid(r_i_m, h_m, b_i_m, b_o_m)`: Neutral radius of a trapezoid in m. Units: r_i_m: m; h_m: m; b_i_m: m; b_o_m: m. Result: r_n_m. Uncertain form.
- `notch_sensitivity_neuber(r_m, rho_m)`: Notch sensitivity of Neuber (plain call). Units: r_m: m; rho_m: m. Result: q. Uncertain form.
- `notch_sensitivity_peterson(r_m, a_m)`: Notch sensitivity of Peterson (plain call). Units: r_m: m; a_m: m. Result: q. Uncertain form.
- `octahedral_shear_stress(s1_pa, s2_pa, s3_pa)`: Octahedral shear stress (plain call). Units: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa. Result: tau_pa. Uncertain form.
- `paris_c_to_si(c, m)`: Paris coefficient in SI units from mm per cycle and MPa sqrt(m). Units: c: 1; m: 1. Result: c_si. Uncertain form.
- `paris_cycles(a0_m, af_m, delta_sigma_pa, y, c, m)`: Cycles of crack growth from `a0_m` to `af_m` with a constant `y` (plain call). Units: a0_m: m; af_m: m; delta_sigma_pa: Pa; y: 1; c: 1; m: 1. Result: cycles. Uncertain form.
- `power_screw_efficiency(force_n, lead_m, torque_n_m)`: Efficiency of a power screw. Units: force_n: N; lead_m: m; torque_n_m: N m. Result: efficiency. Uncertain form.
- `power_screw_lower_torque(force_n, d_m, lead_m, mu, alpha_rad, collar_mu, collar_d_m)`: Torque to lower the load in N m (plain call). Units: force_n: N; d_m: m; lead_m: m; mu: 1; alpha_rad: rad; collar_mu: 1; collar_d_m: m. Result: torque_n_m. Uncertain form.
- `power_screw_raise_torque(force_n, d_m, lead_m, mu, alpha_rad, collar_mu, collar_d_m)`: Torque to raise the load in N m (plain call). Units: force_n: N; d_m: m; lead_m: m; mu: 1; alpha_rad: rad; collar_mu: 1; collar_d_m: m. Result: torque_n_m. Uncertain form.
- `power_screw_self_locking(d_m, lead_m, mu, alpha_rad)`: `out_is_self_locking` is 1 when the screw is self locking. Units: d_m: m; lead_m: m; mu: 1; alpha_rad: rad. Result: is_self_locking.
- `principal_stresses_3d(sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa)`: Principal stresses, largest first (plain call). Units: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa. Result: sigma_1_pa, sigma_2_pa, sigma_3_pa.
- `shaft_diameter_de_elliptic(ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sy_pa, kf, kfs, n)`: Diameter of a solid round shaft in m, distortion energy and elliptic line (plain call). Units: ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sy_pa: Pa; kf: 1; kfs: 1; n: 1. Result: diameter_m. Uncertain form.
- `shaft_diameter_de_goodman(ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sut_pa, kf, kfs, n)`: Diameter of a solid round shaft in m, distortion energy and Goodman line (plain call). Units: ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sut_pa: Pa; kf: 1; kfs: 1; n: 1. Result: diameter_m. Uncertain form.
- `shaft_safety_factor_de_elliptic(d_m, ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sy_pa, kf, kfs)`: Safety factor of a given shaft diameter, elliptic line (plain call). Units: d_m: m; ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sy_pa: Pa; kf: 1; kfs: 1. Result: safety_factor. Uncertain form.
- `shaft_safety_factor_de_goodman(d_m, ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sut_pa, kf, kfs)`: Safety factor of a given shaft diameter, Goodman line (plain call). Units: d_m: m; ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sut_pa: Pa; kf: 1; kfs: 1. Result: safety_factor. Uncertain form.
- `sines_beta(f_pa)`: Coefficient `beta` of the Sines criterion from the bending limit. Units: f_pa: Pa. Result: beta_pa. Uncertain form.
- `sines_criterion(tau_oct_a_pa, sigma_h_mean_pa, alpha, beta_pa)`: Safety factor of the Sines criterion (plain call). Units: tau_oct_a_pa: Pa; sigma_h_mean_pa: Pa; alpha: 1; beta_pa: Pa. Result: n. Uncertain form.
- `size_factor(set_key, diameter_m)`: Size factor of a named set (`nasa_rp1123`); an unknown key gives `config_unknown_set`. Units: set_key: key of a calibration set; diameter_m: m. Result: kb.
- `soderberg(sa_pa, sm_pa, se_pa, sy_pa)`: Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0. Units: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sy_pa: Pa. Result: safety_factor. Uncertain form.
- `stress_invariants_3d(sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa)`: The three invariants of a stress tensor (plain call). Units: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa. Result: i1_pa, i2_pa2, i3_pa3.
- `stress_transform_2d(sigma_x_pa, sigma_y_pa, tau_xy_pa, theta_rad)`: Stresses on axes turned by `theta_rad` (plain call). Units: sigma_x_pa: Pa; sigma_y_pa: Pa; tau_xy_pa: Pa; theta_rad: rad. Result: sigma_x_pa, sigma_y_pa, tau_pa.
- `surface_factor(sut_pa, a, b)`: Surface factor with the coefficients `a` and `b` (plain call). Units: sut_pa: Pa; a: 1; b: 1. Result: ka. Uncertain form.
- `tresca_safety_factor(s1_pa, s2_pa, s3_pa, sy_pa)`: Tresca safety factor; `out_no_load` is 1 when the stress is 0. Units: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa; sy_pa: Pa. Result: safety_factor. Uncertain form.
- `tresca_stress(s1_pa, s2_pa, s3_pa)`: Tresca stress (plain call). Units: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa. Result: sigma_pa. Uncertain form.
- `von_mises_safety_factor(sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa, sy_pa)`: Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity). Units: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa; sy_pa: Pa. Result: safety_factor. Uncertain form.
- `von_mises_stress(sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa)`: Von Mises stress (plain call). Units: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa. Result: sigma_pa. Uncertain form.
- `bolted_joint(kb_n_per_m, km_n_per_m, fi_n, p_n, at_m2, sp_pa, n_bolts)`: Factors of a preloaded bolted joint (plain call). Results: c, separation_factor, bolt_stress_pa, proof_factor, load_factor.
- `clamped_member_stiffness(d_m, d_w_m, layer_thickness_m, layer_modulus_pa)`: Stiffness of the clamped members in N/m (plain call). Layers: 1 to 8, as thickness and modulus arrays. Results: km_n_per_m.
- `clamped_member_stiffness_with(settings, d_m, d_w_m, layer_thickness_m, layer_modulus_pa)`: Stiffness of the clamped members in N/m, with a settings block (cone half angle). Results: km_n_per_m.
- `fillet_weld_group_stress(welds, fx_n, fy_n, fz_n, mx_n_m, my_n_m, torsion_n_m)`: Largest stress of a group of fillet welds; `out_weld` is the index of the weld that holds the point. Results: centroid_x_m, centroid_y_m, area_m2, i_xx_m4, i_yy_m4, i_xy_m4, max_stress_pa, point_x_m, point_y_m, weld.
- `hertz_cylinder_contact(force_n, e1_pa, nu1, d1_m, e2_pa, nu2, d2_m, length_m)`: Hertz contact of two parallel cylinders; a null diameter is a flat plane. Results: b_m, p_max_pa.
- `hertz_sphere_contact(force_n, e1_pa, nu1, d1_m, e2_pa, nu2, d2_m)`: Hertz contact of two spheres; a null diameter is a flat plane. Results: a_m, p_max_pa, approach_m.
- `marin_endurance_limit(se_prime_pa, surface, size, load, temperature, reliability, miscellaneous)`: Endurance limit with the Marin factors; a null factor is not used. `out_used` has 6 entries. Results: se_pa, used.
- `palmgren_miner_damage(applied, to_failure)`: Palmgren-Miner damage sum of the cycles `applied` and `to_failure` (plain call). Results: damage.
- `settings_fingerprint(settings)`: The fingerprint (FNV-1a, 64 bit) of the settings text. Results: out.
- `settings_set_fraction(settings, key, num, den)`: Set a setting to the exact fraction `num / den`. Results: settings block.

## Callback boundary

`paris_cycles_with_geometry` requires a C geometry callback. The MEX gateway has no function-handle callback bridge, and the C callback has no user context parameter to carry a MATLAB handle. Use `paris_cycles` for a constant geometry factor.

## Release notes

- Version 0.1.0: the first version. It has one function for each scalar form of the C library, the uncertain forms,
  the settings calls and `describe`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
