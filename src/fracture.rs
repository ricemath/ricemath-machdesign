//! Notch factors, linear elastic crack growth and multiaxial fatigue criteria.
//!
//! Units are SI: stresses in Pa, lengths in m, stress intensity in Pa sqrt(m), angles in rad. The formulas
//! are derived again from their definitions (see the expansion note). The material lengths of the notch
//! sensitivity (`a` of Peterson, `rho` of Neuber), the Paris coefficient `C` and exponent `m`, and the
//! coefficients `alpha` and `beta` of the multiaxial criteria are arguments of the caller: this module holds
//! no fit of them.
//!
//! The Paris coefficient `C` is for `dK` in Pa sqrt(m) and `da/dN` in m per cycle. Use [`paris_c_to_si`] to
//! convert a value that is given in mm per cycle and MPa sqrt(m).
//!
//! When not to use this module: short cracks, cracks with load history effects (overloads, closure), and any
//! part where a crack can hurt people. Use a fracture control plan with inspection.

#![expect(clippy::cast_precision_loss, reason = "index to f64 conversion is exact for the sizes used")]
#![expect(clippy::doc_markdown, reason = "the form of the formula is kept")]
#![expect(clippy::similar_names, reason = "formula symbols differ by one letter")]
#![expect(clippy::too_many_arguments, reason = "formula inputs are many scalar arguments")]
#![expect(clippy::trivially_copy_pass_by_ref, reason = "trait signatures need references")]

use crate::dual::{Dual, all_positive, forms1};
use crate::error::Error;
use crate::exact::ratio;
use crate::stress::{Eval, check_finite, finish};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::PI;

fn oor(argument: &'static str) -> Error {
    Error::OutOfRange { argument }
}

fn at_least(v: f64, min: f64, name: &'static str) -> Result<(), Error> {
    if v < min { Err(oor(name)) } else { Ok(()) }
}

// ---------------------------------------------------------------- notch factors

fn notch_factor_eval(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    check_finite(v, &["kt", "q"])?;
    at_least(v[0], 1.0, "kt")?;
    if !(0.0..=1.0).contains(&v[1]) {
        return Err(oor("q"));
    }
    let x = Dual::<2>::vars(v);
    Ok((Dual::k(1.0) + x[1] * (x[0] - Dual::k(1.0))).eval())
}

/// Fatigue notch factor `Kf = 1 + q (Kt - 1)` (NASA RP-1123, equation 24, where it is called `Ke`).
///
/// `kt` is the theoretical stress concentration factor (at least 1) and `q` the notch sensitivity (0 to 1).
/// The result has no unit.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `kt` below 1 or `q` outside 0 to 1.
///
/// ```
/// use ricemath_machdesign::fracture::fatigue_notch_factor;
/// assert!((fatigue_notch_factor(2.5, 0.8).unwrap() - 2.2).abs() < 1e-12);
/// ```
pub fn fatigue_notch_factor(kt: f64, q: f64) -> Result<f64, Error> {
    Ok(notch_factor_eval(&[kt, q])?.value)
}
forms1!(
    notch_factor_eval,
    fatigue_notch_factor_u,
    fatigue_notch_factor_propagate,
    2,
    [kt, q],
    "`fatigue_notch_factor`"
);

fn peterson_eval(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    check_finite(v, &["r", "a"])?;
    all_positive(&v[..1], &["r"])?;
    at_least(v[1], 0.0, "a")?;
    let x = Dual::<2>::vars(v);
    Ok((Dual::k(1.0) / (Dual::k(1.0) + x[1] / x[0])).eval())
}

