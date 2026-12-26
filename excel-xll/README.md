<!-- user-page -->
# Machine design functions for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#vb)

This add-in gives the functions of the ricemath machine design library to Excel: stress, fatigue, contact, bolts,
springs, shafts, gears, bearings, fracture and joints. Each function is a worksheet function that starts with
`MACHDESIGN_`. Each number that a paper measured or that a designer chose is a setting with a citation. Each
function can also give the standard deviation of its result. All units are SI (m, kg, s, N, Pa, rad, K). An argument
in another unit has the unit in its name.

## Install

You build the add-in from the source folder. You need a Rust toolchain with the target `x86_64-pc-windows-gnu` and
the cross compiler `x86_64-w64-mingw32-gcc`.

1. In the source folder, run `sh excel-xll/build.sh`. It prints the path of `ricemath_machdesign.xll`.
2. Copy the file to a folder on the computer that has Excel (64-bit).
3. In Excel, open File, Options, Add-ins. Choose Excel Add-ins, then Go, then Browse. Select the file.

After this, type `=MACHDESIGN_` in a cell and Excel shows the names.

## A first call

The shear stress (Pa) of a helical spring for a force of 100 N, a mean coil diameter of 0.02 m and a wire diameter
of 0.002 m. Type this in a cell:

```text
=MACHDESIGN_HELICAL_SPRING_STRESS(100, 0.02, 0.002)
```

The cell shows (15 digits):

```text
668450760.98596
```

## How to read an error

A function that cannot give a result shows an Excel error. It never shows a wrong number.

- `#VALUE!`: an argument is not a number, a required argument is missing, or a settings text is not valid. A
  number that must be a whole number (a kind, an end type) is not whole. Also a standard deviation matrix of the wrong size.
- `#NUM!`: a number is outside the range of the formula, or it is not finite. A negative standard deviation also gives `#NUM!`.
- `#N/A`: the result is not available for these inputs.

A result that is infinity (for example a safety factor when there is no load) shows `#NUM!` in its cell. The
other cells of the same result stay valid.

## How to give an uncertainty

Each function with a result of one number has a second function with the ending `_U`. It takes a row (or a
column) of the input values, a row of their standard deviations, and, if you want, a square matrix of
correlations. Without a matrix the inputs are independent. The result is a row of three cells: the value, its
standard deviation, and a warning text (empty when there is no warning). Select three cells and enter the
formula as an array formula (Excel 365 fills the cells by itself).

Same call as above, with a 2 N standard deviation for the force. Cells A1 to C1 hold `100`, `0.02`, `0.002`. Cells
A2 to C2 hold `2`, `0`, `0`:

```text
=MACHDESIGN_HELICAL_SPRING_STRESS_U(A1:C1, A2:C2)
```

The cells show:

```text
668450760.98596    13369015.2197192
```

A warning text is `near_limit` (the place is near a limit of the formula) or `outside_calibration`. The
name of the input follows after a colon.

## Settings

A function that uses a constant of a paper takes one more, optional, argument at the end: a settings text. The
text is YAML. It is applied on the default settings of the add-in. An empty or missing text means the default.

```text
=MACHDESIGN_ENDURANCE_LIMIT_ESTIMATE(500000000, "machdesign:" & CHAR(10) & "  endurance_limit.ratio: 0.4" & CHAR(10))
```

These functions work with settings:

| Function | What it gives |
| --- | --- |
| `MACHDESIGN_SETTINGS_YAML([settings])` | The settings as YAML text with their citations. |
| `MACHDESIGN_SETTINGS_FROM_FILE(path, [settings])` | The settings after a YAML file is applied. |
| `MACHDESIGN_SETTINGS_FROM_ENV([settings])` | The settings after the environment variables `RICEMATH_MACHDESIGN_*` are applied. |
| `MACHDESIGN_SETTINGS_FROM_ENV_TEXT(text, [settings])` | The settings after the lines of a `.env` text are applied. |
| `MACHDESIGN_SETTINGS_SET_DEFAULT([settings])` | Sets the default settings of the add-in (it starts from the library default). |
| `MACHDESIGN_SETTINGS_GET(key, [settings])` | The value and the standard deviation of one setting (two cells). |
| `MACHDESIGN_SETTINGS_DESCRIBE()` | A table: key, value, standard deviation, unit, citation and locator of each setting. |

