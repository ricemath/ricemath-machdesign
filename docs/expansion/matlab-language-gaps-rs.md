# MATLAB C-header coverage

The generated package adds `bolted_joint(kb_n_per_m, km_n_per_m, fi_n, p_n, at_m2, sp_pa, n_bolts)`,
`clamped_member_stiffness(d_m, d_w_m, layer_thickness_m, layer_modulus_pa)` and
`clamped_member_stiffness_with(settings, d_m, d_w_m, layer_thickness_m, layer_modulus_pa)`.
It also adds `fillet_weld_group_stress(welds, fx_n, fy_n, fz_n, mx_n_m, my_n_m, torsion_n_m)`,
`hertz_sphere_contact(force_n, e1_pa, nu1, d1_m, e2_pa, nu2, d2_m)`,
`hertz_cylinder_contact(force_n, e1_pa, nu1, d1_m, e2_pa, nu2, d2_m, length_m)`,
`marin_endurance_limit(se_prime_pa, surface, size, load, temperature, reliability, miscellaneous)` and
`palmgren_miner_damage(applied, to_failure)`.

`settings_set_fraction(settings, key, num, den)` accepts scalar `int64` integers.
`settings_fingerprint(settings)` returns a scalar `uint64` without passing through double precision.
The language page gives all result fields in C-header order. Optional scalar inputs use `[]`;
welds use an N-by-5 matrix in SI units. The weld result index retains the C zero-based convention.

The language coverage table maps seven batch calls to the existing array functions and maps
`endurance_limit_estimate_with` to the existing `settings` name-value argument.
The replay tests read both oracle rows for every new mathematical wrapper and every array alias
from `tests/data/plain_api.tsv`. Every compared component agrees within relative tolerance 1e-9;
zero-valued components agree exactly. Settings checks cover round trips, fingerprints and failed updates.

The geometry callback form remains outside the package: the MEX gateway has no function-handle
bridge, and the C callback has no user context parameter for the MATLAB handle. The coverage table
records this boundary. The constant-geometry `paris_cycles` call remains available.
