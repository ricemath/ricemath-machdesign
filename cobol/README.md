<!-- user-page -->
# ricemath_machdesign for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

## What it does

`ricemath_machdesign` gives machine design calculations to COBOL programs: stress, fatigue, contact, bolts,
springs, drives, fracture and joints. A COBOL program calls the functions of the C library of the same name with
`CALL "rm_machdesign_..."`, so the numbers are the same as in the Rust, C, Python and JavaScript packages. All
units are SI (m, kg, s, N, Pa, rad, K). A name that ends in `_pa`, `_m`, `_rad` and so on says the unit of the
argument. Angles are in radians.

The package has copybooks (`cobol/copy`), a few helper programs for settings and error text (`cobol/src`), and
tests (`cobol/tests`). It uses GnuCOBOL 3.2 or later.

## Install from the source folder

You need GnuCOBOL (`cobc`), a C compiler, and the Rust toolchain to build the C library. From the root of the
source folder:

```text
cargo build --release -p ricemath-machdesign-capi
cobc -x -free -fstatic-call -Wall -I cobol/copy -o myprogram myprogram.cob cobol/src/rmsettings.cob \
    target/release/libricemath_machdesign_capi.a -lpthread -ldl -lm
```

In your program write `COPY RMCODES.` (constants and status codes), `COPY RMSTRUCT.` (the groups for the C structs:
`RM-DETAIL`, `RM-MEASURED-TABLE`, `RM-UNCERTAIN`, `RM-BUDGET`, `RM-SETTING-INFO`, `RM-WELD-TABLE`) and, if you want
them, `COPY RMARGS.` (working storage for arguments). Use `USAGE COMP-2` for each real number.
The helper file `cobol/src/rmsettings.cob` is needed only for the settings programs and `RMERROR-TEXT`.

## One complete example

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. README-EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMSTRUCT.
01 SIGMA-XX USAGE COMP-2 VALUE 80000000.
01 SIGMA-YY USAGE COMP-2 VALUE -20000000.
01 SIGMA-ZZ USAGE COMP-2 VALUE 30000000.
01 SIGMA-XY USAGE COMP-2 VALUE 25000000.
01 SIGMA-YZ USAGE COMP-2 VALUE -10000000.
01 SIGMA-ZX USAGE COMP-2 VALUE 15000000.
01 SIGMA-PA USAGE COMP-2.
01 SHOW-PA PIC Z(9)9.9.
01 STATUS-CODE USAGE BINARY-LONG.
01 MESSAGE-TEXT PIC X(400).
01 ZERO-VALUE USAGE COMP-2 VALUE 0.
01 BAD-KEY PIC X(11) VALUE "no_such_set".
01 BAD-KEY-LEN USAGE BINARY-DOUBLE UNSIGNED VALUE 11.
01 DIAMETER-M USAGE COMP-2 VALUE 0.02.
01 KB USAGE COMP-2.
PROCEDURE DIVISION.
MAIN-PARA.
    *> A plain call: the von Mises stress of a stress state in Pa.
    CALL "rm_machdesign_von_mises_stress" USING BY VALUE SIGMA-XX SIGMA-YY SIGMA-ZZ SIGMA-XY SIGMA-YZ SIGMA-ZX
        BY REFERENCE SIGMA-PA RM-DETAIL
        RETURNING STATUS-CODE
    MOVE SIGMA-PA TO SHOW-PA
    DISPLAY "status " STATUS-CODE
    DISPLAY "von Mises stress in Pa: " FUNCTION TRIM(SHOW-PA)
    *> The same call with a standard deviation of 1 000 000 Pa on each stress.
    MOVE SIGMA-XX TO RM-MEASURED-VALUE(1)
    MOVE SIGMA-YY TO RM-MEASURED-VALUE(2)
    MOVE SIGMA-ZZ TO RM-MEASURED-VALUE(3)
    MOVE SIGMA-XY TO RM-MEASURED-VALUE(4)
    MOVE SIGMA-YZ TO RM-MEASURED-VALUE(5)
    MOVE SIGMA-ZX TO RM-MEASURED-VALUE(6)
    PERFORM VARYING STATUS-CODE FROM 1 BY 1 UNTIL STATUS-CODE > 6
        MOVE 1000000 TO RM-MEASURED-STD-DEV(STATUS-CODE)
    END-PERFORM
    CALL "rm_machdesign_von_mises_stress_u" USING BY REFERENCE RM-MEASURED-TABLE RM-UNCERTAIN RM-DETAIL
        RETURNING STATUS-CODE
    MOVE RM-UNCERTAIN-VALUE TO SHOW-PA
    DISPLAY "with uncertainty, value in Pa: " FUNCTION TRIM(SHOW-PA)
    MOVE RM-UNCERTAIN-STD-DEV TO SHOW-PA
    DISPLAY "standard deviation in Pa: " FUNCTION TRIM(SHOW-PA)
    *> An error: ask for a set that does not exist, and read the detail.
    CALL "rm_machdesign_size_factor" USING BY REFERENCE BAD-KEY BY VALUE BAD-KEY-LEN DIAMETER-M
        BY REFERENCE KB RM-DETAIL
        RETURNING STATUS-CODE
    CALL "RMERROR-TEXT" USING RM-DETAIL MESSAGE-TEXT
    DISPLAY "status " STATUS-CODE
    DISPLAY FUNCTION TRIM(MESSAGE-TEXT)
    STOP RUN.
