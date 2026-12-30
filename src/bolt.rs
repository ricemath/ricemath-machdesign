//! Bolt stiffness, clamped member stiffness and the load on a bolted joint.
//!
//! Units are SI: forces in N, lengths in m, areas in m^2, stiffness in N/m, stresses in Pa; angles are in radians.
//! The definitions of the joint (stiffness, joint constant, preload, proof load) and the torque relation `T = K d F`
//! are read in NASA RP-1228; each formula is derived again from the definitions (see the expansion note).
//!
//! The clamped members are cones with a half angle `settings.cone_half_angle` (30 degrees by default, a choice of
//! the textbook method, range 20 to 45 degrees). The cones start at both ends of the grip and meet in the middle.
//!
//! When not to use this module: a joint with a soft gasket, a joint that slips (a shear joint), a joint with a load
//! that changes much over time without a fatigue check, and a joint with plastic clamped members.

#![expect(
    clippy::indexing_slicing,
    reason = "array indices are checked or fixed by the formula"
)]
use crate::dual::{Dual, all_positive, forms1};
use crate::error::Error;
use crate::settings::Settings;
use crate::stress::{Eval, check_finite, finish, not_nan};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::PI;

/// The most layers of a clamped joint.
pub const MAX_LAYERS: usize = 8;
/// The number of inputs of `clamped_member_stiffness_propagate`: `d`, `d_w`, the thicknesses, the moduli.
pub const CLAMPED_INPUTS: usize = 2 + 2 * MAX_LAYERS;
const NV: usize = CLAMPED_INPUTS + 1;

/// The result of `bolted_joint`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltedJoint<T = f64> {
    /// Joint constant `C = kb / (kb + km)`.
    pub c: T,
    /// Separation factor `Fi / (P (1 - C))`.
    pub separation_factor: T,
    /// Bolt stress `(C P + Fi) / At`, Pa.
    pub bolt_stress: T,
    /// Proof factor `Sp At / (C P + Fi)`.
    pub proof_factor: T,
    /// Load factor `(Sp At - Fi) / (C P)`.
    pub load_factor: T,
}

// ------------------------------------------------------------ bolt stiffness

fn bolt_eval(v: &[f64; 5]) -> Result<Eval<5>, Error> {
    check_finite(v, &["ad", "at", "e", "l_t", "l_d"])?;
    all_positive(&v[..3], &["ad", "at", "e"])?;
    if v[3] < 0.0 || v[4] < 0.0 || v[3] + v[4] <= 0.0 {
        return Err(Error::OutOfRange { argument: "l_t" });
    }
    let x = Dual::<5>::vars(v);
    Ok((x[0] * x[1] * x[2] / (x[0] * x[3] + x[1] * x[4])).eval())
}

/// Stiffness of a bolt, `kb = Ad At E / (Ad l_t + At l_d)`.
///
/// `ad` is the area of the unthreaded shank (m^2), `at` the tensile stress area of the thread (m^2), `e` the
/// modulus (Pa), `l_t` the threaded length and `l_d` the unthreaded length in the grip (m, not below 0, the sum
/// above 0). Result in N/m.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::bolt::bolt_stiffness;
/// let k = bolt_stiffness(1.0e-4, 1.0e-4, 200e9, 0.01, 0.01).unwrap();
/// assert!((k - 1.0e9).abs() < 1.0);
/// ```
pub fn bolt_stiffness(ad: f64, at: f64, e: f64, l_t: f64, l_d: f64) -> Result<f64, Error> {
    Ok(bolt_eval(&[ad, at, e, l_t, l_d])?.scalar()?)
}
forms1!(
    bolt_eval,
    bolt_stiffness_u,
    bolt_stiffness_propagate,
    5,
    [ad, at, e, l_t, l_d],
    "`bolt_stiffness`"
);

// ------------------------------------------------------ clamped members

