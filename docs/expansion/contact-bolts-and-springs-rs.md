# Contact, bolts and springs (Rust)

Task `MACH-CONTACT-BOLTS-AND-SPRINGS-RS`. Modules `contact`, `bolt` and `spring`.

## Signatures

Each function has `name`, `name_u` and `name_propagate`; `clamped_member_stiffness` also has `_with` (it uses the setting `cone_half_angle`).
- `contact`: `hertz_sphere_contact(force, e1, nu1, d1: Option<f64>, e2, nu2, d2: Option<f64>) -> Result<HertzSphere, Error>`;
  `hertz_cylinder_contact(..., length) -> Result<HertzCylinder, Error>`. In `_propagate` a flat body has `d = f64::INFINITY` (derivative 0).
- `bolt`: `bolt_stiffness(ad, at, e, l_t, l_d)`; `clamped_member_stiffness(d, d_w, &[(t, e)])` and `_with(&Settings, ...)`;
  `bolted_joint(kb, km, fi, p, at, sp, n_bolts: u32) -> Result<BoltedJoint, Error>`; `bolt_torque(k, d, force)`.
  `clamped_member_stiffness_propagate(&Settings, n, &[f64; 18], ...)` takes the inputs `[d, d_w, t0..t7, e0..e7]`.
- `spring`: `helical_spring_direct_shear_factor(c)`, `helical_spring_stress(force, d_mean, d)`, `helical_spring_stress_k(force, d_mean, d, k)`,
  `helical_spring_rate(g, d, d_mean, na)`, `helical_spring_active_coils(EndType, nt)`, `helical_spring_solid_length(EndType, d, nt)`,
  `helical_spring_surge_frequency(EndHold, g, d, d_mean, na, rho)`.

`n_bolts` is a count: it is not an input of the `_propagate` form of `bolted_joint` (it has no uncertainty). The form with a curvature
factor is a separate function (`_stress_k`) so that no input is optional in the low-level form.

## Derivations

All formulas are derived again from their definitions; no code of another library was read.
- Hertz: for two spheres the contact radius is `a = (3 F d/(8 E*))^(1/3)`, the peak pressure `p = 3F/(2 pi a^2)` and the approach `2 a^2/d`
  with `1/d = 1/d1 + 1/d2`; for cylinders `b = sqrt(2 F d/(pi L E*))`, `p = 2F/(pi b L)`.
- Bolt: two springs in series, shank and thread, give `Ad At E/(Ad l_t + At l_d)`. For a frustum of half angle `a`, the integral of
  `dz/(pi E (r(z)^2 - d^2/4))` with `r = D/2 + z tan a` gives the closed form of the task text (the test integrates it numerically).
  With `C = kb/(kb + km)` the bolt carries `C P + Fi`; the separation, proof and load factors follow from their definitions.
- Spring: direct shear adds `tau = 8FD/(pi d^3) * 1/(2C)` to the torsion stress `8FD/(pi d^3)`, so `K = (2C+1)/(2C)`;
  rate from the torsion of the wire; mass `pi d^2/4 * pi D Na rho`.

## Sources

NASA RP-1228 (`docs/sources/ntrs-19900009424.pdf`) was used for the definitions of the joint and for the torque relation `T = K F d`. The torque
coefficient `K` of that text has a long formula with the thread geometry; `K` is an argument here (no default).
The text layer of the PDF has errors; the relation `T = K F d` is the printed form and has no exponent.

## Calibration sets

None. Each number of the formulas is a definition or a derived factor; the cone half angle is a choice and is the setting `cone_half_angle`
(30 degrees, range 20 to 45 degrees). No line was added to `spec/calibrations/shipped.tsv`. The brief rounds `tan 30` to 0.5774 and `2 tan 30` to
1.155; the library uses `tan` of the setting.

## Measured accuracy

The fixtures (`tests/data/mach_cbs.tsv`, from `tools/oracle/mach_cbs.py`, mpmath 50 digits) agree with the crate to a relative 1e-12 for
the values and 1e-8 for the derivatives. The clamped member stiffness is checked against a numerical integration of the cone compliance.
Monte Carlo checks (fixed seeds, 20000 draws, 1 % scatter) agree with the propagated standard deviation within 3 %, one for each module.

## Left out (gaps)

- The fitted factors for the curvature of the spring wire (Wahl and Bergstrasser type): no public source was read. `helical_spring_stress_k`
  takes a factor of the caller.
- The thread-geometry formula of the torque coefficient `K` of RP-1228: the text layer is not certain and the page was not checked on the image here;
  `K` is an argument.
- Batch functions: the batch tasks do them.
- `_propagate` of `clamped_member_stiffness` uses a fixed array of 18 inputs (up to 8 layers).
