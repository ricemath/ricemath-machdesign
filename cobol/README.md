<!-- user-page -->
# ricemath_machdesign for COBOL

## What it does

`ricemath_machdesign` has machine design calculations: stress, fatigue, contact, bolts, springs, drives, fracture and
joints. In COBOL you call the functions of the C library of the same name, so the numbers are the same as in the Rust, C,
Python, JavaScript and Fortran packages. All units are SI (m, kg, s, N, Pa, rad, K). A name that ends in `_pa`, `_m`,
`_rad` and so on says the unit of the argument. Angles are in radians.

Each call is `CALL "rm_machdesign_<name>"`. COBOL calls the C functions directly, so there is no wrapper to learn.

## Install from the source folder

You need GnuCOBOL (`cobc`, version 3.2 or later) and the C library. From the root of the source folder:

```text
cargo build --release -p ricemath-machdesign-capi
cobc -x -free -fstatic-call -Wall -I cobol/copy my_program.cob -o my_program \
    target/release/libricemath_machdesign_capi.a -lpthread -ldl -lm
```

The folder `cobol/copy/` has the copybooks. Write `COPY RMCODES.` for the status codes and the constants, and
`COPY RMTYPES.` for the groups of the C structs (`RM-DETAIL`, `RM-MEASURED`, `RM-UNCERTAIN`, `RM-BUDGET`, `RM-WELD` and
`RM-SETTING-INFO`). `COPY RMARGS.` gives working storage for the arguments that the tests use.

## One complete example

A `double` argument is a `COMP-2` item and you pass it `BY VALUE`. A result is a `COMP-2` item that you pass `BY REFERENCE`.
The call gives the status code as `RETURNING`.

```cobol
>>SOURCE FORMAT IS FREE
IDENTIFICATION DIVISION.
PROGRAM-ID. README.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMTYPES.
01 SIGMA-XX COMP-2 VALUE 80000000.
01 SIGMA-YY COMP-2 VALUE -20000000.
01 SIGMA-ZZ COMP-2 VALUE 30000000.
01 SIGMA-XY COMP-2 VALUE 25000000.
01 SIGMA-YZ COMP-2 VALUE -10000000.
01 SIGMA-ZX COMP-2 VALUE 15000000.
01 VON-MISES COMP-2.
01 BOLT-INPUTS.
   05 BOLT-INPUT OCCURS 3.
      10 INPUT-VALUE COMP-2.
      10 INPUT-STD-DEV COMP-2.
01 SHOWN PIC -(10)9.9(3).
01 RC BINARY-LONG.
PROCEDURE DIVISION.
MAIN-PARA.
    *> A plain call: the von Mises stress of a stress state in Pa.
    CALL "rm_machdesign_von_mises_stress" USING
        BY VALUE SIGMA-XX SIGMA-YY SIGMA-ZZ SIGMA-XY SIGMA-YZ SIGMA-ZX
        BY REFERENCE VON-MISES RM-DETAIL
        RETURNING RC
    COMPUTE SHOWN ROUNDED = VON-MISES
    DISPLAY "von Mises stress: " SHOWN " Pa, status " RC
    *> The same kind of call with a standard deviation: the tightening torque of a bolt in N m.
    MOVE 0.2 TO INPUT-VALUE(1)
    MOVE 0.02 TO INPUT-STD-DEV(1)
    MOVE 0.01 TO INPUT-VALUE(2)
    MOVE 0 TO INPUT-STD-DEV(2)
    MOVE 10000 TO INPUT-VALUE(3)
    MOVE 0 TO INPUT-STD-DEV(3)
    CALL "rm_machdesign_bolt_torque_u" USING
        BY REFERENCE BOLT-INPUTS RM-UNCERTAIN RM-DETAIL
        RETURNING RC
    COMPUTE SHOWN ROUNDED = RM-UNCERTAIN-VALUE
    DISPLAY "torque: " SHOWN " N m, status " RC
    COMPUTE SHOWN ROUNDED = RM-UNCERTAIN-STD-DEV
    DISPLAY "standard deviation: " SHOWN " N m"
    *> An error: a negative standard deviation. The status code is not 0.
    MOVE -1 TO INPUT-STD-DEV(1)
    CALL "rm_machdesign_bolt_torque_u" USING
        BY REFERENCE BOLT-INPUTS RM-UNCERTAIN RM-DETAIL
        RETURNING RC
    IF RC = RM-BAD-STD-DEV
        DISPLAY "error: bad standard deviation, status " RC
    END-IF
    STOP RUN.
```

Output:

```text
von Mises stress:   101734949.747 Pa, status +0000000000
torque:          20.000 N m, status +0000000000
standard deviation:           2.000 N m
error: bad standard deviation, status +0000000020
```

## How to read an error

Each call gives a status code. The code 0 (`RM-OK`) means success. After an error the results stay as they were.
The copybook `RMCODES` names the codes: `RM-NULL-POINTER` (1), `RM-BAD-ARGUMENT` (4), `RM-OUT-OF-RANGE` (10),
`RM-NOT-FINITE` (11), `RM-BAD-SETTING` (12), `RM-BAD-STD-DEV` (20), `RM-BAD-CORRELATION` (21), `RM-UNAVAILABLE` (22) and the
codes of a settings text from 30 (`RM-CONFIG-UNKNOWN-KEY`). Give the group `RM-DETAIL` as the last argument to also get the code
(`RM-DETAIL-KIND`), the line of a settings text (`RM-DETAIL-LINE`) and the name of the argument with the fault
(`RM-DETAIL-ARGUMENT`, a pointer, and `RM-DETAIL-ARGUMENT-LEN`, its length in bytes).

## How to give an uncertainty

A function that has a `_u` form takes a table of `RM-MEASURED` groups (a value and a standard deviation, in the order of the
plain call) and gives the group `RM-UNCERTAIN`: the value, the standard deviation and a warning. A standard deviation of 0
means that the number is exact. A negative standard deviation gives `RM-BAD-STD-DEV`.

A function that has a `_propagate` form takes three tables: the values, the standard deviations and the correlation matrix
(`n` by `n`, by row). Give a null pointer (`POINTER VALUE NULL`, `BY VALUE`) for the correlation when the inputs are
independent. The call also writes the gradient: the change of the result for a change of each input. A correlation entry that
is not possible gives `RM-BAD-CORRELATION`. The rules are in `spec/uncertainty.md`.