fn clamped_eval(
    settings: &Settings,
    n: usize,
    v: &[f64; CLAMPED_INPUTS],
) -> Result<Eval<NV>, Error> {
    settings.validate().map_err(|_| Error::BadSetting {
        key: "cone_half_angle",
    })?;
    if n == 0 || n > MAX_LAYERS {
        return Err(Error::OutOfRange { argument: "layers" });
    }
    check_finite(&v[..2], &["d", "d_w"])?;
    all_positive(&v[..2], &["d", "d_w"])?;
    if v[1] <= v[0] {
        return Err(Error::OutOfRange { argument: "d_w" });
    }
    for i in 0..n {
        all_positive(&[v[2 + i]], &["thickness"])?;
        all_positive(&[v[2 + MAX_LAYERS + i]], &["e"])?;
    }
    let mut all = [0.0; NV];
    all[..CLAMPED_INPUTS].copy_from_slice(v);
    all[CLAMPED_INPUTS] = settings.cone_half_angle.value();
    let x = Dual::<NV>::vars(&all);
    let (d, dw, tn) = (x[0], x[1], x[CLAMPED_INPUTS].tan());
    let mut total = Dual::<NV>::k(0.0);
    for i in 0..n {
        total = total + x[2 + i];
    }
    let half = total / Dual::k(2.0);
    // One part of a layer: it enters the cone at depth `z0` and ends at `z1`; only the part before the middle counts.
    let part = |z0: Dual<NV>, z1: Dual<NV>| -> Option<(Dual<NV>, Dual<NV>)> {
        if z0.v >= half.v {
            return None;
        }
        let end = if z1.v <= half.v { z1 } else { half };
        Some((z0, end - z0))
    };
    let mut compliance = Dual::<NV>::k(0.0);
    let mut z0 = Dual::<NV>::k(0.0);
    for i in 0..n {
        let (t, e) = (x[2 + i], x[2 + MAX_LAYERS + i]);
        let z1 = z0 + t;
        for (enter, th) in [part(z0, z1), part(total - z1, total - z0)]
            .into_iter()
            .flatten()
        {
            let big_d = dw + Dual::k(2.0) * enter * tn;
            let x2 = Dual::k(2.0) * th * tn + big_d;
            let ratio = ((x2 - d) * (big_d + d)) / ((x2 + d) * (big_d - d));
            let k = tn * Dual::k(PI) * e * d / ratio.ln();
            compliance = compliance + k.inv();
        }
        z0 = z1;
    }
    Ok(compliance.inv().eval())
}

fn pack(layers: &[(f64, f64)]) -> Result<(usize, [f64; CLAMPED_INPUTS]), Error> {
    if layers.is_empty() || layers.len() > MAX_LAYERS {
        return Err(Error::OutOfRange { argument: "layers" });
    }
    let mut v = [1.0; CLAMPED_INPUTS];
    for (i, (t, e)) in layers.iter().enumerate() {
        v[2 + i] = *t;
        v[2 + MAX_LAYERS + i] = *e;
    }
    Ok((layers.len(), v))
}

/// Stiffness `km` of the clamped members with the settings of the caller (`settings.cone_half_angle`).
///
/// Each layer is a pair `(thickness, modulus)` from the head side (m, Pa), 1 to 8 layers. `d` is the bolt
/// diameter and `d_w` the diameter of the cone where it starts at the head and at the nut (the bearing diameter),
/// above `d`. For a layer, with the cone angle `a`, `D` the diameter where the cone enters the layer and `t` the
/// thickness in the cone:
/// `k = tan(a) pi E d / ln(((2 t tan(a) + D - d)(D + d)) / ((2 t tan(a) + D + d)(D - d)))`; the layers are in series.
/// The cones start at both ends and meet in the middle of the grip, so a layer that holds the middle is split.
/// Result in N/m.
///
/// # Errors
/// `BadSetting`, `NotFinite`, or `OutOfRange` for an argument outside its range (also for no layer or more than 8).
pub fn clamped_member_stiffness_with(
    settings: &Settings,
    d: f64,
    d_w: f64,
    layers: &[(f64, f64)],
) -> Result<f64, Error> {
    let (n, mut v) = pack(layers)?;
    v[0] = d;
    v[1] = d_w;
    Ok(clamped_eval(settings, n, &v)?.scalar()?)
}

/// `clamped_member_stiffness_with` with the default settings (cone half angle of 30 degrees).
///
/// # Errors
/// As `clamped_member_stiffness_with`.
///
/// ```
/// use ricemath_machdesign::bolt::clamped_member_stiffness;
/// let whole = clamped_member_stiffness(0.01, 0.015, &[(0.02, 200e9)]).unwrap();
/// let cut = clamped_member_stiffness(0.01, 0.015, &[(0.01, 200e9), (0.01, 200e9)]).unwrap();
/// assert!((whole - cut).abs() < 1e-6 * whole);
/// ```
pub fn clamped_member_stiffness(d: f64, d_w: f64, layers: &[(f64, f64)]) -> Result<f64, Error> {
    clamped_member_stiffness_with(&Settings::DEFAULT, d, d_w, layers)
}

