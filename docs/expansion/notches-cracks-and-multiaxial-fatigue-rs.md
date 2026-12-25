# Notches, cracks and multiaxial fatigue (Rust)

Task `MACH-NOTCHES-CRACKS-AND-MULTIAXIAL-FATIGUE-RS`. Module `fracture`.

## Signatures

Each function has `name`, `name_u` and `name_propagate`; `paris_cycles_with_geometry` has the plain form only (it takes a closure).
No function uses a setting, so there is no `_with` form, no new field of `Settings` and no calibration set.
- `fatigue_notch_factor(kt, q)`, `notch_sensitivity_peterson(r, a)`, `notch_sensitivity_neuber(r, rho)`.
- `mode_i_stress_intensity(sigma, a, y)`, `critical_crack_length(kic, sigma, y)`.
- `paris_cycles(a0, af, delta_sigma, y, c, m)`, `paris_c_to_si(c, m)`.
- `paris_cycles_with_geometry(a0, af, delta_sigma, c, m, kic: Option<f64>, intervals, y: impl Fn(f64) -> f64)`.
- `sines_criterion(tau_oct_a, sigma_h_mean, alpha, beta)`, `crossland_criterion(sqrt_j2_a, sigma_h_max, alpha, beta)`, `sines_beta(f)`, `crossland_alpha(t, f)`.

## Sources and derivations

- NASA RP-1123 equation 24 (`Ke = 1 + q (Kt - 1)`), read in the text layer of `docs/sources/ntrs-19840018973.pdf`; the equation is short and the text layer agrees with the definition. The curves of figure 5 are not used.
- Everything else is derived from the definitions and is marked (derived): the two notch sensitivities, `K = Y sigma sqrt(pi a)`, the critical length, the integral of the Paris law, the two multiaxial criteria and the two helpers.
- Paris: with `e = 1 - m/2` and `L = ln(af/a0)`, `N = a0^e L g(e L) / (C (Y ds)^m pi^(m/2))`, `g(x) = expm1(x)/x` (g(0) = 1). This is the closed form for `m` not 2 and the logarithm at `m = 2`, in one expression. The derivative of `g` uses a series for `|x|` below 0.05.
- The unit of `C`: `C_SI = C 1e-3 (1e-6)^m` is for `C` in mm per cycle and MPa sqrt(m). The value in the task text, `C = 1e-11` for "m/cycle and MPa sqrt(m)" gives `C_SI = 1e-29`, which is `(1e-6)^3 1e-11`; the same quantity in mm per cycle is 1e-8. Both readings are the same number in SI. The tests use 1e-8 mm per cycle for the conversion and 1e-29 for the cycles.
- Sines: `beta = sqrt(2) f / 3` puts fully reversed bending of amplitude `f` (`tau_oct_a = sqrt(2) f/3`, no mean stress) at `n = 1`. Crossland: bending gives `sqrt(J2a) = f/sqrt(3)` and `sigma_h_max = f/3`, torsion gives `sqrt(J2a) = t` and `sigma_h_max = 0`; `beta = t` and `alpha = (t - f/sqrt(3))/(f/(3))` give `n = 1` for both (tested).
- `paris_cycles_with_geometry`: 8-point Gauss-Legendre rule in `ln a`, nodes and weights computed with Newton's method on the Legendre polynomial (no table typed). The critical-length check uses `Y(af) ds sqrt(pi af) >= KIc` with maximum stress `ds` (stress ratio 0); this reading is stated in the doc comment.

## Accuracy

Values and derivatives match the 50-digit generator `tools/oracle/mach_fracture.py` (fixtures `tests/data/mach_fracture.tsv`) to a relative 1e-12 for values and 1e-8 for derivatives. Monte Carlo checks with a fixed seed (Paris, stress intensity, Sines with a correlated pair) agree with the first-order standard deviation within 3 %. The Paris result is steep in `m` (relative sensitivity of about 15 per unit of `m` for the example), so the Monte Carlo check uses 0.1 % input spread.

A step of 1e-7 in `m` near 2 changes the result by its slope (a relative 1.6e-6 for the example): the statement "m = 2.0000001 and m = 2 agree to 7 digits" holds for the formula (no jump, tested to 1e-9 against the exact slope), not for any `C`, because the result depends on `m` also through `(Y ds sqrt(pi a))^m`.

## Left out

- Fits of `a` (Peterson) and `rho` (Neuber) against `Sut`: no source was read; they are arguments.
- Geometry factors `Y(a)` of cracked parts: the caller gives them.
- Stress ratio and closure effects, threshold `dK`, short cracks: not in the Paris form.
- No batch function (the batch tasks do that).
- `docs/pages/settings.md` and `docs/pages/calibrations.md` have no change: this task has no setting and no calibration set.
