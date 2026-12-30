//! Hertz contact of two elastic bodies: spheres and parallel cylinders.
//!
//! Units are SI: forces in N, lengths in m, moduli and pressures in Pa. A diameter is `Some(d)` for a body with a
//! convex surface, a negative `d` for a socket (a concave surface) and `None` for a flat body. In the low-level
//! `_propagate` form the diameter of a flat body is `f64::INFINITY`.
//! The formulas are derived again from the Hertz theory (see the expansion note of this module).
//!
//! When not to use this module: plastic contact (the pressure is near the yield strength of the softer body),
//! rough or lubricated surfaces with a thin film, and contact patches that are not small against the bodies.

#![expect(
    clippy::indexing_slicing,
    reason = "array indices are checked or fixed by the formula"
)]
#![expect(
    clippy::needless_pass_by_value,
    reason = "the form of the formula is kept"
)]

use crate::dual::{Dual, all_positive};
use crate::error::Error;
use crate::exact::ratio;
use crate::stress::{Eval, check_finite, finish, not_nan};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::PI;

/// The result of `hertz_sphere_contact`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HertzSphere<T = f64> {
    /// Radius of the contact circle, m.
    pub a: T,
    /// Largest contact pressure, Pa.
    pub p_max: T,
    /// Approach of the two bodies, m.
    pub approach: T,
}

/// The result of `hertz_cylinder_contact`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HertzCylinder<T = f64> {
    /// Half width of the contact strip, m.
    pub b: T,
    /// Largest contact pressure, Pa.
    pub p_max: T,
}

const NAMES: [&str; 7] = ["force", "e1", "nu1", "d1", "e2", "nu2", "d2"];

/// 1/E* and 1/d of the pair, with the input checks.
fn pair(v: &[f64]) -> Result<(Dual<8>, Dual<8>), Error> {
    check_finite(&v[..3], &NAMES[..3])?;
    if v[3].is_nan() || v[6].is_nan() {
        return Err(Error::NotFinite { argument: "d1" });
    }
    check_finite(&v[4..6], &NAMES[4..6])?;
    all_positive(&[v[0], v[1], v[4]], &["force", "e1", "e2"])?;
    for (nu, name) in [(v[2], "nu1"), (v[5], "nu2")] {
        if nu <= -1.0 || nu > 0.5 {
            return Err(Error::OutOfRange { argument: name });
        }
    }
    let x: [Dual<8>; 8] = Dual::vars(&[
        v[0],
        v[1],
        v[2],
        v[3],
        v[4],
        v[5],
        v[6],
        v.get(7).copied().unwrap_or(1.0),
    ]);
    let one = Dual::<8>::k(1.0);
    let u = (one - x[2] * x[2]) / x[1] + (one - x[5] * x[5]) / x[4];
    let inv_d = |d: Dual<8>, name: &'static str| -> Result<Dual<8>, Error> {
        if d.v.is_infinite() && d.v > 0.0 {
            Ok(Dual::k(0.0))
        } else if d.v == 0.0 || d.v.is_infinite() {
            Err(Error::OutOfRange { argument: name })
        } else {
            Ok(d.inv())
        }
    };
    let w = inv_d(x[3], "d1")? + inv_d(x[6], "d2")?;
    if w.v <= 0.0 {
        return Err(Error::OutOfRange { argument: "d1" });
    }
    Ok((u, w))
}

fn sphere_eval(v: &[f64; 7]) -> Result<[Eval<8>; 3], Error> {
    let (u, w) = pair(v)?;
    let f = Dual::<8>::var(0, v[0]);
    let a = (Dual::k(3.0) * f * u / (Dual::k(8.0) * w)).pow(ratio(1, 3));
    let p = Dual::k(3.0) * f / (Dual::k(2.0 * PI) * a * a);
    let ap = Dual::k(2.0) * a * a * w;
    Ok([a.eval(), p.eval(), ap.eval()])
}

fn cylinder_eval(v: &[f64; 8]) -> Result<[Eval<8>; 2], Error> {
    all_positive(&[v[7]], &["length"])?;
    let (u, w) = pair(v)?;
    let f = Dual::<8>::var(0, v[0]);
    let l = Dual::<8>::var(7, v[7]);
    let b = (Dual::k(2.0) * f * u / (Dual::k(PI) * l * w)).sqrt();
    let p = Dual::k(2.0) * f / (Dual::k(PI) * b * l);
    Ok([b.eval(), p.eval()])
}

fn trim7(e: Eval<8>) -> Eval<7> {
    Eval {
        value: e.value,
        grad: core::array::from_fn(|i| e.grad[i]),
        seams: crate::stress::no_seam(),
    }
}

fn flat(d: Option<f64>) -> f64 {
    d.unwrap_or(f64::INFINITY)
}

/// Hertz contact of two spheres (or a sphere and a flat body or a socket).
///
/// `1/E* = (1 - nu1^2)/E1 + (1 - nu2^2)/E2`, `1/d = 1/d1 + 1/d2`, `a = (3 F d / (8 E*))^(1/3)`,
/// `p_max = 3 F / (2 pi a^2)`, `approach = 2 a^2 / d`. `force` in N, above 0; `e` in Pa, above 0; `nu` above -1 and
/// at most 0.5; a diameter in m, not 0 (`None` is flat, negative is a socket); the sum `1/d1 + 1/d2` must be above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::contact::hertz_sphere_contact;
/// let h = hertz_sphere_contact(1000.0, 200e9, 0.3, Some(0.02), 200e9, 0.3, Some(0.02)).unwrap();
/// assert!((h.a - 0.000324357705836).abs() < 1e-14);
/// ```
pub fn hertz_sphere_contact(
    force: f64,
    e1: f64,
    nu1: f64,
    d1: Option<f64>,
    e2: f64,
    nu2: f64,
    d2: Option<f64>,
) -> Result<HertzSphere, Error> {
    let r = sphere_eval(&[force, e1, nu1, flat(d1), e2, nu2, flat(d2)])?;
    not_nan(&[r[0].value, r[1].value, r[2].value])?;
    Ok(HertzSphere {
        a: r[0].value,
        p_max: r[1].value,
        approach: r[2].value,
    })
}