The result of a settings function is YAML text. You can keep it in a cell and give that cell as the settings
argument of other functions. The text has the same format as in the other languages of the library: see
`docs/pages/settings.md`. The add-in reads the settings text with the parser of the C library.

## Functions

A function with more than one result gives a row of cells. Excel 365 fills the cells by itself. In older Excel,
select the cells and enter the formula as an array formula. Some calls of the C library are not in this add-in (see the end of this page).

### `MACHDESIGN_BASQUIN_CYCLES(sa_reversed_pa, sut_pa, se_pa, f)`

Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity).

- Inputs: `sa_reversed_pa` (Pa), `sut_pa` (Pa), `se_pa` (Pa), `f` (no unit).
- Result: `cycles` (no unit), `no_failure` (no unit).

### `MACHDESIGN_BASQUIN_STRENGTH(cycles, sut_pa, se_pa, f)`

Fatigue strength at `cycles`.

- Inputs: `cycles` (no unit), `sut_pa` (Pa), `se_pa` (Pa), `f` (no unit).
- Result: `strength_pa` (Pa).

### `MACHDESIGN_BEARING_EQUIVALENT_RADIAL_LOAD(fr_n, fa_n, x, y, v)`

Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n`.

- Inputs: `fr_n` (N), `fa_n` (N), `x` (no unit), `y` (no unit), `v` (no unit).
- Result: `load_n` (N), `is_floored` (no unit).

### `MACHDESIGN_BEARING_L10_HOURS(c10_n, p_n, exponent, speed_rev_per_s)`

Rating life in hours.

- Inputs: `c10_n` (N), `p_n` (N), `exponent` (no unit), `speed_rev_per_s` (no unit).
- Result: `hours` (no unit).

### `MACHDESIGN_BEARING_L10_HOURS_WITH(kind, c10_n, p_n, speed_rev_per_s, [settings])`

Rating life in hours (`kind`: RM_MACHDESIGN_BEARING_*).

- Inputs: `kind` (no unit), `c10_n` (N), `p_n` (N), `speed_rev_per_s` (no unit); optional `settings`.
- Result: `hours` (no unit).

### `MACHDESIGN_BEARING_L10_LIFE(c10_n, p_n, exponent)`

Rating life in 10^6 revolutions.

- Inputs: `c10_n` (N), `p_n` (N), `exponent` (no unit).
- Result: `life_mrev` (million revolutions).

### `MACHDESIGN_BEARING_L10_LIFE_WITH(kind, c10_n, p_n, [settings])`

Rating life in 10^6 revolutions (`kind`: RM_MACHDESIGN_BEARING_*).

- Inputs: `kind` (no unit), `c10_n` (N), `p_n` (N); optional `settings`.
- Result: `life_mrev` (million revolutions).

### `MACHDESIGN_BOLT_STIFFNESS(ad_m2, at_m2, e_pa, l_t_m, l_d_m)`

Stiffness of the bolt in N/m.

- Inputs: `ad_m2` (m^2), `at_m2` (m^2), `e_pa` (Pa), `l_t_m` (m), `l_d_m` (m).
- Result: `kb_n_per_m` (N/m).

### `MACHDESIGN_BOLT_TORQUE(k, d_m, force_n)`

Tightening torque in N m.

- Inputs: `k` (no unit), `d_m` (m), `force_n` (N).
- Result: `torque_n_m` (N m).

### `MACHDESIGN_BOLTED_JOINT(kb_n_per_m, km_n_per_m, fi_n, p_n, at_m2, sp_pa, n_bolts)`

Factors of a preloaded bolted joint.

- Inputs: `kb_n_per_m` (N/m), `km_n_per_m` (N/m), `fi_n` (N), `p_n` (N), `at_m2` (m^2), `sp_pa` (Pa), `n_bolts` (no unit).
- Result: `c` (no unit), `separation_factor` (no unit), `bolt_stress_pa` (Pa), `proof_factor` (no unit), `load_factor` (no unit).

### `MACHDESIGN_CLUTCH_TORQUE_UNIFORM_PRESSURE(faces, mu, force_n, r_i_m, r_o_m)`

Torque of a clutch in N m, uniform pressure.

- Inputs: `faces` (no unit), `mu` (no unit), `force_n` (N), `r_i_m` (m), `r_o_m` (m).
- Result: `torque_n_m` (N m).

### `MACHDESIGN_CLUTCH_TORQUE_UNIFORM_WEAR(faces, mu, force_n, r_i_m, r_o_m)`

Torque of a clutch in N m, uniform wear.

- Inputs: `faces` (no unit), `mu` (no unit), `force_n` (N), `r_i_m` (m), `r_o_m` (m).
- Result: `torque_n_m` (N m).

### `MACHDESIGN_COULOMB_MOHR_SAFETY_FACTOR(s1_pa, s3_pa, sut_pa, suc_pa)`

Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0.

- Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_CRITICAL_CRACK_LENGTH(kic_pa_sqrt_m, sigma_pa, y)`

