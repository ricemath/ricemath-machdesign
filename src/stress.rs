//! Stress transformation, principal stresses and static failure criteria.
//!
//! Units are SI (Pa) and angles are in radians. A tension is positive. The strengths `sut` and `suc` are
//! positive numbers. Each formula is derived again from its definition (see the expansion note of this module).
//!
//! A function that gives one number has the forms `name`, `name_u` and `name_propagate`. A function that gives
//! several numbers has the forms `name` and `name_u` (the `Propagated` type holds one output). No function of this
//! module uses a setting, so there is no `_with` form.
//!
//! Where two parts of a criterion meet, the derivative of a `_propagate` form is the derivative of the part that
//! the function used, and the result has the warning `near_limit` when the seam is within 2 standard deviations.
//!
//! When not to use this module: a part with a notch or a crack, a material that creeps, or a load that changes
//! with time (see the modules `fatigue` and `fracture`).

#![expect(
    clippy::indexing_slicing,
    reason = "array indices are checked or fixed by the formula"
)]
#![expect(clippy::similar_names, reason = "formula symbols differ by one letter")]
#![expect(clippy::doc_markdown, reason = "the form of the formula is kept")]
#![expect(clippy::manual_midpoint, reason = "the form of the formula is kept")]
#![expect(clippy::needless_range_loop, reason = "index loops mirror the formula")]

use crate::error::Error;
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

/// The six components of a stress tensor in Pa. A tension is positive.
///
/// ```
/// use ricemath_machdesign::stress::StressTensor3D;
/// let t = StressTensor3D { xx: 1.0, yy: 0.0, zz: 0.0, xy: 0.0, yz: 0.0, zx: 0.0 };
/// assert_eq!(t.xx, 1.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StressTensor3D<T = f64> {
    /// Normal stress in x.
    pub xx: T,
    /// Normal stress in y.
    pub yy: T,
    /// Normal stress in z.
    pub zz: T,
    /// Shear stress in the xy plane.
    pub xy: T,
    /// Shear stress in the yz plane.
    pub yz: T,
    /// Shear stress in the zx plane.
    pub zx: T,
}

impl<T: Copy> StressTensor3D<T> {
    fn to_array(self) -> [T; 6] {
        [self.xx, self.yy, self.zz, self.xy, self.yz, self.zx]
    }
}

/// The outcome of a safety factor: a number, or "no load" when the stress is 0 (the factor is infinite).
///
/// ```
/// use ricemath_machdesign::stress::{tresca_safety_factor, SafetyFactor};
/// assert_eq!(tresca_safety_factor(0.0, 0.0, 0.0, 250e6).unwrap(), SafetyFactor::NoLoad);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum SafetyFactor {
    /// The safety factor.
    Finite(f64),
    /// The stress is 0: there is no load and no limit.
    NoLoad,
}

/// Result of `stress_transform_2d`: the stresses on the turned axes (generic over number or uncertain number).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D<T = f64> {
    /// Normal stress on the turned x axis, Pa.
    pub sigma_x: T,
    /// Normal stress on the turned y axis, Pa.
    pub sigma_y: T,
    /// Shear stress on the turned axes, Pa.
    pub tau: T,
}

/// Result of `mohr_circle_2d`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MohrCircle2D<T = f64> {
    /// Centre of the circle, (sx + sy)/2, Pa.
    pub centre: T,
    /// Radius, Pa.
    pub radius: T,
    /// Larger principal stress, Pa.
    pub sigma_1: T,
    /// Smaller principal stress, Pa.
    pub sigma_2: T,
    /// Largest in-plane shear stress (the radius), Pa.
    pub tau_max: T,
    /// Angle from the x axis to the axis of `sigma_1`, rad. 0 when the radius is 0.
    pub theta_p: T,
}

/// The three invariants of a stress tensor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Invariants<T = f64> {
    /// I1, Pa.
    pub i1: T,
    /// I2, Pa^2.
    pub i2: T,
    /// I3, Pa^3.
    pub i3: T,
}

// ---------------------------------------------------------------- engine

// Numerical tolerances of checks; they are not physical values and no paper gave them.
const TOL_CORR: f64 = 1e-12; // exact-ok: tolerance of the correlation checks
const TOL_REL: f64 = 1e-9; // exact-ok: relative tolerance of the checks
const TOL_JACOBI: f64 = 1e-34; // exact-ok: stop of the Jacobi sweeps (squared relative size)

