<!-- user-page -->
# RICEMATH machdesign for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Machine design formulas as Excel functions: failure criteria, fatigue, contact, bolts, springs, drives,
fracture and joints. Each function takes plain numbers and gives plain numbers. A function with the ending `_U`
takes a standard deviation for each input and gives an uncertain result. The mathematics is the Rust library
`ricemath-machdesign`, built to WebAssembly; the results have the same bits as the other languages.
Units are SI (Pa, m, N, rad, K).

## Install

You need Node.js 18 or newer, `tsc` (TypeScript 5) and the file `machdesign.wasm`.
Work in the source folder of the library.

1. Build the WebAssembly file: `sh wasm/build.sh`. The last line it prints is the path of the file.
2. Build the package: `tsc -p excel`. The result is the folder `excel/dist`.
3. Serve `excel/dist`, the file `excel/generated/functions.json` and `machdesign.wasm` from one address
   (for example `https://localhost:3000`).
4. In Excel, add the add-in with the file `excel/generated/manifest.xml`.
5. In the script of the page, call `start(fetch("machdesign.wasm"))` from `excel/dist/office.js`.

The functions are in the namespace `RICEMATH.MACHDESIGN`. Type `=RICEMATH.MACHDESIGN.` in a cell to see them.

## Example

The torque of a bolt is `T = K d F`. In the cells of a sheet:

```excel
=RICEMATH.MACHDESIGN.BOLT_TORQUE(0.2, 0.01, 10000)
-> 20
=RICEMATH.MACHDESIGN.BOLT_TORQUE_U(0.2, 0.01, 10000, 0, 0, 100)
-> 20, 0.19999999999999998, ""
=RICEMATH.MACHDESIGN.VON_MISES_STRESS(80e6, -20e6, 30e6, 25e6, -10e6, 15e6)
-> 101734949.74687903
```

The first result is a number of N m. The second is one row with three cells: value, std_dev and note.
The note is empty when the result has no warning.

## Ranges

Give a range in place of a number and the function gives an array of the same shape. A range for a list
input (for example the layers of a joint) is the data of the list.

## Errors

A bad input gives `#VALUE!` when the input is of the wrong kind (for example text in place of a number),
and `#NUM!` when the number is not allowed (for example a negative diameter or a value that is not finite).
The message has the name of the argument: `#NUM! OutOfRange (d_m)`.

## Uncertain numbers

`NAME_U(values..., standard deviations..., correlation)`: give the inputs, then one standard deviation for each
input (0 for an exact input), then an optional square matrix of correlations. The result is value, std_dev
and note. The note names a warning such as `NearLimit` or `OutsideCalibration`, or it is empty.
A negative standard deviation or a matrix that is not a correlation matrix gives `#NUM!`.
A matrix of the wrong size gives `#VALUE!`.

## Settings

A function that uses a constant of a paper takes a last optional argument `settings`: the config text.
Excel has no file and no environment, so you give text:

- `SETTINGS_DEFAULT()` gives the default settings as config text.
- `SETTINGS_FROM_YAML(text)`: the text of a `.yml` file with the section `machdesign`; gives config text.
- `SETTINGS_FROM_ENV(text)`: lines `NAME=value`, also the names `RICEMATH_MACHDESIGN_*`; gives config text.
- `SETTINGS_SET_DEFAULT(text)`: use this config text when a call has no `settings`; an empty text gives back the
  defaults. The result is the fingerprint of the settings.
- `SETTINGS_YAML(settings)`: the settings written as config text.
- `SETTINGS_GET(key, settings)`: the value and the standard deviation of a key.
- `SETTINGS_DESCRIBE(settings)`: a table with key, value, std_dev, unit, source and origin.

In TypeScript, `settingsFromEnv(process.env)` reads the variables `RICEMATH_MACHDESIGN_*` of an environment object.
The settings are checked by the same parser as the C library: a bad line gives `#VALUE!` with its reason.


### Setting metadata and TypeScript methods

`SETTINGS_INFO_COUNT()` counts the C setting records. `SETTINGS_INFO(index)` returns one row: key, unit, citation, locator, exact, text. The index starts at zero. These records describe top-level fields; `SETTINGS_DESCRIBE` expands their coefficients.

The exported TypeScript `Settings` class provides `set(key, value, stdDev)`, `setFraction(key, numerator, denominator)`, `setNamed(key, setKey)`, `fingerprint()` and `validate()`. Setters change that object and return it. Call `yaml()` to pass its config text to a worksheet function. The fingerprint is a bigint; validation throws on invalid settings. These methods do not change the worksheet default.

