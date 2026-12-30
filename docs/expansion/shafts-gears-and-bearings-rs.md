# Shafts, gears and bearings (Rust)

Task `MACH-SHAFTS-GEARS-AND-BEARINGS-RS`. Module `drive`.

## Signatures

Each function has `name`, `name_u` and `name_propagate`. Functions that use a setting also have `_with`.
- `shaft_diameter_de_goodman(ma, mm, ta, tm, se, sut, kf, kfs, n)`, `shaft_diameter_de_elliptic(ma, mm, ta, tm, se, sy, kf, kfs, n)`.
- `shaft_safety_factor_de_goodman(d, ma, mm, ta, tm, se, sut, kf, kfs)`, `shaft_safety_factor_de_elliptic(d, ma, mm, ta, tm, se, sy, kf, kfs)`.
- `gear_tooth_bending_stress(wt, b, m, y, k)`, `gear_tooth_contact_stress(wt, b, d1, d2, pressure_angle, ze, k)`, `elastic_coefficient(e1, nu1, e2, nu2)`.
- `bearing_equivalent_radial_load(fr, fa, x, y, v) -> Result<EquivalentLoad, Error>` (`load`, `floored`). The `_propagate` and `_u` forms return the load; the lower bound is a seam, so the result has the warning `near_limit` near it.
- `bearing_l10_life(c10, p, exponent)`, `bearing_l10_hours(c10, p, exponent, speed)`; `bearing_l10_life_with`, `bearing_l10_life_with_u`, `bearing_l10_hours_with_u` and `bearing_l10_hours_with(&Settings, BearingKind, ...)`; `bearing_exponent(&Settings, BearingKind)`.
- Settings: `bearing_exponent_ball` (3) and `bearing_exponent_roller` (10/3), each one field of `Settings`, one line of `spec/settings.tsv`.

## Derivations

- Shaft, distortion energy: the von Mises stress of a solid shaft is `sqrt(sigma^2 + 3 tau^2)` with `sigma = 32 M/(pi d^3)` and `tau = 16 T/(pi d^3)`,
  so it is `(16/(pi d^3)) sqrt(4 M^2 + 3 T^2)`. Applying it to the alternating and mean parts with the stress concentration factors gives
  `1/n = (16/(pi d^3)) (sqrt(4 (Kf Ma)^2 + 3 (Kfs Ta)^2)/Se + sqrt(4 (Kf Mm)^2 + 3 (Kfs Tm)^2)/Sut)` (Goodman) and
  `1/n = (16/(pi d^3)) sqrt(4 (Kf Ma/Se)^2 + 3 (Kfs Ta/Se)^2 + 4 (Kf Mm/Sy)^2 + 3 (Kfs Tm/Sy)^2)` (elliptic). The safety factor is the same relation solved for `n`.
- Gear bending: the tooth is a cantilever beam; `sigma = M c/I = 6 Wt l/(F t^2)` (RP-1152 equation 50). With the form factor `Y = t^2 P/(6 l)` and the
  diametral pitch `P`, `sigma = Wt P/(F Y)` (equations 51 and 52). The module `m = 1/P` in SI gives `Wt/(b m Y)`; `k` multiplies it. The form factor of the
  library is the one of the module form of that relation; the caller gives it. The AGMA form (equation 53) and its factor tables are not used.
- Gear contact: two cylinders of radius `d1/2` and `d2/2` loaded by `Wt/cos(pa)` along the line of action. With the Hertz half width `b = sqrt(2 F (1/R1 + 1/R2)/(pi L E*))`
  the peak pressure is `2F/(pi b L)`, which gives `ZE sqrt(F' (1/R1 + 1/R2)/(pi L))` with `F' = Wt/cos(pa)`, and at the pitch point the radii of curvature are
  `(d/2) sin(pa)`. The result is `ZE sqrt(2 k Wt (1/d1 + 1/d2)/(b sin(pa) cos(pa)))` with `ZE = sqrt(1/(pi((1-nu1^2)/E1 + (1-nu2^2)/E2)))`. An internal gear has a negative diameter.
- Bearing: `P = X V Fr + Y Fa` (Zaretsky equation 3, where the paper calls `X` the rotation factor; the task writes the product `X V`); the task asks for the lower bound `V Fr`.
  `L10 = (C/P)^a` (equation 8; the paper has `a = 3` for balls and reports `10/3` for rollers as the value of Lundberg and Palmgren, with `4` in computer codes).
  Hours: `L10 10^6/(3600 n)` for `n` in 1/s.

## Elliptic relation compared with RP-1123

RP-1123 equation 17: `d^3 = (32 FS/pi) B [(Mr/sigma_f)^2 + 3/4 (Tm/sigma_y)^2]^(1/2)` with `B = 1` for a solid shaft (equations 16 and 17, p. 8-9). It is the special case `Ma = Mr`,
`Mm = 0`, `Ta = 0`, `Kf = Kfs = 1` of `shaft_diameter_de_elliptic` with `Se = sigma_f`, `Sy = sigma_y`: `(16 n/pi) sqrt(4 Mr^2/Se^2 + 3 Tm^2/Sy^2) = (32 n/pi) sqrt(Mr^2/Se^2 + 3/4 Tm^2/Sy^2)`.
The two forms are equal. The test `shaft_given_numbers_and_round_trip` and the fixtures cover the general form; the special case is the same expression.
RP-1123 equation 18 (fluctuating bending with fluctuating torsion) prints `d^3 = (32 FS/pi) B [(Mm/sigma_u + Ma/sigma_f)^2 + 3/4 (Tm/sigma_y + Ta/sigma_f,t)^2]^(1/2)`:
the mean and alternating parts are added before the square. The Goodman form of this task adds the two von Mises parts instead. These are two different relations,
and the library ships the form of the task text. A reader who needs the printed form of equation 18 can compare the two with the same inputs.

## Accuracy

Fixtures: `tools/oracle/mach_drive.py` (mpmath, 50 digits, written from the equations). Values agree to 1e-12 relative; derivatives agree with the central
differences of the generator to 1e-8 relative. A Monte Carlo check with a fixed seed (20000 draws, 1 % scatter) agrees with the `_u` standard deviation to 3 %
for the shaft diameter, the contact stress and the bearing life (`monte_carlo_drive`). The numbers of the task text are reproduced: Goodman `d` = 0.0290476952254 m,
elliptic `d` = 0.0271886075847 m, `ZE` = 187027.025779 sqrt(Pa), contact stress 571407905.107 Pa, `(C/P)^a` = 125 and 213.746993335, and the safety factor of the computed diameter is 2.

## Left out

- Calibration sets: none shipped. The planner wrote no record; the two exponents are settings with a citation, not fitted sets.
- Gear load factors, the form factor table and the geometry factors of a gear standard: gap. The caller gives `Y` and `k`.
- Bearing factors `X` and `Y` for given bearing series, and life adjustment factors: gap (they are tables of a standard or of the maker).
- At a zero load pair (for example `Ma = 0` and `Ta = 0`) the root has no derivative; the library gives 0. The diameter for all four loads equal to 0 is an `OutOfRange` error.
- Hollow shafts (the factor `B` of RP-1123) are not built.