pub(crate) struct Eval<const N: usize> {
    pub(crate) value: f64,
    pub(crate) grad: [f64; N],
    /// Seams: (distance g, gradient of g, name). A seam is where g = 0; `INFINITY` means none.
    pub(crate) seams: [(f64, [f64; N], &'static str); 2],
}

impl<const N: usize> Eval<N> {
    /// The value of a plain call: a NaN result (for example from an overflow) is an error.
    pub(crate) fn scalar(&self) -> Result<f64, Error> {
        if self.value.is_nan() {
            return Err(Error::NotFinite { argument: "result" });
        }
        Ok(self.value)
    }
}

/// A NaN in a result of a plain call (for example from an overflow) is an error.
pub(crate) fn not_nan(values: &[f64]) -> Result<(), Error> {
    if values.iter().any(|v| v.is_nan()) {
        return Err(Error::NotFinite { argument: "result" });
    }
    Ok(())
}

pub(crate) fn no_seam<const N: usize>() -> [(f64, [f64; N], &'static str); 2] {
    [(f64::INFINITY, [0.0; N], ""); 2]
}

pub(crate) fn check_finite(values: &[f64], names: &[&'static str]) -> Result<(), Error> {
    for (v, n) in values.iter().zip(names) {
        if !v.is_finite() {
            return Err(Error::NotFinite { argument: n });
        }
    }
    Ok(())
}

fn variance<const N: usize>(g: &[f64; N], u: &[f64; N], r: Option<&[[f64; N]; N]>) -> f64 {
    let mut s = 0.0;
    for i in 0..N {
        for j in 0..N {
            let rij = match r {
                Some(m) => m[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            s += g[i] * g[j] * u[i] * u[j] * rij;
        }
    }
    libm::sqrt(s.max(0.0))
}

fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if (r[i][i] - 1.0).abs() > TOL_CORR {
            return bad("has a diagonal other than 1");
        }
        for j in 0..N {
            if !r[i][j].is_finite()
                || (r[i][j] - r[j][i]).abs() > TOL_CORR
                || r[i][j].abs() > 1.0 + TOL_CORR
            {
                return bad("is not symmetric or has an entry outside -1 to 1");
            }
        }
    }
    // Cholesky test for positive semidefinite (small tolerance).
    let mut l = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut s = r[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k];
            }
            if i == j {
                if s < -TOL_REL {
                    return bad("is not positive semidefinite");
                }
                l[i][i] = libm::sqrt(s.max(0.0));
            } else if l[j][j] > TOL_REL {
                l[i][j] = s / l[j][j];
            } else if s.abs() > TOL_REL {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}

pub(crate) fn finish<const N: usize>(
    ev: &Eval<N>,
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
) -> Result<Propagated<f64, N>, UncertainError> {
    for &s in std_devs {
        if !(s.is_finite() && s >= 0.0) {
            return Err(UncertainError::BadStdDev { input: "" });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    if ev.value.is_infinite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "no load",
        }));
    }
    if !ev.value.is_finite() {
        return Err(Error::NotFinite { argument: "result" }.into());
    }
    if ev.grad.iter().any(|g| !g.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the derivative is not finite at this point",
        }));
    }
    let sd = variance(&ev.grad, std_devs, correlation);
    let mut warning = None;
    for (g, gg, name) in &ev.seams {
        if g.is_finite() && g.abs() <= 2.0 * variance(gg, std_devs, correlation) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    Ok(Propagated {
        output: Uncertain {
            value: ev.value,
            std_dev: sd,
            warning,
        },
        gradient: ev.grad,
    })
}