/// The low-level form of `clamped_member_stiffness`. The inputs are `[d, d_w, t0..t7, e0..e7]` (the entries of
/// layers from `n` on are not used; the derivative for them is 0); `n` is the number of layers. The standard
/// deviation of the cone angle of the settings is added to the result.
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn clamped_member_stiffness_propagate(
    settings: &Settings,
    n: usize,
    values: &[f64; CLAMPED_INPUTS],
    std_devs: &[f64; CLAMPED_INPUTS],
    correlation: Option<&[[f64; CLAMPED_INPUTS]; CLAMPED_INPUTS]>,
) -> Result<Propagated<f64, CLAMPED_INPUTS>, UncertainError> {
    let ev = clamped_eval(settings, n, values)?;
    let mut s = [0.0; NV];
    s[..CLAMPED_INPUTS].copy_from_slice(std_devs);
    s[CLAMPED_INPUTS] = settings.cone_half_angle.std_dev();
    let mut r = [[0.0; NV]; NV];
    r[CLAMPED_INPUTS][CLAMPED_INPUTS] = 1.0;
    for i in 0..CLAMPED_INPUTS {
        for j in 0..CLAMPED_INPUTS {
            r[i][j] = correlation.map_or(f64::from(u8::from(i == j)), |m| m[i][j]);
        }
    }
    let p = finish(&ev, &s, Some(&r))?;
    Ok(Propagated {
        output: p.output,
        gradient: core::array::from_fn(|i| p.gradient[i]),
    })
}

/// The form of `clamped_member_stiffness` with standard deviations (inputs independent).
///
/// # Errors
/// As the `_propagate` form.
pub fn clamped_member_stiffness_u(
    settings: &Settings,
    d: Measured<f64>,
    d_w: Measured<f64>,
    layers: &[(Measured<f64>, Measured<f64>)],
) -> Result<Uncertain<f64>, UncertainError> {
    if layers.is_empty() || layers.len() > MAX_LAYERS {
        return Err(Error::OutOfRange { argument: "layers" }.into());
    }
    let mut v = [1.0; CLAMPED_INPUTS];
    let mut s = [0.0; CLAMPED_INPUTS];
    v[0] = d.value();
    v[1] = d_w.value();
    s[0] = d.std_dev();
    s[1] = d_w.std_dev();
    for (i, (t, e)) in layers.iter().enumerate() {
        v[2 + i] = t.value();
        s[2 + i] = t.std_dev();
        v[2 + MAX_LAYERS + i] = e.value();
        s[2 + MAX_LAYERS + i] = e.std_dev();
    }
    clamped_member_stiffness_propagate(settings, layers.len(), &v, &s, None).map(|p| p.output)
}

// ------------------------------------------------------------- bolted joint

fn joint_eval(n_bolts: u32, v: &[f64; 6]) -> Result<[Eval<6>; 5], Error> {
    check_finite(v, &["kb", "km", "fi", "p", "at", "sp"])?;
    all_positive(&[v[0], v[1], v[4], v[5]], &["kb", "km", "at", "sp"])?;
    if v[2] < 0.0 {
        return Err(Error::OutOfRange { argument: "fi" });
    }
    if v[3] < 0.0 || n_bolts == 0 {
        return Err(Error::OutOfRange { argument: "p" });
    }
    let x = Dual::<6>::vars(v);
    let (kb, km, fi, at, sp) = (x[0], x[1], x[2], x[4], x[5]);
    let p = x[3] / Dual::k(f64::from(n_bolts));
    let c = kb / (kb + km);
    let one = Dual::<6>::k(1.0);
    let load = c * p + fi;
    Ok([
        c.eval(),
        (fi / (p * (one - c))).eval(),
        (load / at).eval(),
        (sp * at / load).eval(),
        ((sp * at - fi) / (c * p)).eval(),
    ])
}

