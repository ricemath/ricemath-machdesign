<!-- user-page -->
# ricemath machdesign for COBOL

This package lets a COBOL program call the machine design formulas of ricemath machdesign. It has
formulas for stress, fatigue, contact, bolts, springs, drives, fracture and joints. Each call works on
numbers in SI units (m, kg, s, N, Pa, rad, K). Each call returns a status. A status of 0 means success.

You call the functions of the C library directly with `CALL "rm_machdesign_..."`. You use GnuCOBOL 3.2
or later. This package has no C wrapper code.

## Install

1. Build the C library in the source folder: `cargo build --release -p ricemath-machdesign-capi`.
   This makes `target/release/libricemath_machdesign_capi.a`.
2. Add `cobol/copy` to the copybook path of your compiler (`-I cobol/copy`).
3. Compile your program with static calls and link the library:

```
cobc -x -free -fstatic-call -Wall -I cobol/copy your_program.cob \
    target/release/libricemath_machdesign_capi.a -lpthread -ldl -lm -o your_program
```

The copybooks are in `cobol/copy`:

- `RMCONST`: the status codes and other constants (for example `RM-MACHDESIGN-OK`).
- `RMTYPES`: one group for each C structure (`RM-DETAIL`, `RM-UNCERTAIN`, `RM-MEASURED`, ...).
- `RMINPUT`: tables for the inputs of uncertain calls.
- `RMSETWS`, `RMSETFC`, `RMSETFD`, `RMSETLK`, `RMSETPRC`: the helpers for settings.

## A first example

The program below calls a plain function, an uncertain function and a function with an error.
A `double` input is `USAGE COMP-2` and you pass it `BY VALUE`. A result is `USAGE COMP-2` and you
pass it `BY REFERENCE`. Every call gets a detail group (`RM-DETAIL`) as its last argument.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
COPY RMTYPES.
COPY RMINPUT.
01 STATUS-CODE USAGE BINARY-LONG.
01 SXX USAGE COMP-2 VALUE 80000000.0.
01 SYY USAGE COMP-2 VALUE -20000000.0.
01 SZZ USAGE COMP-2 VALUE 30000000.0.
01 SXY USAGE COMP-2 VALUE 25000000.0.
01 SYZ USAGE COMP-2 VALUE -10000000.0.
01 SZX USAGE COMP-2 VALUE 15000000.0.
01 BAD-BITS PIC X(8) VALUE X"000000000000F87F".
01 BAD REDEFINES BAD-BITS USAGE COMP-2.
01 RESULT-PA USAGE COMP-2.
01 SHOWN PIC -(11)9.999.
01 SHOWN-SD PIC -(4)9.999.
01 SHOWN-STATUS PIC Z9.
LINKAGE SECTION.
01 NAME-VIEW PIC X(64).
PROCEDURE DIVISION.
MAIN-PARA.
    *> 1. A plain call: von Mises stress of a stress state, in Pa.
    CALL "rm_machdesign_von_mises_stress" USING
        BY VALUE SXX SYY SZZ SXY SYZ SZX
        BY REFERENCE RESULT-PA RM-DETAIL
        RETURNING STATUS-CODE
    END-CALL
    COMPUTE SHOWN ROUNDED = RESULT-PA
    MOVE STATUS-CODE TO SHOWN-STATUS
    DISPLAY "von Mises stress (Pa): " SHOWN " status " SHOWN-STATUS
    *> 2. An uncertain number: tightening torque = k * d * force.
    MOVE 0.2 TO U-VAL(1)
    MOVE 0.02 TO U-STD(1)
    MOVE 0.01 TO U-VAL(2)
    MOVE 0.0 TO U-STD(2)
    MOVE 1000.0 TO U-VAL(3)
    MOVE 0.0 TO U-STD(3)
    CALL "rm_machdesign_bolt_torque_u" USING
        BY REFERENCE U-MEAS RM-UNCERTAIN RM-DETAIL
        RETURNING STATUS-CODE
    END-CALL
    COMPUTE SHOWN-SD ROUNDED = RM-UNCERTAIN-VALUE
    DISPLAY "bolt torque (N m): " SHOWN-SD WITH NO ADVANCING
    COMPUTE SHOWN-SD ROUNDED = RM-UNCERTAIN-STD-DEV
    DISPLAY " +/- " SHOWN-SD
    *> 3. An error: a number that is not finite. The status is not 0.
    CALL "rm_machdesign_von_mises_stress" USING
        BY VALUE BAD SYY SZZ SXY SYZ SZX
        BY REFERENCE RESULT-PA RM-DETAIL
        RETURNING STATUS-CODE
    END-CALL
    MOVE STATUS-CODE TO SHOWN-STATUS
    SET ADDRESS OF NAME-VIEW TO RM-DETAIL-ARGUMENT
    DISPLAY "error status " SHOWN-STATUS " for argument "
        NAME-VIEW(1:RM-DETAIL-ARGUMENT-LEN)
    STOP RUN.
