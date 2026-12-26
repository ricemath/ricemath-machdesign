<!-- user-page -->
# Math::RiceMath::Machdesign

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation. Each function can give the standard deviation of its
result. The module calls the C library of ricemath-machdesign with FFI::Platypus. It is pure Perl and needs no
compiler. All units are SI (m, kg, s, N, Pa, rad, K). An argument in another unit has the unit in its name.

## Install

You need Perl 5.16 or newer, the module FFI::Platypus (2.00 or newer) and the C library. Build the library from the
source folder, then install the module:

```
cargo build --release -p ricemath-machdesign-capi
cd perl
perl Makefile.PL
make
make test
make install
```

The module looks for the library in `target/release` and `target/debug` of the source folder, and in the folder that
`CARGO_TARGET_DIR` names. To use a library in another place, set `MATH_RICEMATH_MACHDESIGN_LIB` to the file.

## A first call

Shear stress (Pa) of a helical spring: a force of 100 N, a mean coil diameter of 0.02 m and a wire diameter of 0.002 m.

```perl
use Math::RiceMath::Machdesign qw(helical_spring_stress);

printf "%.6e\n", helical_spring_stress( 100, 0.02, 0.002 );
```

```text
6.684508e+08
```

A function with one result returns the number. A function with several results returns a hash reference; the keys
are the names of the results.

## The same call with an uncertainty

Give the option `std_dev`: a list with one standard deviation for each number (0 for an exact number). The result is a
hash reference with `value`, `std_dev` and `warning` (`undef`, or a hash with `kind` and `input`). The option
`correlation` is a matrix (a list of rows) that states how the numbers vary together.

```perl
use Math::RiceMath::Machdesign qw(helical_spring_stress);

my $result = helical_spring_stress( 100, 0.02, 0.002, { std_dev => [ 2, 0, 0 ] } );
printf "%.6e %.6e\n", $result->{value}, $result->{std_dev};
```

```text
6.684508e+08 1.336902e+07
```

Only a function that is marked "Also with `std_dev`" in the list below has this form.

## Errors

A function that refuses its input dies with an object of `Math::RiceMath::Machdesign::Error`. It has the methods
`kind`, `argument`, `reason`, `line` and `file`. The object gives a text when you print it.

```perl
use Math::RiceMath::Machdesign qw(helical_spring_stress);

my $nan = 9**9**9 - 9**9**9;
eval { helical_spring_stress( 100, 0.02, $nan ) };
print $@->kind, ' ', $@->argument, "\n";
```

```text
NotFinite d
```

## Settings

A function that uses a number of a paper takes the option `settings`: an object of
`Math::RiceMath::Machdesign::Settings`. Without the option the function uses `settings()`, which holds the defaults,
then the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_MACHDESIGN_*`. `set_default($settings)` changes
the settings of the program. The module never searches a folder for a file.

- `Settings->new`: the defaults. `Settings->from_file($path)` and `Settings->from_env(\%ENV)` build settings from a
  file and from variables. `copy` gives an independent copy.
- `apply_yaml($text)`, `apply_env_text($text)` and `apply_environ(\%env)` apply text; each gives the number of
  settings that were applied. Nothing changes when an error is raised.
- `get($key)` gives a hash with `value` and `std_dev`. `set($key, $number)`, `set($key, [$number, $std_dev])` and
  `set($key, 'name_of_a_set')` change one setting. `set_fraction($key, $num, $den)` sets an exact number.
- `yaml` writes the settings as text. `describe` tells which numbers are in use: for each key the value, the standard
  deviation, the unit, the citation and the origin. `describe( as_hash => 1 )` gives a hash.

```perl
use Math::RiceMath::Machdesign qw(endurance_limit_estimate);
use Math::RiceMath::Machdesign::Settings;