/// Generates the `_u` and `_propagate` forms of a function with one output.
macro_rules! forms {
    ($eval:ident, $u:ident, $prop:ident, $n:literal, [$($a:ident),+], $what:literal) => {
        #[doc = concat!("The low-level form of ", $what, ": correlated inputs and the gradient.")]
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Unavailable` (no load, or no finite derivative) and the plain errors.
        pub fn $prop(
            values: &[f64; $n],
            std_devs: &[f64; $n],
            correlation: Option<&[[f64; $n]; $n]>,
        ) -> Result<Propagated<f64, $n>, UncertainError> {
            let ev = $eval(values)?;
            finish(&ev, std_devs, correlation)
        }

        #[doc = concat!("The form of ", $what, " with a standard deviation (inputs independent).")]
        ///
        /// # Errors
        /// As the `_propagate` form.
        pub fn $u($($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            $prop(&[$($a.value()),+], &[$($a.std_dev()),+], None).map(|p| p.output)
        }
    };
}

// ------------------------------------------------------- 2D transformation

fn transform_parts(sx: f64, sy: f64, txy: f64, theta: f64) -> Result<[(f64, [f64; 4]); 3], Error> {
    check_finite(
        &[sx, sy, txy, theta],
        &["sigma_x", "sigma_y", "tau_xy", "theta"],
    )?;
    let (s, c) = (libm::sin(2.0 * theta), libm::cos(2.0 * theta));
    let d = (sx - sy) / 2.0;
    let x = (sx + sy) / 2.0 + d * c + txy * s;
    let tau = -d * s + txy * c;
    Ok([
        (x, [0.5 + 0.5 * c, 0.5 - 0.5 * c, s, 2.0 * tau]),
        (sx + sy - x, [0.5 - 0.5 * c, 0.5 + 0.5 * c, -s, -2.0 * tau]),
        (tau, [-0.5 * s, 0.5 * s, c, -(x - (sx + sy - x))]),
    ])
}

/// Stresses on axes turned by `theta` (rad, counter-clockwise).
///
/// sigma_x' = (sx + sy)/2 + (sx - sy)/2 cos 2t + txy sin 2t; sigma_y' = sx + sy - sigma_x';
/// tau' = -(sx - sy)/2 sin 2t + txy cos 2t. Inputs in Pa. Valid for all finite inputs.
///
/// # Errors
/// `NotFinite` for an input that is not finite.
///
/// ```
/// use ricemath_machdesign::stress::stress_transform_2d;
/// let r = stress_transform_2d(100e6, 0.0, 0.0, core::f64::consts::FRAC_PI_2).unwrap();
/// assert!((r.sigma_x).abs() < 1e-6 && (r.sigma_y - 100e6).abs() < 1e-6);
/// ```
pub fn stress_transform_2d(
    sigma_x: f64,
    sigma_y: f64,
    tau_xy: f64,
    theta: f64,
) -> Result<Transform2D, Error> {
    let p = transform_parts(sigma_x, sigma_y, tau_xy, theta)?;
    not_nan(&[p[0].0, p[1].0, p[2].0])?;
    Ok(Transform2D {
        sigma_x: p[0].0,
        sigma_y: p[1].0,
        tau: p[2].0,
    })
}

/// The form of `stress_transform_2d` with standard deviations (inputs independent, exact derivatives).
///
/// # Errors
/// `Plain(NotFinite)` for an input that is not finite.
pub fn stress_transform_2d_u(
    sigma_x: Measured<f64>,
    sigma_y: Measured<f64>,
    tau_xy: Measured<f64>,
    theta: Measured<f64>,
) -> Result<Transform2D<Uncertain<f64>>, UncertainError> {
    let p = transform_parts(
        sigma_x.value(),
        sigma_y.value(),
        tau_xy.value(),
        theta.value(),
    )?;
    let u = [
        sigma_x.std_dev(),
        sigma_y.std_dev(),
        tau_xy.std_dev(),
        theta.std_dev(),
    ];
    let one = |(value, g): (f64, [f64; 4])| Uncertain {
        value,
        std_dev: variance(&g, &u, None),
        warning: None,
    };
    Ok(Transform2D {
        sigma_x: one(p[0]),
        sigma_y: one(p[1]),
        tau: one(p[2]),
    })
}

// ------------------------------------------------------------- Mohr circle

/// Mohr circle of a plane stress state: centre, radius, principal stresses, `tau_max` and `theta_p`.
///
/// radius R = hypot((sx - sy)/2, txy); `theta_p` = atan2(2 txy, sx - sy)/2, and 0 when R is 0.
///
/// # Errors
/// `NotFinite` for an input that is not finite.
///
/// ```
/// use ricemath_machdesign::stress::mohr_circle_2d;
/// let m = mohr_circle_2d(80e6, -20e6, 0.0).unwrap();
/// assert!((m.radius - 50e6).abs() < 1e-6 && (m.sigma_1 - 80e6).abs() < 1e-6);
/// ```
pub fn mohr_circle_2d(sigma_x: f64, sigma_y: f64, tau_xy: f64) -> Result<MohrCircle2D, Error> {
    check_finite(
        &[sigma_x, sigma_y, tau_xy],
        &["sigma_x", "sigma_y", "tau_xy"],
    )?;
    let centre = (sigma_x + sigma_y) / 2.0;
    let radius = libm::hypot((sigma_x - sigma_y) / 2.0, tau_xy);
    let theta_p = if radius == 0.0 {
        0.0
    } else {
        libm::atan2(2.0 * tau_xy, sigma_x - sigma_y) / 2.0
    };
    not_nan(&[centre, radius, theta_p])?;
    Ok(MohrCircle2D {
        centre,
        radius,
        sigma_1: centre + radius,
        sigma_2: centre - radius,
        tau_max: radius,
        theta_p,
    })
}

/// The form of `mohr_circle_2d` with standard deviations. An output with no finite derivative (the radius,
/// the principal stresses, `tau_max` and `theta_p` at radius 0) is `Unavailable` when an input has a
/// standard deviation above 0.
///
/// # Errors
/// `Plain(NotFinite)` for an input that is not finite.
pub fn mohr_circle_2d_u(
    sigma_x: Measured<f64>,
    sigma_y: Measured<f64>,
    tau_xy: Measured<f64>,
) -> Result<MohrCircle2D<Field<f64>>, UncertainError> {
    let m = mohr_circle_2d(sigma_x.value(), sigma_y.value(), tau_xy.value())?;
    let u = [sigma_x.std_dev(), sigma_y.std_dev(), tau_xy.std_dev()];
    let any_sd = u.iter().any(|&s| s > 0.0);
    let (a, t, r) = (
        (sigma_x.value() - sigma_y.value()) / 2.0,
        tau_xy.value(),
        m.radius,
    );
    let field = |value: f64, g: [f64; 3], needs_r: bool| -> Field<f64> {
        if needs_r && r == 0.0 && any_sd {
            return Err(Unavailable {
                reason: "the derivative is not finite at radius 0",
            });
        }
        let g = if needs_r && r == 0.0 { [0.0; 3] } else { g };
        Ok(Uncertain {
            value,
            std_dev: variance(&g, &u, None),
            warning: None,
        })
    };
    let (dr, dth) = if r == 0.0 {
        ([0.0; 3], [0.0; 3])
    } else {
        let den = 4.0 * a * a + 4.0 * t * t; // (sx - sy)^2 + 4 t^2, with a = (sx - sy)/2
        (
            [a / (2.0 * r), -a / (2.0 * r), t / r],
            [-t / den, t / den, 2.0 * a / den],
        )
    };
    let plus = [0.5 + dr[0], 0.5 + dr[1], dr[2]];
    let minus = [0.5 - dr[0], 0.5 - dr[1], -dr[2]];
    Ok(MohrCircle2D {
        centre: field(m.centre, [0.5, 0.5, 0.0], false),
        radius: field(m.radius, dr, true),
        sigma_1: field(m.sigma_1, plus, true),
        sigma_2: field(m.sigma_2, minus, true),
        tau_max: field(m.tau_max, dr, true),
        theta_p: field(m.theta_p, dth, true),
    })
}

// -------------------------------------------------------------- 3D states

fn invariants_parts(t: &[f64; 6]) -> [(f64, [f64; 6]); 3] {
    let [xx, yy, zz, xy, yz, zx] = *t;
    [
        (xx + yy + zz, [1.0, 1.0, 1.0, 0.0, 0.0, 0.0]),
        (
            xx * yy + yy * zz + zz * xx - xy * xy - yz * yz - zx * zx,
            [yy + zz, xx + zz, xx + yy, -2.0 * xy, -2.0 * yz, -2.0 * zx],
        ),
        (
            xx * yy * zz + 2.0 * xy * yz * zx - xx * yz * yz - yy * zx * zx - zz * xy * xy,
            [
                yy * zz - yz * yz,
                xx * zz - zx * zx,
                xx * yy - xy * xy,
                2.0 * yz * zx - 2.0 * zz * xy,
                2.0 * xy * zx - 2.0 * xx * yz,
                2.0 * xy * yz - 2.0 * yy * zx,
            ],
        ),
    ]
}

const TENSOR_NAMES: [&str; 6] = ["xx", "yy", "zz", "xy", "yz", "zx"];

/// The invariants I1, I2 and I3 of a stress tensor (Pa, Pa^2, Pa^3).
///
/// I1 = trace; I2 = xx yy + yy zz + zz xx - xy^2 - yz^2 - zx^2; I3 = determinant.
///
/// # Errors
/// `NotFinite` for a component that is not finite.
///
/// ```
/// use ricemath_machdesign::stress::{stress_invariants_3d, StressTensor3D};
/// let t = StressTensor3D { xx: 3.0, yy: 2.0, zz: 1.0, xy: 0.0, yz: 0.0, zx: 0.0 };
/// let i = stress_invariants_3d(&t).unwrap();
/// assert_eq!((i.i1, i.i2, i.i3), (6.0, 11.0, 6.0));
/// ```
pub fn stress_invariants_3d(tensor: &StressTensor3D) -> Result<Invariants, Error> {
    let a = tensor.to_array();
    check_finite(&a, &TENSOR_NAMES)?;
    let p = invariants_parts(&a);
    not_nan(&[p[0].0, p[1].0, p[2].0])?;
    Ok(Invariants {
        i1: p[0].0,
        i2: p[1].0,
        i3: p[2].0,
    })
}

/// The form of `stress_invariants_3d` with standard deviations (components independent).
///
/// # Errors
/// `Plain(NotFinite)` for a component that is not finite.
pub fn stress_invariants_3d_u(
    tensor: &StressTensor3D<Measured<f64>>,
) -> Result<Invariants<Uncertain<f64>>, UncertainError> {
    let a = tensor.to_array();
    let v = a.map(|m| m.value());
    let u = a.map(|m| m.std_dev());
    check_finite(&v, &TENSOR_NAMES)?;
    let p = invariants_parts(&v);
    let one = |(value, g): (f64, [f64; 6])| Uncertain {
        value,
        std_dev: variance(&g, &u, None),
        warning: None,
    };
    Ok(Invariants {
        i1: one(p[0]),
        i2: one(p[1]),
        i3: one(p[2]),
    })
}

/// Eigen-decomposition of a symmetric 3x3 matrix by cyclic Jacobi rotations.
/// Returns the eigenvalues from large to small and the unit eigenvector of each.
fn jacobi3(t: &[f64; 6]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut a = [[t[0], t[3], t[5]], [t[3], t[1], t[4]], [t[5], t[4], t[2]]];
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..60 {
        let off = a[0][1] * a[0][1] + a[1][2] * a[1][2] + a[0][2] * a[0][2];
        let diag = a[0][0] * a[0][0] + a[1][1] * a[1][1] + a[2][2] * a[2][2];
        if off <= TOL_JACOBI * diag || off == 0.0 {
            break;
        }
        for (p, q) in [(0, 1), (1, 2), (0, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let tt = theta.signum() / (theta.abs() + libm::sqrt(theta * theta + 1.0));
            let tt = if theta == 0.0 { 1.0 } else { tt };
            let c = 1.0 / libm::sqrt(tt * tt + 1.0);
            let s = tt * c;
            for k in 0..3 {
                let (akp, akq) = (a[k][p], a[k][q]);
                a[k][p] = c * akp - s * akq;
                a[k][q] = s * akp + c * akq;
            }
            for k in 0..3 {
                let (apk, aqk) = (a[p][k], a[q][k]);
                a[p][k] = c * apk - s * aqk;
                a[q][k] = s * apk + c * aqk;
            }
            for row in &mut v {
                let (vp, vq) = (row[p], row[q]);
                row[p] = c * vp - s * vq;
                row[q] = s * vp + c * vq;
            }
        }
    }
    let mut idx = [0usize, 1, 2];
    let w = [a[0][0], a[1][1], a[2][2]];
    for i in 0..3 {
        for j in 0..2 - i {
            if w[idx[j]] < w[idx[j + 1]] {
                idx.swap(j, j + 1);
            }
        }
    }
    let vec = |k: usize| [v[0][idx[k]], v[1][idx[k]], v[2][idx[k]]];
    ([w[idx[0]], w[idx[1]], w[idx[2]]], [vec(0), vec(1), vec(2)])
}

/// The three principal stresses of a stress tensor, from large to small (Pa).
///
/// A Jacobi rotation method finds the eigenvalues; it keeps its digits when two roots are close, which the
/// trigonometric solution of the cubic does not.
///
/// # Errors
/// `NotFinite` for a component that is not finite.
///
/// ```
/// use ricemath_machdesign::stress::{principal_stresses_3d, StressTensor3D};
/// let t = StressTensor3D { xx: 1.0, yy: 3.0, zz: 2.0, xy: 0.0, yz: 0.0, zx: 0.0 };
/// assert_eq!(principal_stresses_3d(&t).unwrap(), [3.0, 2.0, 1.0]);
/// ```
pub fn principal_stresses_3d(tensor: &StressTensor3D) -> Result<[f64; 3], Error> {
    let a = tensor.to_array();
    check_finite(&a, &TENSOR_NAMES)?;
    let s = jacobi3(&a).0;
    not_nan(&s)?;
    Ok(s)
}

/// The form of `principal_stresses_3d` with standard deviations (components independent).
///
/// d(sigma_i)/d(component) comes from the unit eigenvector of sigma_i. When two principal stresses are equal
/// (relative gap below 1e-9) the derivative is not defined and the output is `Unavailable` when a component
/// has a standard deviation above 0.
///
/// # Errors
/// `Plain(NotFinite)` for a component that is not finite.
pub fn principal_stresses_3d_u(
    tensor: &StressTensor3D<Measured<f64>>,
) -> Result<[Field<f64>; 3], UncertainError> {
    let a = tensor.to_array();
    let v = a.map(|m| m.value());
    let u = a.map(|m| m.std_dev());
    check_finite(&v, &TENSOR_NAMES)?;
    let (w, e) = jacobi3(&v);
    let scale = w[0].abs().max(w[2].abs());
    let any_sd = u.iter().any(|&s| s > 0.0);
    let out = |k: usize| -> Field<f64> {
        let near = |j: usize| (w[k] - w[j]).abs() <= TOL_REL * scale;
        let degenerate = (k > 0 && near(k - 1)) || (k < 2 && near(k + 1));
        if degenerate && any_sd {
            return Err(Unavailable {
                reason: "two principal stresses are equal",
            });
        }
        let x = e[k];
        let g = [
            x[0] * x[0],
            x[1] * x[1],
            x[2] * x[2],
            2.0 * x[0] * x[1],
            2.0 * x[1] * x[2],
            2.0 * x[2] * x[0],
        ];
        Ok(Uncertain {
            value: w[k],
            std_dev: variance(&g, &u, None),
            warning: None,
        })
    };
    Ok([out(0), out(1), out(2)])
}

// ------------------------------------------------------ equivalent stresses

fn names3(a: &'static str) -> [&'static str; 3] {
    [a, "sigma_2", "sigma_3"]
}

fn octahedral_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    check_finite(v, &names3("sigma_1"))?;
    let [s1, s2, s3] = *v;
    let q = (s1 - s2) * (s1 - s2) + (s2 - s3) * (s2 - s3) + (s3 - s1) * (s3 - s1);
    let r = libm::sqrt(q);
    let k = 6.0 * r;
    Ok(Eval {
        value: r / 3.0,
        grad: [
            2.0 * (2.0 * s1 - s2 - s3) / k,
            2.0 * (2.0 * s2 - s1 - s3) / k,
            2.0 * (2.0 * s3 - s1 - s2) / k,
        ],
        seams: no_seam(),
    })
}

/// Octahedral shear stress sqrt((s1 - s2)^2 + (s2 - s3)^2 + (s3 - s1)^2) / 3 (Pa) from the principal stresses.
///
/// # Errors
/// `NotFinite` for an input that is not finite.
///
/// ```
/// use ricemath_machdesign::stress::octahedral_shear_stress;
/// let t = octahedral_shear_stress(3.0, 0.0, 0.0).unwrap();
/// assert!((t - 2.0_f64.sqrt()).abs() < 1e-9);
/// ```
pub fn octahedral_shear_stress(s1: f64, s2: f64, s3: f64) -> Result<f64, Error> {
    Ok(octahedral_eval(&[s1, s2, s3])?.scalar()?)
}
forms!(
    octahedral_eval,
    octahedral_shear_stress_u,
    octahedral_shear_stress_propagate,
    3,
    [s1, s2, s3],
    "`octahedral_shear_stress`"
);

fn von_mises_eval(v: &[f64; 6]) -> Result<Eval<6>, Error> {
    check_finite(v, &TENSOR_NAMES)?;
    let [xx, yy, zz, xy, yz, zx] = *v;
    let q = 0.5 * ((xx - yy) * (xx - yy) + (yy - zz) * (yy - zz) + (zz - xx) * (zz - xx))
        + 3.0 * (xy * xy + yz * yz + zx * zx);
    let r = libm::sqrt(q);
    let k = 2.0 * r;
    Ok(Eval {
        value: r,
        grad: [
            (2.0 * xx - yy - zz) / k,
            (2.0 * yy - xx - zz) / k,
            (2.0 * zz - xx - yy) / k,
            6.0 * xy / k,
            6.0 * yz / k,
            6.0 * zx / k,
        ],
        seams: no_seam(),
    })
}

/// Von Mises stress (Pa) of a stress tensor.
///
/// sqrt(((xx - yy)^2 + (yy - zz)^2 + (zz - xx)^2)/2 + 3 (xy^2 + yz^2 + zx^2)).
///
/// # Errors
/// `NotFinite` for a component that is not finite.
///
/// ```
/// use ricemath_machdesign::stress::{von_mises_stress, StressTensor3D};
/// let t = StressTensor3D { xx: 100e6, yy: 0.0, zz: 0.0, xy: 0.0, yz: 0.0, zx: 0.0 };
/// assert!((von_mises_stress(&t).unwrap() - 100e6).abs() < 1e-6);
/// ```
pub fn von_mises_stress(tensor: &StressTensor3D) -> Result<f64, Error> {
    Ok(von_mises_eval(&tensor.to_array())?.scalar()?)
}
forms!(
    von_mises_eval,
    von_mises_stress_u_raw,
    von_mises_stress_propagate,
    6,
    [a, b, c, d, e, f],
    "`von_mises_stress`"
);

/// The form of `von_mises_stress` with standard deviations (components independent). At a tensor of 0 the
/// derivative is not finite: the result is `Unavailable`.
///
/// # Errors
/// As `von_mises_stress_propagate`.
pub fn von_mises_stress_u(
    tensor: &StressTensor3D<Measured<f64>>,
) -> Result<Uncertain<f64>, UncertainError> {
    let [a, b, c, d, e, f] = tensor.to_array();
    von_mises_stress_u_raw(a, b, c, d, e, f)
}

fn tresca_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    check_finite(v, &names3("sigma_1"))?;
    let (mut hi, mut lo) = (0, 0);
    for i in 1..3 {
        if v[i] > v[hi] {
            hi = i;
        }
        if v[i] < v[lo] {
            lo = i;
        }
    }
    let mut grad = [0.0; 3];
    if hi != lo {
        grad[hi] = 1.0;
        grad[lo] = -1.0;
    }
    Ok(Eval {
        value: v[hi] - v[lo],
        grad,
        seams: no_seam(),
    })
}

/// Tresca stress (Pa): the largest principal stress minus the smallest. The three stresses may be in any order.
///
/// # Errors
/// `NotFinite` for an input that is not finite.
///
/// ```
/// use ricemath_machdesign::stress::tresca_stress;
/// assert_eq!(tresca_stress(-10.0, 30.0, 5.0).unwrap(), 40.0);
/// ```
pub fn tresca_stress(s1: f64, s2: f64, s3: f64) -> Result<f64, Error> {
    Ok(tresca_eval(&[s1, s2, s3])?.scalar()?)
}
forms!(
    tresca_eval,
    tresca_stress_u,
    tresca_stress_propagate,
    3,
    [s1, s2, s3],
    "`tresca_stress`"
);

// ---------------------------------------------------------- safety factors

pub(crate) fn positive(v: f64, name: &'static str) -> Result<(), Error> {
    if !v.is_finite() {
        return Err(Error::NotFinite { argument: name });
    }
    if v <= 0.0 {
        return Err(Error::OutOfRange { argument: name });
    }
    Ok(())
}

/// n = num / d with d >= 0 linear-ish: value and gradient from the gradient of d. d = 0 gives no load.
fn ratio_eval<const N: usize>(
    num: f64,
    dnum: [f64; N],
    den: f64,
    dden: [f64; N],
) -> (f64, [f64; N]) {
    if den <= 0.0 {
        return (f64::INFINITY, [f64::NAN; N]);
    }
    let n = num / den;
    let mut g = [0.0; N];
    for i in 0..N {
        g[i] = (dnum[i] - n * dden[i]) / den;
    }
    (n, g)
}

pub(crate) fn into_factor(x: f64) -> SafetyFactor {
    if x.is_infinite() {
        SafetyFactor::NoLoad
    } else {
        SafetyFactor::Finite(x)
    }
}

fn von_mises_sf_eval(v: &[f64; 7]) -> Result<Eval<7>, Error> {
    positive(v[6], "sy")?;
    let t: [f64; 6] = [v[0], v[1], v[2], v[3], v[4], v[5]];
    let vm = von_mises_eval(&t)?;
    let mut dden = [0.0; 7];
    dden[..6].copy_from_slice(&vm.grad);
    let mut dnum = [0.0; 7];
    dnum[6] = 1.0;
    let (value, grad) = ratio_eval(v[6], dnum, vm.value, dden);
    Ok(Eval {
        value,
        grad,
        seams: no_seam(),
    })
}

/// Safety factor Sy / (von Mises stress) against yielding.
///
/// Valid for `sy` above 0. A tensor of 0 gives `SafetyFactor::NoLoad`.
///
/// # Errors
/// `OutOfRange` when `sy` is not above 0; `NotFinite`.
///
/// ```
/// use ricemath_machdesign::stress::{von_mises_safety_factor, SafetyFactor, StressTensor3D};
/// let t = StressTensor3D { xx: 100e6, yy: 0.0, zz: 0.0, xy: 0.0, yz: 0.0, zx: 0.0 };
/// assert_eq!(von_mises_safety_factor(&t, 300e6).unwrap(), SafetyFactor::Finite(3.0));
/// ```
pub fn von_mises_safety_factor(tensor: &StressTensor3D, sy: f64) -> Result<SafetyFactor, Error> {
    let a = tensor.to_array();
    let v = [a[0], a[1], a[2], a[3], a[4], a[5], sy];
    Ok(into_factor(von_mises_sf_eval(&v)?.scalar()?))
}
forms!(
    von_mises_sf_eval,
    von_mises_sf_u_raw,
    von_mises_safety_factor_propagate,
    7,
    [a, b, c, d, e, f, g],
    "`von_mises_safety_factor` (inputs: xx, yy, zz, xy, yz, zx, sy)"
);

/// The form of `von_mises_safety_factor` with standard deviations. A tensor of 0 gives `Unavailable` ("no load").
///
/// # Errors
/// As `von_mises_safety_factor_propagate`.
pub fn von_mises_safety_factor_u(
    tensor: &StressTensor3D<Measured<f64>>,
    sy: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let [a, b, c, d, e, f] = tensor.to_array();
    von_mises_sf_u_raw(a, b, c, d, e, f, sy)
}

fn tresca_sf_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    positive(v[3], "sy")?;
    let t = tresca_eval(&[v[0], v[1], v[2]])?;
    let (value, grad) = ratio_eval(
        v[3],
        [0.0, 0.0, 0.0, 1.0],
        t.value,
        [t.grad[0], t.grad[1], t.grad[2], 0.0],
    );
    Ok(Eval {
        value,
        grad,
        seams: no_seam(),
    })
}