`SETTINGS_FROM_YAML(text)` applies YAML to the library defaults. It does not patch an existing settings object. A worksheet cannot provide the C function pointer required by `paris_cycles_with_geometry`.

## Functions

Each function name starts with `RICEMATH.MACHDESIGN.`. A name with the ending `_U` is the form with
standard deviations. Units are SI; the unit of an input is the last word of its name in the list.

### STRESS_TRANSFORM_2D

Stresses on axes turned by `theta_rad`.

Notes: `stress_transform_2d`, `mohr_circle_2d`: plane stress. Result types `Transform2D` and `MohrCircle2D`.

- Inputs: sigma_x [pa], sigma_y [pa], tau_xy [pa], theta [rad]
- Result: sigmaX [pa], sigmaY [pa], tau [pa]; one row

### MOHR_CIRCLE_2D

Mohr circle of a plane stress state.

- Inputs: sigma_x [pa], sigma_y [pa], tau_xy [pa]
- Result: centre [pa], radius [pa], sigma1 [pa], sigma2 [pa], tauMax [pa], thetaP [rad]; one row

### STRESS_INVARIANTS_3D

The three invariants of a stress tensor.

Notes: `stress_invariants_3d`, `principal_stresses_3d`: from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.

- Inputs: sigma_xx [pa], sigma_yy [pa], sigma_zz [pa], sigma_xy [pa], sigma_yz [pa], sigma_zx [pa]
- Result: i1 [pa], i2 [pa2], i3 [pa3]; one row

### PRINCIPAL_STRESSES_3D

Principal stresses, largest first.

- Inputs: sigma_xx [pa], sigma_yy [pa], sigma_zz [pa], sigma_xy [pa], sigma_yz [pa], sigma_zx [pa]
- Result: sigma1 [pa], sigma2 [pa], sigma3 [pa]; one row

### OCTAHEDRAL_SHEAR_STRESS

Octahedral shear stress.

Notes: `octahedral_shear_stress`, `von_mises_stress`, `tresca_stress` (the three stresses in any order).

- Inputs: s1 [pa], s2 [pa], s3 [pa]
- Result: tau [pa]; a range gives an array
- `OCTAHEDRAL_SHEAR_STRESS_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### VON_MISES_STRESS

Von Mises stress.

- Inputs: sigma_xx [pa], sigma_yy [pa], sigma_zz [pa], sigma_xy [pa], sigma_yz [pa], sigma_zx [pa]
- Result: sigma [pa]; a range gives an array
- `VON_MISES_STRESS_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### TRESCA_STRESS

Tresca stress.

- Inputs: s1 [pa], s2 [pa], s3 [pa]
- Result: sigma [pa]; a range gives an array
- `TRESCA_STRESS_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### VON_MISES_SAFETY_FACTOR

Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity).

Notes: `von_mises_safety_factor`, `tresca_safety_factor`, `max_normal_stress_safety_factor`, `coulomb_mohr_safety_factor`,

- Inputs: sigma_xx [pa], sigma_yy [pa], sigma_zz [pa], sigma_xy [pa], sigma_yz [pa], sigma_zx [pa], sy [pa]
- Result: safetyFactor, noLoad; one row
- `VON_MISES_SAFETY_FACTOR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### TRESCA_SAFETY_FACTOR

Tresca safety factor; `out_no_load` is 1 when the stress is 0.

- Inputs: s1 [pa], s2 [pa], s3 [pa], sy [pa]
- Result: safetyFactor, noLoad; one row
- `TRESCA_SAFETY_FACTOR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### MAX_NORMAL_STRESS_SAFETY_FACTOR

Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0.

- Inputs: s1 [pa], s3 [pa], sut [pa], suc [pa]
- Result: safetyFactor, noLoad; one row
- `MAX_NORMAL_STRESS_SAFETY_FACTOR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### COULOMB_MOHR_SAFETY_FACTOR

Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0.

- Inputs: s1 [pa], s3 [pa], sut [pa], suc [pa]
- Result: safetyFactor, noLoad; one row
- `COULOMB_MOHR_SAFETY_FACTOR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### MODIFIED_MOHR_SAFETY_FACTOR

Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0.

- Inputs: s1 [pa], s3 [pa], sut [pa], suc [pa]
- Result: safetyFactor, noLoad; one row
- `MODIFIED_MOHR_SAFETY_FACTOR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### ENDURANCE_LIMIT_ESTIMATE

