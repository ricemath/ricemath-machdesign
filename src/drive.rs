//! Shafts, spur gears and rolling bearings: shaft diameter and safety factor, tooth stresses, bearing life.
//!
//! Units are SI: moments in N m, stresses and strengths in Pa, lengths in m, loads in N, angles in rad, speed in
//! 1/s. The formulas are derived again from the definitions (see the expansion note). The standards of gear
//! rating and bearing rating are not used: the load factors of a gear, the form factor `Y`, and the bearing
//! factors `X` and `Y` are arguments of the caller.
//!
//! When not to use this module: a gear or bearing choice for a product (use the full standard and the data of
//! the maker), and critical speeds of a shaft.
//!
//! A load pair with no value (for example `ma = 0` and `ta = 0`) gives a root of 0. The derivative of the
//! root at that point has no single value; this module gives 0 for it.

#![expect(
    clippy::indexing_slicing,
    reason = "array indices are checked or fixed by the formula"
)]
#![expect(
    clippy::too_many_arguments,
    reason = "formula inputs are many scalar arguments"
)]

use crate::dual::{Dual, all_positive, forms1};
use crate::error::Error;
use crate::exact::ratio;
use crate::settings::Settings;
use crate::stress::{Eval, check_finite, finish, no_seam, not_nan};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::{FRAC_PI_2, PI};

/// The type of a rolling bearing, for the load-life exponent of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BearingKind {
    /// A ball bearing (`bearing_exponent_ball`, default 3).
    Ball,
    /// A roller bearing (`bearing_exponent_roller`, default 10/3).
    Roller,
}

/// `sqrt(sum of c_i x_i^2)`. At 0 the value is 0 and the derivative is given as 0.
fn root<const N: usize, const M: usize>(t: [(f64, Dual<N>); M]) -> Dual<N> {
    let mut r = Dual::<N>::k(0.0);
    for (c, x) in t {
        r = r + Dual::k(c) * x * x;
    }
    if r.v == 0.0 { Dual::k(0.0) } else { r.sqrt() }
}