/// Notch sensitivity of Peterson, `q = 1/(1 + a/r)`.
///
/// `r` is the notch radius in m (above 0) and `a` a length of the material in m (0 or more). `a` has no
/// default: the caller gives it with its source. Result from 0 to 1.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `r` at or below 0 or `a` below 0.
///
/// ```
/// use ricemath_machdesign::fracture::notch_sensitivity_peterson;
/// assert!((notch_sensitivity_peterson(0.002, 0.0005).unwrap() - 0.8).abs() < 1e-12);
/// ```
pub fn notch_sensitivity_peterson(r: f64, a: f64) -> Result<f64, Error> {
    Ok(peterson_eval(&[r, a])?.value)
}
forms1!(
    peterson_eval,
    notch_sensitivity_peterson_u,
    notch_sensitivity_peterson_propagate,
    2,
    [r, a],
    "`notch_sensitivity_peterson`"
);

fn neuber_eval(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    check_finite(v, &["r", "rho"])?;
    all_positive(&v[..1], &["r"])?;
    at_least(v[1], 0.0, "rho")?;
    let x = Dual::<2>::vars(v);
    let s = if v[1] == 0.0 {
        // sqrt has no finite slope at 0; the slope with respect to `rho` is given as 0 there.
        Dual::k(0.0)
    } else {
        (x[1] / x[0]).sqrt()
    };
    Ok((Dual::k(1.0) / (Dual::k(1.0) + s)).eval())
}

/// Notch sensitivity of Neuber, `q = 1/(1 + sqrt(rho/r))`.
///
/// `r` is the notch radius in m (above 0) and `rho` a length of the material in m (0 or more); `rho` has no
/// default. At `rho = 0` the derivative with respect to `rho` is given as 0 (the true slope is infinite).
/// Result from 0 to 1.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `r` at or below 0 or `rho` below 0.
///
/// ```
/// use ricemath_machdesign::fracture::notch_sensitivity_neuber;
/// assert!((notch_sensitivity_neuber(0.004, 0.001).unwrap() - 2.0 / 3.0).abs() < 1e-12);
/// ```
pub fn notch_sensitivity_neuber(r: f64, rho: f64) -> Result<f64, Error> {
    Ok(neuber_eval(&[r, rho])?.value)
}
forms1!(
    neuber_eval,
    notch_sensitivity_neuber_u,
    notch_sensitivity_neuber_propagate,
    2,
    [r, rho],
    "`notch_sensitivity_neuber`"
);

// ---------------------------------------------------------------- stress intensity

fn k1_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let names = ["sigma", "a", "y"];
    check_finite(v, &names)?;
    all_positive(v, &names)?;
    let x = Dual::<3>::vars(v);
    Ok((x[2] * x[0] * (Dual::k(PI) * x[1]).sqrt()).eval())
}

/// Mode I stress intensity factor `K = Y sigma sqrt(pi a)`, in Pa sqrt(m).
///
/// `sigma` is the remote stress in Pa, `a` the crack length in m and `y` the geometry factor; all above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument at or below 0.
///
/// ```
/// use ricemath_machdesign::fracture::mode_i_stress_intensity;
/// let k = mode_i_stress_intensity(100e6, 0.001, 1.12).unwrap();
/// assert!((k - 6277590.16237).abs() < 1e-3);
/// ```
pub fn mode_i_stress_intensity(sigma: f64, a: f64, y: f64) -> Result<f64, Error> {
    Ok(k1_eval(&[sigma, a, y])?.value)
}
forms1!(
    k1_eval,
    mode_i_stress_intensity_u,
    mode_i_stress_intensity_propagate,
    3,
    [sigma, a, y],
    "`mode_i_stress_intensity`"
);

fn critical_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let names = ["kic", "sigma", "y"];
    check_finite(v, &names)?;
    all_positive(v, &names)?;
    let x = Dual::<3>::vars(v);
    let r = x[0] / (x[2] * x[1]);
    Ok((r * r / Dual::k(PI)).eval())
}