```

The output of the program is:

```
von Mises stress (Pa):    101734949.747 status  0
bolt torque (N m):     2.000 +/-     0.200
error status 11 for argument xx
```

## How to read an error

A function returns a status. Status 0 is success. When the status is not 0, the function does not
change its results, and `RM-DETAIL-KIND` has the same code. The name of the faulty argument is in
`RM-DETAIL-ARGUMENT` (a pointer) and `RM-DETAIL-ARGUMENT-LEN` (its length in bytes).
The codes are in `RMCONST`:

- `RM-MACHDESIGN-OUT-OF-RANGE` (10): an input is outside the range of the formula.
- `RM-MACHDESIGN-NOT-FINITE` (11): an input is NaN or infinite.
- `RM-MACHDESIGN-BAD-SETTING` (12): a setting is not usable.
- `RM-MACHDESIGN-BAD-STD-DEV` (20), `RM-MACHDESIGN-BAD-CORRELATION` (21): the uncertainty input is wrong.
- `RM-MACHDESIGN-CONFIG-...` (30 to 39): the text of a settings file is wrong. `RM-DETAIL-LINE` is the line.

## How to give an uncertainty

A function that has a `_u` form takes a table of measured numbers. Each item has a value and a standard
deviation. A standard deviation of 0 means the number is exact. The result is a group `RM-UNCERTAIN`
with `RM-UNCERTAIN-VALUE`, `RM-UNCERTAIN-STD-DEV` and a warning kind.
`RM-UNCERTAIN-WARNING-KIND` is `RM-MACHDESIGN-WARNING-NONE` when there is no warning.

```cobol
CALL "rm_machdesign_bolt_torque_u" USING
    BY REFERENCE U-MEAS RM-UNCERTAIN RM-DETAIL RETURNING STATUS-CODE