```

The output is:

```text
status +0000000000
von Mises stress in Pa: 101734949.7
with uncertainty, value in Pa: 101734949.7
standard deviation in Pa: 1383128.1
status +0000000031
error 31
```

## How to read an error

Each function returns a status in the `RETURNING` item. `0` (`RM-OK`) means success. Any other number is an error
and the results stay as they were. The codes are the items `RM-OUT-OF-RANGE` (10), `RM-NOT-FINITE` (11),
`RM-BAD-SETTING` (12), `RM-BAD-STD-DEV` (20), `RM-BAD-CORRELATION` (21), `RM-UNAVAILABLE` (22) and the config
codes `RM-CONFIG-*` (30 to 39); they are in `cobol/copy/RMCODES.cpy`. Pass `RM-DETAIL` as the last argument. After
an error it holds the name of the argument and the reason. `CALL "RMERROR-TEXT" USING RM-DETAIL text` (text is
`PIC X(400)`) writes one line from it. A batch call returns `0` and puts the first bad element in the arguments
`out_first_bad_index` and `out_first_bad_status`.

## How to give an uncertainty

A function with a `_u` form takes a table of measured numbers: set `RM-MEASURED-VALUE(n)` and
`RM-MEASURED-STD-DEV(n)` for each input, in the order of the plain call, and call `rm_machdesign_<name>_u` with
`RM-MEASURED-TABLE RM-UNCERTAIN RM-DETAIL`. The result is `RM-UNCERTAIN-VALUE` and `RM-UNCERTAIN-STD-DEV`. A standard
deviation is 0 or more; a negative one gives `RM-BAD-STD-DEV`. The call `rm_machdesign_<name>_propagate` takes the
tables of values and standard deviations, a correlation matrix (or a null pointer for no correlation), and gives
the gradient too. A warning is in `RM-UNCERTAIN-WARNING-KIND` (`RM-WARNING-NEAR-LIMIT` or
`RM-WARNING-OUTSIDE-CALIBRATION`). The rules are in `spec/uncertainty.md`.

## Settings

A function that uses a constant of a paper has a second form `rm_machdesign_<name>_with`. It takes a settings
block as its first argument. Without a block the plain call uses the defaults. The block is memory that the
program allocates; the programs of `cobol/src/rmsettings.cob` do this for you.

- `CALL "RMSET-INIT" USING pointer status`: the defaults. Start with `pointer` set to `NULL`.
- `CALL "RMSET-FROM-FILE" USING pointer path applied status`: the section `machdesign` of a `.yml` file
  (`path` is `PIC X(256)`, `applied` is `BINARY-DOUBLE UNSIGNED`). The library never searches for a file.
- `CALL "RMSET-FROM-ENV" USING pointer applied status`: the variables `RICEMATH_MACHDESIGN_*`. The name is the key in
  capitals; a `.` is written `__` (for example `RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT`). Add `_SD` for a
  standard deviation.
- `rm_machdesign_settings_apply_yaml` and `rm_machdesign_settings_apply_env_text`: apply config text. The parser is
  the one of the C library.
- `rm_machdesign_settings_set`: one numeric key at a time.
- `CALL "rm_machdesign_settings_get" USING BY VALUE RM-SETTINGS-PTR BY REFERENCE RM-KEY
  BY VALUE RM-KEY-LEN BY REFERENCE RM-MEASURED-TABLE RM-DETAIL RETURNING RM-STATUS`:
  read one key into `RM-MEASURED-VALUE(1)` and `RM-MEASURED-STD-DEV(1)`.
- `CALL "rm_machdesign_settings_set_fraction" USING BY VALUE RM-SETTINGS-PTR BY REFERENCE RM-KEY
  BY VALUE RM-KEY-LEN RM-NUMERATOR RM-DENOMINATOR BY REFERENCE RM-DETAIL RETURNING RM-STATUS`:
  set an exact fraction; numerator and denominator are signed `BINARY-DOUBLE` items.
- `CALL "rm_machdesign_settings_set_named" USING BY VALUE RM-SETTINGS-PTR BY REFERENCE RM-KEY
  BY VALUE RM-KEY-LEN BY REFERENCE RM-SET-KEY BY VALUE RM-SET-KEY-LEN
  BY REFERENCE RM-DETAIL RETURNING RM-STATUS`: select a named set.
  These argument items are in `RMARGS`; text lengths count bytes without trailing spaces.
- `CALL "RMSET-SET-DEFAULT" USING pointer status` and `CALL "RMSET-DEFAULT-GET" USING pointer status`: keep the
  settings of the program and read them back.
- `CALL "RMSET-TO-YAML" USING pointer text length status`: write the settings as config text (`text` is
  `PIC X(16384)`).
- `CALL "RMSET-DESCRIBE" USING pointer text length status`: the values in use, then one line for each key with its
  unit and citation.
- `rm_machdesign_settings_fingerprint` and `rm_machdesign_settings_validate`.

The keys and the config text are in `docs/pages/settings.md`. The package reads no file and no variable unless you call
`RMSET-FROM-FILE` or `RMSET-FROM-ENV`.

## Functions

Each function is a C function that you call with `CALL "rm_machdesign_<name>"`. Give each real number with
`BY VALUE` and `USAGE COMP-2` and each result with `BY REFERENCE`. Give `size_t` as `BINARY-DOUBLE UNSIGNED`,
`int32_t` as `BINARY-LONG` and `uint32_t` as `BINARY-LONG UNSIGNED`. Give a text with its length as two arguments.
The function `rm_machdesign_paris_cycles_with_geometry` needs a C function pointer for the geometry factor; COBOL
cannot make one, so use `rm_machdesign_paris_cycles` (a constant factor) in COBOL.

<!-- functions:start -->
- `rm_machdesign_stress_transform_2d`: Stresses on axes turned by `theta_rad` (plain call). Inputs: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_xy_pa` (Pa), `theta_rad` (rad). Results: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_pa` (Pa).
- `rm_machdesign_mohr_circle_2d`: Mohr circle of a plane stress state (plain call). Inputs: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_xy_pa` (Pa). Results: `centre_pa` (Pa), `radius_pa` (Pa), `sigma_1_pa` (Pa), `sigma_2_pa` (Pa), `tau_max_pa` (Pa), `theta_p_rad` (rad).
- `rm_machdesign_stress_invariants_3d`: The three invariants of a stress tensor (plain call). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `i1_pa` (Pa), `i2_pa2` (Pa2), `i3_pa3` (Pa3).
- `rm_machdesign_principal_stresses_3d`: Principal stresses, largest first (plain call). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `sigma_1_pa` (Pa), `sigma_2_pa` (Pa), `sigma_3_pa` (Pa).
- `rm_machdesign_octahedral_shear_stress`: Octahedral shear stress (plain call). Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: `tau_pa` (Pa). Also `rm_machdesign_octahedral_shear_stress_u` and `rm_machdesign_octahedral_shear_stress_propagate`.
- `rm_machdesign_von_mises_stress`: Von Mises stress (plain call). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa). Results: `sigma_pa` (Pa). Also `rm_machdesign_von_mises_stress_u` and `rm_machdesign_von_mises_stress_propagate`.
- `rm_machdesign_tresca_stress`: Tresca stress (plain call). Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: `sigma_pa` (Pa). Also `rm_machdesign_tresca_stress_u` and `rm_machdesign_tresca_stress_propagate`.
- `rm_machdesign_von_mises_safety_factor`: Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity). Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_von_mises_safety_factor_u` and `rm_machdesign_von_mises_safety_factor_propagate`.
- `rm_machdesign_tresca_safety_factor`: Tresca safety factor; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_tresca_safety_factor_u` and `rm_machdesign_tresca_safety_factor_propagate`.
- `rm_machdesign_max_normal_stress_safety_factor`: Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_max_normal_stress_safety_factor_u` and `rm_machdesign_max_normal_stress_safety_factor_propagate`.
- `rm_machdesign_coulomb_mohr_safety_factor`: Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_coulomb_mohr_safety_factor_u` and `rm_machdesign_coulomb_mohr_safety_factor_propagate`.
- `rm_machdesign_modified_mohr_safety_factor`: Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0. Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_modified_mohr_safety_factor_u` and `rm_machdesign_modified_mohr_safety_factor_propagate`.
- `rm_machdesign_endurance_limit_estimate`: Estimate of the endurance limit of a test bar (plain call). Inputs: `sut_pa` (Pa). Results: `se_prime_pa` (Pa).
- `rm_machdesign_endurance_limit_estimate_with`: Estimate of the endurance limit of a test bar, with a settings block. Inputs: `settings` (1), `sut_pa` (Pa). Results: `se_prime_pa` (Pa).
- `rm_machdesign_size_factor`: Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET. Inputs: `set_key` (1), `diameter_m` (m). Results: `kb` (1).
- `rm_machdesign_surface_factor`: Surface factor with the coefficients `a` and `b` (plain call). Inputs: `sut_pa` (Pa), `a` (1), `b` (1). Results: `ka` (1). Also `rm_machdesign_surface_factor_u` and `rm_machdesign_surface_factor_propagate`.
- `rm_machdesign_marin_endurance_limit`: Endurance limit with the Marin factors; a null factor is not used. `out_used` has 6 entries. Inputs: `se_prime_pa` (Pa), `surface` (1), `size` (1), `load` (1), `temperature` (1), `reliability` (1), `miscellaneous` (1). Results: `se_pa` (Pa), `used` (1).
- `rm_machdesign_basquin_strength`: Fatigue strength at `cycles` (plain call). Inputs: `cycles` (1), `sut_pa` (Pa), `se_pa` (Pa), `f` (1). Results: `strength_pa` (Pa). Also `rm_machdesign_basquin_strength_u` and `rm_machdesign_basquin_strength_propagate`.
- `rm_machdesign_basquin_cycles`: Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity). Inputs: `sa_reversed_pa` (Pa), `sut_pa` (Pa), `se_pa` (Pa), `f` (1). Results: `cycles` (1), `no_failure` (1). Also `rm_machdesign_basquin_cycles_u` and `rm_machdesign_basquin_cycles_propagate`.
- `rm_machdesign_modified_goodman`: Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sut_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_modified_goodman_u` and `rm_machdesign_modified_goodman_propagate`.
- `rm_machdesign_soderberg`: Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_soderberg_u` and `rm_machdesign_soderberg_propagate`.
- `rm_machdesign_gerber`: Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sut_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_gerber_u` and `rm_machdesign_gerber_propagate`.
- `rm_machdesign_elliptic`: Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_elliptic_u` and `rm_machdesign_elliptic_propagate`.
- `rm_machdesign_langer_first_cycle`: Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0. Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `sy_pa` (Pa). Results: `safety_factor` (1), `no_load` (1). Also `rm_machdesign_langer_first_cycle_u` and `rm_machdesign_langer_first_cycle_propagate`.
- `rm_machdesign_palmgren_miner_damage`: Palmgren-Miner damage sum of the cycles `applied` and `to_failure` (plain call). Inputs: `applied` (1), `to_failure` (1). Results: `damage` (1).
- `rm_machdesign_hertz_sphere_contact`: Hertz contact of two spheres; a null diameter is a flat plane. Inputs: `force_n` (N), `e1_pa` (Pa), `nu1` (1), `d1_m` (m), `e2_pa` (Pa), `nu2` (1), `d2_m` (m). Results: `a_m` (m), `p_max_pa` (Pa), `approach_m` (m).
- `rm_machdesign_hertz_cylinder_contact`: Hertz contact of two parallel cylinders; a null diameter is a flat plane. Inputs: `force_n` (N), `e1_pa` (Pa), `nu1` (1), `d1_m` (m), `e2_pa` (Pa), `nu2` (1), `d2_m` (m), `length_m` (m). Results: `b_m` (m), `p_max_pa` (Pa).
- `rm_machdesign_bolt_stiffness`: Stiffness of the bolt in N/m (plain call). Inputs: `ad_m2` (m2), `at_m2` (m2), `e_pa` (Pa), `l_t_m` (m), `l_d_m` (m). Results: `kb_n_per_m` (N/m). Also `rm_machdesign_bolt_stiffness_u` and `rm_machdesign_bolt_stiffness_propagate`.
- `rm_machdesign_clamped_member_stiffness`: Stiffness of the clamped members in N/m (plain call). Layers: 1 to 8, as thickness and modulus arrays. Inputs: `d_m` (m), `d_w_m` (m), `layer_thickness_m` (m), `layer_modulus_pa` (Pa), `n_layers` (1). Results: `km_n_per_m` (N/m).
- `rm_machdesign_clamped_member_stiffness_with`: Stiffness of the clamped members in N/m, with a settings block (cone half angle). Inputs: `settings` (1), `d_m` (m), `d_w_m` (m), `layer_thickness_m` (m), `layer_modulus_pa` (Pa), `n_layers` (1). Results: `km_n_per_m` (N/m).
- `rm_machdesign_bolted_joint`: Factors of a preloaded bolted joint (plain call). Inputs: `kb_n_per_m` (N/m), `km_n_per_m` (N/m), `fi_n` (N), `p_n` (N), `at_m2` (m2), `sp_pa` (Pa), `n_bolts` (1). Results: `c` (1), `separation_factor` (1), `bolt_stress_pa` (Pa), `proof_factor` (1), `load_factor` (1).
- `rm_machdesign_bolt_torque`: Tightening torque in N m (plain call). Inputs: `k` (1), `d_m` (m), `force_n` (N). Results: `torque_n_m` (N m). Also `rm_machdesign_bolt_torque_u` and `rm_machdesign_bolt_torque_propagate`.
- `rm_machdesign_helical_spring_direct_shear_factor`: Direct shear factor of a helical spring (plain call). Inputs: `c` (1). Results: `ks` (1). Also `rm_machdesign_helical_spring_direct_shear_factor_u` and `rm_machdesign_helical_spring_direct_shear_factor_propagate`.
- `rm_machdesign_helical_spring_stress`: Shear stress of a helical spring (plain call). Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m). Results: `tau_pa` (Pa). Also `rm_machdesign_helical_spring_stress_u` and `rm_machdesign_helical_spring_stress_propagate`.
- `rm_machdesign_helical_spring_stress_k`: Shear stress of a helical spring with the factor `k` (plain call). Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m), `k` (1). Results: `tau_pa` (Pa). Also `rm_machdesign_helical_spring_stress_k_u` and `rm_machdesign_helical_spring_stress_k_propagate`.
- `rm_machdesign_helical_spring_rate`: Spring rate in N/m (plain call). Inputs: `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (1). Results: `rate_n_per_m` (N/m). Also `rm_machdesign_helical_spring_rate_u` and `rm_machdesign_helical_spring_rate_propagate`.
- `rm_machdesign_helical_spring_active_coils`: Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*). Inputs: `end_type` (1), `nt` (1). Results: `na` (1).
- `rm_machdesign_helical_spring_solid_length`: Solid length in m (`end_type`: RM_MACHDESIGN_END_*). Inputs: `end_type` (1), `d_m` (m), `nt` (1). Results: `length_m` (m).
- `rm_machdesign_helical_spring_surge_frequency`: Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*). Inputs: `hold` (1), `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (1), `rho_kg_per_m3` (kg/m3). Results: `frequency_hz` (Hz).
- `rm_machdesign_shaft_diameter_de_goodman`: Diameter of a solid round shaft in m, distortion energy and Goodman line (plain call). Inputs: `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sut_pa` (Pa), `kf` (1), `kfs` (1), `n` (1). Results: `diameter_m` (m). Also `rm_machdesign_shaft_diameter_de_goodman_u` and `rm_machdesign_shaft_diameter_de_goodman_propagate`.
- `rm_machdesign_shaft_diameter_de_elliptic`: Diameter of a solid round shaft in m, distortion energy and elliptic line (plain call). Inputs: `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sy_pa` (Pa), `kf` (1), `kfs` (1), `n` (1). Results: `diameter_m` (m). Also `rm_machdesign_shaft_diameter_de_elliptic_u` and `rm_machdesign_shaft_diameter_de_elliptic_propagate`.
- `rm_machdesign_shaft_safety_factor_de_goodman`: Safety factor of a given shaft diameter, Goodman line (plain call). Inputs: `d_m` (m), `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sut_pa` (Pa), `kf` (1), `kfs` (1). Results: `safety_factor` (1). Also `rm_machdesign_shaft_safety_factor_de_goodman_u` and `rm_machdesign_shaft_safety_factor_de_goodman_propagate`.
- `rm_machdesign_shaft_safety_factor_de_elliptic`: Safety factor of a given shaft diameter, elliptic line (plain call). Inputs: `d_m` (m), `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sy_pa` (Pa), `kf` (1), `kfs` (1). Results: `safety_factor` (1). Also `rm_machdesign_shaft_safety_factor_de_elliptic_u` and `rm_machdesign_shaft_safety_factor_de_elliptic_propagate`.
- `rm_machdesign_gear_tooth_bending_stress`: Bending stress of a gear tooth in Pa (plain call). Inputs: `wt_n` (N), `b_m` (m), `m_m` (m), `y` (1), `k` (1). Results: `sigma_pa` (Pa). Also `rm_machdesign_gear_tooth_bending_stress_u` and `rm_machdesign_gear_tooth_bending_stress_propagate`.
- `rm_machdesign_gear_tooth_contact_stress`: Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m` (plain call). Inputs: `wt_n` (N), `b_m` (m), `d1_m` (m), `d2_m` (m), `pressure_angle_rad` (rad), `ze_sqrt_pa` (Pa sqrt(m)), `k` (1). Results: `sigma_pa` (Pa). Also `rm_machdesign_gear_tooth_contact_stress_u` and `rm_machdesign_gear_tooth_contact_stress_propagate`.
- `rm_machdesign_elastic_coefficient`: Elastic coefficient of a gear pair in sqrt(Pa) (plain call). Inputs: `e1_pa` (Pa), `nu1` (1), `e2_pa` (Pa), `nu2` (1). Results: `ze_sqrt_pa` (Pa sqrt(m)). Also `rm_machdesign_elastic_coefficient_u` and `rm_machdesign_elastic_coefficient_propagate`.
- `rm_machdesign_bearing_equivalent_radial_load`: Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n` (plain call). Inputs: `fr_n` (N), `fa_n` (N), `x` (1), `y` (1), `v` (1). Results: `load_n` (N), `is_floored` (1). Also `rm_machdesign_bearing_equivalent_radial_load_u` and `rm_machdesign_bearing_equivalent_radial_load_propagate`.
- `rm_machdesign_bearing_l10_life`: Rating life in 10^6 revolutions (plain call). Inputs: `c10_n` (N), `p_n` (N), `exponent` (1). Results: `life_mrev` (10^6 rev). Also `rm_machdesign_bearing_l10_life_u` and `rm_machdesign_bearing_l10_life_propagate`.
- `rm_machdesign_bearing_l10_life_with`: Rating life in 10^6 revolutions, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*). Inputs: `settings` (1), `kind` (1), `c10_n` (N), `p_n` (N). Results: `life_mrev` (10^6 rev).
- `rm_machdesign_bearing_l10_hours`: Rating life in hours (plain call). Inputs: `c10_n` (N), `p_n` (N), `exponent` (1), `speed_rev_per_s` (1). Results: `hours` (1). Also `rm_machdesign_bearing_l10_hours_u` and `rm_machdesign_bearing_l10_hours_propagate`.
- `rm_machdesign_bearing_l10_hours_with`: Rating life in hours, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*). Inputs: `settings` (1), `kind` (1), `c10_n` (N), `p_n` (N), `speed_rev_per_s` (1). Results: `hours` (1).
- `rm_machdesign_fatigue_notch_factor`: Fatigue notch factor (plain call). Inputs: `kt` (1), `q` (1). Results: `kf` (1). Also `rm_machdesign_fatigue_notch_factor_u` and `rm_machdesign_fatigue_notch_factor_propagate`.
- `rm_machdesign_notch_sensitivity_peterson`: Notch sensitivity of Peterson (plain call). Inputs: `r_m` (m), `a_m` (m). Results: `q` (1). Also `rm_machdesign_notch_sensitivity_peterson_u` and `rm_machdesign_notch_sensitivity_peterson_propagate`.
- `rm_machdesign_notch_sensitivity_neuber`: Notch sensitivity of Neuber (plain call). Inputs: `r_m` (m), `rho_m` (m). Results: `q` (1). Also `rm_machdesign_notch_sensitivity_neuber_u` and `rm_machdesign_notch_sensitivity_neuber_propagate`.
- `rm_machdesign_mode_i_stress_intensity`: Mode I stress intensity in Pa sqrt(m) (plain call). Inputs: `sigma_pa` (Pa), `a_m` (m), `y` (1). Results: `k_pa_sqrt_m` (m). Also `rm_machdesign_mode_i_stress_intensity_u` and `rm_machdesign_mode_i_stress_intensity_propagate`.
- `rm_machdesign_critical_crack_length`: Critical crack length in m (plain call). Inputs: `kic_pa_sqrt_m` (m), `sigma_pa` (Pa), `y` (1). Results: `a_m` (m). Also `rm_machdesign_critical_crack_length_u` and `rm_machdesign_critical_crack_length_propagate`.
- `rm_machdesign_paris_c_to_si`: Paris coefficient in SI units from mm per cycle and MPa sqrt(m). Inputs: `c` (1), `m` (1). Results: `c_si` (1). Also `rm_machdesign_paris_c_to_si_u` and `rm_machdesign_paris_c_to_si_propagate`.
- `rm_machdesign_paris_cycles`: Cycles of crack growth from `a0_m` to `af_m` with a constant `y` (plain call). Inputs: `a0_m` (m), `af_m` (m), `delta_sigma_pa` (Pa), `y` (1), `c` (1), `m` (1). Results: `cycles` (1). Also `rm_machdesign_paris_cycles_u` and `rm_machdesign_paris_cycles_propagate`.
- `rm_machdesign_paris_cycles_with_geometry`: Cycles of crack growth with a geometry factor `y(a_m)` from a C function; a null `kic_pa_sqrt_m` has no limit. Inputs: `a0_m` (m), `af_m` (m), `delta_sigma_pa` (Pa), `c` (1), `m` (1), `kic_pa_sqrt_m` (m), `intervals` (1), `y` (1). Results: `cycles` (1).
- `rm_machdesign_sines_criterion`: Safety factor of the Sines criterion (plain call). Inputs: `tau_oct_a_pa` (Pa), `sigma_h_mean_pa` (Pa), `alpha` (1), `beta_pa` (Pa). Results: `n` (1). Also `rm_machdesign_sines_criterion_u` and `rm_machdesign_sines_criterion_propagate`.
- `rm_machdesign_crossland_criterion`: Safety factor of the Crossland criterion (plain call). Inputs: `sqrt_j2_a_pa` (Pa), `sigma_h_max_pa` (Pa), `alpha` (1), `beta_pa` (Pa). Results: `n` (1). Also `rm_machdesign_crossland_criterion_u` and `rm_machdesign_crossland_criterion_propagate`.
- `rm_machdesign_sines_beta`: Coefficient `beta` of the Sines criterion from the bending limit. Inputs: `f_pa` (Pa). Results: `beta_pa` (Pa). Also `rm_machdesign_sines_beta_u` and `rm_machdesign_sines_beta_propagate`.
- `rm_machdesign_crossland_alpha`: Coefficient `alpha` of the Crossland criterion from the torsion and bending limits. Inputs: `t_pa` (Pa), `f_pa` (Pa). Results: `alpha` (1). Also `rm_machdesign_crossland_alpha_u` and `rm_machdesign_crossland_alpha_propagate`.
- `rm_machdesign_curved_beam_stress`: Stresses at the inner and outer fibre of a curved beam in Pa (plain call). Inputs: `moment_n_m` (N m), `force_n` (N), `area_m2` (m2), `r_c_m` (m), `e_m` (m), `r_i_m` (m), `r_o_m` (m). Results: `inner_pa` (Pa), `outer_pa` (Pa).
- `rm_machdesign_neutral_radius_rectangle`: Neutral radius of a rectangle in m. Inputs: `r_i_m` (m), `h_m` (m). Results: `r_n_m` (N m). Also `rm_machdesign_neutral_radius_rectangle_u` and `rm_machdesign_neutral_radius_rectangle_propagate`.
- `rm_machdesign_neutral_radius_circle`: Neutral radius of a circle in m. Inputs: `r_c_m` (m), `radius_m` (m). Results: `r_n_m` (N m). Also `rm_machdesign_neutral_radius_circle_u` and `rm_machdesign_neutral_radius_circle_propagate`.
- `rm_machdesign_neutral_radius_trapezoid`: Neutral radius of a trapezoid in m. Inputs: `r_i_m` (m), `h_m` (m), `b_i_m` (m), `b_o_m` (m). Results: `r_n_m` (N m). Also `rm_machdesign_neutral_radius_trapezoid_u` and `rm_machdesign_neutral_radius_trapezoid_propagate`.
- `rm_machdesign_neutral_radius_t_section`: Neutral radius of a T section in m. Inputs: `r_i_m` (m), `flange_width_m` (m), `flange_thickness_m` (m), `web_thickness_m` (m), `web_height_m` (m). Results: `r_n_m` (N m). Also `rm_machdesign_neutral_radius_t_section_u` and `rm_machdesign_neutral_radius_t_section_propagate`.
- `rm_machdesign_curved_beam_eccentricity_rectangle`: Eccentricity of a rectangle in m. Inputs: `r_i_m` (m), `h_m` (m). Results: `e_m` (m). Also `rm_machdesign_curved_beam_eccentricity_rectangle_u` and `rm_machdesign_curved_beam_eccentricity_rectangle_propagate`.
- `rm_machdesign_curved_beam_eccentricity_circle`: Eccentricity of a circle in m. Inputs: `r_c_m` (m), `radius_m` (m). Results: `e_m` (m). Also `rm_machdesign_curved_beam_eccentricity_circle_u` and `rm_machdesign_curved_beam_eccentricity_circle_propagate`.
- `rm_machdesign_interference_fit_pressure`: Pressure of a press fit in Pa (plain call). Inputs: `delta_m` (m), `r_m` (m), `r_i_m` (m), `r_o_m` (m), `e_i_pa` (Pa), `nu_i` (1), `e_o_pa` (Pa), `nu_o` (1). Results: `pressure_pa` (Pa). Also `rm_machdesign_interference_fit_pressure_u` and `rm_machdesign_interference_fit_pressure_propagate`.
- `rm_machdesign_interference_fit_stresses`: Pressure and hoop stresses of a press fit in Pa (plain call). Inputs: `delta_m` (m), `r_m` (m), `r_i_m` (m), `r_o_m` (m), `e_i_pa` (Pa), `nu_i` (1), `e_o_pa` (Pa), `nu_o` (1). Results: `pressure_pa` (Pa), `hub_contact_hoop_pa` (Pa), `hub_outer_hoop_pa` (Pa), `shaft_contact_hoop_pa` (Pa), `shaft_bore_hoop_pa` (Pa).
- `rm_machdesign_interference_fit_capacity`: Axial force in N and torque in N m that a press fit holds (plain call). Inputs: `pressure_pa` (Pa), `mu` (1), `r_m` (m), `length_m` (m). Results: `axial_force_n` (N), `torque_n_m` (N m).
- `rm_machdesign_fillet_weld_group_stress`: Largest stress of a group of fillet welds; `out_weld` is the index of the weld that holds the point. Inputs: `welds` (1), `n_welds` (1), `fx_n` (N), `fy_n` (N), `fz_n` (N), `mx_n_m` (N m), `my_n_m` (N m), `torsion_n_m` (N m). Results: `centroid_x_m` (m), `centroid_y_m` (m), `area_m2` (m2), `i_xx_m4` (m4), `i_yy_m4` (m4), `i_xy_m4` (m4), `max_stress_pa` (Pa), `point_x_m` (m), `point_y_m` (m), `weld` (1).
- `rm_machdesign_power_screw_raise_torque`: Torque to raise the load in N m (plain call). Inputs: `force_n` (N), `d_m` (m), `lead_m` (m), `mu` (1), `alpha_rad` (rad), `collar_mu` (1), `collar_d_m` (m). Results: `torque_n_m` (N m). Also `rm_machdesign_power_screw_raise_torque_u` and `rm_machdesign_power_screw_raise_torque_propagate`.
- `rm_machdesign_power_screw_lower_torque`: Torque to lower the load in N m (plain call). Inputs: `force_n` (N), `d_m` (m), `lead_m` (m), `mu` (1), `alpha_rad` (rad), `collar_mu` (1), `collar_d_m` (m). Results: `torque_n_m` (N m). Also `rm_machdesign_power_screw_lower_torque_u` and `rm_machdesign_power_screw_lower_torque_propagate`.
- `rm_machdesign_power_screw_efficiency`: Efficiency of a power screw. Inputs: `force_n` (N), `lead_m` (m), `torque_n_m` (N m). Results: `efficiency` (1). Also `rm_machdesign_power_screw_efficiency_u` and `rm_machdesign_power_screw_efficiency_propagate`.
- `rm_machdesign_power_screw_self_locking`: `out_is_self_locking` is 1 when the screw is self locking. Inputs: `d_m` (m), `lead_m` (m), `mu` (1), `alpha_rad` (rad). Results: `is_self_locking` (1).
- `rm_machdesign_clutch_torque_uniform_wear`: Torque of a clutch in N m, uniform wear (plain call). Inputs: `faces` (1), `mu` (1), `force_n` (N), `r_i_m` (m), `r_o_m` (m). Results: `torque_n_m` (N m). Also `rm_machdesign_clutch_torque_uniform_wear_u` and `rm_machdesign_clutch_torque_uniform_wear_propagate`.
- `rm_machdesign_clutch_torque_uniform_pressure`: Torque of a clutch in N m, uniform pressure (plain call). Inputs: `faces` (1), `mu` (1), `force_n` (N), `r_i_m` (m), `r_o_m` (m). Results: `torque_n_m` (N m). Also `rm_machdesign_clutch_torque_uniform_pressure_u` and `rm_machdesign_clutch_torque_uniform_pressure_propagate`.
- `rm_machdesign_octahedral_shear_stress_batch`: Octahedral shear stress for each element. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: `first_bad_index` (1), `first_bad_status` (1).
- `rm_machdesign_tresca_stress_batch`: Tresca stress for each element. Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa). Results: `first_bad_index` (1), `first_bad_status` (1).
- `rm_machdesign_helical_spring_stress_batch`: Helical spring shear stress for each element. Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m). Results: `first_bad_index` (1), `first_bad_status` (1).
- `rm_machdesign_helical_spring_rate_batch`: Helical spring rate for each element. Inputs: `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (1). Results: `first_bad_index` (1), `first_bad_status` (1).
- `rm_machdesign_bolt_torque_batch`: Bolt tightening torque for each element. Inputs: `k` (1), `d_m` (m), `force_n` (N). Results: `first_bad_index` (1), `first_bad_status` (1).
- `rm_machdesign_gear_tooth_bending_stress_batch`: Gear tooth bending stress for each element. Inputs: `wt_n` (N), `b_m` (m), `m_m` (m), `y` (1), `k` (1). Results: `first_bad_index` (1), `first_bad_status` (1).
- `rm_machdesign_endurance_limit_estimate_batch`: Endurance limit estimate of a test bar for each element, with a settings block. Inputs: `settings` (1), `sut_pa` (Pa). Results: `first_bad_index` (1), `first_bad_status` (1).
<!-- functions:end -->

## Release notes

- 0.1.0: first version of the COBOL package: copybooks, settings programs, error text, and tests that replay the
  reference data of the library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