Estimate of the endurance limit of a test bar.

Notes: `endurance_limit_estimate(sut)`: `Se'` = 0.5 Sut up to 1400 MPa, else 700 MPa (set `nasa_rp1123_endurance`).

- Inputs: sut [pa], settings?
- Result: sePrime [pa]; a range gives an array

### SIZE_FACTOR

Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET.

Notes: `size_factor(&set, diameter)`: `kb` for 0 to 250 mm (set `nasa_rp1123`).

- Inputs: set_key, diameter [m]
- Result: kb; a range gives an array

### SURFACE_FACTOR

Surface factor with the coefficients `a` and `b`.

Notes: `surface_factor(sut, a, b)`: `a (Sut in MPa)^b`, at most 1. `a` and `b` have no default.

- Inputs: sut [pa], a, b
- Result: ka; a range gives an array
- `SURFACE_FACTOR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### MARIN_ENDURANCE_LIMIT

Endurance limit with the Marin factors; a null factor is not used. `out_used` has 6 entries.

Notes: `marin_endurance_limit(se_prime, &MarinFactors)`: the product of the factors that are `Some`; the result lists them in `used` (names in `MARIN_NAMES`). Each factor is above 0 and at most 1.5.

- Inputs: se_prime [pa], surface?, size?, load?, temperature?, reliability?, miscellaneous?
- Result: se [pa], used; one row

### BASQUIN_STRENGTH

Fatigue strength at `cycles`.

Notes: `basquin_strength(cycles, sut, se, f)` and `basquin_cycles(sa_reversed, sut, se, f)`: the line `S = a N^b` for 10^3 to 10^6 cycles; `f` (0.5 to 1) has no default. A stress below `se` gives `Life::NoFailureExpected` (the `_u` form gives `Unavailable`).

- Inputs: cycles, sut [pa], se [pa], f
- Result: strength [pa]; a range gives an array
- `BASQUIN_STRENGTH_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### BASQUIN_CYCLES

Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity).

- Inputs: sa_reversed [pa], sut [pa], se [pa], f
- Result: cycles, noFailure; one row
- `BASQUIN_CYCLES_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### MODIFIED_GOODMAN

Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0.

Notes: `modified_goodman`, `soderberg`, `gerber`, `elliptic` (`sa, sm, se, sut or sy`) and `langer_first_cycle(sa, sm, sy)`. A mean stress below 0 gets no credit (`sm` is taken as 0); Langer uses `|sm|`. No stress gives `SafetyFactor::NoLoad`.

- Inputs: sa [pa], sm [pa], se [pa], sut [pa]
- Result: safetyFactor, noLoad; one row
- `MODIFIED_GOODMAN_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### SODERBERG

Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0.

- Inputs: sa [pa], sm [pa], se [pa], sy [pa]
- Result: safetyFactor, noLoad; one row
- `SODERBERG_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### GERBER

Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0.

- Inputs: sa [pa], sm [pa], se [pa], sut [pa]
- Result: safetyFactor, noLoad; one row
- `GERBER_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### ELLIPTIC

Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0.

- Inputs: sa [pa], sm [pa], se [pa], sy [pa]
- Result: safetyFactor, noLoad; one row
- `ELLIPTIC_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### LANGER_FIRST_CYCLE

Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0.

- Inputs: sa [pa], sm [pa], sy [pa]
- Result: safetyFactor, noLoad; one row
- `LANGER_FIRST_CYCLE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### PALMGREN_MINER_DAMAGE

Palmgren-Miner damage sum of the cycles `applied` and `to_failure`.

Notes: `palmgren_miner_damage(applied, to_failure)` (and `_u`): `sum n_i/N_i`; the limit on the damage is the choice of the caller.

- Inputs: applied, to_failure
- Result: damage; a range gives an array

### HERTZ_SPHERE_CONTACT

Hertz contact of two spheres; a null diameter is a flat plane.

Notes: `hertz_sphere_contact(force, e1, nu1, d1, e2, nu2, d2)`: `a`, `p_max` and `approach`. A diameter is `Some(d)`, `None` (flat) or negative (socket).

- Inputs: force [n], e1 [pa], nu1, d1 [m]?, e2 [pa], nu2, d2 [m]?
- Result: a [m], pMax [pa], approach [m]; one row