Critical crack length in m.

- Inputs: `kic_pa_sqrt_m` (m), `sigma_pa` (Pa), `y` (no unit).
- Result: `a_m` (m).

### `MACHDESIGN_CROSSLAND_ALPHA(t_pa, f_pa)`

Coefficient `alpha` of the Crossland criterion from the torsion and bending limits.

- Inputs: `t_pa` (Pa), `f_pa` (Pa).
- Result: `alpha` (no unit).

### `MACHDESIGN_CROSSLAND_CRITERION(sqrt_j2_a_pa, sigma_h_max_pa, alpha, beta_pa)`

Safety factor of the Crossland criterion.

- Inputs: `sqrt_j2_a_pa` (Pa), `sigma_h_max_pa` (Pa), `alpha` (no unit), `beta_pa` (Pa).
- Result: `n` (no unit).

### `MACHDESIGN_CURVED_BEAM_ECCENTRICITY_CIRCLE(r_c_m, radius_m)`

Eccentricity of a circle in m.

- Inputs: `r_c_m` (m), `radius_m` (m).
- Result: `e_m` (m).

### `MACHDESIGN_CURVED_BEAM_ECCENTRICITY_RECTANGLE(r_i_m, h_m)`

Eccentricity of a rectangle in m.

- Inputs: `r_i_m` (m), `h_m` (m).
- Result: `e_m` (m).

### `MACHDESIGN_CURVED_BEAM_STRESS(moment_n_m, force_n, area_m2, r_c_m, e_m, r_i_m, r_o_m)`

Stresses at the inner and outer fibre of a curved beam in Pa.

- Inputs: `moment_n_m` (N m), `force_n` (N), `area_m2` (m^2), `r_c_m` (m), `e_m` (m), `r_i_m` (m), `r_o_m` (m).
- Result: `inner_pa` (Pa), `outer_pa` (Pa).

### `MACHDESIGN_ELASTIC_COEFFICIENT(e1_pa, nu1, e2_pa, nu2)`

Elastic coefficient of a gear pair in sqrt(Pa).

- Inputs: `e1_pa` (Pa), `nu1` (no unit), `e2_pa` (Pa), `nu2` (no unit).
- Result: `ze_sqrt_pa` (Pa^0.5).

### `MACHDESIGN_ELLIPTIC(sa_pa, sm_pa, se_pa, sy_pa)`

Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0.

- Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sy_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_ENDURANCE_LIMIT_ESTIMATE(sut_pa, [settings])`

Estimate of the endurance limit of a test bar.

- Inputs: `sut_pa` (Pa); optional `settings`.
- Result: `se_prime_pa` (Pa).

### `MACHDESIGN_FATIGUE_NOTCH_FACTOR(kt, q)`

Fatigue notch factor.

- Inputs: `kt` (no unit), `q` (no unit).
- Result: `kf` (no unit).

### `MACHDESIGN_GEAR_TOOTH_BENDING_STRESS(wt_n, b_m, m_m, y, k)`

Bending stress of a gear tooth in Pa.

- Inputs: `wt_n` (N), `b_m` (m), `m_m` (m), `y` (no unit), `k` (no unit).
- Result: `sigma_pa` (Pa).

### `MACHDESIGN_GEAR_TOOTH_CONTACT_STRESS(wt_n, b_m, d1_m, d2_m, pressure_angle_rad, ze_sqrt_pa, k)`

Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m`.

