//! Helical compression springs: shear stress, rate, solid length and surge frequency.
//!
//! Units are SI: forces in N, lengths in m, `g` (shear modulus) in Pa, `rho` in kg/m^3, frequencies in Hz.
//! `d_mean` is the mean coil diameter `D`, `d` the wire diameter, `C = D / d`. The formulas are derived again from
//! the definitions (see the expansion note). The fitted factors of the curvature of the wire are a named gap: the
//! caller gives such a factor to `helical_spring_stress_k`.
//!
//! When not to use this module: springs that buckle (long, slender springs), springs that work hot or at the
//! creep range, springs with a high cycle count that have no fatigue check, and coils that touch in service.

#![expect(clippy::similar_names, reason = "formula symbols differ by one letter")]
#![expect(clippy::too_many_arguments, reason = "formula inputs are many scalar arguments")]
#![expect(clippy::trivially_copy_pass_by_ref, reason = "trait signatures need references")]

use crate::dual::{Dual, all_positive, forms1};
use crate::error::Error;
use crate::stress::{Eval, check_finite, finish};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::PI;

/// The form of the ends of a spring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndType {
    /// Plain ends.
    Plain,
    /// Plain and ground ends.
    PlainGround,
    /// Squared ends, not ground.
    Squared,
    /// Squared and ground ends.
    SquaredGround,
}

/// How the ends of a spring are held for the surge frequency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndHold {
    /// Both ends held.
    BothHeld,
    /// One end held and one end free.
    OneFree,
}

fn factor_eval(v: &[f64; 1]) -> Result<Eval<1>, Error> {
    check_finite(v, &["c"])?;
    all_positive(v, &["c"])?;
    let c = Dual::<1>::var(0, v[0]);
    Ok(((Dual::k(2.0) * c + Dual::k(1.0)) / (Dual::k(2.0) * c)).eval())
}

/// Direct shear factor `K = (2 C + 1) / (2 C)` of a helical spring, with `C = D / d` above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `c` not above 0.
///
/// ```
/// use ricemath_machdesign::spring::helical_spring_direct_shear_factor;
/// assert_eq!(helical_spring_direct_shear_factor(8.0).unwrap(), 1.0625);
/// ```
pub fn helical_spring_direct_shear_factor(c: f64) -> Result<f64, Error> {
    Ok(factor_eval(&[c])?.value)
}
forms1!(
    factor_eval,
    helical_spring_direct_shear_factor_u,
    helical_spring_direct_shear_factor_propagate,
    1,
    [c],
    "`helical_spring_direct_shear_factor`"
);

fn stress_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    check_finite(v, &["force", "d_mean", "d"])?;
    all_positive(&v[1..], &["d_mean", "d"])?;
    let x = Dual::<3>::vars(v);
    let c = x[1] / x[2];
    let k = (Dual::k(2.0) * c + Dual::k(1.0)) / (Dual::k(2.0) * c);
    Ok((k * Dual::k(8.0) * x[0] * x[1] / (Dual::k(PI) * x[2] * x[2] * x[2])).eval())
}

/// Shear stress `tau = K 8 F D / (pi d^3)` of a helical spring with the direct shear factor
/// `K = (2 C + 1) / (2 C)`. `force` in N, `d_mean` and `d` in m (above 0). Result in Pa.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `d_mean` or `d` not above 0.
///
/// ```
/// use ricemath_machdesign::spring::helical_spring_stress;
/// let tau = helical_spring_stress(100.0, 0.016, 0.002).unwrap();
/// assert!((tau - 1.0625 * 8.0 * 100.0 * 0.016 / (std::f64::consts::PI * 8e-9)).abs() < 1.0);
/// ```
pub fn helical_spring_stress(force: f64, d_mean: f64, d: f64) -> Result<f64, Error> {
    Ok(stress_eval(&[force, d_mean, d])?.value)
}
forms1!(
    stress_eval,
    helical_spring_stress_u,
    helical_spring_stress_propagate,
    3,
    [force, d_mean, d],
    "`helical_spring_stress`"
);

fn stress_k_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_finite(v, &["force", "d_mean", "d", "k"])?;
    all_positive(&v[1..], &["d_mean", "d", "k"])?;
    let x = Dual::<4>::vars(v);
    Ok((x[3] * Dual::k(8.0) * x[0] * x[1] / (Dual::k(PI) * x[2] * x[2] * x[2])).eval())
}