/// Critical crack length `ac = (KIc/(Y sigma))^2 / pi`, in m.
///
/// `kic` is the fracture toughness in Pa sqrt(m), `sigma` the stress in Pa, `y` the geometry factor; all above 0.
/// A constant `y` is assumed (a crack for which `Y` depends on `a` needs a root search by the caller).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument at or below 0.
///
/// ```
/// use ricemath_machdesign::fracture::critical_crack_length;
/// let a = critical_crack_length(50e6, 100e6, 1.12).unwrap();
/// assert!((a - 0.0634386731074).abs() < 1e-12);
/// ```
pub fn critical_crack_length(kic: f64, sigma: f64, y: f64) -> Result<f64, Error> {
    Ok(critical_eval(&[kic, sigma, y])?.value)
}
forms1!(
    critical_eval,
    critical_crack_length_u,
    critical_crack_length_propagate,
    3,
    [kic, sigma, y],
    "`critical_crack_length`"
);

// ---------------------------------------------------------------- Paris law

fn c_si_eval(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let names = ["c", "m"];
    check_finite(v, &names)?;
    all_positive(&v[..1], &names[..1])?;
    let x = Dual::<2>::vars(v);
    // C_SI = C 1e-3 (1e-6)^m: mm to m, and MPa to Pa for dK.
    let f = Dual::k(ratio(1, 1_000_000)).powd(x[1]);
    Ok((x[0] * Dual::k(ratio(1, 1000)) * f).eval())
}

/// Converts the Paris coefficient `C` from mm per cycle and MPa sqrt(m) to m per cycle and Pa sqrt(m):
/// `C_SI = C 1e-3 (1e-6)^m`.
///
/// `c` is above 0 and `m` is the Paris exponent. The unit of `C` depends on `m`, so the conversion needs `m`.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `c` at or below 0.
///
/// ```
/// use ricemath_machdesign::fracture::paris_c_to_si;
/// // 1e-8 mm per cycle at m = 3 is 1e-11 m per cycle and MPa sqrt(m), and 1e-29 in SI
/// let c = paris_c_to_si(1e-8, 3.0).unwrap();
/// assert!((c / 1e-29 - 1.0).abs() < 1e-12);
/// ```
pub fn paris_c_to_si(c: f64, m: f64) -> Result<f64, Error> {
    Ok(c_si_eval(&[c, m])?.value)
}
forms1!(
    c_si_eval,
    paris_c_to_si_u,
    paris_c_to_si_propagate,
    2,
    [c, m],
    "`paris_c_to_si`"
);

fn paris_eval(v: &[f64; 6]) -> Result<Eval<6>, Error> {
    let names = ["a0", "af", "delta_sigma", "y", "c", "m"];
    check_finite(v, &names)?;
    all_positive(&v[..5], &names[..5])?;
    if v[1] <= v[0] {
        return Err(oor("af"));
    }
    let x = Dual::<6>::vars(v);
    let (a0, af, ds, y, c, m) = (x[0], x[1], x[2], x[3], x[4], x[5]);
    // N = (af^e - a0^e) / (e C (Y ds)^m pi^(m/2)), e = 1 - m/2; written as
    // a0^e L expm1(e L)/(e L) / (..), L = ln(af/a0), which is stable near e = 0.
    let e = Dual::k(1.0) - m * Dual::k(ratio(1, 2));
    let l = (af / a0).ln();
    let g = (e * l).expm1_over_x();
    let num = a0.powd(e) * l * g;
    let den = c * (y * ds).powd(m) * Dual::k(PI).powd(m * Dual::k(ratio(1, 2)));
    Ok((num / den).eval())
}