/// Safety factor Sy / (largest principal stress - smallest) against yielding (maximum shear stress).
///
/// The stresses may be in any order. All equal gives `NoLoad`.
///
/// # Errors
/// `OutOfRange` when `sy` is not above 0; `NotFinite`.
///
/// ```
/// use ricemath_machdesign::stress::{tresca_safety_factor, SafetyFactor};
/// assert_eq!(tresca_safety_factor(100.0, 0.0, -100.0, 400.0).unwrap(), SafetyFactor::Finite(2.0));
/// ```
pub fn tresca_safety_factor(s1: f64, s2: f64, s3: f64, sy: f64) -> Result<SafetyFactor, Error> {
    Ok(into_factor(tresca_sf_eval(&[s1, s2, s3, sy])?.scalar()?))
}
forms!(
    tresca_sf_eval,
    tresca_safety_factor_u,
    tresca_safety_factor_propagate,
    4,
    [s1, s2, s3, sy],
    "`tresca_safety_factor`"
);

/// Checks s1 >= s3 and the strengths; returns Err for a bad input.
fn check_pair(v: &[f64; 4]) -> Result<(), Error> {
    check_finite(&v[..2], &["s1", "s3"])?;
    positive(v[2], "sut")?;
    positive(v[3], "suc")?;
    if v[0] < v[1] {
        return Err(Error::OutOfRange { argument: "s1" });
    }
    Ok(())
}

