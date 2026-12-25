# Curved beams, fits, welds and screws (Rust)

Task `MACH-CURVED-BEAMS-FITS-WELDS-AND-SCREWS-RS`. Module `joint`.

## Signatures

No function uses a setting, so there is no `_with` form, no new field of `Settings`, no line in `spec/settings.tsv` and no calibration set (no line in `spec/calibrations/shipped.tsv`). Each function below has `name`, `name_u` and `name_propagate`, except where noted.
- `curved_beam_stress(moment, force, area, r_c, e, r_i, r_o) -> CurvedBeamStress { inner, outer }`. The argument is the eccentricity `e`, not `r_n`, so that the caller keeps its digits.
- `neutral_radius_rectangle(r_i, h)`, `neutral_radius_circle(r_c, radius)`, `neutral_radius_trapezoid(r_i, h, b_i, b_o)`, `neutral_radius_t_section(r_i, flange_width, flange_thickness, web_thickness, web_height)`.
- `curved_beam_eccentricity_rectangle(r_i, h)`, `curved_beam_eccentricity_circle(r_c, radius)`.
- `interference_fit_pressure(delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o)`, `interference_fit_stresses(...) -> FitStresses`, `interference_fit_capacity(pressure, mu, r, length) -> FitCapacity`.
- `fillet_weld_group_stress(&[Weld], force: [f64; 3], moment: [f64; 2], torsion) -> WeldGroupStress` (plain form only: the slice has no length at compile time).
- `power_screw_raise_torque` and `power_screw_lower_torque(force, d, lead, mu, alpha, collar_mu, collar_d)` (the text names one `power_screw_torque`; two functions keep the denominators apart, and a collar of 0 means none), `power_screw_efficiency(force, lead, torque)`, `power_screw_self_locking(d, lead, mu, alpha) -> bool` (plain form only).
- `clutch_torque_uniform_wear(faces, mu, force, r_i, r_o)`, `clutch_torque_uniform_pressure(...)`. `faces` is a real number so that it has a gradient; the caller gives a whole number.

## Sources and derivations

All functions are (derived) from the definitions; no document was read for this task.
- Curved beam: `r_n = A/integral(dA/r)` for each section; the stress formulas are those of the task text. The T section is the sum over two rectangles (flange inner, web outer).
- Eccentricity without a difference: rectangle, `e = r_c (atanh t - t)/atanh t` with `t = h/(2 r_c)`, series `atanh t - t = t^3/3 + t^5/5 + ...` (24 terms) for `t < 0.3`, closed form above. Circle: `r_n = (r_c + s)/2`, `e = R^2/(2 (r_c + s))`, `s = sqrt(r_c^2 - R^2)`. The printed form `R^2/(2 (r_c - s))` and this form are the same number; the second has no cancellation.
- Press fit: Lame solution for the hub and shaft. The stresses at the free faces: the hub `2 p r^2/(r_o^2 - r^2)`, the bore of a hollow shaft `-2 p r^2/(r^2 - r_i^2)`. For a solid shaft the field `shaft_bore_hoop` holds the contact value (uniform stress in the shaft). `delta` is radial.
- Weld group: throat `h/sqrt(2)` (exact, not 0.707 h). The second moments are those of lines with the throat as thickness: `t L (m^2 + d^2/12)` for a line of length `L`, mid offset `m` and extent `d` in that direction. The normal stress from `(mx, my)` is `a x + b y` with `a`, `b` solved from the two moment equations including the product of inertia. The vector `(tau_x, tau_y, tau_z)` is summed; the largest length is at an end point, because the vector is affine in the position. The perpendicular force `fz` adds to the perpendicular component.
- Power screw: as the task text; `alpha` is the thread half angle (0 for a square thread). The raise torque is an error when `pi d - mu l s <= 0` (the screw cannot turn).
- Clutch: uniform pressure written as `(2/3) N mu F (r_o^2 + r_o r_i + r_i^2)/(r_o + r_i)`; `r_i = r_o` gives `N mu F r`.

## Accuracy

Values and derivatives match the 60-digit generator `tools/oracle/mach_joint.py` (fixtures `tests/data/mach_joint.tsv`; the neutral radii by numerical integration of `dA/r`, the weld groups by integration along the lines) to a relative 1e-12 for values and 1e-8 for derivatives. The eccentricity of a rectangle at `r_i = 100 m`, `h = 0.02 m` matches the 60-digit difference to 1e-12 relative. The curved beam at `r_i = 1000 m` matches `M c/I` to 2e-3. Task values: rectangle `r_n = 0.0594402682398 m`; fit `p = 60 MPa`; screw raise `10.3813430722 N m`; clutch `45.0` and `46.6666666667 N m`. A square group of four equal welds under torsion has equal corner stress (tested). Monte Carlo checks with a fixed seed (fit pressure, screw torque, clutch torque with a correlated pair) agree with the first-order standard deviation within 3 %.

## Left out

- Eccentricity helpers for the trapezoid and the T section: `e = r_c - r_n` for them loses digits at large radius; the caller can use the neutral radius and a high radius ratio only where `e` is not small.
- Welds: no `_u` and no `_propagate` form (slice input); no fatigue or access rules (code books, not used).
- The test of the fit with different lengths of shaft and hub, and a fit that heats up.
- Shear of the curved beam and thick-beam corrections.