/// Number of cycles to grow a crack from `a0` to `af` by `da/dN = C dK^m`, with `dK = Y delta_sigma sqrt(pi a)`
/// and a constant `Y`.
///
/// Closed form `(af^(1-m/2) - a0^(1-m/2)) / ((1 - m/2) C (Y ds)^m pi^(m/2))` for `m` not equal to 2, and
/// `ln(af/a0) / (C (Y ds)^2 pi)` for `m = 2`. Both are one expression with `expm1`, so the result is stable
/// for `m` near 2.
///
/// `a0`, `af` in m (`af` above `a0`), `delta_sigma` in Pa, `y` the geometry factor, `c` for `dK` in Pa sqrt(m)
/// and `da/dN` in m (see [`paris_c_to_si`]), `m` the exponent (any finite value). Result in cycles. The call does
/// not compare `af` with a critical length: use [`critical_crack_length`] or
/// [`paris_cycles_with_geometry`].
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `af` not above `a0` or another argument (except `m`) at or below 0.
///
/// ```
/// use ricemath_machdesign::fracture::paris_cycles;
/// let n = paris_cycles(0.001, 0.01, 100e6, 1.12, 1e-29, 3.0).unwrap();
/// assert!((n - 552793.057331).abs() < 1e-3);
/// ```
pub fn paris_cycles(
    a0: f64,
    af: f64,
    delta_sigma: f64,
    y: f64,
    c: f64,
    m: f64,
) -> Result<f64, Error> {
    Ok(paris_eval(&[a0, af, delta_sigma, y, c, m])?.value)
}
forms1!(
    paris_eval,
    paris_cycles_u,
    paris_cycles_propagate,
    6,
    [a0, af, delta_sigma, y, c, m],
    "`paris_cycles`"
);

/// Gauss-Legendre rule of 8 points on -1 to 1: nodes and weights from Newton's method on `P8`.
fn gauss_legendre_8() -> [(f64, f64); 8] {
    const N: usize = 8;
    let n = N as f64;
    let mut out = [(0.0, 0.0); N];
    for i in 0..N / 2 {
        let mut x = libm::cos(PI * (i as f64 + 0.75) / (n + 0.5));
        let mut dp = 1.0;
        for _ in 0..50 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 1..N {
                let kf = k as f64;
                let p2 = ((2.0 * kf + 1.0) * x * p1 - kf * p0) / (kf + 1.0);
                p0 = p1;
                p1 = p2;
            }
            dp = n * (x * p1 - p0) / (x * x - 1.0);
            let dx = p1 / dp;
            x -= dx;
            if dx.abs() < f64::EPSILON {
                break;
            }
        }
        let w = 2.0 / ((1.0 - x * x) * dp * dp);
        out[i] = (-x, w);
        out[N - 1 - i] = (x, w);
    }
    out
}

/// Number of cycles as [`paris_cycles`], with a geometry factor `y(a)` that depends on the crack length.
///
/// The integral of `da / (C (Y(a) ds)^m (pi a)^(m/2))` is done in `ln a` by an 8-point Gauss-Legendre rule on
/// `intervals` equal parts of `ln a0` to `ln af` (`intervals` of the caller, at least 1). `y` is a closure of the
/// caller, positive and finite on `a0` to `af`. When `kic` is `Some`, the call refuses an `af` whose
/// maximum stress intensity `Y(af) ds sqrt(pi af)` (stress ratio 0, so the maximum stress is `delta_sigma`) is
/// at or above `kic`. Plain form only: there is no `_u` form.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `af` not above `a0`, an argument at or below 0, `intervals` of 0, a value
/// of `y` that is not above 0, or `af` at or above the critical length.
///
/// ```
/// use ricemath_machdesign::fracture::{paris_cycles, paris_cycles_with_geometry};
/// let n = paris_cycles_with_geometry(0.001, 0.01, 100e6, 1e-29, 3.0, None, 4, |_a| 1.12).unwrap();
/// let r = paris_cycles(0.001, 0.01, 100e6, 1.12, 1e-29, 3.0).unwrap();
/// assert!((n / r - 1.0).abs() < 1e-12);
/// ```
pub fn paris_cycles_with_geometry(
    a0: f64,
    af: f64,
    delta_sigma: f64,
    c: f64,
    m: f64,
    kic: Option<f64>,
    intervals: usize,
    y: impl Fn(f64) -> f64,
) -> Result<f64, Error> {
    let v = [a0, af, delta_sigma, c, m];
    let names = ["a0", "af", "delta_sigma", "c", "m"];
    check_finite(&v, &names)?;
    all_positive(&v[..4], &names[..4])?;
    if af <= a0 {
        return Err(oor("af"));
    }
    if intervals == 0 {
        return Err(oor("intervals"));
    }
    if let Some(k) = kic {
        if !k.is_finite() {
            return Err(Error::NotFinite { argument: "kic" });
        }
        if k <= 0.0 {
            return Err(oor("kic"));
        }
        let yf = y(af);
        if !yf.is_finite() {
            return Err(Error::NotFinite { argument: "y" });
        }
        if yf * delta_sigma * libm::sqrt(PI * af) >= k {
            return Err(oor("af"));
        }
    }
    let (u0, u1) = (libm::log(a0), libm::log(af));
    let h = (u1 - u0) / intervals as f64;
    let rule = gauss_legendre_8();
    let mut total = 0.0;
    for j in 0..intervals {
        let mid = u0 + h * (j as f64 + 0.5);
        for (t, w) in rule {
            let a = libm::exp(mid + 0.5 * h * t);
            let ya = y(a);
            if !ya.is_finite() {
                return Err(Error::NotFinite { argument: "y" });
            }
            if ya <= 0.0 {
                return Err(oor("y"));
            }
            // da/dN = C (Y ds)^m (pi a)^(m/2); dN = a dln(a) / (da/dN)
            let rate = c * libm::pow(ya * delta_sigma, m) * libm::pow(PI * a, m * 0.5);
            total += w * 0.5 * h * a / rate;
        }
    }
    if total.is_finite() {
        Ok(total)
    } else {
        Err(Error::NotFinite { argument: "result" })
    }
}