- Inputs: `wt_n` (N), `b_m` (m), `d1_m` (m), `d2_m` (m), `pressure_angle_rad` (rad), `ze_sqrt_pa` (Pa^0.5), `k` (no unit).
- Result: `sigma_pa` (Pa).

### `MACHDESIGN_GERBER(sa_pa, sm_pa, se_pa, sut_pa)`

Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0.

- Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sut_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_HELICAL_SPRING_ACTIVE_COILS(end_type, nt)`

Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*).

- Inputs: `end_type` (no unit), `nt` (no unit).
- Result: `na` (no unit).

### `MACHDESIGN_HELICAL_SPRING_DIRECT_SHEAR_FACTOR(c)`

Direct shear factor of a helical spring.

- Inputs: `c` (no unit).
- Result: `ks` (no unit).

### `MACHDESIGN_HELICAL_SPRING_RATE(g_pa, d_m, d_mean_m, na)`

Spring rate in N/m.

- Inputs: `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (no unit).
- Result: `rate_n_per_m` (N/m).

### `MACHDESIGN_HELICAL_SPRING_SOLID_LENGTH(end_type, d_m, nt)`

Solid length in m (`end_type`: RM_MACHDESIGN_END_*).

- Inputs: `end_type` (no unit), `d_m` (m), `nt` (no unit).
- Result: `length_m` (m).

### `MACHDESIGN_HELICAL_SPRING_STRESS(force_n, d_mean_m, d_m)`

Shear stress of a helical spring.

- Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m).
- Result: `tau_pa` (Pa).

### `MACHDESIGN_HELICAL_SPRING_STRESS_K(force_n, d_mean_m, d_m, k)`

Shear stress of a helical spring with the factor `k`.

- Inputs: `force_n` (N), `d_mean_m` (m), `d_m` (m), `k` (no unit).
- Result: `tau_pa` (Pa).

### `MACHDESIGN_HELICAL_SPRING_SURGE_FREQUENCY(hold, g_pa, d_m, d_mean_m, na, rho_kg_per_m3)`

Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*).

- Inputs: `hold` (no unit), `g_pa` (Pa), `d_m` (m), `d_mean_m` (m), `na` (no unit), `rho_kg_per_m3` (kg/m3).
- Result: `frequency_hz` (Hz).

### `MACHDESIGN_INTERFERENCE_FIT_CAPACITY(pressure_pa, mu, r_m, length_m)`

Axial force in N and torque in N m that a press fit holds.

- Inputs: `pressure_pa` (Pa), `mu` (no unit), `r_m` (m), `length_m` (m).
- Result: `axial_force_n` (N), `torque_n_m` (N m).

### `MACHDESIGN_INTERFERENCE_FIT_PRESSURE(delta_m, r_m, r_i_m, r_o_m, e_i_pa, nu_i, e_o_pa, nu_o)`

Pressure of a press fit in Pa.

- Inputs: `delta_m` (m), `r_m` (m), `r_i_m` (m), `r_o_m` (m), `e_i_pa` (Pa), `nu_i` (no unit), `e_o_pa` (Pa), `nu_o` (no unit).
- Result: `pressure_pa` (Pa).

### `MACHDESIGN_INTERFERENCE_FIT_STRESSES(delta_m, r_m, r_i_m, r_o_m, e_i_pa, nu_i, e_o_pa, nu_o)`

Pressure and hoop stresses of a press fit in Pa.

- Inputs: `delta_m` (m), `r_m` (m), `r_i_m` (m), `r_o_m` (m), `e_i_pa` (Pa), `nu_i` (no unit), `e_o_pa` (Pa), `nu_o` (no unit).
- Result: `pressure_pa` (Pa), `hub_contact_hoop_pa` (Pa), `hub_outer_hoop_pa` (Pa), `shaft_contact_hoop_pa` (Pa), `shaft_bore_hoop_pa` (Pa).

### `MACHDESIGN_LANGER_FIRST_CYCLE(sa_pa, sm_pa, sy_pa)`

Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0.

- Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `sy_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_MAX_NORMAL_STRESS_SAFETY_FACTOR(s1_pa, s3_pa, sut_pa, suc_pa)`

Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0.

- Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_MODE_I_STRESS_INTENSITY(sigma_pa, a_m, y)`

Mode I stress intensity in Pa sqrt(m).

- Inputs: `sigma_pa` (Pa), `a_m` (m), `y` (no unit).
- Result: `k_pa_sqrt_m` (m).

### `MACHDESIGN_MODIFIED_GOODMAN(sa_pa, sm_pa, se_pa, sut_pa)`

Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0.

- Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sut_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_MODIFIED_MOHR_SAFETY_FACTOR(s1_pa, s3_pa, sut_pa, suc_pa)`

Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0.

- Inputs: `s1_pa` (Pa), `s3_pa` (Pa), `sut_pa` (Pa), `suc_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_MOHR_CIRCLE_2D(sigma_x_pa, sigma_y_pa, tau_xy_pa)`

Mohr circle of a plane stress state.

- Inputs: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_xy_pa` (Pa).
- Result: `centre_pa` (Pa), `radius_pa` (Pa), `sigma_1_pa` (Pa), `sigma_2_pa` (Pa), `tau_max_pa` (Pa), `theta_p_rad` (rad).

### `MACHDESIGN_NEUTRAL_RADIUS_CIRCLE(r_c_m, radius_m)`

Neutral radius of a circle in m.

- Inputs: `r_c_m` (m), `radius_m` (m).
- Result: `r_n_m` (N m).

### `MACHDESIGN_NEUTRAL_RADIUS_RECTANGLE(r_i_m, h_m)`

Neutral radius of a rectangle in m.

- Inputs: `r_i_m` (m), `h_m` (m).
- Result: `r_n_m` (N m).

### `MACHDESIGN_NEUTRAL_RADIUS_T_SECTION(r_i_m, flange_width_m, flange_thickness_m, web_thickness_m, web_height_m)`

Neutral radius of a T section in m.

- Inputs: `r_i_m` (m), `flange_width_m` (m), `flange_thickness_m` (m), `web_thickness_m` (m), `web_height_m` (m).
- Result: `r_n_m` (N m).

### `MACHDESIGN_NEUTRAL_RADIUS_TRAPEZOID(r_i_m, h_m, b_i_m, b_o_m)`

Neutral radius of a trapezoid in m.

- Inputs: `r_i_m` (m), `h_m` (m), `b_i_m` (m), `b_o_m` (m).
- Result: `r_n_m` (N m).

### `MACHDESIGN_NOTCH_SENSITIVITY_NEUBER(r_m, rho_m)`

Notch sensitivity of Neuber.

- Inputs: `r_m` (m), `rho_m` (m).
- Result: `q` (no unit).

### `MACHDESIGN_NOTCH_SENSITIVITY_PETERSON(r_m, a_m)`

Notch sensitivity of Peterson.

- Inputs: `r_m` (m), `a_m` (m).
- Result: `q` (no unit).

### `MACHDESIGN_OCTAHEDRAL_SHEAR_STRESS(s1_pa, s2_pa, s3_pa)`

Octahedral shear stress.

- Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa).
- Result: `tau_pa` (Pa).

### `MACHDESIGN_PARIS_C_TO_SI(c, m)`

Paris coefficient in SI units from mm per cycle and MPa sqrt(m).

- Inputs: `c` (no unit), `m` (no unit).
- Result: `c_si` (no unit).

### `MACHDESIGN_PARIS_CYCLES(a0_m, af_m, delta_sigma_pa, y, c, m)`

Cycles of crack growth from `a0_m` to `af_m` with a constant `y`.

- Inputs: `a0_m` (m), `af_m` (m), `delta_sigma_pa` (Pa), `y` (no unit), `c` (no unit), `m` (no unit).
- Result: `cycles` (no unit).

### `MACHDESIGN_POWER_SCREW_EFFICIENCY(force_n, lead_m, torque_n_m)`

Efficiency of a power screw.

- Inputs: `force_n` (N), `lead_m` (m), `torque_n_m` (N m).
- Result: `efficiency` (no unit).

### `MACHDESIGN_POWER_SCREW_LOWER_TORQUE(force_n, d_m, lead_m, mu, alpha_rad, collar_mu, collar_d_m)`

Torque to lower the load in N m.

- Inputs: `force_n` (N), `d_m` (m), `lead_m` (m), `mu` (no unit), `alpha_rad` (rad), `collar_mu` (no unit), `collar_d_m` (m).
- Result: `torque_n_m` (N m).

### `MACHDESIGN_POWER_SCREW_RAISE_TORQUE(force_n, d_m, lead_m, mu, alpha_rad, collar_mu, collar_d_m)`

Torque to raise the load in N m.

- Inputs: `force_n` (N), `d_m` (m), `lead_m` (m), `mu` (no unit), `alpha_rad` (rad), `collar_mu` (no unit), `collar_d_m` (m).
- Result: `torque_n_m` (N m).

### `MACHDESIGN_POWER_SCREW_SELF_LOCKING(d_m, lead_m, mu, alpha_rad)`

`out_is_self_locking` is 1 when the screw is self locking.

- Inputs: `d_m` (m), `lead_m` (m), `mu` (no unit), `alpha_rad` (rad).
- Result: `is_self_locking` (no unit).

### `MACHDESIGN_PRINCIPAL_STRESSES_3D(sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa)`

Principal stresses, largest first.

- Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa).
- Result: `sigma_1_pa` (Pa), `sigma_2_pa` (Pa), `sigma_3_pa` (Pa).

### `MACHDESIGN_SHAFT_DIAMETER_DE_ELLIPTIC(ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sy_pa, kf, kfs, n)`

Diameter of a solid round shaft in m, distortion energy and elliptic line.

- Inputs: `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sy_pa` (Pa), `kf` (no unit), `kfs` (no unit), `n` (no unit).
- Result: `diameter_m` (m).

### `MACHDESIGN_SHAFT_DIAMETER_DE_GOODMAN(ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sut_pa, kf, kfs, n)`

Diameter of a solid round shaft in m, distortion energy and Goodman line.

- Inputs: `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sut_pa` (Pa), `kf` (no unit), `kfs` (no unit), `n` (no unit).
- Result: `diameter_m` (m).

### `MACHDESIGN_SHAFT_SAFETY_FACTOR_DE_ELLIPTIC(d_m, ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sy_pa, kf, kfs)`

Safety factor of a given shaft diameter, elliptic line.

- Inputs: `d_m` (m), `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sy_pa` (Pa), `kf` (no unit), `kfs` (no unit).
- Result: `safety_factor` (no unit).

### `MACHDESIGN_SHAFT_SAFETY_FACTOR_DE_GOODMAN(d_m, ma_n_m, mm_n_m, ta_n_m, tm_n_m, se_pa, sut_pa, kf, kfs)`

Safety factor of a given shaft diameter, Goodman line.

- Inputs: `d_m` (m), `ma_n_m` (N m), `mm_n_m` (N m), `ta_n_m` (N m), `tm_n_m` (N m), `se_pa` (Pa), `sut_pa` (Pa), `kf` (no unit), `kfs` (no unit).
- Result: `safety_factor` (no unit).

### `MACHDESIGN_SINES_BETA(f_pa)`

Coefficient `beta` of the Sines criterion from the bending limit.

- Inputs: `f_pa` (Pa).
- Result: `beta_pa` (Pa).

### `MACHDESIGN_SINES_CRITERION(tau_oct_a_pa, sigma_h_mean_pa, alpha, beta_pa)`

Safety factor of the Sines criterion.

- Inputs: `tau_oct_a_pa` (Pa), `sigma_h_mean_pa` (Pa), `alpha` (no unit), `beta_pa` (Pa).
- Result: `n` (no unit).

### `MACHDESIGN_SODERBERG(sa_pa, sm_pa, se_pa, sy_pa)`

Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0.

- Inputs: `sa_pa` (Pa), `sm_pa` (Pa), `se_pa` (Pa), `sy_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_STRESS_INVARIANTS_3D(sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa)`

The three invariants of a stress tensor.

- Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa).
- Result: `i1_pa` (Pa), `i2_pa2` (Pa^2), `i3_pa3` (Pa^3).

### `MACHDESIGN_STRESS_TRANSFORM_2D(sigma_x_pa, sigma_y_pa, tau_xy_pa, theta_rad)`

Stresses on axes turned by `theta_rad`.

- Inputs: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_xy_pa` (Pa), `theta_rad` (rad).
- Result: `sigma_x_pa` (Pa), `sigma_y_pa` (Pa), `tau_pa` (Pa).