/// Shear stress `tau = K 8 F D / (pi d^3)` with a factor `k` of the caller (for example a factor for the curvature
/// of the wire). `k` has no default. Units as in `helical_spring_stress`.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `d_mean`, `d` or `k` not above 0.
///
/// ```
/// use ricemath_machdesign::spring::helical_spring_stress_k;
/// let tau = helical_spring_stress_k(100.0, 0.016, 0.002, 1.0).unwrap();
/// assert!((tau - 8.0 * 100.0 * 0.016 / (std::f64::consts::PI * 8e-9)).abs() < 1.0);
/// ```
pub fn helical_spring_stress_k(force: f64, d_mean: f64, d: f64, k: f64) -> Result<f64, Error> {
    Ok(stress_k_eval(&[force, d_mean, d, k])?.value)
}
forms1!(
    stress_k_eval,
    helical_spring_stress_k_u,
    helical_spring_stress_k_propagate,
    4,
    [force, d_mean, d, k],
    "`helical_spring_stress_k`"
);

fn rate_expr<const N: usize>(g: Dual<N>, d: Dual<N>, dm: Dual<N>, na: Dual<N>) -> Dual<N> {
    d * d * d * d * g / (Dual::k(8.0) * dm * dm * dm * na)
}

fn rate_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_finite(v, &["g", "d", "d_mean", "na"])?;
    all_positive(v, &["g", "d", "d_mean", "na"])?;
    let x = Dual::<4>::vars(v);
    Ok(rate_expr(x[0], x[1], x[2], x[3]).eval())
}

/// Spring rate `k = d^4 G / (8 D^3 Na)`. `g` in Pa, `d` and `d_mean` in m, `na` the number of active coils (all
/// above 0). Result in N/m.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument not above 0.
///
/// ```
/// use ricemath_machdesign::spring::helical_spring_rate;
/// assert!((helical_spring_rate(80e9, 0.002, 0.016, 10.0).unwrap() - 3906.25).abs() < 1e-9);
/// ```
pub fn helical_spring_rate(g: f64, d: f64, d_mean: f64, na: f64) -> Result<f64, Error> {
    Ok(rate_eval(&[g, d, d_mean, na])?.value)
}
forms1!(
    rate_eval,
    helical_spring_rate_u,
    helical_spring_rate_propagate,
    4,
    [g, d, d_mean, na],
    "`helical_spring_rate`"
);

fn active_eval(end: EndType, v: &[f64; 1]) -> Result<Eval<1>, Error> {
    check_finite(v, &["nt"])?;
    let drop = match end {
        EndType::Plain => 0.0,
        EndType::PlainGround => 1.0,
        EndType::Squared | EndType::SquaredGround => 2.0,
    };
    if v[0] - drop <= 0.0 {
        return Err(Error::OutOfRange { argument: "nt" });
    }
    Ok((Dual::<1>::var(0, v[0]) - Dual::k(drop)).eval())
}

/// Active coils from the total coils `nt`: `Nt` (plain), `Nt - 1` (plain and ground), `Nt - 2` (squared, and
/// squared and ground). The result must be above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` when the result is not above 0.
///
/// ```
/// use ricemath_machdesign::spring::{helical_spring_active_coils, EndType};
/// assert_eq!(helical_spring_active_coils(EndType::SquaredGround, 12.0).unwrap(), 10.0);
/// ```
pub fn helical_spring_active_coils(end: EndType, nt: f64) -> Result<f64, Error> {
    Ok(active_eval(end, &[nt])?.value)
}

/// The low-level form of `helical_spring_active_coils`.
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn helical_spring_active_coils_propagate(
    end: EndType,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    finish(&active_eval(end, values)?, std_devs, correlation)
}

/// The form of `helical_spring_active_coils` with a standard deviation.
///
/// # Errors
/// As the `_propagate` form.
pub fn helical_spring_active_coils_u(
    end: EndType,
    nt: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    helical_spring_active_coils_propagate(end, &[nt.value()], &[nt.std_dev()], None)
        .map(|p| p.output)
}