/// The inputs are finite; those from `first` on are above 0, and so is input 0 when `diameter` is set.
fn check_shaft(
    v: &[f64; 9],
    names: &[&'static str; 9],
    first: usize,
    diameter: bool,
) -> Result<(), Error> {
    check_finite(v, names)?;
    if diameter {
        all_positive(&v[..1], &names[..1])?;
    }
    all_positive(&v[first..], &names[first..])
}

const GOODMAN_NAMES: [&str; 9] = ["ma", "mm", "ta", "tm", "se", "sut", "kf", "kfs", "n"];
const ELLIPTIC_NAMES: [&str; 9] = ["ma", "mm", "ta", "tm", "se", "sy", "kf", "kfs", "n"];
const SAFETY_GOODMAN_NAMES: [&str; 9] = ["d", "ma", "mm", "ta", "tm", "se", "sut", "kf", "kfs"];
const SAFETY_ELLIPTIC_NAMES: [&str; 9] = ["d", "ma", "mm", "ta", "tm", "se", "sy", "kf", "kfs"];

/// `d^3 / (16 n / pi)` of the Goodman form: `sqrt(4 (Kf Ma)^2 + 3 (Kfs Ta)^2)/Se + sqrt(..Mm, Tm..)/Sut`.
fn goodman_sum(x: &[Dual<9>; 9], i: [usize; 9]) -> Dual<9> {
    let [ma, mm, ta, tm, se, sut, kf, kfs, _] = i.map(|k| x[k]);
    root([(4.0, kf * ma), (3.0, kfs * ta)]) / se + root([(4.0, kf * mm), (3.0, kfs * tm)]) / sut
}

fn elliptic_sum(x: &[Dual<9>; 9], i: [usize; 9]) -> Dual<9> {
    let [ma, mm, ta, tm, se, sy, kf, kfs, _] = i.map(|k| x[k]);
    root([
        (4.0, kf * ma / se),
        (3.0, kfs * ta / se),
        (4.0, kf * mm / sy),
        (3.0, kfs * tm / sy),
    ])
}

fn diameter(d3: Dual<9>) -> Result<Eval<9>, Error> {
    if d3.v <= 0.0 {
        return Err(Error::OutOfRange { argument: "loads" });
    }
    Ok(d3.pow(ratio(1, 3)).eval())
}

fn goodman_eval(v: &[f64; 9]) -> Result<Eval<9>, Error> {
    check_shaft(v, &GOODMAN_NAMES, 4, false)?;
    let x = Dual::<9>::vars(v);
    let s = goodman_sum(&x, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    diameter(Dual::k(16.0) * x[8] / Dual::k(PI) * s)
}

fn elliptic_eval(v: &[f64; 9]) -> Result<Eval<9>, Error> {
    check_shaft(v, &ELLIPTIC_NAMES, 4, false)?;
    let x = Dual::<9>::vars(v);
    let s = elliptic_sum(&x, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    diameter(Dual::k(16.0) * x[8] / Dual::k(PI) * s)
}

fn safety(d: Dual<9>, s: Dual<9>) -> Result<Eval<9>, Error> {
    if s.v <= 0.0 {
        return Err(Error::OutOfRange { argument: "loads" });
    }
    Ok((d * d * d * Dual::k(PI) / Dual::k(16.0) / s).eval())
}

fn safety_goodman_eval(v: &[f64; 9]) -> Result<Eval<9>, Error> {
    check_shaft(v, &SAFETY_GOODMAN_NAMES, 5, true)?;
    let x = Dual::<9>::vars(v);
    // inputs: d, ma, mm, ta, tm, se, sut, kf, kfs
    let s = goodman_sum(&x, [1, 2, 3, 4, 5, 6, 7, 8, 0]);
    safety(x[0], s)
}

fn safety_elliptic_eval(v: &[f64; 9]) -> Result<Eval<9>, Error> {
    check_shaft(v, &SAFETY_ELLIPTIC_NAMES, 5, true)?;
    let x = Dual::<9>::vars(v);
    let s = elliptic_sum(&x, [1, 2, 3, 4, 5, 6, 7, 8, 0]);
    safety(x[0], s)
}

/// Diameter `d` of a solid round shaft (distortion energy, Goodman line, alternating and mean bending and torsion):
/// `d^3 = (16 n/pi) (sqrt(4 (Kf Ma)^2 + 3 (Kfs Ta)^2)/Se + sqrt(4 (Kf Mm)^2 + 3 (Kfs Tm)^2)/Sut)`.
///
/// `ma`, `mm` in N m (alternating and mean bending moment), `ta`, `tm` in N m (torsion), `se` and `sut` in Pa
/// (endurance limit and tensile strength), `kf`, `kfs` the fatigue stress concentration factors, `n` the safety
/// factor. The moments are finite (the sign does not matter); `se`, `sut`, `kf`, `kfs` and `n` are above 0.
/// Result in m.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range or when all four loads are 0.
///
/// ```
/// use ricemath_machdesign::drive::shaft_diameter_de_goodman;
/// let d = shaft_diameter_de_goodman(100.0, 0.0, 0.0, 150.0, 200e6, 600e6, 1.8, 1.4, 2.0).unwrap();
/// assert!((d - 0.0290476952254).abs() < 1e-12);
/// ```
pub fn shaft_diameter_de_goodman(
    ma: f64,
    mm: f64,
    ta: f64,
    tm: f64,
    se: f64,
    sut: f64,
    kf: f64,
    kfs: f64,
    n: f64,
) -> Result<f64, Error> {
    Ok(goodman_eval(&[ma, mm, ta, tm, se, sut, kf, kfs, n])?.scalar()?)
}
forms1!(
    goodman_eval,
    shaft_diameter_de_goodman_u,
    shaft_diameter_de_goodman_propagate,
    9,
    [ma, mm, ta, tm, se, sut, kf, kfs, n],
    "`shaft_diameter_de_goodman`"
);

/// Diameter `d` of a solid round shaft (distortion energy, elliptic line):
/// `d^3 = (16 n/pi) sqrt(4 (Kf Ma/Se)^2 + 3 (Kfs Ta/Se)^2 + 4 (Kf Mm/Sy)^2 + 3 (Kfs Tm/Sy)^2)`.
///
/// Arguments as `shaft_diameter_de_goodman`, with `sy` (yield strength, Pa) in place of `sut`. Result in m.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range or when all four loads are 0.
///
/// ```
/// use ricemath_machdesign::drive::shaft_diameter_de_elliptic;
/// let d = shaft_diameter_de_elliptic(100.0, 0.0, 0.0, 150.0, 200e6, 450e6, 1.8, 1.4, 2.0).unwrap();
/// assert!((d - 0.0271886075847).abs() < 1e-12);
/// ```
pub fn shaft_diameter_de_elliptic(
    ma: f64,
    mm: f64,
    ta: f64,
    tm: f64,
    se: f64,
    sy: f64,
    kf: f64,
    kfs: f64,
    n: f64,
) -> Result<f64, Error> {
    Ok(elliptic_eval(&[ma, mm, ta, tm, se, sy, kf, kfs, n])?.scalar()?)
}
forms1!(
    elliptic_eval,
    shaft_diameter_de_elliptic_u,
    shaft_diameter_de_elliptic_propagate,
    9,
    [ma, mm, ta, tm, se, sy, kf, kfs, n],
    "`shaft_diameter_de_elliptic`"
);

/// Safety factor `n` of a solid round shaft of diameter `d` (m, above 0) for the Goodman form of
/// `shaft_diameter_de_goodman`: `n = (pi d^3/16) / (sqrt(..)/Se + sqrt(..)/Sut)`. The other arguments are as there.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range or when all four loads are 0.
///
/// ```
/// use ricemath_machdesign::drive::{shaft_diameter_de_goodman, shaft_safety_factor_de_goodman};
/// let d = shaft_diameter_de_goodman(100.0, 0.0, 0.0, 150.0, 200e6, 600e6, 1.8, 1.4, 2.0).unwrap();
/// let n = shaft_safety_factor_de_goodman(d, 100.0, 0.0, 0.0, 150.0, 200e6, 600e6, 1.8, 1.4).unwrap();
/// assert!((n - 2.0).abs() < 1e-12);
/// ```
pub fn shaft_safety_factor_de_goodman(
    d: f64,
    ma: f64,
    mm: f64,
    ta: f64,
    tm: f64,
    se: f64,
    sut: f64,
    kf: f64,
    kfs: f64,
) -> Result<f64, Error> {
    Ok(safety_goodman_eval(&[d, ma, mm, ta, tm, se, sut, kf, kfs])?.scalar()?)
}
forms1!(
    safety_goodman_eval,
    shaft_safety_factor_de_goodman_u,
    shaft_safety_factor_de_goodman_propagate,
    9,
    [d, ma, mm, ta, tm, se, sut, kf, kfs],
    "`shaft_safety_factor_de_goodman`"
);

/// Safety factor `n` of a solid round shaft of diameter `d` for the elliptic form of
/// `shaft_diameter_de_elliptic`: `n = (pi d^3/16) / sqrt(..)`. The other arguments are as there.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range or when all four loads are 0.
///
/// ```
/// use ricemath_machdesign::drive::{shaft_diameter_de_elliptic, shaft_safety_factor_de_elliptic};
/// let d = shaft_diameter_de_elliptic(100.0, 0.0, 0.0, 150.0, 200e6, 450e6, 1.8, 1.4, 2.0).unwrap();
/// let n = shaft_safety_factor_de_elliptic(d, 100.0, 0.0, 0.0, 150.0, 200e6, 450e6, 1.8, 1.4).unwrap();
/// assert!((n - 2.0).abs() < 1e-12);
/// ```
pub fn shaft_safety_factor_de_elliptic(
    d: f64,
    ma: f64,
    mm: f64,
    ta: f64,
    tm: f64,
    se: f64,
    sy: f64,
    kf: f64,
    kfs: f64,
) -> Result<f64, Error> {
    Ok(safety_elliptic_eval(&[d, ma, mm, ta, tm, se, sy, kf, kfs])?.scalar()?)
}
forms1!(
    safety_elliptic_eval,
    shaft_safety_factor_de_elliptic_u,
    shaft_safety_factor_de_elliptic_propagate,
    9,
    [d, ma, mm, ta, tm, se, sy, kf, kfs],
    "`shaft_safety_factor_de_elliptic`"
);

fn bending_eval(v: &[f64; 5]) -> Result<Eval<5>, Error> {
    check_finite(v, &["wt", "b", "m", "y", "k"])?;
    all_positive(v, &["wt", "b", "m", "y", "k"])?;
    let x = Dual::<5>::vars(v);
    Ok((x[4] * x[0] / (x[1] * x[2] * x[3])).eval())
}

/// Lewis bending stress of a spur gear tooth: `sigma = k Wt / (b m Y)`.
///
/// `wt` the tangential load in N, `b` the face width in m, `m` the module in m, `y` the form factor (the module
/// form of the tooth form factor; the caller gives it), `k` the product of the load factors (the caller gives
/// it). All above 0. Result in Pa.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument not above 0.
///
/// ```
/// use ricemath_machdesign::drive::gear_tooth_bending_stress;
/// let s = gear_tooth_bending_stress(1000.0, 0.02, 0.004, 0.3, 1.0).unwrap();
/// assert!((s - 1000.0 / (0.02 * 0.004 * 0.3)).abs() < 1e-3);
/// ```
pub fn gear_tooth_bending_stress(wt: f64, b: f64, m: f64, y: f64, k: f64) -> Result<f64, Error> {
    Ok(bending_eval(&[wt, b, m, y, k])?.scalar()?)
}
forms1!(
    bending_eval,
    gear_tooth_bending_stress_u,
    gear_tooth_bending_stress_propagate,
    5,
    [wt, b, m, y, k],
    "`gear_tooth_bending_stress`"
);

fn contact_eval(v: &[f64; 7]) -> Result<Eval<7>, Error> {
    check_finite(v, &["wt", "b", "d1", "d2", "pressure_angle", "ze", "k"])?;
    all_positive(&v[..3], &["wt", "b", "d1"])?;
    all_positive(&v[5..], &["ze", "k"])?;
    if v[3] == 0.0 || !(v[4] > 0.0 && v[4] < FRAC_PI_2) || 1.0 / v[2] + 1.0 / v[3] <= 0.0 {
        let argument = if v[4] > 0.0 && v[4] < FRAC_PI_2 {
            "d2"
        } else {
            "pressure_angle"
        };
        return Err(Error::OutOfRange { argument });
    }
    let x = Dual::<7>::vars(v);
    let curv = x[2].inv() + x[3].inv();
    let r = Dual::k(2.0) * x[6] * x[0] * curv / (x[1] * x[4].sin() * x[4].cos());
    Ok((x[5] * r.sqrt()).eval())
}

/// Hertz contact stress at the pitch point of two spur gears (two cylinders):
/// `sigma_H = ZE sqrt(2 k Wt (1/d1 + 1/d2) / (b sin(pa) cos(pa)))`.
///
/// `wt` in N, `b` in m, `d1` and `d2` the pitch diameters in m (an internal gear has a negative `d2`, with
/// `|d2|` above `d1`), `pressure_angle` in rad (above 0 and below pi/2), `ze` the elastic coefficient in
/// sqrt(Pa) (see `elastic_coefficient`), `k` the product of the load factors. Result in Pa.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range (also when `1/d1 + 1/d2` is not above 0).
///
/// ```
/// use ricemath_machdesign::drive::gear_tooth_contact_stress;
/// let s = gear_tooth_contact_stress(1000.0, 0.02, 0.05, 0.1, 20f64.to_radians(), 187027.025779, 1.0).unwrap();
/// assert!((s / 571407905.107 - 1.0).abs() < 1e-9);
/// ```
pub fn gear_tooth_contact_stress(
    wt: f64,
    b: f64,
    d1: f64,
    d2: f64,
    pressure_angle: f64,
    ze: f64,
    k: f64,
) -> Result<f64, Error> {
    Ok(contact_eval(&[wt, b, d1, d2, pressure_angle, ze, k])?.scalar()?)
}
forms1!(
    contact_eval,
    gear_tooth_contact_stress_u,
    gear_tooth_contact_stress_propagate,
    7,
    [wt, b, d1, d2, pressure_angle, ze, k],
    "`gear_tooth_contact_stress`"
);

fn elastic_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_finite(v, &["e1", "nu1", "e2", "nu2"])?;
    all_positive(&[v[0], v[2]], &["e1", "e2"])?;
    for (i, n) in [(1, "nu1"), (3, "nu2")] {
        if v[i] <= -1.0 || v[i] > ratio(1, 2) {
            return Err(Error::OutOfRange { argument: n });
        }
    }
    let x = Dual::<4>::vars(v);
    let one = Dual::k(1.0);
    let c = (one - x[1] * x[1]) / x[0] + (one - x[3] * x[3]) / x[2];
    Ok((one / (Dual::k(PI) * c)).sqrt().eval())
}

/// Elastic coefficient of two bodies in contact: `ZE = sqrt(1 / (pi ((1 - nu1^2)/E1 + (1 - nu2^2)/E2)))`.
///
/// `e1`, `e2` in Pa (above 0), `nu1`, `nu2` Poisson ratios (above -1, at most 1/2). Result in sqrt(Pa).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::drive::elastic_coefficient;
/// let ze = elastic_coefficient(200e9, 0.3, 200e9, 0.3).unwrap();
/// assert!((ze - 187027.025779).abs() < 1e-5);
/// ```
pub fn elastic_coefficient(e1: f64, nu1: f64, e2: f64, nu2: f64) -> Result<f64, Error> {
    Ok(elastic_eval(&[e1, nu1, e2, nu2])?.scalar()?)
}
forms1!(
    elastic_eval,
    elastic_coefficient_u,
    elastic_coefficient_propagate,
    4,
    [e1, nu1, e2, nu2],
    "`elastic_coefficient`"
);

/// The equivalent radial load of a bearing and a flag for the lower bound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EquivalentLoad {
    /// The load in N: the larger of `X V Fr + Y Fa` and `V Fr`.
    pub load: f64,
    /// `true` when `V Fr` is the larger and was used (the table values `X` and `Y` give less than `V Fr`).
    pub floored: bool,
}

fn load_eval(v: &[f64; 5]) -> Result<(Eval<5>, bool), Error> {
    check_finite(v, &["fr", "fa", "x", "y", "v"])?;
    for (i, n) in [(0, "fr"), (1, "fa"), (2, "x"), (3, "y")] {
        if v[i] < 0.0 {
            return Err(Error::OutOfRange { argument: n });
        }
    }
    all_positive(&v[4..], &["v"])?;
    let [fr, fa, x, y, rot] = *v;
    let formula = x * rot * fr + y * fa;
    let floor = rot * fr;
    let floored = floor > formula;
    let (value, grad) = if floored {
        (floor, [rot, 0.0, 0.0, 0.0, fr])
    } else {
        (formula, [x * rot, y, rot * fr, fa, x * fr])
    };
    let mut seams = no_seam();
    if fr > 0.0 {
        seams[0] = (
            formula - floor,
            [(x - 1.0) * rot, y, rot * fr, fa, (x - 1.0) * fr],
            "X V Fr + Y Fa equals V Fr (lower bound)",
        );
    }
    Ok((Eval { value, grad, seams }, floored))
}

/// Equivalent radial load `P = X V Fr + Y Fa`, not smaller than `V Fr` (the usual tables give such a value; the
/// larger of the two is returned and `floored` says when `V Fr` was used).
///
/// `fr` and `fa` the radial and axial load in N (at least 0), `x` and `y` the factors of the caller (at least 0),
/// `v` the rotation factor (above 0). Result in N.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::drive::bearing_equivalent_radial_load;
/// let p = bearing_equivalent_radial_load(1000.0, 500.0, 0.56, 1.5, 1.0).unwrap();
/// assert!(!p.floored && (p.load - 1310.0).abs() < 1e-9);
/// let q = bearing_equivalent_radial_load(1000.0, 10.0, 0.4, 1.0, 1.0).unwrap();
/// assert!(q.floored && q.load == 1000.0);
/// ```
pub fn bearing_equivalent_radial_load(
    fr: f64,
    fa: f64,
    x: f64,
    y: f64,
    v: f64,
) -> Result<EquivalentLoad, Error> {
    let (ev, floored) = load_eval(&[fr, fa, x, y, v])?;
    not_nan(&[ev.value])?;
    Ok(EquivalentLoad {
        load: ev.value,
        floored,
    })
}

/// The low-level form of `bearing_equivalent_radial_load`: the result is the load; the lower bound is a seam
/// (the result has the warning `near_limit` when the two values are close).
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn bearing_equivalent_radial_load_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let (ev, _) = load_eval(values)?;
    finish(&ev, std_devs, correlation)
}

