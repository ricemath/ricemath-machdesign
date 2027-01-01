<!-- user-page -->
# ricemath_machdesign for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

## What it does

`ricemath_machdesign` is a Fortran module for machine design calculations: stress, fatigue, contact, bolts,
springs, drives, fracture and joints. It calls the C library of the same name, so the numbers are the same as in
the Rust, C, Python and JavaScript packages. All units are SI (m, kg, s, N, Pa, rad, K). A name that ends in `_pa`,
`_m`, `_rad` and so on says the unit of the argument. Angles are in radians.

## Install from the source folder

You need `gfortran` (version 9 or later), the Fortran package manager `fpm`, and the C library. From the root of the
source folder:

```text
cargo build --release -p ricemath-machdesign-capi
cd fortran
fpm build --flag "-std=f2018 -Wall -Wextra" --link-flag "-L../target/release -Wl,-rpath,$PWD/../target/release"
fpm test  --flag "-std=f2018 -Wall -Wextra" --link-flag "-L../target/release -Wl,-rpath,$PWD/../target/release"
```

To use the package in your own program, add the folder `fortran` as a path dependency in the `fpm.toml` of your program:

```toml
[dependencies]
ricemath_machdesign = { path = "/path/to/source/fortran" }
```

Then write `use ricemath_machdesign` and link with `-lricemath_machdesign_capi`.

## One complete example

```fortran
program readme
    use ricemath_machdesign
    implicit none
    real(dp) :: sigma, kb
    type(uncertain) :: result
    integer :: stat
    character(len=120) :: msg

    ! A plain call: the von Mises stress of a stress state in Pa.
    call von_mises_stress(80.0e6_dp, -20.0e6_dp, 30.0e6_dp, 25.0e6_dp, -10.0e6_dp, 15.0e6_dp, sigma)
    print '(a,es12.5,a)', 'von Mises stress: ', sigma, ' Pa'

    ! The same call with a standard deviation on each stress.
    call von_mises_stress(measured(80.0e6_dp, 1.0e6_dp), measured(-20.0e6_dp, 1.0e6_dp), &
                          measured(30.0e6_dp, 1.0e6_dp), measured(25.0e6_dp, 1.0e6_dp), &
                          measured(-10.0e6_dp, 1.0e6_dp), measured(15.0e6_dp, 1.0e6_dp), result)
    print '(a,es12.5,a,es12.5,a)', 'with uncertainty: ', result%value, ' +- ', result%std_dev, ' Pa'

    ! An error: ask for a set that does not exist, and read stat and errmsg.
    call size_factor('no_such_set', 0.02_dp, kb, stat=stat, errmsg=msg)
    print '(a,i0,a)', 'stat ', stat, ': ' // trim(msg)
end program readme
```

The output is:

```text
von Mises stress:  1.01735E+08 Pa
with uncertainty:  1.01735E+08 +-  1.38313E+06 Pa
stat 31: ConfigUnknownSet
```

## How to read an error

Each call has the optional arguments `stat` and `errmsg`. `stat` is 0 when the call worked. When it is not 0,
`errmsg` has the kind of the error, the name of the argument and the reason. The kinds are `OutOfRange`, `NotFinite`,
`BadSetting`, `BadStdDev`, `BadCorrelation`, `Unavailable` and the config errors (`ConfigUnknownKey` and others).
The module also has the number of each kind (for example `md_out_of_range`) and the function `error_name(stat)`.
When you give no `stat`, an error stops the program with the message. After an error the result is not a number (NaN).

## How to give an uncertainty

A call that has a form with an uncertain number takes arguments of the type `measured` (`measured(value, std_dev)`) in the
place of all the real arguments. The result is a `type(uncertain)` with `value`, `std_dev`, `warning_kind` and
`warning_input`. A standard deviation of 0 is an exact number. For inputs that are correlated, call
`name_propagate(values, std_devs, result, gradient, correlation=matrix)`. `correlation` is a square matrix with one row for
each input; the result has the gradient for each input. The rules are in `spec/uncertainty.md`.