### HERTZ_CYLINDER_CONTACT

Hertz contact of two parallel cylinders; a null diameter is a flat plane.

Notes: `hertz_cylinder_contact(force, e1, nu1, d1, e2, nu2, d2, length)`: `b` and `p_max`.

- Inputs: force [n], e1 [pa], nu1, d1 [m]?, e2 [pa], nu2, d2 [m]?, length [m]
- Result: b [m], pMax [pa]; one row

### BOLT_STIFFNESS

Stiffness of the bolt in N/m.

Notes: `bolt_stiffness(ad, at, e, l_t, l_d)`: `Ad At E / (Ad l_t + At l_d)`.

- Inputs: ad [m2], at [m2], e [pa], l_t [m], l_d [m]
- Result: kb [n_per_m]; a range gives an array
- `BOLT_STIFFNESS_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### CLAMPED_MEMBER_STIFFNESS

Stiffness of the clamped members in N/m. Layers: 1 to 8, as thickness and modulus arrays.

Notes: `clamped_member_stiffness(d, d_w, &[(t, e)])` and `_with(&settings, ...)`: cones that start at both ends and meet in the middle; set `cone_half_angle`. 1 to 8 layers.

- Inputs: d [m], d_w [m], layers, settings?
- Result: km [n_per_m]; a range gives an array

### BOLTED_JOINT

Factors of a preloaded bolted joint.

Notes: `bolted_joint(kb, km, fi, p, at, sp, n_bolts)`: joint constant, separation factor, bolt stress, proof factor and load factor. `p` is the total outside load; each bolt takes `p / n_bolts`.

- Inputs: kb [n_per_m], km [n_per_m], fi [n], p [n], at [m2], sp [pa], n_bolts
- Result: c, separationFactor, boltStress [pa], proofFactor, loadFactor; one row

### BOLT_TORQUE

Tightening torque in N m.

Notes: `bolt_torque(k, d, force)`: `T = K d F`; `k` has no default.

- Inputs: k, d [m], force [n]
- Result: torque [n_m]; a range gives an array
- `BOLT_TORQUE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### HELICAL_SPRING_DIRECT_SHEAR_FACTOR

Direct shear factor of a helical spring.

Notes: `helical_spring_direct_shear_factor(c)`, `helical_spring_stress(force, d_mean, d)` (direct shear) and `helical_spring_stress_k(force, d_mean, d, k)` (a factor of the caller; the fitted curvature factors are a gap, see the expansion note).

- Inputs: c
- Result: ks; a range gives an array
- `HELICAL_SPRING_DIRECT_SHEAR_FACTOR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### HELICAL_SPRING_STRESS

Shear stress of a helical spring.

- Inputs: force [n], d_mean [m], d [m]
- Result: tau [pa]; a range gives an array
- `HELICAL_SPRING_STRESS_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### HELICAL_SPRING_STRESS_K

Shear stress of a helical spring with the factor `k`.

- Inputs: force [n], d_mean [m], d [m], k
- Result: tau [pa]; a range gives an array
- `HELICAL_SPRING_STRESS_K_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### HELICAL_SPRING_RATE

Spring rate in N/m.

Notes: `helical_spring_rate(g, d, d_mean, na)`; `helical_spring_active_coils(end, nt)` and `helical_spring_solid_length(end, d, nt)` for `EndType`; `helical_spring_surge_frequency(hold, g, d, d_mean, na, rho)` for `EndHold`.

- Inputs: g [pa], d [m], d_mean [m], na
- Result: rate [n_per_m]; a range gives an array
- `HELICAL_SPRING_RATE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### HELICAL_SPRING_ACTIVE_COILS

Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*).

- Inputs: end_type, nt
- Result: na; a range gives an array

### HELICAL_SPRING_SOLID_LENGTH

Solid length in m (`end_type`: RM_MACHDESIGN_END_*).

- Inputs: end_type, d [m], nt
- Result: length [m]; a range gives an array

### HELICAL_SPRING_SURGE_FREQUENCY

Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*).

- Inputs: hold, g [pa], d [m], d_mean [m], na, rho [kg_per_m3]
- Result: frequency [hz]; a range gives an array

### SHAFT_DIAMETER_DE_GOODMAN

Diameter of a solid round shaft in m, distortion energy and Goodman line.