fn max_normal_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_pair(v)?;
    let [s1, s3, sut, suc] = *v;
    let t = ratio_eval(sut, [0.0, 0.0, 1.0, 0.0], s1, [1.0, 0.0, 0.0, 0.0]);
    let c = ratio_eval(suc, [0.0, 0.0, 0.0, 1.0], -s3, [0.0, -1.0, 0.0, 0.0]);
    let (value, grad) = if s3 >= 0.0 {
        t
    } else if s1 <= 0.0 {
        c
    } else if t.0 <= c.0 {
        t
    } else {
        c
    };
    let mut seams = no_seam();
    if s1 > 0.0 && s3 < 0.0 {
        seams[0] = (
            t.0 - c.0,
            core::array::from_fn(|i| t.1[i] - c.1[i]),
            "s1 and s3 (tension or compression governs)",
        );
    }
    Ok(Eval { value, grad, seams })
}

/// Safety factor of the maximum normal stress criterion: the smaller of Sut/s1 (s1 > 0) and Suc/|s3| (s3 < 0).
///
/// `s1` is the largest and `s3` the smallest principal stress. 0 stress gives `NoLoad`.
///
/// # Errors
/// `OutOfRange` when `sut` or `suc` is not above 0, or `s1` is below `s3`; `NotFinite`.
///
/// ```
/// use ricemath_machdesign::stress::{max_normal_stress_safety_factor, SafetyFactor};
/// let n = max_normal_stress_safety_factor(100.0, -100.0, 200.0, 800.0).unwrap();
/// assert_eq!(n, SafetyFactor::Finite(2.0));
/// ```
pub fn max_normal_stress_safety_factor(
    s1: f64,
    s3: f64,
    sut: f64,
    suc: f64,
) -> Result<SafetyFactor, Error> {
    Ok(into_factor(max_normal_eval(&[s1, s3, sut, suc])?.scalar()?))
}
forms!(
    max_normal_eval,
    max_normal_stress_safety_factor_u,
    max_normal_stress_safety_factor_propagate,
    4,
    [s1, s3, sut, suc],
    "`max_normal_stress_safety_factor`"
);

