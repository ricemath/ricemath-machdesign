# Batch calls: choice of functions and SIMD candidates

Part 1 (scalar kernels). The candidates of PLAN.md, section "Batch calls and SIMD", are the functions that a user calls for a table of loads or sizes or for a Monte Carlo sample. Chosen: 7 functions (the plain forms with `f64` in and out).

## Chosen

| Batch call | Plain function | SIMD candidate | Reason |
|---|---|---|---|
| `octahedral_shear_stress_batch` | `octahedral_shear_stress` | yes | add, subtract, multiply, one square root |
| `tresca_stress_batch` | `tresca_stress` | yes | subtract, compare |
| `helical_spring_stress_batch` | `helical_spring_stress` | yes | fixed multiply and divide |
| `helical_spring_rate_batch` | `helical_spring_rate` | yes | fixed multiply and divide |
| `bolt_torque_batch` | `bolt_torque` | yes | product of three values |
| `gear_tooth_bending_stress_batch` | `gear_tooth_bending_stress` | yes | fixed multiply and divide |
| `endurance_limit_estimate_batch` | `endurance_limit_estimate_with` | yes | multiply and compare; takes `&Settings` |

A candidate here means the main work is a fixed sequence of add, subtract, multiply, divide and square root. No gain is measured yet: parts 2 to 4 measure it. Each element of a SIMD kernel must keep the operation order of the scalar code (no fused multiply-add, no reordered sum).

## Left out

- Functions with a `_u` or `_propagate` form: they return structures with gradients; the batch calls are for the plain `f64` forms.
- Functions with a struct or slice input (`von_mises_stress`, `von_mises_safety_factor`, `clamped_member_stiffness`, `palmgren_miner_damage`, `marin_endurance_limit`, `stress_transform_2d`, `mohr_circle_2d`, `principal_stresses_3d`): not a flat slice per input, or a structured result.
- Functions with a structured result (`SafetyFactor`, `Life`, contact results, fit stresses, `bolted_joint`): the result is not one `f64`.
- Functions with `exp`, `log`, `pow`, `sin` or `cos` as the main work (`basquin_strength`, `basquin_cycles`, `bearing_l10_life`, `bearing_l10_hours`, `power_screw_*`, `shaft_diameter_*`, `paris_cycles`, `surface_factor`, `size_factor`, `notch_sensitivity_*`): the time is in the `libm` call, so they are not SIMD candidates, and no batch call is written now (open for a later task).
- Functions with an enum or non-`f64` input (`helical_spring_active_coils`, `helical_spring_solid_length`, `power_screw_self_locking`, `bearing_exponent`).
- Other small formulas (`bolt_stiffness`, `curved_beam_*`, `neutral_radius_*`, `hertz_*`): open; same pattern, not needed for this part.

## Open

Parts 2 to 4 (AVX2, NEON, measurements) are not done.