Notes: `shaft_diameter_de_goodman(ma, mm, ta, tm, se, sut, kf, kfs, n)` and `shaft_diameter_de_elliptic(ma, mm, ta, tm, se, sy, kf, kfs, n)`: the diameter in m (distortion energy; Goodman line or elliptic line).

- Inputs: ma [n_m], mm [n_m], ta [n_m], tm [n_m], se [pa], sut [pa], kf, kfs, n
- Result: diameter [m]; a range gives an array
- `SHAFT_DIAMETER_DE_GOODMAN_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### SHAFT_DIAMETER_DE_ELLIPTIC

Diameter of a solid round shaft in m, distortion energy and elliptic line.

- Inputs: ma [n_m], mm [n_m], ta [n_m], tm [n_m], se [pa], sy [pa], kf, kfs, n
- Result: diameter [m]; a range gives an array
- `SHAFT_DIAMETER_DE_ELLIPTIC_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### SHAFT_SAFETY_FACTOR_DE_GOODMAN

Safety factor of a given shaft diameter, Goodman line.

Notes: `shaft_safety_factor_de_goodman(d, ...)` and `shaft_safety_factor_de_elliptic(d, ...)`: the safety factor of a given diameter.

- Inputs: d [m], ma [n_m], mm [n_m], ta [n_m], tm [n_m], se [pa], sut [pa], kf, kfs
- Result: safetyFactor; a range gives an array
- `SHAFT_SAFETY_FACTOR_DE_GOODMAN_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### SHAFT_SAFETY_FACTOR_DE_ELLIPTIC

Safety factor of a given shaft diameter, elliptic line.

- Inputs: d [m], ma [n_m], mm [n_m], ta [n_m], tm [n_m], se [pa], sy [pa], kf, kfs
- Result: safetyFactor; a range gives an array
- `SHAFT_SAFETY_FACTOR_DE_ELLIPTIC_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### GEAR_TOOTH_BENDING_STRESS

Bending stress of a gear tooth in Pa.

Notes: `gear_tooth_bending_stress(wt, b, m, y, k)`: `k Wt/(b m Y)`; `y` and `k` are arguments.

- Inputs: wt [n], b [m], m [m], y, k
- Result: sigma [pa]; a range gives an array
- `GEAR_TOOTH_BENDING_STRESS_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### GEAR_TOOTH_CONTACT_STRESS

Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m`.

Notes: `gear_tooth_contact_stress(wt, b, d1, d2, pressure_angle, ze, k)` and `elastic_coefficient(e1, nu1, e2, nu2)`; an internal gear has a negative `d2`.

- Inputs: wt [n], b [m], d1 [m], d2 [m], pressure_angle [rad], ze [sqrt_pa], k
- Result: sigma [pa]; a range gives an array
- `GEAR_TOOTH_CONTACT_STRESS_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### ELASTIC_COEFFICIENT

Elastic coefficient of a gear pair in sqrt(Pa).

- Inputs: e1 [pa], nu1, e2 [pa], nu2
- Result: ze [sqrt_pa]; a range gives an array
- `ELASTIC_COEFFICIENT_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### BEARING_EQUIVALENT_RADIAL_LOAD

Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n`.

Notes: `bearing_equivalent_radial_load(fr, fa, x, y, v)`: `X V Fr + Y Fa`, not below `V Fr`; the result has the flag `floored`.

- Inputs: fr [n], fa [n], x, y, v
- Result: load [n], isFloored; one row
- `BEARING_EQUIVALENT_RADIAL_LOAD_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### BEARING_L10_LIFE

Rating life in 10^6 revolutions.

Notes: `bearing_l10_life(c10, p, exponent)` (10^6 revolutions), `bearing_l10_hours(c10, p, exponent, speed)`, and the `_with(&settings, BearingKind, ...)` forms that read `bearing_exponent_ball` (3) and `bearing_exponent_roller` (10/3).

- Inputs: c10 [n], p [n], exponent, settings?
- Result: life [mrev]; a range gives an array
- `BEARING_L10_LIFE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### BEARING_L10_HOURS

Rating life in hours.

- Inputs: c10 [n], p [n], exponent, speed_rev_per_s, settings?
- Result: hours; a range gives an array
- `BEARING_L10_HOURS_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### FATIGUE_NOTCH_FACTOR

Fatigue notch factor.

Notes: `fatigue_notch_factor(kt, q)`: `1 + q (Kt - 1)`. `notch_sensitivity_peterson(r, a)` and `notch_sensitivity_neuber(r, rho)`: `a` and `rho` are lengths of the material that the caller gives; the module stores no fit of them.