### `MACHDESIGN_SURFACE_FACTOR(sut_pa, a, b)`

Surface factor with the coefficients `a` and `b`.

- Inputs: `sut_pa` (Pa), `a` (no unit), `b` (no unit).
- Result: `ka` (no unit).

### `MACHDESIGN_TRESCA_SAFETY_FACTOR(s1_pa, s2_pa, s3_pa, sy_pa)`

Tresca safety factor; `out_no_load` is 1 when the stress is 0.

- Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa), `sy_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_TRESCA_STRESS(s1_pa, s2_pa, s3_pa)`

Tresca stress.

- Inputs: `s1_pa` (Pa), `s2_pa` (Pa), `s3_pa` (Pa).
- Result: `sigma_pa` (Pa).

### `MACHDESIGN_VON_MISES_SAFETY_FACTOR(sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa, sy_pa)`

Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity).

- Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa), `sy_pa` (Pa).
- Result: `safety_factor` (no unit), `no_load` (no unit).

### `MACHDESIGN_VON_MISES_STRESS(sigma_xx_pa, sigma_yy_pa, sigma_zz_pa, sigma_xy_pa, sigma_yz_pa, sigma_zx_pa)`

Von Mises stress.

- Inputs: `sigma_xx_pa` (Pa), `sigma_yy_pa` (Pa), `sigma_zz_pa` (Pa), `sigma_xy_pa` (Pa), `sigma_yz_pa` (Pa), `sigma_zx_pa` (Pa).
- Result: `sigma_pa` (Pa).