## Settings

A function that uses the constant of a paper has the optional argument `settings` of the type `md_settings`.
Without it the defaults are used.

- `settings_init(s)`: the defaults.
- `settings_from_file(s, path)`: the section `machdesign` of a `.yml` file (the library never searches for a file).
- `settings_from_env(s, applied)`: the variables `RICEMATH_MACHDESIGN_*`. The name is the key in capitals; a `.` is written `__`
  (for example `RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT`). Add `_SD` for a standard deviation.
- `settings_apply_yaml(s, text, applied)` and `settings_apply_env_text(s, text, applied)`: apply config text.
- `settings_set(s, key, value, std_dev)`, `settings_set_fraction`, `settings_set_named(s, key, set_key)`, `settings_get(s, key, value, std_dev)`.
- `settings_set_default(s)` and `settings_default_get(s)`: keep the settings of the program.
- `settings_to_yaml(s, text)`: write the settings as YAML text.
- `settings_describe(s, text)`: the value, standard deviation and source of each key.
- `settings_fingerprint(s)` and `settings_validate(s)`.
- `settings_info_count()` gives the number of metadata entries. `settings_info(index, info, stat, errmsg)`
  reads one entry into `type(setting_info)` using an index from 1 through that count. Its fields are
  `key`, `unit`, `citation`, `locator`, `text` and logical `exact`. An invalid index preserves `info`.

The keys and the config text are in `docs/pages/settings.md`. The package reads no file and no variable unless you call
`settings_from_file` or `settings_from_env`.

## Functions

Each function is a subroutine. The inputs come first, then the results, then the optional `settings` (when it exists), `stat` and
`errmsg`. A result has the name of the C library result (`out_...`). A call with a list takes an array
(`real(dp), intent(in) :: x(:)`); a call that names a calibration set takes a text. The calibrations are in
`docs/pages/calibrations.md`.