## Settings

A function that uses a constant of a paper has a second form that ends in `_with` and takes a settings block first. The block is an
area of bytes, `PIC X(8192)` at least; `rm_machdesign_settings_size` gives the size that the library needs. These calls
are the same as in the Python package:

- `rm_machdesign_settings_default`: write the defaults into the block.
- `rm_machdesign_settings_apply_yaml`: apply the section `machdesign` of the text of a `.yml` file (read the file with COBOL).
- `rm_machdesign_settings_apply_env_text` and `rm_machdesign_settings_apply_env_var`: apply the variables `RICEMATH_MACHDESIGN_*`.
- `rm_machdesign_settings_set`, `rm_machdesign_settings_set_fraction`, `rm_machdesign_settings_set_named` and
  `rm_machdesign_settings_get`: change or read one setting by its key.
- `rm_machdesign_settings_yaml`: write the settings as YAML text. `rm_machdesign_settings_fingerprint`: a short number for the settings.
- `rm_machdesign_settings_validate`: check the settings. `rm_machdesign_settings_info_count` and `rm_machdesign_settings_info`: describe each
  setting (key, unit, citation, locator and text).

A text argument is a pointer and a length in bytes (`BY REFERENCE` text, `BY VALUE` length as `BINARY-DOUBLE UNSIGNED`). The parser
is the one of the C library; the same cases as in the other languages are in `spec/config_cases.tsv`. The page `docs/pages/settings.md` lists
the settings and `docs/pages/calibrations.md` the calibration sets.

## Functions

Each entry gives the call, the names of the arguments and the result. The units are in the names of the arguments. An argument
that starts with `out_` is a result that you pass `BY REFERENCE`. The meaning of each function is in `docs/pages/functions.md`.
The function `rm_machdesign_paris_cycles_with_geometry` takes a pointer to a C function for the geometry factor; a COBOL
program cannot give one, so use `rm_machdesign_paris_cycles` with a number for the factor.

<!-- function-list:begin -->