## Functions with an uncertainty

Each name below has the arguments `values`, `std_devs` and `[correlation]`. The values are in the order shown.

- `MACHDESIGN_BASQUIN_CYCLES_U`: sa_reversed, sut, se, f
- `MACHDESIGN_BASQUIN_STRENGTH_U`: cycles, sut, se, f
- `MACHDESIGN_BEARING_EQUIVALENT_RADIAL_LOAD_U`: fr, fa, x, y, v
- `MACHDESIGN_BEARING_L10_HOURS_U`: c10, p, exponent, speed
- `MACHDESIGN_BEARING_L10_LIFE_U`: c10, p, exponent
- `MACHDESIGN_BOLT_STIFFNESS_U`: ad, at, e, l_t, l_d
- `MACHDESIGN_BOLT_TORQUE_U`: k, d, force
- `MACHDESIGN_CLUTCH_TORQUE_UNIFORM_PRESSURE_U`: faces, mu, force, r_i, r_o
- `MACHDESIGN_CLUTCH_TORQUE_UNIFORM_WEAR_U`: faces, mu, force, r_i, r_o
- `MACHDESIGN_COULOMB_MOHR_SAFETY_FACTOR_U`: s1, s3, sut, suc
- `MACHDESIGN_CRITICAL_CRACK_LENGTH_U`: kic, sigma, y
- `MACHDESIGN_CROSSLAND_ALPHA_U`: t, f
- `MACHDESIGN_CROSSLAND_CRITERION_U`: sqrt_j2_a, sigma_h_max, alpha, beta
- `MACHDESIGN_CURVED_BEAM_ECCENTRICITY_CIRCLE_U`: r_c, radius
- `MACHDESIGN_CURVED_BEAM_ECCENTRICITY_RECTANGLE_U`: r_i, h
- `MACHDESIGN_ELASTIC_COEFFICIENT_U`: e1, nu1, e2, nu2
- `MACHDESIGN_ELLIPTIC_U`: sa, sm, se, sy
- `MACHDESIGN_FATIGUE_NOTCH_FACTOR_U`: kt, q
- `MACHDESIGN_GEAR_TOOTH_BENDING_STRESS_U`: wt, b, m, y, k
- `MACHDESIGN_GEAR_TOOTH_CONTACT_STRESS_U`: wt, b, d1, d2, pressure_angle, ze, k
- `MACHDESIGN_GERBER_U`: sa, sm, se, sut
- `MACHDESIGN_HELICAL_SPRING_DIRECT_SHEAR_FACTOR_U`: c
- `MACHDESIGN_HELICAL_SPRING_RATE_U`: g, d, d_mean, na
- `MACHDESIGN_HELICAL_SPRING_STRESS_U`: force, d_mean, d
- `MACHDESIGN_HELICAL_SPRING_STRESS_K_U`: force, d_mean, d, k
- `MACHDESIGN_INTERFERENCE_FIT_PRESSURE_U`: delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o
- `MACHDESIGN_LANGER_FIRST_CYCLE_U`: sa, sm, sy
- `MACHDESIGN_MAX_NORMAL_STRESS_SAFETY_FACTOR_U`: s1, s3, sut, suc
- `MACHDESIGN_MODE_I_STRESS_INTENSITY_U`: sigma, a, y
- `MACHDESIGN_MODIFIED_GOODMAN_U`: sa, sm, se, sut
- `MACHDESIGN_MODIFIED_MOHR_SAFETY_FACTOR_U`: s1, s3, sut, suc
- `MACHDESIGN_NEUTRAL_RADIUS_CIRCLE_U`: r_c, radius
- `MACHDESIGN_NEUTRAL_RADIUS_RECTANGLE_U`: r_i, h
- `MACHDESIGN_NEUTRAL_RADIUS_T_SECTION_U`: r_i, flange_width, flange_thickness, web_thickness, web_height
- `MACHDESIGN_NEUTRAL_RADIUS_TRAPEZOID_U`: r_i, h, b_i, b_o
- `MACHDESIGN_NOTCH_SENSITIVITY_NEUBER_U`: r, rho
- `MACHDESIGN_NOTCH_SENSITIVITY_PETERSON_U`: r, a
- `MACHDESIGN_OCTAHEDRAL_SHEAR_STRESS_U`: s1, s2, s3
- `MACHDESIGN_PARIS_C_TO_SI_U`: c, m
- `MACHDESIGN_PARIS_CYCLES_U`: a0, af, delta_sigma, y, c, m
- `MACHDESIGN_POWER_SCREW_EFFICIENCY_U`: force, lead, torque
- `MACHDESIGN_POWER_SCREW_LOWER_TORQUE_U`: force, d, lead, mu, alpha, collar_mu, collar_d
- `MACHDESIGN_POWER_SCREW_RAISE_TORQUE_U`: force, d, lead, mu, alpha, collar_mu, collar_d
- `MACHDESIGN_SHAFT_DIAMETER_DE_ELLIPTIC_U`: ma, mm, ta, tm, se, sy, kf, kfs, n
- `MACHDESIGN_SHAFT_DIAMETER_DE_GOODMAN_U`: ma, mm, ta, tm, se, sut, kf, kfs, n
- `MACHDESIGN_SHAFT_SAFETY_FACTOR_DE_ELLIPTIC_U`: d, ma, mm, ta, tm, se, sy, kf, kfs
- `MACHDESIGN_SHAFT_SAFETY_FACTOR_DE_GOODMAN_U`: d, ma, mm, ta, tm, se, sut, kf, kfs
- `MACHDESIGN_SINES_BETA_U`: f
- `MACHDESIGN_SINES_CRITERION_U`: tau_oct_a, sigma_h_mean, alpha, beta
- `MACHDESIGN_SODERBERG_U`: sa, sm, se, sy
- `MACHDESIGN_SURFACE_FACTOR_U`: sut, a, b
- `MACHDESIGN_TRESCA_SAFETY_FACTOR_U`: s1, s2, s3, sy
- `MACHDESIGN_TRESCA_STRESS_U`: s1, s2, s3
- `MACHDESIGN_VON_MISES_SAFETY_FACTOR_U`: sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx, sy
- `MACHDESIGN_VON_MISES_STRESS_U`: sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx

## Not in this add-in

These calls of the C library need a list, a text key or a function as input. They are not worksheet functions.

- `bolt_torque_batch`
- `clamped_member_stiffness`
- `clamped_member_stiffness_with`
- `endurance_limit_estimate_batch`
- `fillet_weld_group_stress`
- `gear_tooth_bending_stress_batch`
- `helical_spring_rate_batch`
- `helical_spring_stress_batch`
- `hertz_cylinder_contact`
- `hertz_sphere_contact`
- `marin_endurance_limit`
- `octahedral_shear_stress_batch`
- `palmgren_miner_damage`
- `paris_cycles_with_geometry`
- `size_factor`
- `tresca_stress_batch`

## Release notes

- 0.1.0: first version. Worksheet functions for each plain call of the C library that takes numbers, the `_U`
  forms with standard deviations and correlation, and the settings functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