fn coulomb_mohr_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_pair(v)?;
    let [s1, s3, sut, suc] = *v;
    let (value, grad) = if s3 >= 0.0 {
        ratio_eval(sut, [0.0, 0.0, 1.0, 0.0], s1, [1.0, 0.0, 0.0, 0.0])
    } else if s1 <= 0.0 {
        ratio_eval(suc, [0.0, 0.0, 0.0, 1.0], -s3, [0.0, -1.0, 0.0, 0.0])
    } else {
        // 1/n = s1/Sut - s3/Suc
        let d = s1 / sut - s3 / suc;
        let dd = [1.0 / sut, -1.0 / suc, -s1 / (sut * sut), s3 / (suc * suc)];
        let n = 1.0 / d;
        (n, dd.map(|x| -n * n * x))
    };
    let mut seams = no_seam();
    seams[0] = (s3, [0.0, 1.0, 0.0, 0.0], "s3 (sign change)");
    seams[1] = (s1, [1.0, 0.0, 0.0, 0.0], "s1 (sign change)");
    Ok(Eval { value, grad, seams })
}

/// Safety factor of the Coulomb-Mohr criterion. For s1 >= 0 >= s3: 1/n = s1/Sut - s3/Suc. Both stresses in
/// tension: n = Sut/s1. Both in compression: n = Suc/|s3|. 0 stress gives `NoLoad`.
///
/// # Errors
/// `OutOfRange` when `sut` or `suc` is not above 0, or `s1` is below `s3`; `NotFinite`.
///
/// ```
/// use ricemath_machdesign::stress::{coulomb_mohr_safety_factor, SafetyFactor};
/// let n = coulomb_mohr_safety_factor(100e6, -100e6, 200e6, 800e6).unwrap();
/// assert!(matches!(n, SafetyFactor::Finite(x) if (x - 1.6).abs() < 1e-9));
/// ```
pub fn coulomb_mohr_safety_factor(
    s1: f64,
    s3: f64,
    sut: f64,
    suc: f64,
) -> Result<SafetyFactor, Error> {
    Ok(into_factor(
        coulomb_mohr_eval(&[s1, s3, sut, suc])?.scalar()?,
    ))
}
forms!(
    coulomb_mohr_eval,
    coulomb_mohr_safety_factor_u,
    coulomb_mohr_safety_factor_propagate,
    4,
    [s1, s3, sut, suc],
    "`coulomb_mohr_safety_factor`"
);