```

When the inputs are correlated, use the `_propagate` form. It takes the values, the standard deviations
and a correlation matrix (row by row). Give a null pointer (`USAGE POINTER VALUE NULL`, `BY VALUE`)
when the inputs are independent. It also gives the gradient.

## Settings

A function that uses a constant of a paper has a `_with` form. It takes a settings block as its first
argument. The plain form uses the defaults. Copy `RMSETWS` in WORKING-STORAGE and `RMSETPRC` at the end of
the PROCEDURE DIVISION (also `RMSETFC`, `RMSETFD` and `RMSETLK` when you read a file). Then you
`PERFORM` these paragraphs. The text parser is the one of the C library.

- `RS-DEFAULTS`: put the default settings in `RS-BLOCK`.
- `RS-FROM-FILE`: apply the file named in `RS-FILE-NAME` (a name that ends in `.env` is an env file, other names are YAML).
- `RS-FROM-ENV`: apply the variables `RICEMATH_MACHDESIGN_*` of the environment (Linux).
  The name `RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT` sets `constants.speed_of_light`.
  Add `_SD` to the name to set a standard deviation.
- `RS-SET-DEFAULT` and `RS-USE-DEFAULT`: keep a block as your default and take it back.
- `RS-WRITE-YAML`: write the settings as YAML in `RS-YAML`. `RS-NEEDED` is its length.
- `RS-DESCRIBE`: show the key, unit and source of each setting.

Pass `RS-BLOCK` as the first argument of a `_with` function. See `docs/pages/settings.md` for the keys.

## Functions

All inputs are `COMP-2` `BY VALUE`, and all results are `COMP-2` `BY REFERENCE`, unless the text says
otherwise. The units are in brackets. See `docs/pages/functions.md` for the formulas.

<!-- functions-begin -->
- `rm_machdesign_stress_transform_2d`: Stresses on axes turned by `theta_rad`. Inputs: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_xy_pa` (Pa), `theta_rad` (rad). Results: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_pa` (Pa). Forms: plain.
- `rm_machdesign_mohr_circle_2d`: Mohr circle of a plane stress state. Inputs: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_xy_pa` (Pa). Results: `centre_pa` (Pa), `radius_pa` (Pa), `sigma_1_pa` (Pa), `sigma_2_pa` (Pa), `tau_max_pa` (Pa), `theta_p_rad` (rad). Forms: plain.
- `rm_machdesign_stress_invariants_3d`: The three invariants of a stress tensor. Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `i1_pa` (Pa), `i2_pa2` (Pa^2), `i3_pa3` (Pa^3). Forms: plain.
- `rm_machdesign_principal_stresses_3d`: Principal stresses, largest first. Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `sigma_1_pa` (Pa), `sigma_2_pa` (Pa), `sigma_3_pa` (Pa). Forms: plain.
- `rm_machdesign_octahedral_shear_stress`: Octahedral shear stress. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: `tau_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`), batch (`_batch`).
- `rm_machdesign_von_mises_stress`: Von Mises stress. Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `sigma_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_tresca_stress`: Tresca stress. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: `sigma_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`), batch (`_batch`).
- `rm_machdesign_von_mises_safety_factor`: Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_tresca_safety_factor`: Tresca safety factor; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_max_normal_stress_safety_factor`: Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_coulomb_mohr_safety_factor`: Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_modified_mohr_safety_factor`: Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_endurance_limit_estimate`: Estimate of the endurance limit of a test bar. Inputs: `sut_pa` (Pa). Results: `se_prime_pa` (Pa). Forms: plain, with settings, batch (`_batch`).
- `rm_machdesign_size_factor`: Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET. Inputs: `set_key`, `set_key_len`, `diameter_m` (m). Results: `kb` (no unit). Forms: plain.
- `rm_machdesign_surface_factor`: Surface factor with the coefficients `a` and `b`. Inputs: `sut_pa` (Pa), `a` (no unit), `b` (no unit). Results: `ka` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_marin_endurance_limit`: Endurance limit with the Marin factors; a null factor is not used. `out_used` has 6 entries. Inputs: `se_prime_pa` (Pa), `surface`, `size`, `load`, `temperature`, `reliability`, `miscellaneous`. Results: `se_pa` (Pa), `used`. Forms: plain.
- `rm_machdesign_basquin_strength`: Fatigue strength at `cycles`. Inputs: `cycles` (no unit), `sut_pa` (Pa), `se_pa` (Pa), `f` (no unit). Results: `strength_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_basquin_cycles`: Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity). Inputs: `sa_reversed_pa` (Pa), `sut_pa` (Pa), `se_pa` (Pa), `f` (no unit). Results: `cycles` (no unit), `no_failure`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_modified_goodman`: Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sut_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_soderberg`: Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_gerber`: Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sut_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_elliptic`: Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_langer_first_cycle`: Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (no unit), `no_load`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_palmgren_miner_damage`: Palmgren-Miner damage sum of the cycles `applied` and `to_failure`. Inputs: `applied`, `applied_len`, `to_failure`, `to_failure_len`. Results: `damage` (no unit). Forms: plain.
- `rm_machdesign_hertz_sphere_contact`: Hertz contact of two spheres; a null diameter is a flat plane. Inputs: `force_n` (N), `e1_pa` (Pa), `nu1` (no unit), `d1_m`, `e2_pa` (Pa), `nu2` (no unit), `d2_m`. Results: `a_m` (m), `p_max_pa` (Pa), `approach_m` (m). Forms: plain.
- `rm_machdesign_hertz_cylinder_contact`: Hertz contact of two parallel cylinders; a null diameter is a flat plane. Inputs: `force_n` (N), `e1_pa` (Pa), `nu1` (no unit), `d1_m`, `e2_pa` (Pa), `nu2` (no unit), `d2_m`, `length_m` (m). Results: `b_m` (m), `p_max_pa` (Pa). Forms: plain.
- `rm_machdesign_bolt_stiffness`: Stiffness of the bolt in N/m. Inputs: `ad_m2` (m^2), `at_m2` (m^2), `e_pa` (Pa), `l_t_m` (m), `l_d_m` (m). Results: `kb_n_per_m` (N/m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_clamped_member_stiffness`: Stiffness of the clamped members in N/m. Layers: 1 to 8, as thickness and modulus arrays. Inputs: `d_m` (m), `d_w_m` (m), `layer_thickness_m`, `layer_modulus_pa`, `n_layers`. Results: `km_n_per_m` (N/m). Forms: plain, with settings.
- `rm_machdesign_bolted_joint`: Factors of a preloaded bolted joint. Inputs: `kb_n_per_m` (N/m), `km_n_per_m` (N/m), `fi_n` (N), `p_n` (N), `at_m2` (m^2), `sp_pa` (Pa), `n_bolts`. Results: `c` (no unit), `separation_factor` (no unit), `bolt_stress_pa` (Pa), `proof_factor` (no unit), `load_factor` (no unit). Forms: plain.
- `rm_machdesign_bolt_torque`: Tightening torque in N m. Inputs: `k` (no unit), `d_m` (m), `force_n` (N). Results: `torque_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`), batch (`_batch`).
- `rm_machdesign_helical_spring_direct_shear_factor`: Direct shear factor of a helical spring. Inputs: `c` (no unit). Results: `ks` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_helical_spring_stress`: Shear stress of a helical spring. Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m). Results: `tau_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`), batch (`_batch`).
- `rm_machdesign_helical_spring_stress_k`: Shear stress of a helical spring with the factor `k`. Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m), `k` (no unit). Results: `tau_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_helical_spring_rate`: Spring rate in N/m. Inputs: `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (no unit). Results: `rate_n_per_m` (N/m). Forms: plain, uncertain (`_u`, `_propagate`), batch (`_batch`).
- `rm_machdesign_helical_spring_active_coils`: Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*). Inputs: `end_type`, `nt` (no unit). Results: `na` (no unit). Forms: plain.
- `rm_machdesign_helical_spring_solid_length`: Solid length in m (`end_type`: RM_MACHDESIGN_END_*). Inputs: `end_type`, `d_m` (m), `nt` (no unit). Results: `length_m` (m). Forms: plain.
- `rm_machdesign_helical_spring_surge_frequency`: Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*). Inputs: `hold`, `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (no unit), `rho_kg_per_m3` (kg/m^3). Results: `frequency_hz` (Hz). Forms: plain.
- `rm_machdesign_shaft_diameter_de_goodman`: Diameter of a solid round shaft in m, distortion energy and Goodman line. Inputs: `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sut_pa` (Pa), `kf` (no unit), `kfs` (no unit), `n` (no unit). Results: `diameter_m` (m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_shaft_diameter_de_elliptic`: Diameter of a solid round shaft in m, distortion energy and elliptic line. Inputs: `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sy_pa` (Pa), `kf` (no unit), `kfs` (no unit), `n` (no unit). Results: `diameter_m` (m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_shaft_safety_factor_de_goodman`: Safety factor of a given shaft diameter, Goodman line. Inputs: `d_m` (m), `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sut_pa` (Pa), `kf` (no unit), `kfs` (no unit). Results: `safety_factor` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_shaft_safety_factor_de_elliptic`: Safety factor of a given shaft diameter, elliptic line. Inputs: `d_m` (m), `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sy_pa` (Pa), `kf` (no unit), `kfs` (no unit). Results: `safety_factor` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_gear_tooth_bending_stress`: Bending stress of a gear tooth in Pa. Inputs: `wt_n` (N), `b_m` (m), `m_m` (m), `y` (no unit), `k` (no unit). Results: `sigma_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`), batch (`_batch`).
- `rm_machdesign_gear_tooth_contact_stress`: Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m`. Inputs: `wt_n` (N), `b_m` (m), `d1_m` (m), `d2_m` (m), `pressure_angle_rad` (rad), `ze_sqrt_pa` (Pa^0.5), `k` (no unit). Results: `sigma_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_elastic_coefficient`: Elastic coefficient of a gear pair in sqrt(Pa). Inputs: `e1_pa` (Pa), `nu1` (no unit), `e2_pa` (Pa), `nu2` (no unit). Results: `ze_sqrt_pa` (Pa^0.5). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_bearing_equivalent_radial_load`: Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n`. Inputs: `fr_n` (N), `fa_n` (N), `x` (no unit), `y` (no unit), `v` (no unit). Results: `load_n` (N), `is_floored`. Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_bearing_l10_life`: Rating life in 10^6 revolutions. Inputs: `c10_n` (N), `p_n` (N), `exponent` (no unit). Results: `life_mrev` (10^6 rev). Forms: plain, with settings, uncertain (`_u`, `_propagate`).
- `rm_machdesign_bearing_l10_hours`: Rating life in hours. Inputs: `c10_n` (N), `p_n` (N), `exponent` (no unit), `speed_rev_per_s` (rev/s). Results: `hours` (no unit). Forms: plain, with settings, uncertain (`_u`, `_propagate`).
- `rm_machdesign_fatigue_notch_factor`: Fatigue notch factor. Inputs: `kt` (no unit), `q` (no unit). Results: `kf` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_notch_sensitivity_peterson`: Notch sensitivity of Peterson. Inputs: `r_m` (m), `a_m` (m). Results: `q` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_notch_sensitivity_neuber`: Notch sensitivity of Neuber. Inputs: `r_m` (m), `rho_m` (m). Results: `q` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_mode_i_stress_intensity`: Mode I stress intensity in Pa sqrt(m). Inputs: `sigma_pa` (Pa), `a_m` (m), `y` (no unit). Results: `k_pa_sqrt_m` (Pa m^0.5). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_critical_crack_length`: Critical crack length in m. Inputs: `kic_pa_sqrt_m` (Pa m^0.5), `sigma_pa` (Pa), `y` (no unit). Results: `a_m` (m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_paris_c_to_si`: Paris coefficient in SI units from mm per cycle and MPa sqrt(m). Inputs: `c` (no unit), `m` (no unit). Results: `c_si` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_paris_cycles`: Cycles of crack growth from `a0_m` to `af_m` with a constant `y`. Inputs: `a0_m` (m), `af_m` (m), `delta_sigma_pa` (Pa), `y` (no unit), `c` (no unit), `m` (no unit). Results: `cycles` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_paris_cycles_with_geometry`: Cycles of crack growth with a geometry factor `y(a_m)` from a C function; a null `kic_pa_sqrt_m` has no limit. Inputs: `a0_m` (m), `af_m` (m), `delta_sigma_pa` (Pa), `c` (no unit), `m` (no unit), `kic_pa_sqrt_m`, `intervals`, `y`. Results: `cycles` (no unit). Forms: plain.
- `rm_machdesign_sines_criterion`: Safety factor of the Sines criterion. Inputs: `tau_oct_a_pa` (Pa), `sigma_h_mean_pa` (Pa), `alpha` (no unit), `beta_pa` (Pa). Results: `n` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_crossland_criterion`: Safety factor of the Crossland criterion. Inputs: `sqrt_j2_a_pa` (Pa), `sigma_h_max_pa` (Pa), `alpha` (no unit), `beta_pa` (Pa). Results: `n` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_sines_beta`: Coefficient `beta` of the Sines criterion from the bending limit. Inputs: `f_pa` (Pa). Results: `beta_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_crossland_alpha`: Coefficient `alpha` of the Crossland criterion from the torsion and bending limits. Inputs: `t_pa` (Pa), `f_pa` (Pa). Results: `alpha` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_curved_beam_stress`: Stresses at the inner and outer fibre of a curved beam in Pa. Inputs: `moment_n_m` (N m), `force_n` (N), `area_m2` (m^2), `r_c_m` (m), `e_m` (m), `r_i_m` (m), `r_o_m` (m). Results: `inner_pa` (Pa), `outer_pa` (Pa). Forms: plain.
- `rm_machdesign_neutral_radius_rectangle`: Neutral radius of a rectangle in m. Inputs: `r_i_m` (m), `h_m` (m). Results: `r_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_neutral_radius_circle`: Neutral radius of a circle in m. Inputs: `r_c_m` (m), `radius_m` (m). Results: `r_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_neutral_radius_trapezoid`: Neutral radius of a trapezoid in m. Inputs: `r_i_m` (m), `h_m` (m), `b_i_m` (m), `b_o_m` (m). Results: `r_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_neutral_radius_t_section`: Neutral radius of a T section in m. Inputs: `r_i_m` (m), `flange_width_m` (m), `flange_thickness_m` (m), `web_thickness_m` (m), `web_height_m` (m). Results: `r_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_curved_beam_eccentricity_rectangle`: Eccentricity of a rectangle in m. Inputs: `r_i_m` (m), `h_m` (m). Results: `e_m` (m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_curved_beam_eccentricity_circle`: Eccentricity of a circle in m. Inputs: `r_c_m` (m), `radius_m` (m). Results: `e_m` (m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_interference_fit_pressure`: Pressure of a press fit in Pa. Inputs: `delta_m` (m), `r_m` (m), `r_i_m` (m), `r_o_m` (m), `e_i_pa` (Pa), `nu_i` (no unit), `e_o_pa` (Pa), `nu_o` (no unit). Results: `pressure_pa` (Pa). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_interference_fit_stresses`: Pressure and hoop stresses of a press fit in Pa. Inputs: `delta_m` (m), `r_m` (m), `r_i_m` (m), `r_o_m` (m), `e_i_pa` (Pa), `nu_i` (no unit), `e_o_pa` (Pa), `nu_o` (no unit). Results: `pressure_pa` (Pa), `hub_contact_hoop_pa` (Pa), `hub_outer_hoop_pa` (Pa), `shaft_contact_hoop_pa` (Pa), `shaft_bore_hoop_pa` (Pa). Forms: plain.
- `rm_machdesign_interference_fit_capacity`: Axial force in N and torque in N m that a press fit holds. Inputs: `pressure_pa` (Pa), `mu` (no unit), `r_m` (m), `length_m` (m). Results: `axial_force_n` (N), `torque_n_m` (N m). Forms: plain.
- `rm_machdesign_fillet_weld_group_stress`: Largest stress of a group of fillet welds; `out_weld` is the index of the weld that holds the point. Inputs: `welds`, `n_welds`, `fx_n` (N), `fy_n` (N), `fz_n` (N), `mx_n_m` (N m), `my_n_m` (N m), `torsion_n_m` (N m). Results: `centroid_x_m` (m), `centroid_y_m` (m), `area_m2` (m^2), `i_xx_m4` (m^4), `i_yy_m4` (m^4), `i_xy_m4` (m^4), `max_stress_pa` (Pa), `point_x_m` (m), `point_y_m` (m), `weld`. Forms: plain.
- `rm_machdesign_power_screw_raise_torque`: Torque to raise the load in N m. Inputs: `force_n` (N), `d_m` (m), `lead_m` (m), `mu` (no unit), `alpha_rad` (rad), `collar_mu` (no unit), `collar_d_m` (m). Results: `torque_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_power_screw_lower_torque`: Torque to lower the load in N m. Inputs: `force_n` (N), `d_m` (m), `lead_m` (m), `mu` (no unit), `alpha_rad` (rad), `collar_mu` (no unit), `collar_d_m` (m). Results: `torque_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_power_screw_efficiency`: Efficiency of a power screw. Inputs: `force_n` (N), `lead_m` (m), `torque_n_m` (N m). Results: `efficiency` (no unit). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_power_screw_self_locking`: `out_is_self_locking` is 1 when the screw is self locking. Inputs: `d_m` (m), `lead_m` (m), `mu` (no unit), `alpha_rad` (rad). Results: `is_self_locking`. Forms: plain.
- `rm_machdesign_clutch_torque_uniform_wear`: Torque of a clutch in N m, uniform wear. Inputs: `faces` (no unit), `mu` (no unit), `force_n` (N), `r_i_m` (m), `r_o_m` (m). Results: `torque_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`).
- `rm_machdesign_clutch_torque_uniform_pressure`: Torque of a clutch in N m, uniform pressure. Inputs: `faces` (no unit), `mu` (no unit), `force_n` (N), `r_i_m` (m), `r_o_m` (m). Results: `torque_n_m` (N m). Forms: plain, uncertain (`_u`, `_propagate`).
<!-- functions-end -->

## Release notes

- 0.1.0: first COBOL package. Calls of all modules, uncertain forms, settings helpers and tests.
