# C library: calls with uncertainty

New exports (57 forms, 114 functions), written by `tools/gen_capi_uncertain.py` into `capi/src/calls_u.rs`:

- `rm_machdesign_<name>_u(const rm_machdesign_measured* inputs, rm_machdesign_uncertain* out, rm_machdesign_detail* detail)`
- `rm_machdesign_<name>_propagate(values, std_devs, correlation, out, out_gradient, detail)`; `correlation` is n*n doubles row by row or null.

The order of the inputs is the order of the Rust call (the doc comment of each export lists the names).
A warning is a field of `rm_machdesign_uncertain`. An output that is not available returns `RM_MACHDESIGN_UNAVAILABLE`
with the reason in the detail struct; after any error the outputs stay as they were.

Measured: `capi/tests/uncertain.rs` replays the reference rows of drive, fracture, joint and stress with the bits of the Rust call.

Left out (named in `OPEN` of the tool, with the reason): forms with several outputs (`bolted_joint`, `hertz_*`, `curved_beam_stress`,
`interference_fit_stresses`, `interference_fit_capacity`, `stress_transform_2d`, `mohr_circle_2d`, `stress_invariants_3d`,
`principal_stresses_3d`), forms with a settings block or a named set (`clamped_member_stiffness`, `endurance_limit_estimate`,
`size_factor`, `bearing_l10_life_with`), the Marin form, the three spring forms with an enum argument, and `palmgren_miner_damage`.
The crate has no `_budget` function, so no `_budget` export exists.
