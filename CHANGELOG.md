# Changelog

## Unreleased

- The gate builds the library for a microcontroller (`thumbv7em-none-eabihf`, without the standard library, with and without the feature `simd`). No result changes.
- C library `capi/` (not published): status codes, detail struct, measured/uncertain/budget structs and the settings calls (`rm_machdesign_settings_*`); header `capi/include/ricemath_machdesign.h` from `tools/gen_capi.py`; a C99 smoke test in the gate.
- C library: the plain calls of the modules `stress`, `fatigue`, `contact`, `bolt` and `spring`, and the `_with` calls that take a settings block (`endurance_limit_estimate_with`, `clamped_member_stiffness_with`); `capi/src/calls.rs` is written by `tools/gen_capi_calls.py`. Enums are `int32_t` constants (`RM_MACHDESIGN_END_*`, `RM_MACHDESIGN_HOLD_*`); a calibration set goes in by its key. The `_u` and `_propagate` forms are not in C yet.
- C library: the plain calls of the modules `drive`, `fracture` and `joint`, and the `_with` calls of the bearing life (`bearing_l10_life_with`, `bearing_l10_hours_with`); `capi/src/calls_more.rs` is written by `tools/gen_capi_calls.py`. `RM_MACHDESIGN_BEARING_*` are `int32_t` constants; welds go in as an array of `rm_machdesign_weld`; `paris_cycles_with_geometry` takes a C function for the factor `Y(a)`. The `_u` and `_propagate` forms are not in C yet.
- Batch calls (`batch` module): seven `<name>_batch` functions with scalar kernels, bit-identical to the plain functions, and `BatchError` for wrong lengths.
- Documentation: the source rule of the owner (2026-12-25) is in AGENTS.md; a paper gives the formula, not the right to copy its text, tables or figures. No result changes.
- The rules of the library: settings with cited constants (`spec/settings.md`), uncertainty and exact numbers (`spec/uncertainty.md`), the first set of constants and the planner records of the calibrations.
- Settings, cited constants (CODATA 2022) and the config text forms (`apply_yaml`, `apply_env_text`, `apply_env_var`, `yaml`, `fingerprint`); uncertainty types.
- Exact numbers stay exact (`spec/exact.md`): module `exact`, fractions `p/q` in config text, `Settings::set_fraction`, and a gate check for decimal literals in `src/`.
- Module `stress`: stress transformation, Mohr circle, principal stresses and five static failure criteria, with `_u` and `_propagate` forms.
- Module `fatigue`: endurance limit and size factor (NASA RP-1123), surface and Marin factors, Basquin finite life, five fatigue safety factors and Palmgren-Miner damage, with `_u` and `_propagate` forms; calibration sets `size_factor` and `endurance_limit`.
- Modules `contact`, `bolt` and `spring`: Hertz contact of spheres and cylinders, bolt and clamped member stiffness, bolted joint load factors, bolt torque, helical spring stress, rate, ends and surge frequency, with `_u` and `_propagate` forms; the setting `cone_half_angle`.
- Module `drive`: shaft diameter and safety factor (distortion energy, Goodman and elliptic), spur gear bending and contact stress, elastic coefficient, bearing equivalent load and L10 life, with `_u` and `_propagate` forms; the settings `bearing_exponent_ball` and `bearing_exponent_roller`.
- Module `fracture`: fatigue notch factor and notch sensitivity, mode I stress intensity, critical crack length, Paris law cycles (also with a geometry factor of the caller), Sines and Crossland safety factors, with `_u` and `_propagate` forms.
- Module `joint`: curved beam stress and neutral radius (rectangle, circle, trapezoid, T section), press fit pressure, stresses and capacity, fillet weld group stress, power screw torque, efficiency and self-locking, and clutch torque, with `_u` and `_propagate` forms; no new setting.