/// The low-level form of `hertz_sphere_contact`: correlated inputs and one gradient for each output. Inputs in the
/// order `force, e1, nu1, d1, e2, nu2, d2`; the diameter of a flat body is `f64::INFINITY` (its derivative is 0).
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn hertz_sphere_contact_propagate(
    values: &[f64; 7],
    std_devs: &[f64; 7],
    correlation: Option<&[[f64; 7]; 7]>,
) -> Result<HertzSphere<Propagated<f64, 7>>, UncertainError> {
    let r = sphere_eval(values)?;
    let [a, p, ap] = r.map(trim7);
    Ok(HertzSphere {
        a: finish(&a, std_devs, correlation)?,
        p_max: finish(&p, std_devs, correlation)?,
        approach: finish(&ap, std_devs, correlation)?,
    })
}

/// The form of `hertz_sphere_contact` with standard deviations (inputs independent). A flat body is `None`.
///
/// # Errors
/// As the `_propagate` form.
pub fn hertz_sphere_contact_u(
    force: Measured<f64>,
    e1: Measured<f64>,
    nu1: Measured<f64>,
    d1: Option<Measured<f64>>,
    e2: Measured<f64>,
    nu2: Measured<f64>,
    d2: Option<Measured<f64>>,
) -> Result<HertzSphere<Uncertain<f64>>, UncertainError> {
    let m = |d: Option<Measured<f64>>| d.map_or((f64::INFINITY, 0.0), |x| (x.value(), x.std_dev()));
    let (d1v, d1s) = m(d1);
    let (d2v, d2s) = m(d2);
    let p = hertz_sphere_contact_propagate(
        &[
            force.value(),
            e1.value(),
            nu1.value(),
            d1v,
            e2.value(),
            nu2.value(),
            d2v,
        ],
        &[
            force.std_dev(),
            e1.std_dev(),
            nu1.std_dev(),
            d1s,
            e2.std_dev(),
            nu2.std_dev(),
            d2s,
        ],
        None,
    )?;
    Ok(HertzSphere {
        a: p.a.output,
        p_max: p.p_max.output,
        approach: p.approach.output,
    })
}

/// Hertz contact of two parallel cylinders (or a cylinder and a flat body or a groove) of length `length`.
///
/// `b = sqrt(2 F d / (pi L E*))`, `p_max = 2 F / (pi b L)`; `E*` and `d` as in `hertz_sphere_contact`.
/// `length` in m, above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::contact::hertz_cylinder_contact;
/// let h = hertz_cylinder_contact(5000.0, 200e9, 0.3, Some(0.04), 200e9, 0.3, Some(0.04), 0.05).unwrap();
/// assert!((h.b - 0.000107640512155).abs() < 1e-14);
/// ```
pub fn hertz_cylinder_contact(
    force: f64,
    e1: f64,
    nu1: f64,
    d1: Option<f64>,
    e2: f64,
    nu2: f64,
    d2: Option<f64>,
    length: f64,
) -> Result<HertzCylinder, Error> {
    let r = cylinder_eval(&[force, e1, nu1, flat(d1), e2, nu2, flat(d2), length])?;
    not_nan(&[r[0].value, r[1].value])?;
    Ok(HertzCylinder {
        b: r[0].value,
        p_max: r[1].value,
    })
}

/// The low-level form of `hertz_cylinder_contact`. Inputs in the order `force, e1, nu1, d1, e2, nu2, d2, length`;
/// the diameter of a flat body is `f64::INFINITY`.
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn hertz_cylinder_contact_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<HertzCylinder<Propagated<f64, 8>>, UncertainError> {
    let r = cylinder_eval(values)?;
    Ok(HertzCylinder {
        b: finish(&r[0], std_devs, correlation)?,
        p_max: finish(&r[1], std_devs, correlation)?,
    })
}

/// The form of `hertz_cylinder_contact` with standard deviations (inputs independent). A flat body is `None`.
///
/// # Errors
/// As the `_propagate` form.
pub fn hertz_cylinder_contact_u(
    force: Measured<f64>,
    e1: Measured<f64>,
    nu1: Measured<f64>,
    d1: Option<Measured<f64>>,
    e2: Measured<f64>,
    nu2: Measured<f64>,
    d2: Option<Measured<f64>>,
    length: Measured<f64>,
) -> Result<HertzCylinder<Uncertain<f64>>, UncertainError> {
    let m = |d: Option<Measured<f64>>| d.map_or((f64::INFINITY, 0.0), |x| (x.value(), x.std_dev()));
    let (d1v, d1s) = m(d1);
    let (d2v, d2s) = m(d2);
    let p = hertz_cylinder_contact_propagate(
        &[
            force.value(),
            e1.value(),
            nu1.value(),
            d1v,
            e2.value(),
            nu2.value(),
            d2v,
            length.value(),
        ],
        &[
            force.std_dev(),
            e1.std_dev(),
            nu1.std_dev(),
            d1s,
            e2.std_dev(),
            nu2.std_dev(),
            d2s,
            length.std_dev(),
        ],
        None,
    )?;
    Ok(HertzCylinder {
        b: p.b.output,
        p_max: p.p_max.output,
    })
}