// ---------------------------------------------------------------- multiaxial fatigue

fn criterion_eval(v: &[f64; 4], k: f64, names: &[&'static str; 4]) -> Result<Eval<4>, Error> {
    check_finite(v, names)?;
    at_least(v[0], 0.0, names[0])?;
    all_positive(&v[3..], &names[3..])?;
    let x = Dual::<4>::vars(v);
    let d = x[0] + Dual::k(k) * x[2] * x[1];
    if d.v <= 0.0 {
        return Err(oor("loads"));
    }
    Ok((x[3] / d).eval())
}

fn sines_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    criterion_eval(v, 3.0, &["tau_oct_a", "sigma_h_mean", "alpha", "beta"])
}

fn crossland_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    criterion_eval(v, 1.0, &["sqrt_j2_a", "sigma_h_max", "alpha", "beta"])
}

/// Safety factor of the Sines criterion, `n = beta / (tau_oct_a + 3 alpha sigma_h_mean)`.
///
/// `tau_oct_a` is the amplitude of the octahedral shear stress (Pa, 0 or more), `sigma_h_mean` the mean
/// hydrostatic stress (Pa, any sign; `3 sigma_h_mean` is the sum of the mean normal stresses), `alpha` the
/// coefficient of the mean stress and `beta` a stress (Pa, above 0). `beta` is a coefficient of the criterion, not
/// the endurance limit: see [`sines_beta`]. The amplitude plus the mean term must be above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `tau_oct_a` below 0, `beta` at or below 0, or a denominator at or below 0.
///
/// ```
/// use ricemath_machdesign::fracture::{sines_beta, sines_criterion};
/// let f = 300e6;
/// let tau = 2.0_f64.sqrt() / 3.0 * f; // fully reversed bending of amplitude f
/// let n = sines_criterion(tau, 0.0, 0.5, sines_beta(f).unwrap()).unwrap();
/// assert!((n - 1.0).abs() < 1e-12);
/// ```
pub fn sines_criterion(
    tau_oct_a: f64,
    sigma_h_mean: f64,
    alpha: f64,
    beta: f64,
) -> Result<f64, Error> {
    Ok(sines_eval(&[tau_oct_a, sigma_h_mean, alpha, beta])?.value)
}
forms1!(
    sines_eval,
    sines_criterion_u,
    sines_criterion_propagate,
    4,
    [tau_oct_a, sigma_h_mean, alpha, beta],
    "`sines_criterion`"
);