/// The form of `bearing_equivalent_radial_load` with a standard deviation (inputs independent).
///
/// # Errors
/// As the `_propagate` form.
pub fn bearing_equivalent_radial_load_u(
    fr: Measured<f64>,
    fa: Measured<f64>,
    x: Measured<f64>,
    y: Measured<f64>,
    v: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    bearing_equivalent_radial_load_propagate(
        &[fr.value(), fa.value(), x.value(), y.value(), v.value()],
        &[
            fr.std_dev(),
            fa.std_dev(),
            x.std_dev(),
            y.std_dev(),
            v.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

fn life_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    check_finite(v, &["c10", "p", "exponent"])?;
    all_positive(v, &["c10", "p", "exponent"])?;
    let x = Dual::<3>::vars(v);
    Ok((x[0] / x[1]).powd(x[2]).eval())
}

/// Basic rating life `L10 = (C/P)^a` in millions of revolutions.
///
/// `c10` the basic dynamic load rating in N, `p` the equivalent load in N, `exponent` the load-life exponent `a`
/// (3 for ball bearings and 10/3 for roller bearings; see `bearing_l10_life_with`). All above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument not above 0.
///
/// ```
/// use ricemath_machdesign::drive::bearing_l10_life;
/// assert!((bearing_l10_life(5000.0, 1000.0, 3.0).unwrap() - 125.0).abs() < 1e-9);
/// ```
pub fn bearing_l10_life(c10: f64, p: f64, exponent: f64) -> Result<f64, Error> {
    Ok(life_eval(&[c10, p, exponent])?.scalar()?)
}
forms1!(
    life_eval,
    bearing_l10_life_u,
    bearing_l10_life_propagate,
    3,
    [c10, p, exponent],
    "`bearing_l10_life`"
);

/// The exponent of a bearing kind from the settings.
///
/// # Errors
/// `BadSetting` for a value outside its range.
pub fn bearing_exponent(settings: &Settings, kind: BearingKind) -> Result<Measured<f64>, Error> {
    let (key, m) = match kind {
        BearingKind::Ball => ("bearing_exponent_ball", settings.bearing_exponent_ball),
        BearingKind::Roller => ("bearing_exponent_roller", settings.bearing_exponent_roller),
    };
    if !(m.value().is_finite() && (3.0..=4.0).contains(&m.value())) {
        return Err(Error::BadSetting { key });
    }
    Ok(m)
}

/// `bearing_l10_life` with the exponent of the settings of the caller for the bearing kind.
///
/// # Errors
/// `BadSetting`, `NotFinite`, or `OutOfRange`.
///
/// ```
/// use ricemath_machdesign::{Settings, drive::{bearing_l10_life_with, BearingKind}};
/// let l = bearing_l10_life_with(&Settings::DEFAULT, BearingKind::Roller, 5000.0, 1000.0).unwrap();
/// assert!((l - 213.746993335).abs() < 1e-8);
/// ```
pub fn bearing_l10_life_with(
    settings: &Settings,
    kind: BearingKind,
    c10: f64,
    p: f64,
) -> Result<f64, Error> {
    bearing_l10_life(c10, p, bearing_exponent(settings, kind)?.value())
}

/// The form of `bearing_l10_life_with` with standard deviations; the standard deviation of the exponent of the
/// settings is added.
///
/// # Errors
/// As the `_propagate` form and `BadSetting`.
pub fn bearing_l10_life_with_u(
    settings: &Settings,
    kind: BearingKind,
    c10: Measured<f64>,
    p: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    bearing_l10_life_u(c10, p, bearing_exponent(settings, kind)?)
}

fn hours_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_finite(v, &["c10", "p", "exponent", "speed"])?;
    all_positive(v, &["c10", "p", "exponent", "speed"])?;
    let x = Dual::<4>::vars(v);
    let l = (x[0] / x[1]).powd(x[2]);
    Ok((l * Dual::k(ratio(2500, 9)) / x[3]).eval())
}

/// Life in hours `L10h = 10^6 (C/P)^a / (3600 n)` for a speed `speed` in 1/s (revolutions per second, above 0).
/// The other arguments are as `bearing_l10_life`.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument not above 0.
///
/// ```
/// use ricemath_machdesign::drive::bearing_l10_hours;
/// let h = bearing_l10_hours(5000.0, 1000.0, 3.0, 25.0).unwrap();
/// assert!((h - 125.0e6 / 3600.0 / 25.0).abs() < 1e-6);
/// ```
pub fn bearing_l10_hours(c10: f64, p: f64, exponent: f64, speed: f64) -> Result<f64, Error> {
    Ok(hours_eval(&[c10, p, exponent, speed])?.scalar()?)
}
forms1!(
    hours_eval,
    bearing_l10_hours_u,
    bearing_l10_hours_propagate,
    4,
    [c10, p, exponent, speed],
    "`bearing_l10_hours`"
);

/// `bearing_l10_hours` with the exponent of the settings of the caller for the bearing kind.
///
/// # Errors
/// `BadSetting`, `NotFinite`, or `OutOfRange`.
pub fn bearing_l10_hours_with(
    settings: &Settings,
    kind: BearingKind,
    c10: f64,
    p: f64,
    speed: f64,
) -> Result<f64, Error> {
    bearing_l10_hours(c10, p, bearing_exponent(settings, kind)?.value(), speed)
}

/// The form of `bearing_l10_hours_with` with standard deviations; the standard deviation of the exponent of the
/// settings is added. The value is the plain result, bit for bit.
///
/// # Errors
/// As the `_propagate` form and `BadSetting`.
///
/// ```
/// use ricemath_machdesign::{Measured, Settings, drive::{bearing_l10_hours_with_u, BearingKind}};
/// let u = bearing_l10_hours_with_u(
///     &Settings::DEFAULT,
///     BearingKind::Ball,
///     Measured::new(5000.0, 50.0).unwrap(),
///     Measured::new(1000.0, 10.0).unwrap(),
///     Measured::exact(25.0),
/// )
/// .unwrap();
/// assert!(u.std_dev > 0.0);
/// ```
pub fn bearing_l10_hours_with_u(
    settings: &Settings,
    kind: BearingKind,
    c10: Measured<f64>,
    p: Measured<f64>,
    speed: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    bearing_l10_hours_u(c10, p, bearing_exponent(settings, kind)?, speed)
}