- Inputs: kt, q
- Result: kf; a range gives an array
- `FATIGUE_NOTCH_FACTOR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### NOTCH_SENSITIVITY_PETERSON

Notch sensitivity of Peterson.

- Inputs: r [m], a [m]
- Result: q; a range gives an array
- `NOTCH_SENSITIVITY_PETERSON_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### NOTCH_SENSITIVITY_NEUBER

Notch sensitivity of Neuber.

- Inputs: r [m], rho [m]
- Result: q; a range gives an array
- `NOTCH_SENSITIVITY_NEUBER_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### MODE_I_STRESS_INTENSITY

Mode I stress intensity in Pa sqrt(m).

Notes: `mode_i_stress_intensity(sigma, a, y)`: `Y sigma sqrt(pi a)`. `critical_crack_length(kic, sigma, y)`: `(KIc/(Y sigma))^2/pi`.

- Inputs: sigma [pa], a [m], y
- Result: kPaSqrt [m]; a range gives an array
- `MODE_I_STRESS_INTENSITY_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### CRITICAL_CRACK_LENGTH

Critical crack length in m.

- Inputs: kic_pa_sqrt [m], sigma [pa], y
- Result: a [m]; a range gives an array
- `CRITICAL_CRACK_LENGTH_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### PARIS_C_TO_SI

Paris coefficient in SI units from mm per cycle and MPa sqrt(m).

- Inputs: c, m
- Result: cSi; a range gives an array
- `PARIS_C_TO_SI_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### PARIS_CYCLES

Cycles of crack growth from `a0_m` to `af_m` with a constant `y`.

Notes: `paris_cycles(a0, af, delta_sigma, y, c, m)`: cycles from `a0` to `af` for `da/dN = C dK^m` with constant `Y`; `C` is for `dK` in Pa sqrt(m) and `da/dN` in m, so `paris_c_to_si(c, m)` converts a `C` in mm per cycle and MPa sqrt(m). The form is stable near `m = 2`.

- Inputs: a0 [m], af [m], delta_sigma [pa], y, c, m
- Result: cycles; a range gives an array
- `PARIS_CYCLES_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### SINES_CRITERION

Safety factor of the Sines criterion.

Notes: `sines_criterion(tau_oct_a, sigma_h_mean, alpha, beta)` and `crossland_criterion(sqrt_j2_a, sigma_h_max, alpha, beta)`: `n = beta/(first + alpha k second)`, `k` = 3 for Sines and 1 for Crossland. `beta` is a coefficient of the criterion and not the endurance limit; `sines_beta(f)` and `crossland_alpha(t, f)` (with `beta = t`) give the coefficients from the bending limit `f` and the torsion limit `t`.

- Inputs: tau_oct_a [pa], sigma_h_mean [pa], alpha, beta [pa]
- Result: n; a range gives an array
- `SINES_CRITERION_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### CROSSLAND_CRITERION

Safety factor of the Crossland criterion.

- Inputs: sqrt_j2_a [pa], sigma_h_max [pa], alpha, beta [pa]
- Result: n; a range gives an array
- `CROSSLAND_CRITERION_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### SINES_BETA

Coefficient `beta` of the Sines criterion from the bending limit.

- Inputs: f [pa]
- Result: beta [pa]; a range gives an array
- `SINES_BETA_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### CROSSLAND_ALPHA

Coefficient `alpha` of the Crossland criterion from the torsion and bending limits.

- Inputs: t [pa], f [pa]
- Result: alpha; a range gives an array
- `CROSSLAND_ALPHA_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### CURVED_BEAM_STRESS

Stresses at the inner and outer fibre of a curved beam in Pa.

- Inputs: moment [n_m], force [n], area [m2], r_c [m], e [m], r_i [m], r_o [m]
- Result: inner [pa], outer [pa]; one row

### NEUTRAL_RADIUS_RECTANGLE

Neutral radius of a rectangle in m.

- Inputs: r_i [m], h [m]
- Result: r [n_m]; a range gives an array
- `NEUTRAL_RADIUS_RECTANGLE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### NEUTRAL_RADIUS_CIRCLE

Neutral radius of a circle in m.

