<!-- user-page -->
# machdesign for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The distribution `Math::RiceMath::Machdesign` calls a C library with `FFI::Platypus`. It needs Perl 5.30 or
later, `FFI::Platypus` 2.00 or later and `FFI::CheckLib`. All units are SI (m, kg, s, N, Pa, rad, K); an input in
another unit has the unit in its name.

## Install

Install the Perl distribution from CPAN:

```sh
cpanm Math::RiceMath::Machdesign
```

The C library is separate. Get the source from
[the repository](https://github.com/ricemath/ricemath-machdesign), then build the C library:

```
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-machdesign-capi
```

For an install from the source folder:

```sh
cd perl
perl Makefile.PL
make
make test
make install
```

Set `PLRMATHMACHDESIGN_LIB` to the file of the C library (for example `target/release/libricemath_machdesign_capi.so`)
when the library is not in a folder that the system searches. Linux uses `libricemath_machdesign_capi.so`,
macOS uses `libricemath_machdesign_capi.dylib`, and Windows uses `ricemath_machdesign_capi.dll`. The loader checks
this variable first, then optional `Alien::RiceMath`, then system folders through `FFI::CheckLib`, then the
repository target folder. `Alien::RiceMath` is not required. For a run before `make install`, use
`perl -Iperl/lib program.pl` from the source folder.

## A first call

The torque of a bolt for a nut factor of 0.2, a diameter of 0.01 m and a force of 10000 N.

```perl
# example
use strict;
use warnings;
use Math::RiceMath::Machdesign qw(bolt_torque);
use Math::RiceMath::Machdesign::Settings;

print bolt_torque( 0.2, 0.01, 10000 ), "\n";
my $u = bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 0.02, 0, 100 ] } );
print "$u->{value} ", ( $u->{std_dev} > 0 ? 'yes' : 'no' ), "\n";
eval { bolt_torque( 0.2, 0.01, -1 ); 1 } or print $@->kind, ' ', $@->argument, "\n";
print Math::RiceMath::Machdesign::Settings->new->get('constants.speed_of_light')->{value}, "\n";
```

```text
20
20 yes
OutOfRange force
299792458
```

## How to read an error

A call with a bad input dies with an object of the class `Math::RiceMath::Machdesign::Error`. In `eval`, the object is
in `$@`. `kind` is the name of the kind, for example `OutOfRange` or `NotFinite`. `argument` is the name of the
input and `reason` gives more text when the library has it (it can be empty). A config text error has a kind that starts with `Config` and gives `line`, `start` and
`end` of the fault. A call that dies does not change the settings. Printing the object gives the kind, the input and the
reason.

## How to give an uncertainty

Add the option `std_dev` as a hash reference after the inputs. Its value is a list with one standard deviation for each
input, or a hash reference with the names of the inputs (an input that is not named has a standard deviation of 0).
The result is a hash reference with `value`, `std_dev` and `warning` (undef when there is none; else a hash reference
with `kind` and `input`). With the option `correlation`, a list of lists (one row for each input), the result also has
`gradient`, the derivative for each input. Only a function with inputs that are all numbers has the option; the call
with an uncertainty uses the built-in default settings.

## Settings

A function that uses a constant of a paper takes the option `settings`. The `_with` form of a function takes the
settings object as its first input.

- `Math::RiceMath::Machdesign::Settings->new` has the defaults. `from_yaml($text)` and `from_file($path)` read the
  section `machdesign` of a YAML text. `from_env_text($text)` reads `.env` text.
- `from_environment(\%ENV)` reads the variables `RICEMATH_MACHDESIGN_*`.
- `get($key)` gives a hash reference with `value` and `std_dev`. `set($key, $value, $std_dev)`,
  `set_fraction($key, $num, $den)` and `set_named($key, $set)` change a setting and give the object back.
- `Math::RiceMath::Machdesign::Settings->set_default($settings)` sets the settings that the calls without the
  option use. `set_default(undef)` removes them.
- `yaml` writes the settings as text, `describe` lists each setting with its unit and citation, `validate` checks
  all values and `fingerprint` gives a number for the settings.

```perl
use Math::RiceMath::Machdesign qw(endurance_limit_estimate);
use Math::RiceMath::Machdesign::Settings;

my $s = Math::RiceMath::Machdesign::Settings->from_yaml("machdesign:\n  endurance_limit.ratio: 0.45\n");
print endurance_limit_estimate( 8.0e8, { settings => $s } ), "\n";
```

```text
360000000
```

## Arrays

A function with the name `<name>_batch` takes one list reference for each input, all of the same length. It gives a
hash reference with `values` (a list) and `first_bad` (undef, or a hash reference with `index` and `kind` of the first
element that gave an error).

## Functions

Each function is a name of the package `Math::RiceMath::Machdesign`. Give the inputs in the order of the list. A function with a result of one number returns the number. Another function returns a hash reference with one key for each result. A function with a `_with` form takes a settings object first. A function with the form for uncertain numbers also takes the option `std_dev`. Units are SI; the unit of an input is in the list. A result key has the name of the result in the list.

- `stress_transform_2d`: inputs sigma_x_pa (Pa), sigma_y_pa (Pa), tau_xy_pa (Pa), theta_rad (rad). Result: sigma_x_pa (Pa), sigma_y_pa (Pa), tau_pa (Pa). plane stress. Result types `Transform2D` and `MohrCircle2D`.
- `mohr_circle_2d`: inputs sigma_x_pa (Pa), sigma_y_pa (Pa), tau_xy_pa (Pa). Result: centre_pa (Pa), radius_pa (Pa), sigma_1_pa (Pa), sigma_2_pa (Pa), tau_max_pa (Pa), theta_p_rad (rad). plane stress. Result types `Transform2D` and `MohrCircle2D`.
- `stress_invariants_3d`: inputs sigma_xx_pa (Pa), sigma_yy_pa (Pa), sigma_zz_pa (Pa), sigma_xy_pa (Pa), sigma_yz_pa (Pa), sigma_zx_pa (Pa). Result: i1_pa (Pa), i2_pa2 (Pa2), i3_pa3 (Pa3). from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.
- `principal_stresses_3d`: inputs sigma_xx_pa (Pa), sigma_yy_pa (Pa), sigma_zz_pa (Pa), sigma_xy_pa (Pa), sigma_yz_pa (Pa), sigma_zx_pa (Pa). Result: sigma_1_pa (Pa), sigma_2_pa (Pa), sigma_3_pa (Pa). from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.
- `octahedral_shear_stress`: inputs s1_pa (Pa), s2_pa (Pa), s3_pa (Pa). Result: tau_pa (Pa). Option `std_dev`.
- `von_mises_stress`: inputs sigma_xx_pa (Pa), sigma_yy_pa (Pa), sigma_zz_pa (Pa), sigma_xy_pa (Pa), sigma_yz_pa (Pa), sigma_zx_pa (Pa). Result: sigma_pa (Pa). Option `std_dev`.
- `tresca_stress`: inputs s1_pa (Pa), s2_pa (Pa), s3_pa (Pa). Result: sigma_pa (Pa). Option `std_dev`.
- `von_mises_safety_factor`: inputs sigma_xx_pa (Pa), sigma_yy_pa (Pa), sigma_zz_pa (Pa), sigma_xy_pa (Pa), sigma_yz_pa (Pa), sigma_zx_pa (Pa), sy_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `tresca_safety_factor`: inputs s1_pa (Pa), s2_pa (Pa), s3_pa (Pa), sy_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `max_normal_stress_safety_factor`: inputs s1_pa (Pa), s3_pa (Pa), sut_pa (Pa), suc_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `coulomb_mohr_safety_factor`: inputs s1_pa (Pa), s3_pa (Pa), sut_pa (Pa), suc_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `modified_mohr_safety_factor`: inputs s1_pa (Pa), s3_pa (Pa), sut_pa (Pa), suc_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `endurance_limit_estimate`: inputs sut_pa (Pa). Result: se_prime_pa (Pa).
- `endurance_limit_estimate_with`: inputs settings (no unit), sut_pa (Pa). Result: se_prime_pa (Pa).
- `size_factor`: inputs set_key (no unit), diameter_m (m). Result: kb (no unit).
- `surface_factor`: inputs sut_pa (Pa), a (no unit), b (no unit). Result: ka (no unit). Option `std_dev`.
- `marin_endurance_limit`: inputs se_prime_pa (Pa), surface (no unit), size (no unit), load (no unit), temperature (no unit), reliability (no unit), miscellaneous (no unit). Result: se_pa (Pa), used (no unit).
- `basquin_strength`: inputs cycles (no unit), sut_pa (Pa), se_pa (Pa), f (no unit). Result: strength_pa (Pa). Option `std_dev`.
- `basquin_cycles`: inputs sa_reversed_pa (Pa), sut_pa (Pa), se_pa (Pa), f (no unit). Result: cycles (no unit), no_failure (no unit). Option `std_dev`.
- `modified_goodman`: inputs sa_pa (Pa), sm_pa (Pa), se_pa (Pa), sut_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `soderberg`: inputs sa_pa (Pa), sm_pa (Pa), se_pa (Pa), sy_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `gerber`: inputs sa_pa (Pa), sm_pa (Pa), se_pa (Pa), sut_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `elliptic`: inputs sa_pa (Pa), sm_pa (Pa), se_pa (Pa), sy_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `langer_first_cycle`: inputs sa_pa (Pa), sm_pa (Pa), sy_pa (Pa). Result: safety_factor (no unit), no_load (no unit). Option `std_dev`.
- `palmgren_miner_damage`: inputs applied (no unit), to_failure (no unit). Result: damage (no unit).
- `hertz_sphere_contact`: inputs force_n (N), e1_pa (Pa), nu1 (no unit), d1_m (m), e2_pa (Pa), nu2 (no unit), d2_m (m). Result: a_m (m), p_max_pa (Pa), approach_m (m).
- `hertz_cylinder_contact`: inputs force_n (N), e1_pa (Pa), nu1 (no unit), d1_m (m), e2_pa (Pa), nu2 (no unit), d2_m (m), length_m (m). Result: b_m (m), p_max_pa (Pa).
- `bolt_stiffness`: inputs ad_m2 (m2), at_m2 (m2), e_pa (Pa), l_t_m (m), l_d_m (m). Result: kb_n_per_m (N/m). Option `std_dev`.
- `clamped_member_stiffness`: inputs d_m (m), d_w_m (m), layers (no unit). Result: km_n_per_m (N/m).
- `clamped_member_stiffness_with`: inputs settings (no unit), d_m (m), d_w_m (m), layers (no unit). Result: km_n_per_m (N/m).
- `bolted_joint`: inputs kb_n_per_m (N/m), km_n_per_m (N/m), fi_n (N), p_n (N), at_m2 (m2), sp_pa (Pa), n_bolts (no unit). Result: c (no unit), separation_factor (no unit), bolt_stress_pa (Pa), proof_factor (no unit), load_factor (no unit).
- `bolt_torque`: inputs k (no unit), d_m (m), force_n (N). Result: torque_n_m (N m). Option `std_dev`.
- `helical_spring_direct_shear_factor`: inputs c (no unit). Result: ks (no unit). Option `std_dev`.
- `helical_spring_stress`: inputs force_n (N), d_mean_m (m), d_m (m). Result: tau_pa (Pa). Option `std_dev`.
- `helical_spring_stress_k`: inputs force_n (N), d_mean_m (m), d_m (m), k (no unit). Result: tau_pa (Pa). Option `std_dev`.
- `helical_spring_rate`: inputs g_pa (Pa), d_m (m), d_mean_m (m), na (no unit). Result: rate_n_per_m (N/m). Option `std_dev`.
- `helical_spring_active_coils`: inputs end_type (no unit), nt (no unit). Result: na (no unit).
- `helical_spring_solid_length`: inputs end_type (no unit), d_m (m), nt (no unit). Result: length_m (m).
- `helical_spring_surge_frequency`: inputs hold (no unit), g_pa (Pa), d_m (m), d_mean_m (m), na (no unit), rho_kg_per_m3 (kg/m3). Result: frequency_hz (Hz).
- `shaft_diameter_de_goodman`: inputs ma_n_m (N m), mm_n_m (N m), ta_n_m (N m), tm_n_m (N m), se_pa (Pa), sut_pa (Pa), kf (no unit), kfs (no unit), n (no unit). Result: diameter_m (m). Option `std_dev`.
- `shaft_diameter_de_elliptic`: inputs ma_n_m (N m), mm_n_m (N m), ta_n_m (N m), tm_n_m (N m), se_pa (Pa), sy_pa (Pa), kf (no unit), kfs (no unit), n (no unit). Result: diameter_m (m). Option `std_dev`.
- `shaft_safety_factor_de_goodman`: inputs d_m (m), ma_n_m (N m), mm_n_m (N m), ta_n_m (N m), tm_n_m (N m), se_pa (Pa), sut_pa (Pa), kf (no unit), kfs (no unit). Result: safety_factor (no unit). Option `std_dev`.
- `shaft_safety_factor_de_elliptic`: inputs d_m (m), ma_n_m (N m), mm_n_m (N m), ta_n_m (N m), tm_n_m (N m), se_pa (Pa), sy_pa (Pa), kf (no unit), kfs (no unit). Result: safety_factor (no unit). Option `std_dev`.
- `gear_tooth_bending_stress`: inputs wt_n (N), b_m (m), m_m (m), y (no unit), k (no unit). Result: sigma_pa (Pa). Option `std_dev`.
- `gear_tooth_contact_stress`: inputs wt_n (N), b_m (m), d1_m (m), d2_m (m), pressure_angle_rad (rad), ze_sqrt_pa (Pa sqrt(m)), k (no unit). Result: sigma_pa (Pa). Option `std_dev`.
- `elastic_coefficient`: inputs e1_pa (Pa), nu1 (no unit), e2_pa (Pa), nu2 (no unit). Result: ze_sqrt_pa (Pa sqrt(m)). Option `std_dev`.
- `bearing_equivalent_radial_load`: inputs fr_n (N), fa_n (N), x (no unit), y (no unit), v (no unit). Result: load_n (N), is_floored (no unit). Option `std_dev`.
- `bearing_l10_life`: inputs c10_n (N), p_n (N), exponent (no unit). Result: life_mrev (million revolutions). Option `std_dev`.
- `bearing_l10_life_with`: inputs settings (no unit), kind (no unit), c10_n (N), p_n (N). Result: life_mrev (million revolutions).
- `bearing_l10_hours`: inputs c10_n (N), p_n (N), exponent (no unit), speed_rev_per_s (no unit). Result: hours (no unit). Option `std_dev`.
- `bearing_l10_hours_with`: inputs settings (no unit), kind (no unit), c10_n (N), p_n (N), speed_rev_per_s (no unit). Result: hours (no unit).
- `fatigue_notch_factor`: inputs kt (no unit), q (no unit). Result: kf (no unit). Option `std_dev`.
- `notch_sensitivity_peterson`: inputs r_m (m), a_m (m). Result: q (no unit). Option `std_dev`.
- `notch_sensitivity_neuber`: inputs r_m (m), rho_m (m). Result: q (no unit). Option `std_dev`.
- `mode_i_stress_intensity`: inputs sigma_pa (Pa), a_m (m), y (no unit). Result: k_pa_sqrt_m (m). Option `std_dev`.
- `critical_crack_length`: inputs kic_pa_sqrt_m (m), sigma_pa (Pa), y (no unit). Result: a_m (m). Option `std_dev`.
- `paris_c_to_si`: inputs c (no unit), m (no unit). Result: c_si (no unit). Option `std_dev`.
- `paris_cycles`: inputs a0_m (m), af_m (m), delta_sigma_pa (Pa), y (no unit), c (no unit), m (no unit). Result: cycles (no unit). Option `std_dev`.
- `sines_criterion`: inputs tau_oct_a_pa (Pa), sigma_h_mean_pa (Pa), alpha (no unit), beta_pa (Pa). Result: n (no unit). Option `std_dev`.
- `crossland_criterion`: inputs sqrt_j2_a_pa (Pa), sigma_h_max_pa (Pa), alpha (no unit), beta_pa (Pa). Result: n (no unit). Option `std_dev`.
- `sines_beta`: inputs f_pa (Pa). Result: beta_pa (Pa). Option `std_dev`.
- `crossland_alpha`: inputs t_pa (Pa), f_pa (Pa). Result: alpha (no unit). Option `std_dev`.
- `curved_beam_stress`: inputs moment_n_m (N m), force_n (N), area_m2 (m2), r_c_m (m), e_m (m), r_i_m (m), r_o_m (m). Result: inner_pa (Pa), outer_pa (Pa).
- `neutral_radius_rectangle`: inputs r_i_m (m), h_m (m). Result: r_n_m (N m). Option `std_dev`.
- `neutral_radius_circle`: inputs r_c_m (m), radius_m (m). Result: r_n_m (N m). Option `std_dev`.
- `neutral_radius_trapezoid`: inputs r_i_m (m), h_m (m), b_i_m (m), b_o_m (m). Result: r_n_m (N m). Option `std_dev`.
- `neutral_radius_t_section`: inputs r_i_m (m), flange_width_m (m), flange_thickness_m (m), web_thickness_m (m), web_height_m (m). Result: r_n_m (N m). Option `std_dev`.
- `curved_beam_eccentricity_rectangle`: inputs r_i_m (m), h_m (m). Result: e_m (m). Option `std_dev`.
- `curved_beam_eccentricity_circle`: inputs r_c_m (m), radius_m (m). Result: e_m (m). Option `std_dev`.
- `interference_fit_pressure`: inputs delta_m (m), r_m (m), r_i_m (m), r_o_m (m), e_i_pa (Pa), nu_i (no unit), e_o_pa (Pa), nu_o (no unit). Result: pressure_pa (Pa). Option `std_dev`.
- `interference_fit_stresses`: inputs delta_m (m), r_m (m), r_i_m (m), r_o_m (m), e_i_pa (Pa), nu_i (no unit), e_o_pa (Pa), nu_o (no unit). Result: pressure_pa (Pa), hub_contact_hoop_pa (Pa), hub_outer_hoop_pa (Pa), shaft_contact_hoop_pa (Pa), shaft_bore_hoop_pa (Pa).
- `interference_fit_capacity`: inputs pressure_pa (Pa), mu (no unit), r_m (m), length_m (m). Result: axial_force_n (N), torque_n_m (N m).
- `fillet_weld_group_stress`: inputs welds (no unit), fx_n (N), fy_n (N), fz_n (N), mx_n_m (N m), my_n_m (N m), torsion_n_m (N m). Result: centroid_x_m (m), centroid_y_m (m), area_m2 (m2), i_xx_m4 (m4), i_yy_m4 (m4), i_xy_m4 (m4), max_stress_pa (Pa), point_x_m (m), point_y_m (m), weld (no unit).
- `power_screw_raise_torque`: inputs force_n (N), d_m (m), lead_m (m), mu (no unit), alpha_rad (rad), collar_mu (no unit), collar_d_m (m). Result: torque_n_m (N m). Option `std_dev`.
- `power_screw_lower_torque`: inputs force_n (N), d_m (m), lead_m (m), mu (no unit), alpha_rad (rad), collar_mu (no unit), collar_d_m (m). Result: torque_n_m (N m). Option `std_dev`.
- `power_screw_efficiency`: inputs force_n (N), lead_m (m), torque_n_m (N m). Result: efficiency (no unit). Option `std_dev`.
- `power_screw_self_locking`: inputs d_m (m), lead_m (m), mu (no unit), alpha_rad (rad). Result: is_self_locking (no unit).
- `clutch_torque_uniform_wear`: inputs faces (no unit), mu (no unit), force_n (N), r_i_m (m), r_o_m (m). Result: torque_n_m (N m). Option `std_dev`.
- `clutch_torque_uniform_pressure`: inputs faces (no unit), mu (no unit), force_n (N), r_i_m (m), r_o_m (m). Result: torque_n_m (N m). Option `std_dev`.
- `octahedral_shear_stress_batch`: inputs s1_pa (Pa), s2_pa (Pa), s3_pa (Pa). Result: a hash reference with `values` and `first_bad`.
- `tresca_stress_batch`: inputs s1_pa (Pa), s2_pa (Pa), s3_pa (Pa). Result: a hash reference with `values` and `first_bad`.
- `helical_spring_stress_batch`: inputs force_n (N), d_mean_m (m), d_m (m). Result: a hash reference with `values` and `first_bad`.
- `helical_spring_rate_batch`: inputs g_pa (Pa), d_m (m), d_mean_m (m), na (no unit). Result: a hash reference with `values` and `first_bad`.
- `bolt_torque_batch`: inputs k (no unit), d_m (m), force_n (N). Result: a hash reference with `values` and `first_bad`.
- `gear_tooth_bending_stress_batch`: inputs wt_n (N), b_m (m), m_m (m), y (no unit), k (no unit). Result: a hash reference with `values` and `first_bad`.
- `endurance_limit_estimate_batch`: inputs settings (no unit), sut_pa (Pa). Result: a hash reference with `values` and `first_bad`.

## Release notes

- 0.1.0: the first version. It has the calls of the C library, settings and uncertain numbers.
- Not in this version: `paris_cycles_with_geometry` (it needs a function pointer).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