my $settings = Math::RiceMath::Machdesign::Settings->new;
$settings->apply_yaml("machdesign:\n  endurance_limit:\n    ratio: 0.45\n");
print endurance_limit_estimate( 8.0e8, { settings => $settings } ), "\n";
print $settings->describe( as_hash => 1 )->{'endurance_limit.ratio'}{origin}, "\n";
```

```text
360000000
text
```

A function that takes a calibration set of a paper has the argument `set_key`. `calibrations()` lists the keys. The
keys of the settings are in `docs/pages/settings.md` of the source folder.

## Functions

Each function takes its numbers in the order of the list. An enumeration argument is a name or a number. The last
argument can be a hash reference with the options `settings`, `std_dev` and `correlation`. The unit of each number
follows its name. Import a function by name, or all with `:all`.

<!-- functions:begin (written by tools/gen_perl.py) -->
- `basquin_cycles`: Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity). Inputs: sa_reversed_pa: Pa; sut_pa: Pa; se_pa: Pa; f: 1. Result: cycles (1). Also with `std_dev`.
- `basquin_strength`: Fatigue strength at `cycles`. Inputs: cycles: 1; sut_pa: Pa; se_pa: Pa; f: 1. Result: strength_pa (Pa). Also with `std_dev`.
- `bearing_equivalent_radial_load`: Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n`. Inputs: fr_n: N; fa_n: N; x: 1; y: 1; v: 1. Result: load_n (N). Also with `std_dev`.
- `bearing_l10_hours`: Rating life in hours. Inputs: c10_n: N; p_n: N; exponent: 1; speed_rev_per_s: rev/s. Result: hours (1). Also with `std_dev`.
- `bearing_l10_hours_with`: Rating life in hours, with a settings block (`kind`: BEARING_*). Inputs: kind: kind of rolling bearing (a name such as `BALL`); c10_n: N; p_n: N; speed_rev_per_s: rev/s. Result: hours (1).
- `bearing_l10_life`: Rating life in 10^6 revolutions. Inputs: c10_n: N; p_n: N; exponent: 1. Result: life_mrev (10^6 rev). Also with `std_dev`.
- `bearing_l10_life_with`: Rating life in 10^6 revolutions, with a settings block (`kind`: BEARING_*). Inputs: kind: kind of rolling bearing (a name such as `BALL`); c10_n: N; p_n: N. Result: life_mrev (10^6 rev).
- `bolt_stiffness`: Stiffness of the bolt in N/m. Inputs: ad_m2: m^2; at_m2: m^2; e_pa: Pa; l_t_m: m; l_d_m: m. Result: kb_n_per_m (N/m). Also with `std_dev`.
- `bolt_torque`: Tightening torque in N m. Inputs: k: 1; d_m: m; force_n: N. Result: torque_n_m (N m). Also with `std_dev`.
- `clutch_torque_uniform_pressure`: Torque of a clutch in N m, uniform pressure. Inputs: faces: 1; mu: 1; force_n: N; r_i_m: m; r_o_m: m. Result: torque_n_m (N m). Also with `std_dev`.
- `clutch_torque_uniform_wear`: Torque of a clutch in N m, uniform wear. Inputs: faces: 1; mu: 1; force_n: N; r_i_m: m; r_o_m: m. Result: torque_n_m (N m). Also with `std_dev`.
- `coulomb_mohr_safety_factor`: Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0. Inputs: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `critical_crack_length`: Critical crack length in m. Inputs: kic_pa_sqrt_m: Pa m^0.5; sigma_pa: Pa; y: 1. Result: a_m (m). Also with `std_dev`.
- `crossland_alpha`: Coefficient `alpha` of the Crossland criterion from the torsion and bending limits. Inputs: t_pa: Pa; f_pa: Pa. Result: alpha (1). Also with `std_dev`.
- `crossland_criterion`: Safety factor of the Crossland criterion. Inputs: sqrt_j2_a_pa: Pa; sigma_h_max_pa: Pa; alpha: 1; beta_pa: Pa. Result: n (1). Also with `std_dev`.
- `curved_beam_eccentricity_circle`: Eccentricity of a circle in m. Inputs: r_c_m: m; radius_m: m. Result: e_m (m). Also with `std_dev`.
- `curved_beam_eccentricity_rectangle`: Eccentricity of a rectangle in m. Inputs: r_i_m: m; h_m: m. Result: e_m (m). Also with `std_dev`.
- `curved_beam_stress`: Stresses at the inner and outer fibre of a curved beam in Pa. Inputs: moment_n_m: N m; force_n: N; area_m2: m^2; r_c_m: m; e_m: m; r_i_m: m; r_o_m: m. Result: inner_pa (Pa), outer_pa (Pa) (a hash for several results).
- `elastic_coefficient`: Elastic coefficient of a gear pair in sqrt(Pa). Inputs: e1_pa: Pa; nu1: 1; e2_pa: Pa; nu2: 1. Result: ze_sqrt_pa (Pa^0.5). Also with `std_dev`.
- `elliptic`: Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0. Inputs: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sy_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `endurance_limit_estimate`: Estimate of the endurance limit of a test bar. Inputs: sut_pa: Pa. Result: se_prime_pa (Pa).
- `fatigue_notch_factor`: Fatigue notch factor. Inputs: kt: 1; q: 1. Result: kf (1). Also with `std_dev`.
- `gear_tooth_bending_stress`: Bending stress of a gear tooth in Pa. Inputs: wt_n: N; b_m: m; m_m: m; y: 1; k: 1. Result: sigma_pa (Pa). Also with `std_dev`.
- `gear_tooth_contact_stress`: Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m`. Inputs: wt_n: N; b_m: m; d1_m: m; d2_m: m; pressure_angle_rad: rad; ze_sqrt_pa: Pa^0.5; k: 1. Result: sigma_pa (Pa). Also with `std_dev`.
- `gerber`: Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0. Inputs: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sut_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `helical_spring_active_coils`: Active coils from the total coils (`end_type`: END_*). Inputs: end_type: end type of a helical spring (a name such as `PLAIN`); nt: 1. Result: na (1).
- `helical_spring_direct_shear_factor`: Direct shear factor of a helical spring. Inputs: c: 1. Result: ks (1). Also with `std_dev`.
- `helical_spring_rate`: Spring rate in N/m. Inputs: g_pa: Pa; d_m: m; d_mean_m: m; na: 1. Result: rate_n_per_m (N/m). Also with `std_dev`.
- `helical_spring_solid_length`: Solid length in m (`end_type`: END_*). Inputs: end_type: end type of a helical spring (a name such as `PLAIN`); d_m: m; nt: 1. Result: length_m (m).
- `helical_spring_stress`: Shear stress of a helical spring. Inputs: force_n: N; d_mean_m: m; d_m: m. Result: tau_pa (Pa). Also with `std_dev`.
- `helical_spring_stress_k`: Shear stress of a helical spring with the factor `k`. Inputs: force_n: N; d_mean_m: m; d_m: m; k: 1. Result: tau_pa (Pa). Also with `std_dev`.
- `helical_spring_surge_frequency`: Surge frequency in Hz (`hold`: HOLD_*). Inputs: hold: how the ends of a spring are held (a name such as `BOTH_HELD`); g_pa: Pa; d_m: m; d_mean_m: m; na: 1; rho_kg_per_m3: kg/m^3. Result: frequency_hz (Hz).
- `interference_fit_capacity`: Axial force in N and torque in N m that a press fit holds. Inputs: pressure_pa: Pa; mu: 1; r_m: m; length_m: m. Result: axial_force_n (N), torque_n_m (N m) (a hash for several results).
- `interference_fit_pressure`: Pressure of a press fit in Pa. Inputs: delta_m: m; r_m: m; r_i_m: m; r_o_m: m; e_i_pa: Pa; nu_i: 1; e_o_pa: Pa; nu_o: 1. Result: pressure_pa (Pa). Also with `std_dev`.
- `interference_fit_stresses`: Pressure and hoop stresses of a press fit in Pa. Inputs: delta_m: m; r_m: m; r_i_m: m; r_o_m: m; e_i_pa: Pa; nu_i: 1; e_o_pa: Pa; nu_o: 1. Result: pressure_pa (Pa), hub_contact_hoop_pa (Pa), hub_outer_hoop_pa (Pa), shaft_contact_hoop_pa (Pa), shaft_bore_hoop_pa (Pa) (a hash for several results).
- `langer_first_cycle`: Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0. Inputs: sa_pa: Pa; sm_pa: Pa; sy_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `max_normal_stress_safety_factor`: Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0. Inputs: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `mode_i_stress_intensity`: Mode I stress intensity in Pa sqrt(m). Inputs: sigma_pa: Pa; a_m: m; y: 1. Result: k_pa_sqrt_m (Pa m^0.5). Also with `std_dev`.
- `modified_goodman`: Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0. Inputs: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sut_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `modified_mohr_safety_factor`: Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0. Inputs: s1_pa: Pa; s3_pa: Pa; sut_pa: Pa; suc_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `mohr_circle_2d`: Mohr circle of a plane stress state. Inputs: sigma_x_pa: Pa; sigma_y_pa: Pa; tau_xy_pa: Pa. Result: centre_pa (Pa), radius_pa (Pa), sigma_1_pa (Pa), sigma_2_pa (Pa), tau_max_pa (Pa), theta_p_rad (rad) (a hash for several results).
- `neutral_radius_circle`: Neutral radius of a circle in m. Inputs: r_c_m: m; radius_m: m. Result: r_n_m (N m). Also with `std_dev`.
- `neutral_radius_rectangle`: Neutral radius of a rectangle in m. Inputs: r_i_m: m; h_m: m. Result: r_n_m (N m). Also with `std_dev`.
- `neutral_radius_t_section`: Neutral radius of a T section in m. Inputs: r_i_m: m; flange_width_m: m; flange_thickness_m: m; web_thickness_m: m; web_height_m: m. Result: r_n_m (N m). Also with `std_dev`.
- `neutral_radius_trapezoid`: Neutral radius of a trapezoid in m. Inputs: r_i_m: m; h_m: m; b_i_m: m; b_o_m: m. Result: r_n_m (N m). Also with `std_dev`.
- `notch_sensitivity_neuber`: Notch sensitivity of Neuber. Inputs: r_m: m; rho_m: m. Result: q (1). Also with `std_dev`.
- `notch_sensitivity_peterson`: Notch sensitivity of Peterson. Inputs: r_m: m; a_m: m. Result: q (1). Also with `std_dev`.
- `octahedral_shear_stress`: Octahedral shear stress. Inputs: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa. Result: tau_pa (Pa). Also with `std_dev`.
- `paris_c_to_si`: Paris coefficient in SI units from mm per cycle and MPa sqrt(m). Inputs: c: 1; m: 1. Result: c_si (1). Also with `std_dev`.
- `paris_cycles`: Cycles of crack growth from `a0_m` to `af_m` with a constant `y`. Inputs: a0_m: m; af_m: m; delta_sigma_pa: Pa; y: 1; c: 1; m: 1. Result: cycles (1). Also with `std_dev`.
- `power_screw_efficiency`: Efficiency of a power screw. Inputs: force_n: N; lead_m: m; torque_n_m: N m. Result: efficiency (1). Also with `std_dev`.
- `power_screw_lower_torque`: Torque to lower the load in N m. Inputs: force_n: N; d_m: m; lead_m: m; mu: 1; alpha_rad: rad; collar_mu: 1; collar_d_m: m. Result: torque_n_m (N m). Also with `std_dev`.
- `power_screw_raise_torque`: Torque to raise the load in N m. Inputs: force_n: N; d_m: m; lead_m: m; mu: 1; alpha_rad: rad; collar_mu: 1; collar_d_m: m. Result: torque_n_m (N m). Also with `std_dev`.
- `power_screw_self_locking`: `out_is_self_locking` is 1 when the screw is self locking. Inputs: d_m: m; lead_m: m; mu: 1; alpha_rad: rad. Result: .
- `principal_stresses_3d`: Principal stresses, largest first. Inputs: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa. Result: sigma_1_pa (Pa), sigma_2_pa (Pa), sigma_3_pa (Pa) (a hash for several results).
- `shaft_diameter_de_elliptic`: Diameter of a solid round shaft in m, distortion energy and elliptic line. Inputs: ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sy_pa: Pa; kf: 1; kfs: 1; n: 1. Result: diameter_m (m). Also with `std_dev`.
- `shaft_diameter_de_goodman`: Diameter of a solid round shaft in m, distortion energy and Goodman line. Inputs: ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sut_pa: Pa; kf: 1; kfs: 1; n: 1. Result: diameter_m (m). Also with `std_dev`.
- `shaft_safety_factor_de_elliptic`: Safety factor of a given shaft diameter, elliptic line. Inputs: d_m: m; ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sy_pa: Pa; kf: 1; kfs: 1. Result: safety_factor (1). Also with `std_dev`.
- `shaft_safety_factor_de_goodman`: Safety factor of a given shaft diameter, Goodman line. Inputs: d_m: m; ma_n_m: N m; mm_n_m: N m; ta_n_m: N m; tm_n_m: N m; se_pa: Pa; sut_pa: Pa; kf: 1; kfs: 1. Result: safety_factor (1). Also with `std_dev`.
- `sines_beta`: Coefficient `beta` of the Sines criterion from the bending limit. Inputs: f_pa: Pa. Result: beta_pa (Pa). Also with `std_dev`.
- `sines_criterion`: Safety factor of the Sines criterion. Inputs: tau_oct_a_pa: Pa; sigma_h_mean_pa: Pa; alpha: 1; beta_pa: Pa. Result: n (1). Also with `std_dev`.
- `size_factor`: Size factor of a named set (`nasa_rp1123`); an unknown key gives CONFIG_UNKNOWN_SET. Inputs: set_key: key of the calibration set; diameter_m: m. Result: kb (1).
- `soderberg`: Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0. Inputs: sa_pa: Pa; sm_pa: Pa; se_pa: Pa; sy_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `stress_invariants_3d`: The three invariants of a stress tensor. Inputs: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa. Result: i1_pa (Pa), i2_pa2 (Pa^2), i3_pa3 (Pa^3) (a hash for several results).
- `stress_transform_2d`: Stresses on axes turned by `theta_rad`. Inputs: sigma_x_pa: Pa; sigma_y_pa: Pa; tau_xy_pa: Pa; theta_rad: rad. Result: sigma_x_pa (Pa), sigma_y_pa (Pa), tau_pa (Pa) (a hash for several results).
- `surface_factor`: Surface factor with the coefficients `a` and `b`. Inputs: sut_pa: Pa; a: 1; b: 1. Result: ka (1). Also with `std_dev`.
- `tresca_safety_factor`: Tresca safety factor; `out_no_load` is 1 when the stress is 0. Inputs: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa; sy_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `tresca_stress`: Tresca stress. Inputs: s1_pa: Pa; s2_pa: Pa; s3_pa: Pa. Result: sigma_pa (Pa). Also with `std_dev`.
- `von_mises_safety_factor`: Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity). Inputs: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa; sy_pa: Pa. Result: safety_factor (1). Also with `std_dev`.
- `von_mises_stress`: Von Mises stress. Inputs: sigma_xx_pa: Pa; sigma_yy_pa: Pa; sigma_zz_pa: Pa; sigma_xy_pa: Pa; sigma_yz_pa: Pa; sigma_zx_pa: Pa. Result: sigma_pa (Pa). Also with `std_dev`.
<!-- functions:end -->

Calls that take a list, a structure or a function (`bolted_joint`, `clamped_member_stiffness`, `fillet_weld_group_stress`,
`hertz_cylinder_contact`, `hertz_sphere_contact`, `marin_endurance_limit`, `palmgren_miner_damage`,
`paris_cycles_with_geometry`) and the calls on whole lists (`*_batch`) are not in this module yet.

## Release notes

### 0.1.0

- The first release of the Perl module: all functions of the C library with plain numbers, the form with
  `std_dev` and `correlation`, the settings with files and environment variables, and errors as objects.