<!-- functions:start -->
- `stress_transform_2d`: Stresses on axes turned by `theta_rad` (plain call). Inputs: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_xy_pa` (Pa), `theta_rad` (rad). Results: `out_sigma_x_pa` (Pa), `out_sigma_y_pa` (Pa), `out_tau_pa` (Pa).
- `mohr_circle_2d`: Mohr circle of a plane stress state (plain call). Inputs: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_xy_pa` (Pa). Results: `out_centre_pa` (Pa), `out_radius_pa` (Pa), `out_sigma_1_pa` (Pa), `out_sigma_2_pa` (Pa), `out_tau_max_pa` (Pa), `out_theta_p_rad` (rad).
- `stress_invariants_3d`: The three invariants of a stress tensor (plain call). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `out_i1_pa` (Pa), `out_i2_pa2` (Pa2), `out_i3_pa3` (Pa3).
- `principal_stresses_3d`: Principal stresses, largest first (plain call). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `out_sigma_1_pa` (Pa), `out_sigma_2_pa` (Pa), `out_sigma_3_pa` (Pa).
- `octahedral_shear_stress`: Octahedral shear stress (plain call). Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: `out_tau_pa` (Pa). Also with `measured` arguments, and `octahedral_shear_stress_propagate`.
- `von_mises_stress`: Von Mises stress (plain call). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `out_sigma_pa` (Pa). Also with `measured` arguments, and `von_mises_stress_propagate`.
- `tresca_stress`: Tresca stress (plain call). Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: `out_sigma_pa` (Pa). Also with `measured` arguments, and `tresca_stress_propagate`.
- `von_mises_safety_factor`: Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa), `sy_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `von_mises_safety_factor_propagate`.
- `tresca_safety_factor`: Tresca safety factor; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa), `sy_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `tresca_safety_factor_propagate`.
- `max_normal_stress_safety_factor`: Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `max_normal_stress_safety_factor_propagate`.
- `coulomb_mohr_safety_factor`: Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `coulomb_mohr_safety_factor_propagate`.
- `modified_mohr_safety_factor`: Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `modified_mohr_safety_factor_propagate`.
- `size_factor`: Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET. Inputs: `set_key` (1), `diameter_m` (m). Results: `out_kb` (1).
- `surface_factor`: Surface factor with the coefficients `a` and `b` (plain call). Inputs: `sut_pa` (Pa), `a` (1), `b` (1). Results: `out_ka` (1). Also with `measured` arguments, and `surface_factor_propagate`.
- `marin_endurance_limit`: Endurance limit with the Marin factors; a null factor is not used. `out_used` has 6 entries. Inputs: `se_prime_pa` (Pa), `surface` (1), `size` (1), `load` (1), `temperature` (1), `reliability` (1), `miscellaneous` (1). Results: `out_se_pa` (Pa), `out_used` (integer).
- `basquin_strength`: Fatigue strength at `cycles` (plain call). Inputs: `cycles` (1), `sut_pa` (Pa), `se_pa` (Pa), `f` (1). Results: `out_strength_pa` (Pa). Also with `measured` arguments, and `basquin_strength_propagate`.
- `basquin_cycles`: Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity). Inputs: `sa_reversed_pa` (Pa), `sut_pa` (Pa), `se_pa` (Pa), `f` (1). Results: `out_cycles` (1), `out_no_failure` (integer). Also with `measured` arguments, and `basquin_cycles_propagate`.
- `modified_goodman`: Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sut_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `modified_goodman_propagate`.
- `soderberg`: Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sy_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `soderberg_propagate`.
- `gerber`: Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sut_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `gerber_propagate`.
- `elliptic`: Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sy_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `elliptic_propagate`.
- `langer_first_cycle`: Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `sy_pa` (Pa). Results: `out_safety_factor` (1), `out_no_load` (integer). Also with `measured` arguments, and `langer_first_cycle_propagate`.
- `palmgren_miner_damage`: Palmgren-Miner damage sum of the cycles `applied` and `to_failure` (plain call). Inputs: `applied` (1), `to_failure` (1). Results: `out_damage` (1).
- `hertz_sphere_contact`: Hertz contact of two spheres; a null diameter is a flat plane. Inputs: `force_n` (N), `e1_pa` (Pa), `nu1` (1), `d1_m` (m), `e2_pa` (Pa), `nu2` (1), `d2_m` (m). Results: `out_a_m` (m), `out_p_max_pa` (Pa), `out_approach_m` (m).
- `hertz_cylinder_contact`: Hertz contact of two parallel cylinders; a null diameter is a flat plane. Inputs: `force_n` (N), `e1_pa` (Pa), `nu1` (1), `d1_m` (m), `e2_pa` (Pa), `nu2` (1), `d2_m` (m), `length_m` (m). Results: `out_b_m` (m), `out_p_max_pa` (Pa).
- `bolt_stiffness`: Stiffness of the bolt in N/m (plain call). Inputs: `ad_m2` (m2), `at_m2` (m2), `e_pa` (Pa), `l_t_m` (m), `l_d_m` (m). Results: `out_kb_n_per_m` (N/m). Also with `measured` arguments, and `bolt_stiffness_propagate`.
- `bolted_joint`: Factors of a preloaded bolted joint (plain call). Inputs: `kb_n_per_m` (N/m), `km_n_per_m` (N/m), `fi_n` (N), `p_n` (N), `at_m2` (m2), `sp_pa` (Pa), `n_bolts` (1). Results: `out_c` (1), `out_separation_factor` (1), `out_bolt_stress_pa` (Pa), `out_proof_factor` (1), `out_load_factor` (1).
- `bolt_torque`: Tightening torque in N m (plain call). Inputs: `k` (1), `d_m` (m), `force_n` (N). Results: `out_torque_n_m` (N m). Also with `measured` arguments, and `bolt_torque_propagate`.
- `helical_spring_direct_shear_factor`: Direct shear factor of a helical spring (plain call). Inputs: `c` (1). Results: `out_ks` (1). Also with `measured` arguments, and `helical_spring_direct_shear_factor_propagate`.
- `helical_spring_stress`: Shear stress of a helical spring (plain call). Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m). Results: `out_tau_pa` (Pa). Also with `measured` arguments, and `helical_spring_stress_propagate`.
- `helical_spring_stress_k`: Shear stress of a helical spring with the factor `k` (plain call). Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m), `k` (1). Results: `out_tau_pa` (Pa). Also with `measured` arguments, and `helical_spring_stress_k_propagate`.
- `helical_spring_rate`: Spring rate in N/m (plain call). Inputs: `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (1). Results: `out_rate_n_per_m` (N/m). Also with `measured` arguments, and `helical_spring_rate_propagate`.
- `helical_spring_active_coils`: Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*). Inputs: `end_type` (1), `nt` (1). Results: `out_na` (1).
- `helical_spring_solid_length`: Solid length in m (`end_type`: RM_MACHDESIGN_END_*). Inputs: `end_type` (1), `d_m` (m), `nt` (1). Results: `out_length_m` (m).
- `helical_spring_surge_frequency`: Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*). Inputs: `hold` (1), `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (1), `rho_kg_per_m3` (kg/m3). Results: `out_frequency_hz` (Hz).
- `shaft_diameter_de_goodman`: Diameter of a solid round shaft in m, distortion energy and Goodman line (plain call). Inputs: `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sut_pa` (Pa), `kf` (1), `kfs` (1), `n` (1). Results: `out_diameter_m` (m). Also with `measured` arguments, and `shaft_diameter_de_goodman_propagate`.
- `shaft_diameter_de_elliptic`: Diameter of a solid round shaft in m, distortion energy and elliptic line (plain call). Inputs: `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sy_pa` (Pa), `kf` (1), `kfs` (1), `n` (1). Results: `out_diameter_m` (m). Also with `measured` arguments, and `shaft_diameter_de_elliptic_propagate`.
- `shaft_safety_factor_de_goodman`: Safety factor of a given shaft diameter, Goodman line (plain call). Inputs: `d_m` (m), `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sut_pa` (Pa), `kf` (1), `kfs` (1). Results: `out_safety_factor` (1). Also with `measured` arguments, and `shaft_safety_factor_de_goodman_propagate`.
- `shaft_safety_factor_de_elliptic`: Safety factor of a given shaft diameter, elliptic line (plain call). Inputs: `d_m` (m), `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sy_pa` (Pa), `kf` (1), `kfs` (1). Results: `out_safety_factor` (1). Also with `measured` arguments, and `shaft_safety_factor_de_elliptic_propagate`.
- `gear_tooth_bending_stress`: Bending stress of a gear tooth in Pa (plain call). Inputs: `wt_n` (N), `b_m` (m), `m_m` (m), `y` (1), `k` (1). Results: `out_sigma_pa` (Pa). Also with `measured` arguments, and `gear_tooth_bending_stress_propagate`.
- `gear_tooth_contact_stress`: Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m` (plain call). Inputs: `wt_n` (N), `b_m` (m), `d1_m` (m), `d2_m` (m), `pressure_angle_rad` (rad), `ze_sqrt_pa` (Pa sqrt(m)), `k` (1). Results: `out_sigma_pa` (Pa). Also with `measured` arguments, and `gear_tooth_contact_stress_propagate`.
- `elastic_coefficient`: Elastic coefficient of a gear pair in sqrt(Pa) (plain call). Inputs: `e1_pa` (Pa), `nu1` (1), `e2_pa` (Pa), `nu2` (1). Results: `out_ze_sqrt_pa` (Pa sqrt(m)). Also with `measured` arguments, and `elastic_coefficient_propagate`.
- `bearing_equivalent_radial_load`: Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n` (plain call). Inputs: `fr_n` (N), `fa_n` (N), `x` (1), `y` (1), `v` (1). Results: `out_load_n` (N), `out_is_floored` (integer). Also with `measured` arguments, and `bearing_equivalent_radial_load_propagate`.
- `bearing_l10_life`: Rating life in 10^6 revolutions (plain call). Inputs: `c10_n` (N), `p_n` (N), `exponent` (1). Results: `out_life_mrev` (10^6 rev). Also with `measured` arguments, and `bearing_l10_life_propagate`.
- `bearing_l10_life_with`: Rating life in 10^6 revolutions, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*). Inputs: `kind` (1), `c10_n` (N), `p_n` (N). Results: `out_life_mrev` (10^6 rev). Optional argument `settings`.
- `bearing_l10_hours`: Rating life in hours (plain call). Inputs: `c10_n` (N), `p_n` (N), `exponent` (1), `speed_rev_per_s` (1). Results: `out_hours` (1). Also with `measured` arguments, and `bearing_l10_hours_propagate`.
- `bearing_l10_hours_with`: Rating life in hours, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*). Inputs: `kind` (1), `c10_n` (N), `p_n` (N), `speed_rev_per_s` (1). Results: `out_hours` (1). Optional argument `settings`.
- `fatigue_notch_factor`: Fatigue notch factor (plain call). Inputs: `kt` (1), `q` (1). Results: `out_kf` (1). Also with `measured` arguments, and `fatigue_notch_factor_propagate`.
- `notch_sensitivity_peterson`: Notch sensitivity of Peterson (plain call). Inputs: `r_m` (m), `a_m` (m). Results: `out_q` (1). Also with `measured` arguments, and `notch_sensitivity_peterson_propagate`.
- `notch_sensitivity_neuber`: Notch sensitivity of Neuber (plain call). Inputs: `r_m` (m), `rho_m` (m). Results: `out_q` (1). Also with `measured` arguments, and `notch_sensitivity_neuber_propagate`.
- `mode_i_stress_intensity`: Mode I stress intensity in Pa sqrt(m) (plain call). Inputs: `sigma_pa` (Pa), `a_m` (m), `y` (1). Results: `out_k_pa_sqrt_m` (m). Also with `measured` arguments, and `mode_i_stress_intensity_propagate`.
- `critical_crack_length`: Critical crack length in m (plain call). Inputs: `kic_pa_sqrt_m` (m), `sigma_pa` (Pa), `y` (1). Results: `out_a_m` (m). Also with `measured` arguments, and `critical_crack_length_propagate`.
- `paris_c_to_si`: Paris coefficient in SI units from mm per cycle and MPa sqrt(m). Inputs: `c` (1), `m` (1). Results: `out_c_si` (1). Also with `measured` arguments, and `paris_c_to_si_propagate`.
- `paris_cycles`: Cycles of crack growth from `a0_m` to `af_m` with a constant `y` (plain call). Inputs: `a0_m` (m), `af_m` (m), `delta_sigma_pa` (Pa), `y` (1), `c` (1), `m` (1). Results: `out_cycles` (1). Also with `measured` arguments, and `paris_cycles_propagate`.
- `paris_cycles_with_geometry`: Cycles of crack growth with a geometry factor `y(a_m)` from a C function; a null `kic_pa_sqrt_m` has no limit. Inputs: `a0_m` (m), `af_m` (m), `delta_sigma_pa` (Pa), `c` (1), `m` (1), `kic_pa_sqrt_m` (m), `intervals` (1), `y` (1). Results: `out_cycles` (1).
- `sines_criterion`: Safety factor of the Sines criterion (plain call). Inputs: `tau_oct_a_pa` (Pa), `sigma_h_mean_pa` (Pa), `alpha` (1), `beta_pa` (Pa). Results: `out_n` (1). Also with `measured` arguments, and `sines_criterion_propagate`.
- `crossland_criterion`: Safety factor of the Crossland criterion (plain call). Inputs: `sqrt_j2_a_pa` (Pa), `sigma_h_max_pa` (Pa), `alpha` (1), `beta_pa` (Pa). Results: `out_n` (1). Also with `measured` arguments, and `crossland_criterion_propagate`.
- `sines_beta`: Coefficient `beta` of the Sines criterion from the bending limit. Inputs: `f_pa` (Pa). Results: `out_beta_pa` (Pa). Also with `measured` arguments, and `sines_beta_propagate`.
- `crossland_alpha`: Coefficient `alpha` of the Crossland criterion from the torsion and bending limits. Inputs: `t_pa` (Pa), `f_pa` (Pa). Results: `out_alpha` (1). Also with `measured` arguments, and `crossland_alpha_propagate`.
- `curved_beam_stress`: Stresses at the inner and outer fibre of a curved beam in Pa (plain call). Inputs: `moment_n_m` (N m), `force_n` (N), `area_m2` (m2), `r_c_m` (m), `e_m` (m), `r_i_m` (m), `r_o_m` (m). Results: `out_inner_pa` (Pa), `out_outer_pa` (Pa).
- `neutral_radius_rectangle`: Neutral radius of a rectangle in m. Inputs: `r_i_m` (m), `h_m` (m). Results: `out_r_n_m` (N m). Also with `measured` arguments, and `neutral_radius_rectangle_propagate`.
- `neutral_radius_circle`: Neutral radius of a circle in m. Inputs: `r_c_m` (m), `radius_m` (m). Results: `out_r_n_m` (N m). Also with `measured` arguments, and `neutral_radius_circle_propagate`.
- `neutral_radius_trapezoid`: Neutral radius of a trapezoid in m. Inputs: `r_i_m` (m), `h_m` (m), `b_i_m` (m), `b_o_m` (m). Results: `out_r_n_m` (N m). Also with `measured` arguments, and `neutral_radius_trapezoid_propagate`.
- `neutral_radius_t_section`: Neutral radius of a T section in m. Inputs: `r_i_m` (m), `flange_width_m` (m), `flange_thickness_m` (m), `web_thickness_m` (m), `web_height_m` (m). Results: `out_r_n_m` (N m). Also with `measured` arguments, and `neutral_radius_t_section_propagate`.
- `curved_beam_eccentricity_rectangle`: Eccentricity of a rectangle in m. Inputs: `r_i_m` (m), `h_m` (m). Results: `out_e_m` (m). Also with `measured` arguments, and `curved_beam_eccentricity_rectangle_propagate`.
- `curved_beam_eccentricity_circle`: Eccentricity of a circle in m. Inputs: `r_c_m` (m), `radius_m` (m). Results: `out_e_m` (m). Also with `measured` arguments, and `curved_beam_eccentricity_circle_propagate`.
- `interference_fit_pressure`: Pressure of a press fit in Pa (plain call). Inputs: `delta_m` (m), `r_m` (m), `r_i_m` (m), `r_o_m` (m), `e_i_pa` (Pa), `nu_i` (1), `e_o_pa` (Pa), `nu_o` (1). Results: `out_pressure_pa` (Pa). Also with `measured` arguments, and `interference_fit_pressure_propagate`.
- `interference_fit_stresses`: Pressure and hoop stresses of a press fit in Pa (plain call). Inputs: `delta_m` (m), `r_m` (m), `r_i_m` (m), `r_o_m` (m), `e_i_pa` (Pa), `nu_i` (1), `e_o_pa` (Pa), `nu_o` (1). Results: `out_pressure_pa` (Pa), `out_hub_contact_hoop_pa` (Pa), `out_hub_outer_hoop_pa` (Pa), `out_shaft_contact_hoop_pa` (Pa), `out_shaft_bore_hoop_pa` (Pa).
- `interference_fit_capacity`: Axial force in N and torque in N m that a press fit holds (plain call). Inputs: `pressure_pa` (Pa), `mu` (1), `r_m` (m), `length_m` (m). Results: `out_axial_force_n` (N), `out_torque_n_m` (N m).
- `fillet_weld_group_stress`: Largest stress of a group of fillet welds; `out_weld` is the index of the weld that holds the point. Inputs: `welds` (1), `fx_n` (N), `fy_n` (N), `fz_n` (N), `mx_n_m` (N m), `my_n_m` (N m), `torsion_n_m` (N m). Results: `out_centroid_x_m` (m), `out_centroid_y_m` (m), `out_area_m2` (m2), `out_i_xx_m4` (m4), `out_i_yy_m4` (m4), `out_i_xy_m4` (m4), `out_max_stress_pa` (Pa), `out_point_x_m` (m), `out_point_y_m` (m), `out_weld` (integer).
- `power_screw_raise_torque`: Torque to raise the load in N m (plain call). Inputs: `force_n` (N), `d_m` (m), `lead_m` (m), `mu` (1), `alpha_rad` (rad), `collar_mu` (1), `collar_d_m` (m). Results: `out_torque_n_m` (N m). Also with `measured` arguments, and `power_screw_raise_torque_propagate`.
- `power_screw_lower_torque`: Torque to lower the load in N m (plain call). Inputs: `force_n` (N), `d_m` (m), `lead_m` (m), `mu` (1), `alpha_rad` (rad), `collar_mu` (1), `collar_d_m` (m). Results: `out_torque_n_m` (N m). Also with `measured` arguments, and `power_screw_lower_torque_propagate`.
- `power_screw_efficiency`: Efficiency of a power screw. Inputs: `force_n` (N), `lead_m` (m), `torque_n_m` (N m). Results: `out_efficiency` (1). Also with `measured` arguments, and `power_screw_efficiency_propagate`.
- `power_screw_self_locking`: `out_is_self_locking` is 1 when the screw is self locking. Inputs: `d_m` (m), `lead_m` (m), `mu` (1), `alpha_rad` (rad). Results: `out_is_self_locking` (integer).
- `clutch_torque_uniform_wear`: Torque of a clutch in N m, uniform wear (plain call). Inputs: `faces` (1), `mu` (1), `force_n` (N), `r_i_m` (m), `r_o_m` (m). Results: `out_torque_n_m` (N m). Also with `measured` arguments, and `clutch_torque_uniform_wear_propagate`.
- `clutch_torque_uniform_pressure`: Torque of a clutch in N m, uniform pressure (plain call). Inputs: `faces` (1), `mu` (1), `force_n` (N), `r_i_m` (m), `r_o_m` (m). Results: `out_torque_n_m` (N m). Also with `measured` arguments, and `clutch_torque_uniform_pressure_propagate`.
- `octahedral_shear_stress_batch`: Octahedral shear stress for each element. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: batch result.
- `tresca_stress_batch`: Tresca stress for each element. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: batch result.
- `helical_spring_stress_batch`: Helical spring shear stress for each element. Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m). Results: batch result.
- `helical_spring_rate_batch`: Helical spring rate for each element. Inputs: `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (1). Results: batch result.
- `bolt_torque_batch`: Bolt tightening torque for each element. Inputs: `k` (1), `d_m` (m), `force_n` (N). Results: batch result.
- `gear_tooth_bending_stress_batch`: Gear tooth bending stress for each element. Inputs: `wt_n` (N), `b_m` (m), `m_m` (m), `y` (1), `k` (1). Results: batch result.
- `endurance_limit_estimate_batch`: Endurance limit estimate of a test bar for each element, with a settings block. Inputs: `sut_pa` (Pa). Results: batch result. Optional argument `settings`.
- `endurance_limit_estimate`: Estimate of the endurance limit of a test bar, with a settings block. Inputs: `sut_pa` (Pa). Results: `out_se_prime_pa` (Pa). Optional argument `settings`.
- `clamped_member_stiffness`: Stiffness of the clamped members in N/m, with a settings block (cone half angle). Inputs: `d_m` (m), `d_w_m` (m), `layer_thickness_m` (m). Results: `out_km_n_per_m` (N/m). Optional argument `settings`.
<!-- functions:end -->

## Release notes

- Unreleased: first Fortran package. All the calls of the C header, the generic forms with `measured`, the `_propagate` forms, the
  settings calls, and the tests of the other languages (reference rows and config cases).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