- `CALL "rm_machdesign_settings_size"` with ``: Size in bytes of the settings block that the caller gives.
- `CALL "rm_machdesign_settings_align"` with ``: Alignment in bytes of the settings block.
- `CALL "rm_machdesign_settings_default"` with `out, detail`: Write the default settings into the caller block.
- `CALL "rm_machdesign_settings_get"` with `settings, key, key_len, out, detail`: Read a setting by key (`name`, `field.coefficient`, or the same with `_sd`).
- `CALL "rm_machdesign_settings_set"` with `settings, key, key_len, value, std_dev, detail`: Set a setting by key, with a value and a standard deviation. For a key that ends in `_sd`,
- `CALL "rm_machdesign_settings_set_fraction"` with `settings, key, key_len, num, den, detail`: Set a setting to the exact fraction `num / den`.
- `CALL "rm_machdesign_settings_set_named"` with `settings, key, key_len, set_key, set_key_len, detail`: Select a named set (`set_key`) for a set field (`key`).
- `CALL "rm_machdesign_settings_apply_yaml"` with `settings, text_ptr, text_len, applied, detail`: Apply the section `machdesign` of a `.yml` text. `applied` receives the number of lines applied.
- `CALL "rm_machdesign_settings_apply_env_text"` with `settings, text_ptr, text_len, applied, detail`: Apply the text of a `.env` file. `applied` receives the number of lines applied.
- `CALL "rm_machdesign_settings_apply_env_var"` with `settings, name, name_len, value, value_len, used, detail`: Apply one environment variable. `used` receives 1 when the name is for this library, else 0.
- `CALL "rm_machdesign_settings_yaml"` with `settings, buffer, capacity, needed, detail`: Write the settings as config text into `buffer` (`capacity` bytes, no NUL byte added).
- `CALL "rm_machdesign_settings_fingerprint"` with `settings, out, detail`: The fingerprint (FNV-1a, 64 bit) of the settings text.
- `CALL "rm_machdesign_settings_validate"` with `settings, detail`: Check that all settings are finite and in range.
- `CALL "rm_machdesign_settings_info_count"` with ``: Number of settings that `rm_machdesign_settings_info` describes.
- `CALL "rm_machdesign_settings_info"` with `index, out, detail`: Describe the setting at `index` (key, unit, citation, locator and text).
- `CALL "rm_machdesign_stress_transform_2d"` with `sigma_x_pa, sigma_y_pa, tau_xy_pa, theta_rad, out_sigma_x_pa, out_sigma_y_pa, out_tau_pa, detail`: Stresses on axes turned by `theta_rad` (plain call).
- `CALL "rm_machdesign_mohr_circle_2d"` with `sigma_x_pa, sigma_y_pa, tau_xy_pa, out_centre_pa, out_radius_pa, out_sigma_1_pa, out_sigma_2_pa, out_tau_max_pa, out_theta_p_rad, detail`: Mohr circle of a plane stress state (plain call).
- `CALL "rm_machdesign_stress_invariants_3d"` with `sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa, out_i1_pa, out_i2_pa2, out_i3_pa3, detail`: The three invariants of a stress tensor (plain call).
- `CALL "rm_machdesign_principal_stresses_3d"` with `sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa, out_sigma_1_pa, out_sigma_2_pa, out_sigma_3_pa, detail`: Principal stresses, largest first (plain call).
- `CALL "rm_machdesign_octahedral_shear_stress"` with `s1_pa, s2_pa, s3_pa, out_tau_pa, detail`: Octahedral shear stress (plain call).
- `CALL "rm_machdesign_von_mises_stress"` with `sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa, out_sigma_pa, detail`: Von Mises stress (plain call).
- `CALL "rm_machdesign_tresca_stress"` with `s1_pa, s2_pa, s3_pa, out_sigma_pa, detail`: Tresca stress (plain call).
- `CALL "rm_machdesign_von_mises_safety_factor"` with `sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa, sy_pa, out_safety_factor, out_no_load, detail`: Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity).
- `CALL "rm_machdesign_tresca_safety_factor"` with `s1_pa, s2_pa, s3_pa, sy_pa, out_safety_factor, out_no_load, detail`: Tresca safety factor; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_max_normal_stress_safety_factor"` with `s1_pa, s3_pa, sut_pa, suc_pa, out_safety_factor, out_no_load, detail`: Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_coulomb_mohr_safety_factor"` with `s1_pa, s3_pa, sut_pa, suc_pa, out_safety_factor, out_no_load, detail`: Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_modified_mohr_safety_factor"` with `s1_pa, s3_pa, sut_pa, suc_pa, out_safety_factor, out_no_load, detail`: Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_endurance_limit_estimate"` with `sut_pa, out_se_prime_pa, detail`: Estimate of the endurance limit of a test bar (plain call).
- `CALL "rm_machdesign_endurance_limit_estimate_with"` with `settings, sut_pa, out_se_prime_pa, detail`: Estimate of the endurance limit of a test bar, with a settings block.
- `CALL "rm_machdesign_size_factor"` with `set_key, set_key_len, diameter_m, out_kb, detail`: Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET.
- `CALL "rm_machdesign_surface_factor"` with `sut_pa, a, b, out_ka, detail`: Surface factor with the coefficients `a` and `b` (plain call).
- `CALL "rm_machdesign_marin_endurance_limit"` with `se_prime_pa, surface, size, load, temperature, reliability, miscellaneous, out_se_pa, out_used, detail`: Endurance limit with the Marin factors; a null factor is not used. `out_used` has 6 entries.
- `CALL "rm_machdesign_basquin_strength"` with `cycles, sut_pa, se_pa, f, out_strength_pa, detail`: Fatigue strength at `cycles` (plain call).
- `CALL "rm_machdesign_basquin_cycles"` with `sa_reversed_pa, sut_pa, se_pa, f, out_cycles, out_no_failure, detail`: Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity).
- `CALL "rm_machdesign_modified_goodman"` with `sa_pa, sm_pa, se_pa, sut_pa, out_safety_factor, out_no_load, detail`: Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_soderberg"` with `sa_pa, sm_pa, se_pa, sy_pa, out_safety_factor, out_no_load, detail`: Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_gerber"` with `sa_pa, sm_pa, se_pa, sut_pa, out_safety_factor, out_no_load, detail`: Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_elliptic"` with `sa_pa, sm_pa, se_pa, sy_pa, out_safety_factor, out_no_load, detail`: Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_langer_first_cycle"` with `sa_pa, sm_pa, sy_pa, out_safety_factor, out_no_load, detail`: Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0.
- `CALL "rm_machdesign_palmgren_miner_damage"` with `applied, applied_len, to_failure, to_failure_len, out_damage, detail`: Palmgren-Miner damage sum of the cycles `applied` and `to_failure` (plain call).
- `CALL "rm_machdesign_hertz_sphere_contact"` with `force_n, e1_pa, nu1, d1_m, e2_pa, nu2, d2_m, out_a_m, out_p_max_pa, out_approach_m, detail`: Hertz contact of two spheres; a null diameter is a flat plane.
- `CALL "rm_machdesign_hertz_cylinder_contact"` with `force_n, e1_pa, nu1, d1_m, e2_pa, nu2, d2_m, length_m, out_b_m, out_p_max_pa, detail`: Hertz contact of two parallel cylinders; a null diameter is a flat plane.
- `CALL "rm_machdesign_bolt_stiffness"` with `ad_m2, at_m2, e_pa, l_t_m, l_d_m, out_kb_n_per_m, detail`: Stiffness of the bolt in N/m (plain call).
- `CALL "rm_machdesign_clamped_member_stiffness"` with `d_m, d_w_m, layer_thickness_m, layer_modulus_pa, n_layers, out_km_n_per_m, detail`: Stiffness of the clamped members in N/m (plain call). Layers: 1 to 8, as thickness and modulus arrays.
- `CALL "rm_machdesign_clamped_member_stiffness_with"` with `settings, d_m, d_w_m, layer_thickness_m, layer_modulus_pa, n_layers, out_km_n_per_m, detail`: Stiffness of the clamped members in N/m, with a settings block (cone half angle).
- `CALL "rm_machdesign_bolted_joint"` with `kb_n_per_m, km_n_per_m, fi_n, p_n, at_m2, sp_pa, n_bolts, out_c, out_separation_factor, out_bolt_stress_pa, out_proof_factor, out_load_factor, detail`: Factors of a preloaded bolted joint (plain call).
- `CALL "rm_machdesign_bolt_torque"` with `k, d_m, force_n, out_torque_n_m, detail`: Tightening torque in N m (plain call).
- `CALL "rm_machdesign_helical_spring_direct_shear_factor"` with `c, out_ks, detail`: Direct shear factor of a helical spring (plain call).
- `CALL "rm_machdesign_helical_spring_stress"` with `force_n, d_mean_m, d_m, out_tau_pa, detail`: Shear stress of a helical spring (plain call).
- `CALL "rm_machdesign_helical_spring_stress_k"` with `force_n, d_mean_m, d_m, k, out_tau_pa, detail`: Shear stress of a helical spring with the factor `k` (plain call).
- `CALL "rm_machdesign_helical_spring_rate"` with `g_pa, d_m, d_mean_m, na, out_rate_n_per_m, detail`: Spring rate in N/m (plain call).
- `CALL "rm_machdesign_helical_spring_active_coils"` with `end_type, nt, out_na, detail`: Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*).
- `CALL "rm_machdesign_helical_spring_solid_length"` with `end_type, d_m, nt, out_length_m, detail`: Solid length in m (`end_type`: RM_MACHDESIGN_END_*).
- `CALL "rm_machdesign_helical_spring_surge_frequency"` with `hold, g_pa, d_m, d_mean_m, na, rho_kg_per_m3, out_frequency_hz, detail`: Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*).
- `CALL "rm_machdesign_shaft_diameter_de_goodman"` with `ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sut_pa, kf, kfs, n, out_diameter_m, detail`: Diameter of a solid round shaft in m, distortion energy and Goodman line (plain call).
- `CALL "rm_machdesign_shaft_diameter_de_elliptic"` with `ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sy_pa, kf, kfs, n, out_diameter_m, detail`: Diameter of a solid round shaft in m, distortion energy and elliptic line (plain call).
- `CALL "rm_machdesign_shaft_safety_factor_de_goodman"` with `d_m, ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sut_pa, kf, kfs, out_safety_factor, detail`: Safety factor of a given shaft diameter, Goodman line (plain call).
- `CALL "rm_machdesign_shaft_safety_factor_de_elliptic"` with `d_m, ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sy_pa, kf, kfs, out_safety_factor, detail`: Safety factor of a given shaft diameter, elliptic line (plain call).
- `CALL "rm_machdesign_gear_tooth_bending_stress"` with `wt_n, b_m, m_m, y, k, out_sigma_pa, detail`: Bending stress of a gear tooth in Pa (plain call).
- `CALL "rm_machdesign_gear_tooth_contact_stress"` with `wt_n, b_m, d1_m, d2_m, pressure_angle_rad, ze_sqrt_pa, k, out_sigma_pa, detail`: Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m` (plain call).
- `CALL "rm_machdesign_elastic_coefficient"` with `e1_pa, nu1, e2_pa, nu2, out_ze_sqrt_pa, detail`: Elastic coefficient of a gear pair in sqrt(Pa) (plain call).
- `CALL "rm_machdesign_bearing_equivalent_radial_load"` with `fr_n, fa_n, x, y, v, out_load_n, out_is_floored, detail`: Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n` (plain call).
- `CALL "rm_machdesign_bearing_l10_life"` with `c10_n, p_n, exponent, out_life_mrev, detail`: Rating life in 10^6 revolutions (plain call).
- `CALL "rm_machdesign_bearing_l10_life_with"` with `settings, kind, c10_n, p_n, out_life_mrev, detail`: Rating life in 10^6 revolutions, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*).
- `CALL "rm_machdesign_bearing_l10_hours"` with `c10_n, p_n, exponent, speed_rev_per_s, out_hours, detail`: Rating life in hours (plain call).
- `CALL "rm_machdesign_bearing_l10_hours_with"` with `settings, kind, c10_n, p_n, speed_rev_per_s, out_hours, detail`: Rating life in hours, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*).
- `CALL "rm_machdesign_fatigue_notch_factor"` with `kt, q, out_kf, detail`: Fatigue notch factor (plain call).
- `CALL "rm_machdesign_notch_sensitivity_peterson"` with `r_m, a_m, out_q, detail`: Notch sensitivity of Peterson (plain call).
- `CALL "rm_machdesign_notch_sensitivity_neuber"` with `r_m, rho_m, out_q, detail`: Notch sensitivity of Neuber (plain call).
- `CALL "rm_machdesign_mode_i_stress_intensity"` with `sigma_pa, a_m, y, out_k_pa_sqrt_m, detail`: Mode I stress intensity in Pa sqrt(m) (plain call).
- `CALL "rm_machdesign_critical_crack_length"` with `kic_pa_sqrt_m, sigma_pa, y, out_a_m, detail`: Critical crack length in m (plain call).
- `CALL "rm_machdesign_paris_c_to_si"` with `c, m, out_c_si, detail`: Paris coefficient in SI units from mm per cycle and MPa sqrt(m).
- `CALL "rm_machdesign_paris_cycles"` with `a0_m, af_m, delta_sigma_pa, y, c, m, out_cycles, detail`: Cycles of crack growth from `a0_m` to `af_m` with a constant `y` (plain call).
- `CALL "rm_machdesign_paris_cycles_with_geometry"` with `a0_m, af_m, delta_sigma_pa, c, m, kic_pa_sqrt_m, intervals, y, out_cycles, detail`: Cycles of crack growth with a geometry factor `y(a_m)` from a C function; a null `kic_pa_sqrt_m` has no limit.
- `CALL "rm_machdesign_sines_criterion"` with `tau_oct_a_pa, sigma_h_mean_pa, alpha, beta_pa, out_n, detail`: Safety factor of the Sines criterion (plain call).
- `CALL "rm_machdesign_crossland_criterion"` with `sqrt_j2_a_pa, sigma_h_max_pa, alpha, beta_pa, out_n, detail`: Safety factor of the Crossland criterion (plain call).
- `CALL "rm_machdesign_sines_beta"` with `f_pa, out_beta_pa, detail`: Coefficient `beta` of the Sines criterion from the bending limit.
- `CALL "rm_machdesign_crossland_alpha"` with `t_pa, f_pa, out_alpha, detail`: Coefficient `alpha` of the Crossland criterion from the torsion and bending limits.
- `CALL "rm_machdesign_curved_beam_stress"` with `moment_n_m, force_n, area_m2, r_c_m, e_m, r_i_m, r_o_m, out_inner_pa, out_outer_pa, detail`: Stresses at the inner and outer fibre of a curved beam in Pa (plain call).
- `CALL "rm_machdesign_neutral_radius_rectangle"` with `r_i_m, h_m, out_r_n_m, detail`: Neutral radius of a rectangle in m.
- `CALL "rm_machdesign_neutral_radius_circle"` with `r_c_m, radius_m, out_r_n_m, detail`: Neutral radius of a circle in m.
- `CALL "rm_machdesign_neutral_radius_trapezoid"` with `r_i_m, h_m, b_i_m, b_o_m, out_r_n_m, detail`: Neutral radius of a trapezoid in m.
- `CALL "rm_machdesign_neutral_radius_t_section"` with `r_i_m, flange_width_m, flange_thickness_m, web_thickness_m, web_height_m, out_r_n_m, detail`: Neutral radius of a T section in m.
- `CALL "rm_machdesign_curved_beam_eccentricity_rectangle"` with `r_i_m, h_m, out_e_m, detail`: Eccentricity of a rectangle in m.
- `CALL "rm_machdesign_curved_beam_eccentricity_circle"` with `r_c_m, radius_m, out_e_m, detail`: Eccentricity of a circle in m.
- `CALL "rm_machdesign_interference_fit_pressure"` with `delta_m, r_m, r_i_m, r_o_m, e_i_pa, nu_i, e_o_pa, nu_o, out_pressure_pa, detail`: Pressure of a press fit in Pa (plain call).
- `CALL "rm_machdesign_interference_fit_stresses"` with `delta_m, r_m, r_i_m, r_o_m, e_i_pa, nu_i, e_o_pa, nu_o, out_pressure_pa, out_hub_contact_hoop_pa, out_hub_outer_hoop_pa, out_shaft_contact_hoop_pa, out_shaft_bore_hoop_pa, detail`: Pressure and hoop stresses of a press fit in Pa (plain call).
- `CALL "rm_machdesign_interference_fit_capacity"` with `pressure_pa, mu, r_m, length_m, out_axial_force_n, out_torque_n_m, detail`: Axial force in N and torque in N m that a press fit holds (plain call).
- `CALL "rm_machdesign_fillet_weld_group_stress"` with `welds, n_welds, fx_n, fy_n, fz_n, mx_n_m, my_n_m, torsion_n_m, out_centroid_x_m, out_centroid_y_m, out_area_m2, out_i_xx_m4, out_i_yy_m4, out_i_xy_m4, out_max_stress_pa, out_point_x_m, out_point_y_m, out_weld, detail`: Largest stress of a group of fillet welds; `out_weld` is the index of the weld that holds the point.
- `CALL "rm_machdesign_power_screw_raise_torque"` with `force_n, d_m, lead_m, mu, alpha_rad, collar_mu, collar_d_m, out_torque_n_m, detail`: Torque to raise the load in N m (plain call).
- `CALL "rm_machdesign_power_screw_lower_torque"` with `force_n, d_m, lead_m, mu, alpha_rad, collar_mu, collar_d_m, out_torque_n_m, detail`: Torque to lower the load in N m (plain call).
- `CALL "rm_machdesign_power_screw_efficiency"` with `force_n, lead_m, torque_n_m, out_efficiency, detail`: Efficiency of a power screw.
- `CALL "rm_machdesign_power_screw_self_locking"` with `d_m, lead_m, mu, alpha_rad, out_is_self_locking, detail`: `out_is_self_locking` is 1 when the screw is self locking.
- `CALL "rm_machdesign_clutch_torque_uniform_wear"` with `faces, mu, force_n, r_i_m, r_o_m, out_torque_n_m, detail`: Torque of a clutch in N m, uniform wear (plain call).
- `CALL "rm_machdesign_clutch_torque_uniform_pressure"` with `faces, mu, force_n, r_i_m, r_o_m, out_torque_n_m, detail`: Torque of a clutch in N m, uniform pressure (plain call).
- `CALL "rm_machdesign_bolt_stiffness_u"` with `inputs, out, detail`: `bolt_stiffness` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order ad, at, e, l_t, l_d.
- `CALL "rm_machdesign_bolt_stiffness_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `bolt_stiffness` with correlated inputs: `values` and `std_devs` have 5 numbers in the order ad, at, e, l_t, l_d; `correlation` is
- `CALL "rm_machdesign_bolt_torque_u"` with `inputs, out, detail`: `bolt_torque` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order k, d, force.
- `CALL "rm_machdesign_bolt_torque_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `bolt_torque` with correlated inputs: `values` and `std_devs` have 3 numbers in the order k, d, force; `correlation` is
- `CALL "rm_machdesign_shaft_diameter_de_goodman_u"` with `inputs, out, detail`: `shaft_diameter_de_goodman` with standard deviations (inputs independent): `inputs` has 9 measured numbers in the order ma, mm, ta, tm, se, sut, kf, kfs, n.
- `CALL "rm_machdesign_shaft_diameter_de_goodman_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `shaft_diameter_de_goodman` with correlated inputs: `values` and `std_devs` have 9 numbers in the order ma, mm, ta, tm, se, sut, kf, kfs, n; `correlation` is
- `CALL "rm_machdesign_shaft_diameter_de_elliptic_u"` with `inputs, out, detail`: `shaft_diameter_de_elliptic` with standard deviations (inputs independent): `inputs` has 9 measured numbers in the order ma, mm, ta, tm, se, sy, kf, kfs, n.
- `CALL "rm_machdesign_shaft_diameter_de_elliptic_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `shaft_diameter_de_elliptic` with correlated inputs: `values` and `std_devs` have 9 numbers in the order ma, mm, ta, tm, se, sy, kf, kfs, n; `correlation` is
- `CALL "rm_machdesign_shaft_safety_factor_de_goodman_u"` with `inputs, out, detail`: `shaft_safety_factor_de_goodman` with standard deviations (inputs independent): `inputs` has 9 measured numbers in the order d, ma, mm, ta, tm, se, sut, kf, kfs.
- `CALL "rm_machdesign_shaft_safety_factor_de_goodman_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `shaft_safety_factor_de_goodman` with correlated inputs: `values` and `std_devs` have 9 numbers in the order d, ma, mm, ta, tm, se, sut, kf, kfs; `correlation` is
- `CALL "rm_machdesign_shaft_safety_factor_de_elliptic_u"` with `inputs, out, detail`: `shaft_safety_factor_de_elliptic` with standard deviations (inputs independent): `inputs` has 9 measured numbers in the order d, ma, mm, ta, tm, se, sy, kf, kfs.
- `CALL "rm_machdesign_shaft_safety_factor_de_elliptic_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `shaft_safety_factor_de_elliptic` with correlated inputs: `values` and `std_devs` have 9 numbers in the order d, ma, mm, ta, tm, se, sy, kf, kfs; `correlation` is
- `CALL "rm_machdesign_gear_tooth_bending_stress_u"` with `inputs, out, detail`: `gear_tooth_bending_stress` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order wt, b, m, y, k.
- `CALL "rm_machdesign_gear_tooth_bending_stress_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `gear_tooth_bending_stress` with correlated inputs: `values` and `std_devs` have 5 numbers in the order wt, b, m, y, k; `correlation` is
- `CALL "rm_machdesign_gear_tooth_contact_stress_u"` with `inputs, out, detail`: `gear_tooth_contact_stress` with standard deviations (inputs independent): `inputs` has 7 measured numbers in the order wt, b, d1, d2, pressure_angle, ze, k.
- `CALL "rm_machdesign_gear_tooth_contact_stress_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `gear_tooth_contact_stress` with correlated inputs: `values` and `std_devs` have 7 numbers in the order wt, b, d1, d2, pressure_angle, ze, k; `correlation` is
- `CALL "rm_machdesign_elastic_coefficient_u"` with `inputs, out, detail`: `elastic_coefficient` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order e1, nu1, e2, nu2.
- `CALL "rm_machdesign_elastic_coefficient_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `elastic_coefficient` with correlated inputs: `values` and `std_devs` have 4 numbers in the order e1, nu1, e2, nu2; `correlation` is
- `CALL "rm_machdesign_bearing_l10_life_u"` with `inputs, out, detail`: `bearing_l10_life` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order c10, p, exponent.
- `CALL "rm_machdesign_bearing_l10_life_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `bearing_l10_life` with correlated inputs: `values` and `std_devs` have 3 numbers in the order c10, p, exponent; `correlation` is
- `CALL "rm_machdesign_bearing_l10_hours_u"` with `inputs, out, detail`: `bearing_l10_hours` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order c10, p, exponent, speed.
- `CALL "rm_machdesign_bearing_l10_hours_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `bearing_l10_hours` with correlated inputs: `values` and `std_devs` have 4 numbers in the order c10, p, exponent, speed; `correlation` is
- `CALL "rm_machdesign_bearing_equivalent_radial_load_u"` with `inputs, out, detail`: `bearing_equivalent_radial_load` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order fr, fa, x, y, v.
- `CALL "rm_machdesign_bearing_equivalent_radial_load_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `bearing_equivalent_radial_load` with correlated inputs: `values` and `std_devs` have 5 numbers in the order fr, fa, x, y, v; `correlation` is
- `CALL "rm_machdesign_modified_goodman_u"` with `inputs, out, detail`: `modified_goodman` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa, sm, se, sut.
- `CALL "rm_machdesign_modified_goodman_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `modified_goodman` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa, sm, se, sut; `correlation` is
- `CALL "rm_machdesign_soderberg_u"` with `inputs, out, detail`: `soderberg` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa, sm, se, sy.
- `CALL "rm_machdesign_soderberg_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `soderberg` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa, sm, se, sy; `correlation` is
- `CALL "rm_machdesign_gerber_u"` with `inputs, out, detail`: `gerber` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa, sm, se, sut.
- `CALL "rm_machdesign_gerber_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `gerber` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa, sm, se, sut; `correlation` is
- `CALL "rm_machdesign_elliptic_u"` with `inputs, out, detail`: `elliptic` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa, sm, se, sy.
- `CALL "rm_machdesign_elliptic_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `elliptic` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa, sm, se, sy; `correlation` is
- `CALL "rm_machdesign_langer_first_cycle_u"` with `inputs, out, detail`: `langer_first_cycle` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order sa, sm, sy.
- `CALL "rm_machdesign_langer_first_cycle_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `langer_first_cycle` with correlated inputs: `values` and `std_devs` have 3 numbers in the order sa, sm, sy; `correlation` is
- `CALL "rm_machdesign_surface_factor_u"` with `inputs, out, detail`: `surface_factor` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order sut, a, b.
- `CALL "rm_machdesign_surface_factor_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `surface_factor` with correlated inputs: `values` and `std_devs` have 3 numbers in the order sut, a, b; `correlation` is
- `CALL "rm_machdesign_basquin_strength_u"` with `inputs, out, detail`: `basquin_strength` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order cycles, sut, se, f.
- `CALL "rm_machdesign_basquin_strength_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `basquin_strength` with correlated inputs: `values` and `std_devs` have 4 numbers in the order cycles, sut, se, f; `correlation` is
- `CALL "rm_machdesign_basquin_cycles_u"` with `inputs, out, detail`: `basquin_cycles` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa_reversed, sut, se, f.
- `CALL "rm_machdesign_basquin_cycles_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `basquin_cycles` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa_reversed, sut, se, f; `correlation` is
- `CALL "rm_machdesign_fatigue_notch_factor_u"` with `inputs, out, detail`: `fatigue_notch_factor` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order kt, q.
- `CALL "rm_machdesign_fatigue_notch_factor_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `fatigue_notch_factor` with correlated inputs: `values` and `std_devs` have 2 numbers in the order kt, q; `correlation` is
- `CALL "rm_machdesign_notch_sensitivity_peterson_u"` with `inputs, out, detail`: `notch_sensitivity_peterson` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r, a.
- `CALL "rm_machdesign_notch_sensitivity_peterson_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `notch_sensitivity_peterson` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r, a; `correlation` is
- `CALL "rm_machdesign_notch_sensitivity_neuber_u"` with `inputs, out, detail`: `notch_sensitivity_neuber` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r, rho.
- `CALL "rm_machdesign_notch_sensitivity_neuber_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `notch_sensitivity_neuber` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r, rho; `correlation` is
- `CALL "rm_machdesign_mode_i_stress_intensity_u"` with `inputs, out, detail`: `mode_i_stress_intensity` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order sigma, a, y.
- `CALL "rm_machdesign_mode_i_stress_intensity_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `mode_i_stress_intensity` with correlated inputs: `values` and `std_devs` have 3 numbers in the order sigma, a, y; `correlation` is
- `CALL "rm_machdesign_critical_crack_length_u"` with `inputs, out, detail`: `critical_crack_length` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order kic, sigma, y.
- `CALL "rm_machdesign_critical_crack_length_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `critical_crack_length` with correlated inputs: `values` and `std_devs` have 3 numbers in the order kic, sigma, y; `correlation` is
- `CALL "rm_machdesign_paris_c_to_si_u"` with `inputs, out, detail`: `paris_c_to_si` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order c, m.
- `CALL "rm_machdesign_paris_c_to_si_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `paris_c_to_si` with correlated inputs: `values` and `std_devs` have 2 numbers in the order c, m; `correlation` is
- `CALL "rm_machdesign_paris_cycles_u"` with `inputs, out, detail`: `paris_cycles` with standard deviations (inputs independent): `inputs` has 6 measured numbers in the order a0, af, delta_sigma, y, c, m.
- `CALL "rm_machdesign_paris_cycles_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `paris_cycles` with correlated inputs: `values` and `std_devs` have 6 numbers in the order a0, af, delta_sigma, y, c, m; `correlation` is
- `CALL "rm_machdesign_sines_criterion_u"` with `inputs, out, detail`: `sines_criterion` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order tau_oct_a, sigma_h_mean, alpha, beta.
- `CALL "rm_machdesign_sines_criterion_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `sines_criterion` with correlated inputs: `values` and `std_devs` have 4 numbers in the order tau_oct_a, sigma_h_mean, alpha, beta; `correlation` is
- `CALL "rm_machdesign_crossland_criterion_u"` with `inputs, out, detail`: `crossland_criterion` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sqrt_j2_a, sigma_h_max, alpha, beta.
- `CALL "rm_machdesign_crossland_criterion_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `crossland_criterion` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sqrt_j2_a, sigma_h_max, alpha, beta; `correlation` is
- `CALL "rm_machdesign_sines_beta_u"` with `inputs, out, detail`: `sines_beta` with standard deviations (inputs independent): `inputs` has 1 measured numbers in the order f.
- `CALL "rm_machdesign_sines_beta_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `sines_beta` with correlated inputs: `values` and `std_devs` have 1 numbers in the order f; `correlation` is
- `CALL "rm_machdesign_crossland_alpha_u"` with `inputs, out, detail`: `crossland_alpha` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order t, f.
- `CALL "rm_machdesign_crossland_alpha_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `crossland_alpha` with correlated inputs: `values` and `std_devs` have 2 numbers in the order t, f; `correlation` is
- `CALL "rm_machdesign_neutral_radius_rectangle_u"` with `inputs, out, detail`: `neutral_radius_rectangle` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r_i, h.
- `CALL "rm_machdesign_neutral_radius_rectangle_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `neutral_radius_rectangle` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r_i, h; `correlation` is
- `CALL "rm_machdesign_neutral_radius_circle_u"` with `inputs, out, detail`: `neutral_radius_circle` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r_c, radius.
- `CALL "rm_machdesign_neutral_radius_circle_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `neutral_radius_circle` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r_c, radius; `correlation` is
- `CALL "rm_machdesign_neutral_radius_trapezoid_u"` with `inputs, out, detail`: `neutral_radius_trapezoid` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order r_i, h, b_i, b_o.
- `CALL "rm_machdesign_neutral_radius_trapezoid_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `neutral_radius_trapezoid` with correlated inputs: `values` and `std_devs` have 4 numbers in the order r_i, h, b_i, b_o; `correlation` is
- `CALL "rm_machdesign_neutral_radius_t_section_u"` with `inputs, out, detail`: `neutral_radius_t_section` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order r_i, flange_width, flange_thickness, web_thickness, web_height.
- `CALL "rm_machdesign_neutral_radius_t_section_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `neutral_radius_t_section` with correlated inputs: `values` and `std_devs` have 5 numbers in the order r_i, flange_width, flange_thickness, web_thickness, web_height; `correlation` is
- `CALL "rm_machdesign_curved_beam_eccentricity_rectangle_u"` with `inputs, out, detail`: `curved_beam_eccentricity_rectangle` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r_i, h.
- `CALL "rm_machdesign_curved_beam_eccentricity_rectangle_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `curved_beam_eccentricity_rectangle` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r_i, h; `correlation` is
- `CALL "rm_machdesign_curved_beam_eccentricity_circle_u"` with `inputs, out, detail`: `curved_beam_eccentricity_circle` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r_c, radius.
- `CALL "rm_machdesign_curved_beam_eccentricity_circle_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `curved_beam_eccentricity_circle` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r_c, radius; `correlation` is
- `CALL "rm_machdesign_interference_fit_pressure_u"` with `inputs, out, detail`: `interference_fit_pressure` with standard deviations (inputs independent): `inputs` has 8 measured numbers in the order delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o.
- `CALL "rm_machdesign_interference_fit_pressure_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `interference_fit_pressure` with correlated inputs: `values` and `std_devs` have 8 numbers in the order delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o; `correlation` is
- `CALL "rm_machdesign_power_screw_raise_torque_u"` with `inputs, out, detail`: `power_screw_raise_torque` with standard deviations (inputs independent): `inputs` has 7 measured numbers in the order force, d, lead, mu, alpha, collar_mu, collar_d.
- `CALL "rm_machdesign_power_screw_raise_torque_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `power_screw_raise_torque` with correlated inputs: `values` and `std_devs` have 7 numbers in the order force, d, lead, mu, alpha, collar_mu, collar_d; `correlation` is
- `CALL "rm_machdesign_power_screw_lower_torque_u"` with `inputs, out, detail`: `power_screw_lower_torque` with standard deviations (inputs independent): `inputs` has 7 measured numbers in the order force, d, lead, mu, alpha, collar_mu, collar_d.
- `CALL "rm_machdesign_power_screw_lower_torque_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `power_screw_lower_torque` with correlated inputs: `values` and `std_devs` have 7 numbers in the order force, d, lead, mu, alpha, collar_mu, collar_d; `correlation` is
- `CALL "rm_machdesign_power_screw_efficiency_u"` with `inputs, out, detail`: `power_screw_efficiency` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order force, lead, torque.
- `CALL "rm_machdesign_power_screw_efficiency_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `power_screw_efficiency` with correlated inputs: `values` and `std_devs` have 3 numbers in the order force, lead, torque; `correlation` is
- `CALL "rm_machdesign_clutch_torque_uniform_wear_u"` with `inputs, out, detail`: `clutch_torque_uniform_wear` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order faces, mu, force, r_i, r_o.
- `CALL "rm_machdesign_clutch_torque_uniform_wear_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `clutch_torque_uniform_wear` with correlated inputs: `values` and `std_devs` have 5 numbers in the order faces, mu, force, r_i, r_o; `correlation` is
- `CALL "rm_machdesign_clutch_torque_uniform_pressure_u"` with `inputs, out, detail`: `clutch_torque_uniform_pressure` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order faces, mu, force, r_i, r_o.
- `CALL "rm_machdesign_clutch_torque_uniform_pressure_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `clutch_torque_uniform_pressure` with correlated inputs: `values` and `std_devs` have 5 numbers in the order faces, mu, force, r_i, r_o; `correlation` is
- `CALL "rm_machdesign_helical_spring_direct_shear_factor_u"` with `inputs, out, detail`: `helical_spring_direct_shear_factor` with standard deviations (inputs independent): `inputs` has 1 measured numbers in the order c.
- `CALL "rm_machdesign_helical_spring_direct_shear_factor_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `helical_spring_direct_shear_factor` with correlated inputs: `values` and `std_devs` have 1 numbers in the order c; `correlation` is
- `CALL "rm_machdesign_helical_spring_stress_u"` with `inputs, out, detail`: `helical_spring_stress` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order force, d_mean, d.
- `CALL "rm_machdesign_helical_spring_stress_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `helical_spring_stress` with correlated inputs: `values` and `std_devs` have 3 numbers in the order force, d_mean, d; `correlation` is
- `CALL "rm_machdesign_helical_spring_stress_k_u"` with `inputs, out, detail`: `helical_spring_stress_k` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order force, d_mean, d, k.
- `CALL "rm_machdesign_helical_spring_stress_k_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `helical_spring_stress_k` with correlated inputs: `values` and `std_devs` have 4 numbers in the order force, d_mean, d, k; `correlation` is
- `CALL "rm_machdesign_helical_spring_rate_u"` with `inputs, out, detail`: `helical_spring_rate` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order g, d, d_mean, na.
- `CALL "rm_machdesign_helical_spring_rate_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `helical_spring_rate` with correlated inputs: `values` and `std_devs` have 4 numbers in the order g, d, d_mean, na; `correlation` is
- `CALL "rm_machdesign_octahedral_shear_stress_u"` with `inputs, out, detail`: `octahedral_shear_stress` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order s1, s2, s3.
- `CALL "rm_machdesign_octahedral_shear_stress_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `octahedral_shear_stress` with correlated inputs: `values` and `std_devs` have 3 numbers in the order s1, s2, s3; `correlation` is
- `CALL "rm_machdesign_von_mises_stress_u"` with `inputs, out, detail`: `von_mises_stress` with standard deviations (inputs independent): `inputs` has 6 measured numbers in the order sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx.
- `CALL "rm_machdesign_von_mises_stress_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `von_mises_stress` with correlated inputs: `values` and `std_devs` have 6 numbers in the order sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx; `correlation` is
- `CALL "rm_machdesign_tresca_stress_u"` with `inputs, out, detail`: `tresca_stress` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order s1, s2, s3.
- `CALL "rm_machdesign_tresca_stress_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `tresca_stress` with correlated inputs: `values` and `std_devs` have 3 numbers in the order s1, s2, s3; `correlation` is
- `CALL "rm_machdesign_von_mises_safety_factor_u"` with `inputs, out, detail`: `von_mises_safety_factor` with standard deviations (inputs independent): `inputs` has 7 measured numbers in the order sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx, sy.
- `CALL "rm_machdesign_von_mises_safety_factor_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `von_mises_safety_factor` with correlated inputs: `values` and `std_devs` have 7 numbers in the order sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx, sy; `correlation` is
- `CALL "rm_machdesign_tresca_safety_factor_u"` with `inputs, out, detail`: `tresca_safety_factor` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order s1, s2, s3, sy.
- `CALL "rm_machdesign_tresca_safety_factor_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `tresca_safety_factor` with correlated inputs: `values` and `std_devs` have 4 numbers in the order s1, s2, s3, sy; `correlation` is
- `CALL "rm_machdesign_max_normal_stress_safety_factor_u"` with `inputs, out, detail`: `max_normal_stress_safety_factor` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order s1, s3, sut, suc.
- `CALL "rm_machdesign_max_normal_stress_safety_factor_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `max_normal_stress_safety_factor` with correlated inputs: `values` and `std_devs` have 4 numbers in the order s1, s3, sut, suc; `correlation` is
- `CALL "rm_machdesign_coulomb_mohr_safety_factor_u"` with `inputs, out, detail`: `coulomb_mohr_safety_factor` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order s1, s3, sut, suc.
- `CALL "rm_machdesign_coulomb_mohr_safety_factor_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `coulomb_mohr_safety_factor` with correlated inputs: `values` and `std_devs` have 4 numbers in the order s1, s3, sut, suc; `correlation` is
- `CALL "rm_machdesign_modified_mohr_safety_factor_u"` with `inputs, out, detail`: `modified_mohr_safety_factor` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order s1, s3, sut, suc.
- `CALL "rm_machdesign_modified_mohr_safety_factor_propagate"` with `values, std_devs, correlation, out, out_gradient, detail`: `modified_mohr_safety_factor` with correlated inputs: `values` and `std_devs` have 4 numbers in the order s1, s3, sut, suc; `correlation` is
- `CALL "rm_machdesign_octahedral_shear_stress_batch"` with `s1_pa, s2_pa, s3_pa, len, out, out_len, out_first_bad_index, out_first_bad_status, detail`: Octahedral shear stress for each element.
- `CALL "rm_machdesign_tresca_stress_batch"` with `s1_pa, s2_pa, s3_pa, len, out, out_len, out_first_bad_index, out_first_bad_status, detail`: Tresca stress for each element.
- `CALL "rm_machdesign_helical_spring_stress_batch"` with `force_n, d_mean_m, d_m, len, out, out_len, out_first_bad_index, out_first_bad_status, detail`: Helical spring shear stress for each element.
- `CALL "rm_machdesign_helical_spring_rate_batch"` with `g_pa, d_m, d_mean_m, na, len, out, out_len, out_first_bad_index, out_first_bad_status, detail`: Helical spring rate for each element.
- `CALL "rm_machdesign_bolt_torque_batch"` with `k, d_m, force_n, len, out, out_len, out_first_bad_index, out_first_bad_status, detail`: Bolt tightening torque for each element.
- `CALL "rm_machdesign_gear_tooth_bending_stress_batch"` with `wt_n, b_m, m_m, y, k, len, out, out_len, out_first_bad_index, out_first_bad_status, detail`: Gear tooth bending stress for each element.
- `CALL "rm_machdesign_endurance_limit_estimate_batch"` with `settings, sut_pa, len, out, out_len, out_first_bad_index, out_first_bad_status, detail`: Endurance limit estimate of a test bar for each element, with a settings block.

<!-- function-list:end -->

## Release notes

- First version. The package is not in a registry; install it from the source folder as above.