fn modified_mohr_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_pair(v)?;
    let [s1, s3, sut, suc] = *v;
    if suc < sut {
        return Err(Error::OutOfRange { argument: "suc" });
    }
    let (value, grad) = if s3 >= 0.0 || (s1 > 0.0 && -s3 <= s1) {
        ratio_eval(sut, [0.0, 0.0, 1.0, 0.0], s1, [1.0, 0.0, 0.0, 0.0])
    } else if s1 <= 0.0 {
        ratio_eval(suc, [0.0, 0.0, 0.0, 1.0], -s3, [0.0, -1.0, 0.0, 0.0])
    } else {
        // 1/n = (Suc - Sut) s1 / (Suc Sut) - s3/Suc = s1/Sut - s1/Suc - s3/Suc
        let d = s1 / sut - (s1 + s3) / suc;
        let dd = [
            1.0 / sut - 1.0 / suc,
            -1.0 / suc,
            -s1 / (sut * sut),
            (s1 + s3) / (suc * suc),
        ];
        let n = 1.0 / d;
        (n, dd.map(|x| -n * n * x))
    };
    let mut seams = no_seam();
    seams[0] = (s1 + s3, [1.0, 1.0, 0.0, 0.0], "s1 and s3 (|s3| = s1)");
    seams[1] = (s3, [0.0, 1.0, 0.0, 0.0], "s3 (sign change)");
    Ok(Eval { value, grad, seams })
}

