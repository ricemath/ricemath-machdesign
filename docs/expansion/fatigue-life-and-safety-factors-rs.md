# Fatigue life and safety factors (Rust)

## New signatures
Module `fatigue`. Types: `MarinFactors`, `Marin`, `Life` (`Cycles`, `NoFailureExpected`), `MARIN_NAMES`.
Settings module: `SizeFactor` (set `nasa_rp1123`) and `EnduranceLimit` (set `nasa_rp1123_endurance`); `Settings` fields
`size_factor` and `endurance_limit` (8 numeric keys, 2 lines in spec/settings.tsv, 14 lines in shipped.tsv).
- `endurance_limit_estimate(sut)`, `_with(&Settings, sut)`, `_u(&Settings, Measured)`, `_propagate(&Settings, ...)`.
- `size_factor(&SizeFactor, diameter)`, `_u(&SizeFactor, Measured)`, `_propagate(&SizeFactor, ...)`.
- `surface_factor(sut, a, b)`, `_u`, `_propagate`.
- `marin_endurance_limit(se_prime, &MarinFactors) -> Result<Marin, Error>`, `_u(se_prime, [Option<Measured>; 6])`,
  `_propagate(values, std_devs, correlation, used)`.
- `basquin_strength(cycles, sut, se, f)` and `basquin_cycles(sa_reversed, sut, se, f) -> Result<Life, Error>`: `_u`, `_propagate`.
- `modified_goodman`, `soderberg`, `gerber`, `elliptic` (`sa, sm, se, strength`), `langer_first_cycle(sa, sm, sy)`: `_u`, `_propagate`.
- `palmgren_miner_damage(&[f64], &[f64])` and `_u` (no `_propagate`: the length is not known).

## Sources and readings
NASA RP-1123 (docs/sources/ntrs-19840018973.pdf, PROVENANCE.md). Equation 20 is read in the text layer and on the page
image: 0.5 Sut up to 1400 MPa (200 ksi), 700 MPa (100 ksi) above. Equation 21 (page image): `kb = (d/0.76)^-0.068` with the
words "d in millimetres", and `(d/0.3)^-0.068` with d in inches; Figure 4 prints 0.76 for "cm units". The task text says 7.6 mm;
this module uses 7.6 mm (0.76 cm, 0.30 in); the printed text reading (0.76 mm) is not used and the set is shipped with 7.6 mm.
Equation 22: `kb = 1.85 d^-0.19` (d in mm) = `d^-0.19` (d in inches); the two relations differ by about 0.2 % at 50 mm. There is no
planner record for these sets (the planner wrote none); the readings above are the first reading, so the sets rest on one
reading of the page image.
The surface factor, Marin product, Basquin line and the safety factors are derived from their definitions; the
Basquin line check is `a N^b` = f Sut at 10^3 and Se at 10^6 cycles. Gerber is solved as `n = 2/(A + sqrt(A^2 + 4B^2))`.

## Measured accuracy
Values agree with the mpmath generator (tools/oracle/fatigue.py, 60 digits) within 1e-12 relative; gradients within 1e-9 of the
largest entry. Monte Carlo (fixed seed, 100000 draws): Gerber with correlated sa and sm, Basquin cycles and the size factor
agree with the linear standard deviation within 2 to 3 %. The planner numbers (Goodman 1.3333, Soderberg 1.2, Gerber 1.65685,
elliptic 1.66410, Langer 1.8; a = 1458 MPa, b = -0.143787921386) are tests.

## Left out
- No surface factor values (a and b have no source here: the text of RP-1123 has a chart only); they are arguments.
- No batch functions, no `_budget` form (the sets give no scatter), no limit-check function for the Miner damage (the caller compares).
- `marin_endurance_limit` has `_u` and `_propagate` with a fixed number of six factors, as slices are not needed.
- The standard deviation of the settings at a seam (`sut_limit`, `boundary`) is not propagated through the seam position.