/// Load on a bolted joint with a preload `fi` and an outside load.
///
/// `C = kb / (kb + km)`; separation factor `Fi / (P (1 - C))`; bolt stress `(C P + Fi) / At`; proof factor
/// `Sp At / (C P + Fi)`; load factor `(Sp At - Fi) / (C P)`. `P = p / n_bolts` is the outside load of one bolt.
/// `kb`, `km` in N/m (above 0), `fi` in N (not below 0), `p` in N (not below 0), `at` in m^2 and `sp` (proof
/// strength) in Pa (above 0). With `p` = 0 the separation factor and the load factor are infinite.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range (also `n_bolts` = 0).
///
/// ```
/// use ricemath_machdesign::bolt::bolted_joint;
/// let j = bolted_joint(1.0e9, 3.0e9, 10e3, 5e3, 1.0e-4, 600e6, 1).unwrap();
/// assert!((j.c - 0.25).abs() < 1e-12);
/// ```
pub fn bolted_joint(
    kb: f64,
    km: f64,
    fi: f64,
    p: f64,
    at: f64,
    sp: f64,
    n_bolts: u32,
) -> Result<BoltedJoint, Error> {
    let r = joint_eval(n_bolts, &[kb, km, fi, p, at, sp])?;
    not_nan(&[r[0].value, r[1].value, r[2].value, r[3].value, r[4].value])?;
    Ok(BoltedJoint {
        c: r[0].value,
        separation_factor: r[1].value,
        bolt_stress: r[2].value,
        proof_factor: r[3].value,
        load_factor: r[4].value,
    })
}

/// The low-level form of `bolted_joint`. Inputs in the order `kb, km, fi, p, at, sp`. With `p` = 0 the infinite
/// outputs give `Unavailable` (no load).
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn bolted_joint_propagate(
    n_bolts: u32,
    values: &[f64; 6],
    std_devs: &[f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<BoltedJoint<Propagated<f64, 6>>, UncertainError> {
    let r = joint_eval(n_bolts, values)?;
    Ok(BoltedJoint {
        c: finish(&r[0], std_devs, correlation)?,
        separation_factor: finish(&r[1], std_devs, correlation)?,
        bolt_stress: finish(&r[2], std_devs, correlation)?,
        proof_factor: finish(&r[3], std_devs, correlation)?,
        load_factor: finish(&r[4], std_devs, correlation)?,
    })
}

/// The form of `bolted_joint` with standard deviations (inputs independent).
///
/// # Errors
/// As the `_propagate` form.
pub fn bolted_joint_u(
    kb: Measured<f64>,
    km: Measured<f64>,
    fi: Measured<f64>,
    p: Measured<f64>,
    at: Measured<f64>,
    sp: Measured<f64>,
    n_bolts: u32,
) -> Result<BoltedJoint<Uncertain<f64>>, UncertainError> {
    let q = bolted_joint_propagate(
        n_bolts,
        &[
            kb.value(),
            km.value(),
            fi.value(),
            p.value(),
            at.value(),
            sp.value(),
        ],
        &[
            kb.std_dev(),
            km.std_dev(),
            fi.std_dev(),
            p.std_dev(),
            at.std_dev(),
            sp.std_dev(),
        ],
        None,
    )?;
    Ok(BoltedJoint {
        c: q.c.output,
        separation_factor: q.separation_factor.output,
        bolt_stress: q.bolt_stress.output,
        proof_factor: q.proof_factor.output,
        load_factor: q.load_factor.output,
    })
}

// ------------------------------------------------------------------- torque

fn torque_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    check_finite(v, &["k", "d", "force"])?;
    all_positive(v, &["k", "d", "force"])?;
    let x = Dual::<3>::vars(v);
    Ok((x[0] * x[1] * x[2]).eval())
}

/// Tightening torque `T = K d F` (NASA RP-1228). `k` (the torque coefficient) has no default: it depends on the
/// thread and the surface. `d` is the bolt diameter in m and `force` the axial load in N. Result in N m.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument that is not above 0.
///
/// ```
/// use ricemath_machdesign::bolt::bolt_torque;
/// // K = 0.2 is an example number of the caller, not a default of the library.
/// assert!((bolt_torque(0.2, 0.01, 10e3).unwrap() - 20.0).abs() < 1e-12);
/// ```
pub fn bolt_torque(k: f64, d: f64, force: f64) -> Result<f64, Error> {
    Ok(torque_eval(&[k, d, force])?.scalar()?)
}
forms1!(
    torque_eval,
    bolt_torque_u,
    bolt_torque_propagate,
    3,
    [k, d, force],
    "`bolt_torque`"
);