- Inputs: r_c [m], radius [m]
- Result: r [n_m]; a range gives an array
- `NEUTRAL_RADIUS_CIRCLE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### NEUTRAL_RADIUS_TRAPEZOID

Neutral radius of a trapezoid in m.

- Inputs: r_i [m], h [m], b_i [m], b_o [m]
- Result: r [n_m]; a range gives an array
- `NEUTRAL_RADIUS_TRAPEZOID_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### NEUTRAL_RADIUS_T_SECTION

Neutral radius of a T section in m.

- Inputs: r_i [m], flange_width [m], flange_thickness [m], web_thickness [m], web_height [m]
- Result: r [n_m]; a range gives an array
- `NEUTRAL_RADIUS_T_SECTION_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### CURVED_BEAM_ECCENTRICITY_RECTANGLE

Eccentricity of a rectangle in m.

- Inputs: r_i [m], h [m]
- Result: e [m]; a range gives an array
- `CURVED_BEAM_ECCENTRICITY_RECTANGLE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### CURVED_BEAM_ECCENTRICITY_CIRCLE

Eccentricity of a circle in m.

- Inputs: r_c [m], radius [m]
- Result: e [m]; a range gives an array
- `CURVED_BEAM_ECCENTRICITY_CIRCLE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### INTERFERENCE_FIT_PRESSURE

Pressure of a press fit in Pa.

- Inputs: delta [m], r [m], r_i [m], r_o [m], e_i [pa], nu_i, e_o [pa], nu_o
- Result: pressure [pa]; a range gives an array
- `INTERFERENCE_FIT_PRESSURE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### INTERFERENCE_FIT_STRESSES

Pressure and hoop stresses of a press fit in Pa.

- Inputs: delta [m], r [m], r_i [m], r_o [m], e_i [pa], nu_i, e_o [pa], nu_o
- Result: pressure [pa], hubContactHoop [pa], hubOuterHoop [pa], shaftContactHoop [pa], shaftBoreHoop [pa]; one row

### INTERFERENCE_FIT_CAPACITY

Axial force in N and torque in N m that a press fit holds.

- Inputs: pressure [pa], mu, r [m], length [m]
- Result: axialForce [n], torque [n_m]; one row

### FILLET_WELD_GROUP_STRESS

Largest stress of a group of fillet welds; `out_weld` is the index of the weld that holds the point.

- Inputs: welds, fx [n], fy [n], fz [n], mx [n_m], my [n_m], torsion [n_m]
- Result: centroidX [m], centroidY [m], area [m2], iXx [m4], iYy [m4], iXy [m4], maxStress [pa], pointX [m], pointY [m], weld; one row

### POWER_SCREW_RAISE_TORQUE

Torque to raise the load in N m.

- Inputs: force [n], d [m], lead [m], mu, alpha [rad], collar_mu, collar_d [m]
- Result: torque [n_m]; a range gives an array
- `POWER_SCREW_RAISE_TORQUE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### POWER_SCREW_LOWER_TORQUE

Torque to lower the load in N m.

- Inputs: force [n], d [m], lead [m], mu, alpha [rad], collar_mu, collar_d [m]
- Result: torque [n_m]; a range gives an array
- `POWER_SCREW_LOWER_TORQUE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### POWER_SCREW_EFFICIENCY

Efficiency of a power screw.

- Inputs: force [n], lead [m], torque [n_m]
- Result: efficiency; a range gives an array
- `POWER_SCREW_EFFICIENCY_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### POWER_SCREW_SELF_LOCKING

`out_is_self_locking` is 1 when the screw is self locking.

- Inputs: d [m], lead [m], mu, alpha [rad]
- Result: isSelfLocking; a range gives an array

### CLUTCH_TORQUE_UNIFORM_WEAR

Torque of a clutch in N m, uniform wear.

- Inputs: faces, mu, force [n], r_i [m], r_o [m]
- Result: torque [n_m]; a range gives an array
- `CLUTCH_TORQUE_UNIFORM_WEAR_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

### CLUTCH_TORQUE_UNIFORM_PRESSURE

Torque of a clutch in N m, uniform pressure.

- Inputs: faces, mu, force [n], r_i [m], r_o [m]
- Result: torque [n_m]; a range gives an array
- `CLUTCH_TORQUE_UNIFORM_PRESSURE_U`: the same inputs, then a standard deviation for each input, then an optional correlation matrix. Result: value, std_dev, note.

## Release notes

- 0.1.0: first version. A function for each call of the C library with numbers and text, the `_U` forms with
  standard deviations and correlation, and the settings functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