/// Safety factor of the modified Mohr criterion, for s1 >= 0 >= s3 in three parts: when |s3| <= s1,
/// n = Sut/s1; when |s3| > s1, 1/n = (Suc - Sut) s1/(Suc Sut) - s3/Suc. The parts meet at |s3| = s1.
/// Both stresses in tension: n = Sut/s1; both in compression: n = Suc/|s3|. 0 stress gives `NoLoad`.
///
/// # Errors
/// `OutOfRange` when `sut` or `suc` is not above 0, `suc` is below `sut`, or `s1` is below `s3`; `NotFinite`.
///
/// ```
/// use ricemath_machdesign::stress::{modified_mohr_safety_factor, SafetyFactor};
/// let n = modified_mohr_safety_factor(100e6, -100e6, 200e6, 800e6).unwrap();
/// assert_eq!(n, SafetyFactor::Finite(2.0));
/// ```
pub fn modified_mohr_safety_factor(
    s1: f64,
    s3: f64,
    sut: f64,
    suc: f64,
) -> Result<SafetyFactor, Error> {
    Ok(into_factor(
        modified_mohr_eval(&[s1, s3, sut, suc])?.scalar()?,
    ))
}
forms!(
    modified_mohr_eval,
    modified_mohr_safety_factor_u,
    modified_mohr_safety_factor_propagate,
    4,
    [s1, s3, sut, suc],
    "`modified_mohr_safety_factor`"
);