/// Safety factor of the Crossland criterion, `n = beta / (sqrt_j2_a + alpha sigma_h_max)`.
///
/// `sqrt_j2_a` is the amplitude of the square root of the second invariant of the stress deviator (Pa, 0 or
/// more), `sigma_h_max` the maximum hydrostatic stress in the cycle (Pa, any sign), `alpha` the coefficient and
/// `beta` a stress (Pa, above 0). See [`crossland_alpha`] for `alpha` from two fatigue limits (and `beta` is the
/// torsion limit).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `sqrt_j2_a` below 0, `beta` at or below 0, or a denominator at or below 0.
///
/// ```
/// use ricemath_machdesign::fracture::{crossland_alpha, crossland_criterion};
/// let (t, f) = (200e6, 300e6);
/// let alpha = crossland_alpha(t, f).unwrap();
/// // fully reversed bending of amplitude f: sqrt(J2a) = f/sqrt(3), hydrostatic maximum f/3
/// let n = crossland_criterion(f / 3.0_f64.sqrt(), f / 3.0, alpha, t).unwrap();
/// assert!((n - 1.0).abs() < 1e-12);
/// ```
pub fn crossland_criterion(
    sqrt_j2_a: f64,
    sigma_h_max: f64,
    alpha: f64,
    beta: f64,
) -> Result<f64, Error> {
    Ok(crossland_eval(&[sqrt_j2_a, sigma_h_max, alpha, beta])?.value)
}
forms1!(
    crossland_eval,
    crossland_criterion_u,
    crossland_criterion_propagate,
    4,
    [sqrt_j2_a, sigma_h_max, alpha, beta],
    "`crossland_criterion`"
);

fn sines_beta_eval(v: &[f64; 1]) -> Result<Eval<1>, Error> {
    check_finite(v, &["f"])?;
    all_positive(v, &["f"])?;
    let x = Dual::<1>::vars(v);
    Ok((Dual::k(2.0).sqrt() * x[0] / Dual::k(3.0)).eval())
}

/// The coefficient `beta = sqrt(2) f / 3` of the Sines criterion, for the fully reversed bending fatigue limit
/// `f` (Pa, above 0). `alpha` is an argument of [`sines_criterion`].
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `f` at or below 0.
///
/// ```
/// use ricemath_machdesign::fracture::sines_beta;
/// assert!((sines_beta(3.0).unwrap() - 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
pub fn sines_beta(f: f64) -> Result<f64, Error> {
    Ok(sines_beta_eval(&[f])?.value)
}
forms1!(
    sines_beta_eval,
    sines_beta_u,
    sines_beta_propagate,
    1,
    [f],
    "`sines_beta`"
);

fn crossland_alpha_eval(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let names = ["t", "f"];
    check_finite(v, &names)?;
    all_positive(v, &names)?;
    let x = Dual::<2>::vars(v);
    let (t, f) = (x[0], x[1]);
    Ok(((t - f / Dual::k(3.0).sqrt()) / (f / Dual::k(3.0))).eval())
}

/// The coefficient `alpha = (t - f/sqrt(3)) / (f/3)` of the Crossland criterion from the fully reversed torsion
/// limit `t` and the fully reversed bending limit `f` (Pa, both above 0). The coefficient `beta` of the same
/// criterion is `t`.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument at or below 0.
///
/// ```
/// use ricemath_machdesign::fracture::crossland_alpha;
/// let a = crossland_alpha(200e6, 300e6).unwrap();
/// assert!((a - (200e6 - 300e6 / 3.0_f64.sqrt()) / 100e6).abs() < 1e-12);
/// ```
pub fn crossland_alpha(t: f64, f: f64) -> Result<f64, Error> {
    Ok(crossland_alpha_eval(&[t, f])?.value)
}
forms1!(
    crossland_alpha_eval,
    crossland_alpha_u,
    crossland_alpha_propagate,
    2,
    [t, f],
    "`crossland_alpha`"
);