fn solid_eval(end: EndType, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    check_finite(v, &["d", "nt"])?;
    all_positive(&v[..1], &["d"])?;
    let add = match end {
        EndType::Plain | EndType::Squared => 1.0,
        EndType::PlainGround | EndType::SquaredGround => 0.0,
    };
    if v[1] + add <= 0.0 {
        return Err(Error::OutOfRange { argument: "nt" });
    }
    let x = Dual::<2>::vars(v);
    Ok((x[0] * (x[1] + Dual::k(add))).eval())
}

/// Solid length: `d (Nt + 1)` for plain and for squared ends, `d Nt` for ground ends (plain and ground, squared
/// and ground). `d` in m (above 0), `nt` the total coils. Result in m.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `d` not above 0 or a length not above 0.
///
/// ```
/// use ricemath_machdesign::spring::{helical_spring_solid_length, EndType};
/// assert!((helical_spring_solid_length(EndType::Squared, 0.002, 10.0).unwrap() - 0.022).abs() < 1e-15);
/// ```
pub fn helical_spring_solid_length(end: EndType, d: f64, nt: f64) -> Result<f64, Error> {
    Ok(solid_eval(end, &[d, nt])?.value)
}

/// The low-level form of `helical_spring_solid_length`.
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn helical_spring_solid_length_propagate(
    end: EndType,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    finish(&solid_eval(end, values)?, std_devs, correlation)
}

/// The form of `helical_spring_solid_length` with standard deviations (inputs independent).
///
/// # Errors
/// As the `_propagate` form.
pub fn helical_spring_solid_length_u(
    end: EndType,
    d: Measured<f64>,
    nt: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    helical_spring_solid_length_propagate(
        end,
        &[d.value(), nt.value()],
        &[d.std_dev(), nt.std_dev()],
        None,
    )
    .map(|p| p.output)
}

fn surge_eval(hold: EndHold, v: &[f64; 5]) -> Result<Eval<5>, Error> {
    check_finite(v, &["g", "d", "d_mean", "na", "rho"])?;
    all_positive(v, &["g", "d", "d_mean", "na", "rho"])?;
    let x = Dual::<5>::vars(v);
    let k = rate_expr(x[0], x[1], x[2], x[3]);
    let m = Dual::k(PI * PI) * x[1] * x[1] * x[2] * x[3] * x[4] / Dual::k(4.0);
    let div = match hold {
        EndHold::BothHeld => 2.0,
        EndHold::OneFree => 4.0,
    };
    Ok(((k / m).sqrt() / Dual::k(div)).eval())
}

/// Surge frequency `f = (1/2) sqrt(k / m)` with both ends held, `(1/4) sqrt(k / m)` with one end free, with the
/// rate `k` of `helical_spring_rate` and the mass of the active coils `m = pi^2 d^2 D Na rho / 4`. `rho` in
/// kg/m^3. Result in Hz.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument not above 0.
///
/// ```
/// use ricemath_machdesign::spring::{helical_spring_surge_frequency, EndHold};
/// let f = helical_spring_surge_frequency(EndHold::BothHeld, 80e9, 0.002, 0.016, 10.0, 7850.0).unwrap();
/// assert!((f - 280.676032733).abs() < 1e-8);
/// ```
pub fn helical_spring_surge_frequency(
    hold: EndHold,
    g: f64,
    d: f64,
    d_mean: f64,
    na: f64,
    rho: f64,
) -> Result<f64, Error> {
    Ok(surge_eval(hold, &[g, d, d_mean, na, rho])?.value)
}

/// The low-level form of `helical_spring_surge_frequency`. Inputs in the order `g, d, d_mean, na, rho`.
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn helical_spring_surge_frequency_propagate(
    hold: EndHold,
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    finish(&surge_eval(hold, values)?, std_devs, correlation)
}

/// The form of `helical_spring_surge_frequency` with standard deviations (inputs independent).
///
/// # Errors
/// As the `_propagate` form.
pub fn helical_spring_surge_frequency_u(
    hold: EndHold,
    g: Measured<f64>,
    d: Measured<f64>,
    d_mean: Measured<f64>,
    na: Measured<f64>,
    rho: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    helical_spring_surge_frequency_propagate(
        hold,
        &[
            g.value(),
            d.value(),
            d_mean.value(),
            na.value(),
            rho.value(),
        ],
        &[
            g.std_dev(),
            d.std_dev(),
            d_mean.std_dev(),
            na.std_dev(),
            rho.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}
