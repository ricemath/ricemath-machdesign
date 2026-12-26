//! Endurance limit, finite life and fatigue safety factors.
//!
//! Units are SI: stresses in Pa, diameters in m, cycles are counts. `sa` is the alternating stress amplitude,
//! `sm` the mean stress, `se` the corrected endurance limit, `sut` the tensile strength and `sy` the yield strength.
//! The formulas of the safety factors and of the Basquin line are derived again from their definitions (see the
//! expansion note of this module). The endurance estimate and the size factor use the relations of NASA RP-1123,
//! which are calibration sets of `Settings` (`endurance_limit` and `size_factor`).
//!
//! A mean stress below 0 gets no credit from the Goodman, Soderberg, Gerber and elliptic lines: `sm` is taken as 0.
//! The Langer line uses `|sm|`. At `sm` = 0 the result has the warning `near_limit` when the point is within 2
//! standard deviations of the change.
//!
//! When not to use this module: aluminium and other metals with no endurance limit, corrosion, or a part whose
//! failure can hurt a person and that has no tests.

#![expect(clippy::similar_names, reason = "formula symbols differ by one letter")]
#![expect(clippy::doc_markdown, reason = "the form of the formula is kept")]
#![expect(clippy::needless_range_loop, reason = "index loops mirror the formula")]
#![expect(clippy::too_many_arguments, reason = "formula inputs are many scalar arguments")]
#![expect(clippy::manual_midpoint, reason = "the form of the formula is kept")]
#![expect(clippy::trivially_copy_pass_by_ref, reason = "trait signatures need references")]

use crate::error::Error;
use crate::exact::ratio;
use crate::settings::Settings;
use crate::settings::{EnduranceLimit, SizeFactor};
use crate::stress::{Eval, SafetyFactor, check_finite, finish, into_factor, no_seam, positive};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

const LN10: f64 = core::f64::consts::LN_10;
const MM_PER_M: f64 = 1000.0;
const CYCLES_LOW: f64 = 1.0e3;
const CYCLES_HIGH: f64 = 1.0e6;
const MPA: f64 = 1.0e6;
const F_LOW: f64 = ratio(1, 2);
const MARIN_MAX: f64 = ratio(3, 2);
const THREE: f64 = 3.0;

/// Add the variance of the settings (partial times standard deviation, squared) and the warnings of ranges.
/// `ranges` holds (index of input, lowest, highest, name).
fn finish_s<const N: usize, const K: usize>(
    ev: &Eval<N>,
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    settings: &[(f64, f64); K],
    ranges: &[(usize, f64, f64, &'static str)],
) -> Result<Propagated<f64, N>, UncertainError> {
    let mut p = finish(ev, std_devs, correlation)?;
    let mut extra = 0.0;
    for (partial, sd) in settings {
        extra += (partial * sd) * (partial * sd);
    }
    p.output.std_dev = libm::sqrt(p.output.std_dev * p.output.std_dev + extra);
    if p.output.warning.is_none() {
        for &(i, lo, hi, name) in ranges {
            if values[i] - 2.0 * std_devs[i] < lo || values[i] + 2.0 * std_devs[i] > hi {
                p.output.warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: name,
                });
                break;
            }
        }
    }
    Ok(p)
}

fn sds1(a: Measured<f64>) -> ([f64; 1], [f64; 1]) {
    ([a.value()], [a.std_dev()])
}

fn eval_of<const N: usize>(value: f64, grad: [f64; N]) -> Eval<N> {
    Eval {
        value,
        grad,
        seams: no_seam(),
    }
}

// ------------------------------------------------------ endurance estimate

fn endurance_eval(set: &EnduranceLimit, v: &[f64; 1]) -> Result<(Eval<1>, [(f64, f64); 3]), Error> {
    let sut = v[0];
    positive(sut, "sut")?;
    let (ratio_v, limit, cap) = (set.ratio, set.sut_limit, set.cap);
    let low = sut <= limit.value();
    let (value, grad, partials) = if low {
        (ratio_v.value() * sut, [ratio_v.value()], [sut, 0.0, 0.0])
    } else {
        (cap.value(), [0.0], [0.0, 0.0, 1.0])
    };
    let mut ev = eval_of(value, grad);
    ev.seams[0] = (limit.value() - sut, [-1.0], "sut");
    let s = [
        (partials[0], ratio_v.std_dev()),
        (partials[1], limit.std_dev()),
        (partials[2], cap.std_dev()),
    ];
    Ok((ev, s))
}

/// Endurance limit `Se'` of a steel specimen from its tensile strength (NASA RP-1123, equation 20).
///
/// `Se' = ratio * sut` up to `sut_limit`, else `cap`. The default set is `nasa_rp1123_endurance`
/// (0.5, 1400 MPa and 700 MPa): a rule of thumb for steel. `sut` in Pa, above 0. Result in Pa.
///
/// # Errors
/// `NotFinite` or `OutOfRange` for `sut`.
///
/// ```
/// use ricemath_machdesign::fatigue::endurance_limit_estimate;
/// assert_eq!(endurance_limit_estimate(600e6).unwrap(), 300e6);
/// assert_eq!(endurance_limit_estimate(2000e6).unwrap(), 700e6);
/// ```
pub fn endurance_limit_estimate(sut: f64) -> Result<f64, Error> {
    endurance_limit_estimate_with(&Settings::DEFAULT, sut)
}

/// The form of `endurance_limit_estimate` with the settings of the caller (`settings.endurance_limit`).
///
/// # Errors
/// `BadSetting` for a setting that is outside its range, and the errors of `endurance_limit_estimate`.
pub fn endurance_limit_estimate_with(settings: &Settings, sut: f64) -> Result<f64, Error> {
    settings.validate().map_err(|_| Error::BadSetting {
        key: "endurance_limit",
    })?;
    Ok(endurance_eval(&settings.endurance_limit, &[sut])?.0.value)
}

/// The low-level form of `endurance_limit_estimate`: correlated inputs and the gradient.
/// The standard deviations of the settings of the set are included.
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn endurance_limit_estimate_propagate(
    settings: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    settings.validate().map_err(|_| Error::BadSetting {
        key: "endurance_limit",
    })?;
    let (ev, s) = endurance_eval(&settings.endurance_limit, values)?;
    finish_s(&ev, values, std_devs, correlation, &s, &[])
}

/// The form of `endurance_limit_estimate` with a standard deviation.
///
/// # Errors
/// As the `_propagate` form.
pub fn endurance_limit_estimate_u(
    settings: &Settings,
    sut: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = sds1(sut);
    endurance_limit_estimate_propagate(settings, &v, &u, None).map(|p| p.output)
}

// ------------------------------------------------------------ size factor

fn size_eval(set: &SizeFactor, v: &[f64; 1]) -> Result<(Eval<1>, [(f64, f64); 4]), Error> {
    let d = v[0];
    positive(d, "diameter")?;
    if d > set.valid_max_diameter {
        return Err(Error::OutOfRange {
            argument: "diameter",
        });
    }
    let boundary = set.boundary.value();
    let (value, partials) = if d <= boundary {
        let (d0, e) = (set.reference_diameter.value(), set.exponent.value());
        let kb = libm::pow(d / d0, e);
        (kb, [-e * kb / d0, kb * libm::log(d / d0), 0.0, 0.0])
    } else {
        let (c, e) = (set.large_coefficient.value(), set.large_exponent.value());
        let kb = c * libm::pow(MM_PER_M * d, e);
        (kb, [0.0, 0.0, kb / c, kb * libm::log(MM_PER_M * d)])
    };
    let exponent = if d <= boundary {
        set.exponent.value()
    } else {
        set.large_exponent.value()
    };
    let mut ev = eval_of(value, [exponent * value / d]);
    ev.seams[0] = (boundary - d, [-1.0], "diameter");
    let s = [
        (partials[0], set.reference_diameter.std_dev()),
        (partials[1], set.exponent.std_dev()),
        (partials[2], set.large_coefficient.std_dev()),
        (partials[3], set.large_exponent.std_dev()),
    ];
    Ok((ev, s))
}

/// Size factor `kb` of a shaft in bending (NASA RP-1123, equations 21 and 22).
///
/// Up to the boundary (50 mm): `kb = (d / 7.6 mm)^-0.068`. From 50 mm to 250 mm: `kb = 1.85 d^-0.19` with `d`
/// in mm. The numbers are the fields of the set `set` (the named set is `SizeFactor::NASA_RP1123`; the field of
/// the settings is `settings.size_factor`). `diameter` in m, above 0 and at most 0.25. The result is a
/// dimensionless number. The set has no scatter, so there is no budget form.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for a diameter that is not above 0 or is above the range of the set.
///
/// ```
/// use ricemath_machdesign::fatigue::size_factor;
/// use ricemath_machdesign::settings::SizeFactor;
/// let kb = size_factor(&SizeFactor::NASA_RP1123, 0.0076).unwrap();
/// assert!((kb - 1.0).abs() < 1e-12);
/// ```
pub fn size_factor(set: &SizeFactor, diameter: f64) -> Result<f64, Error> {
    Ok(size_eval(set, &[diameter])?.0.value)
}

/// The low-level form of `size_factor`: correlated inputs and the gradient (the coefficients of the set are the
/// settings part of the uncertainty).
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn size_factor_propagate(
    set: &SizeFactor,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (ev, s) = size_eval(set, values)?;
    finish_s(
        &ev,
        values,
        std_devs,
        correlation,
        &s,
        &[(0, 0.0, set.valid_max_diameter, "diameter")],
    )
}

/// The form of `size_factor` with a standard deviation.
///
/// # Errors
/// As the `_propagate` form.
pub fn size_factor_u(
    set: &SizeFactor,
    diameter: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = sds1(diameter);
    size_factor_propagate(set, &v, &u, None).map(|p| p.output)
}

// ---------------------------------------------------------- surface factor

fn surface_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    check_finite(v, &["sut", "a", "b"])?;
    positive(v[0], "sut")?;
    positive(v[1], "a")?;
    let (sut, a, b) = (v[0] / MPA, v[1], v[2]);
    let raw = a * libm::pow(sut, b);
    let g = [b * raw / v[0], raw / a, raw * libm::log(sut)];
    let mut ev = if raw >= 1.0 {
        eval_of(1.0, [0.0; 3])
    } else {
        eval_of(raw, g)
    };
    ev.seams[0] = (1.0 - raw, [-g[0], -g[1], -g[2]], "sut");
    Ok(ev)
}

/// Surface factor `ka = a * (sut in MPa)^b`, limited to 1.
///
/// `a` and `b` have no default: the editions of the textbooks give different numbers. `sut` in Pa and above 0;
/// `a` above 0 (dimensionless for `sut` in MPa); `b` is dimensionless.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `sut` or `a` that is not above 0.
///
/// ```
/// use ricemath_machdesign::fatigue::surface_factor;
/// // a = 4.5 and b = -0.265 are example numbers of the caller, not a default of the library.
/// let ka = surface_factor(600e6, 4.5, -0.265).unwrap();
/// assert!(ka > 0.0 && ka <= 1.0);
/// ```
pub fn surface_factor(sut: f64, a: f64, b: f64) -> Result<f64, Error> {
    Ok(surface_eval(&[sut, a, b])?.value)
}

/// The low-level form of `surface_factor`: correlated inputs and the gradient.
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn surface_factor_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let ev = surface_eval(values)?;
    finish(&ev, std_devs, correlation)
}

/// The form of `surface_factor` with standard deviations (inputs independent).
///
/// # Errors
/// As the `_propagate` form.
pub fn surface_factor_u(
    sut: Measured<f64>,
    a: Measured<f64>,
    b: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    surface_factor_propagate(
        &[sut.value(), a.value(), b.value()],
        &[sut.std_dev(), a.std_dev(), b.std_dev()],
        None,
    )
    .map(|p| p.output)
}

// ---------------------------------------------------------- Marin product

/// The names of the six Marin factors, in the order of `MarinFactors`.
pub const MARIN_NAMES: [&str; 6] = [
    "surface",
    "size",
    "load",
    "temperature",
    "reliability",
    "miscellaneous",
];

/// The Marin factors. A factor that is `None` is not used (it counts as 1).
///
/// ```
/// use ricemath_machdesign::fatigue::MarinFactors;
/// let f = MarinFactors { surface: Some(0.8), ..MarinFactors::default() };
/// assert!(f.size.is_none());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MarinFactors {
    /// Surface factor.
    pub surface: Option<f64>,
    /// Size factor.
    pub size: Option<f64>,
    /// Load factor.
    pub load: Option<f64>,
    /// Temperature factor.
    pub temperature: Option<f64>,
    /// Reliability factor.
    pub reliability: Option<f64>,
    /// Miscellaneous factor.
    pub miscellaneous: Option<f64>,
}

impl MarinFactors {
    fn array(self) -> [Option<f64>; 6] {
        [
            self.surface,
            self.size,
            self.load,
            self.temperature,
            self.reliability,
            self.miscellaneous,
        ]
    }
}

/// The result of `marin_endurance_limit`: the limit and the factors that were used.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marin {
    /// The corrected endurance limit, Pa.
    pub value: f64,
    /// `used[i]` is true when the factor `MARIN_NAMES[i]` was in the product.
    pub used: [bool; 6],
}

fn marin_eval(v: &[f64; 7], used: &[bool; 6]) -> Result<Eval<7>, Error> {
    check_finite(
        v,
        &[
            "se_prime",
            "surface",
            "size",
            "load",
            "temperature",
            "reliability",
            "miscellaneous",
        ],
    )?;
    positive(v[0], "se_prime")?;
    for i in 0..6 {
        if used[i] && !(v[i + 1] > 0.0 && v[i + 1] <= MARIN_MAX) {
            return Err(Error::OutOfRange {
                argument: MARIN_NAMES[i],
            });
        }
    }
    let f = |i: usize| if used[i] { v[i + 1] } else { 1.0 };
    let mut value = v[0];
    for i in 0..6 {
        value *= f(i);
    }
    let mut grad = [0.0; 7];
    grad[0] = value / v[0];
    for i in 0..6 {
        let mut p = v[0];
        for j in 0..6 {
            if j != i {
                p *= f(j);
            }
        }
        grad[i + 1] = p;
    }
    Ok(eval_of(value, grad))
}

fn marin_values(se_prime: f64, factors: &MarinFactors) -> ([f64; 7], [bool; 6]) {
    let a = factors.array();
    let mut v = [se_prime, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let mut used = [false; 6];
    for i in 0..6 {
        if let Some(x) = a[i] {
            v[i + 1] = x;
            used[i] = true;
        }
    }
    (v, used)
}

/// Corrected endurance limit `Se = Se' * ka * kb * kc * kd * ke * kf` (the product of the factors that are given).
///
/// `se_prime` in Pa and above 0. Each factor that is given is above 0 and at most 1.5. The answer lists the
/// factors that were used. The product is a definition (derived).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` naming the argument (a factor is named by `MARIN_NAMES`).
///
/// ```
/// use ricemath_machdesign::fatigue::{marin_endurance_limit, MarinFactors};
/// let f = MarinFactors { surface: Some(0.8), size: Some(0.9), ..MarinFactors::default() };
/// let r = marin_endurance_limit(300e6, &f).unwrap();
/// assert!((r.value - 216e6).abs() < 1.0);
/// assert_eq!(r.used, [true, true, false, false, false, false]);
/// ```
pub fn marin_endurance_limit(se_prime: f64, factors: &MarinFactors) -> Result<Marin, Error> {
    let (v, used) = marin_values(se_prime, factors);
    Ok(Marin {
        value: marin_eval(&v, &used)?.value,
        used,
    })
}

/// The low-level form of `marin_endurance_limit`. `values` holds `se_prime` and the six factors; a factor with
/// `used` false counts as 1 and has standard deviation 0 (its gradient entry is still given).
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn marin_endurance_limit_propagate(
    values: &[f64; 7],
    std_devs: &[f64; 7],
    correlation: Option<&[[f64; 7]; 7]>,
    used: &[bool; 6],
) -> Result<Propagated<f64, 7>, UncertainError> {
    let ev = marin_eval(values, used)?;
    let mut u = *std_devs;
    for i in 0..6 {
        if !used[i] {
            u[i + 1] = 0.0;
        }
    }
    let ranges = [
        (1, 0.0, MARIN_MAX, "surface"),
        (2, 0.0, MARIN_MAX, "size"),
        (3, 0.0, MARIN_MAX, "load"),
        (4, 0.0, MARIN_MAX, "temperature"),
        (5, 0.0, MARIN_MAX, "reliability"),
        (6, 0.0, MARIN_MAX, "miscellaneous"),
    ];
    let mut checked = [(0, 0.0, 0.0, ""); 6];
    let mut n = 0;
    for r in ranges {
        if used[r.0 - 1] {
            checked[n] = r;
            n += 1;
        }
    }
    finish_s(
        &ev,
        values,
        &u,
        correlation,
        &[] as &[(f64, f64); 0],
        &checked[..n],
    )
}

/// The form of `marin_endurance_limit` with standard deviations (inputs independent). A factor that is
/// `None` is not used.
///
/// # Errors
/// As the `_propagate` form.
pub fn marin_endurance_limit_u(
    se_prime: Measured<f64>,
    factors: [Option<Measured<f64>>; 6],
) -> Result<Uncertain<f64>, UncertainError> {
    let mut v = [se_prime.value(), 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let mut u = [se_prime.std_dev(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let mut used = [false; 6];
    for i in 0..6 {
        if let Some(m) = factors[i] {
            v[i + 1] = m.value();
            u[i + 1] = m.std_dev();
            used[i] = true;
        }
    }
    marin_endurance_limit_propagate(&v, &u, None, &used).map(|p| p.output)
}

// ------------------------------------------------------------ Basquin line

/// The outcome of `basquin_cycles`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Life {
    /// The cycles to failure, between 10^3 and 10^6.
    Cycles(f64),
    /// The reversed stress is below the endurance limit: no failure is expected.
    NoFailureExpected,
}

fn basquin_check(sut: f64, se: f64, f: f64) -> Result<(), Error> {
    positive(sut, "sut")?;
    positive(se, "se")?;
    if !f.is_finite() {
        return Err(Error::NotFinite { argument: "f" });
    }
    if !(F_LOW..=1.0).contains(&f) {
        return Err(Error::OutOfRange { argument: "f" });
    }
    if f * sut <= se {
        return Err(Error::OutOfRange { argument: "se" });
    }
    Ok(())
}

/// `a`, `b`, `ln` of the strength at the point and their partials with respect to `sut`, `se`, `f`.
fn basquin_ab(sut: f64, se: f64, f: f64) -> (f64, f64, [f64; 3], [f64; 3]) {
    let a = f * sut * f * sut / se;
    let b = -libm::log10(f * sut / se) / THREE;
    let da = [2.0 / sut, -1.0 / se, 2.0 / f]; // d ln a
    let k = 1.0 / (THREE * LN10);
    let db = [-k / sut, k / se, -k / f];
    (a, b, da, db)
}

fn strength_eval(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_finite(v, &["cycles", "sut", "se", "f"])?;
    positive(v[0], "cycles")?;
    basquin_check(v[1], v[2], v[3])?;
    if !(CYCLES_LOW..=CYCLES_HIGH).contains(&v[0]) {
        return Err(Error::OutOfRange { argument: "cycles" });
    }
    let (a, b, da, db) = basquin_ab(v[1], v[2], v[3]);
    let ln_n = libm::log(v[0]);
    let s = a * libm::pow(v[0], b);
    let g = [
        b * s / v[0],
        s * (da[0] + db[0] * ln_n),
        s * (da[1] + db[1] * ln_n),
        s * (da[2] + db[2] * ln_n),
    ];
    Ok(eval_of(s, g))
}

/// Strength `S = a N^b` of the Basquin line at `cycles` (10^3 to 10^6), with `a = (f sut)^2 / se` and
/// `b = -log10(f sut / se) / 3`. Stresses in Pa. `f` is the strength fraction at 10^3 cycles (0.5 to 1; no default).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `cycles` outside 10^3 to 10^6, `f` outside 0.5 to 1, a stress that is not
/// above 0, or `f * sut` that is not above `se`.
///
/// ```
/// use ricemath_machdesign::fatigue::basquin_strength;
/// let s = basquin_strength(1e3, 600e6, 200e6, 0.9).unwrap();
/// assert!((s - 540e6).abs() < 1.0);
/// ```
pub fn basquin_strength(cycles: f64, sut: f64, se: f64, f: f64) -> Result<f64, Error> {
    Ok(strength_eval(&[cycles, sut, se, f])?.value)
}

/// The low-level form of `basquin_strength`: correlated inputs and the gradient.
///
/// # Errors
/// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
pub fn basquin_strength_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    let ev = strength_eval(values)?;
    finish_s(
        &ev,
        values,
        std_devs,
        correlation,
        &[] as &[(f64, f64); 0],
        &[(0, CYCLES_LOW, CYCLES_HIGH, "cycles"), (3, F_LOW, 1.0, "f")],
    )
}

/// The form of `basquin_strength` with standard deviations (inputs independent).
///
/// # Errors
/// As the `_propagate` form.
pub fn basquin_strength_u(
    cycles: Measured<f64>,
    sut: Measured<f64>,
    se: Measured<f64>,
    f: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    basquin_strength_propagate(
        &[cycles.value(), sut.value(), se.value(), f.value()],
        &[cycles.std_dev(), sut.std_dev(), se.std_dev(), f.std_dev()],
        None,
    )
    .map(|p| p.output)
}

fn cycles_eval(v: &[f64; 4]) -> Result<Option<Eval<4>>, Error> {
    check_finite(v, &["sa", "sut", "se", "f"])?;
    positive(v[0], "sa")?;
    basquin_check(v[1], v[2], v[3])?;
    if v[0] < v[2] {
        return Ok(None);
    }
    if v[0] > v[3] * v[1] {
        return Err(Error::OutOfRange { argument: "sa" });
    }
    let (a, b, da, db) = basquin_ab(v[1], v[2], v[3]);
    let g0 = libm::log(v[0] / a);
    let ln_n = g0 / b;
    let n = libm::exp(ln_n);
    // d ln N = (d ln sa - d ln a) / b - g0 db / b^2
    let part = |dln_sa: f64, dla: f64, dbi: f64| n * ((dln_sa - dla) / b - g0 * dbi / (b * b));
    let g = [
        part(1.0 / v[0], 0.0, 0.0),
        part(0.0, da[0], db[0]),
        part(0.0, da[1], db[1]),
        part(0.0, da[2], db[2]),
    ];
    Ok(Some(eval_of(n, g)))
}

/// Cycles to failure from a fully reversed stress `sa_reversed`, on the Basquin line: `N = (sa / a)^(1/b)`.
///
/// Stresses in Pa. A stress below `se` gives `Life::NoFailureExpected`. A stress above `f * sut` (fewer than
/// 10^3 cycles) is an error.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` as for `basquin_strength` and for a stress above `f * sut`.
///
/// ```
/// use ricemath_machdesign::fatigue::{basquin_cycles, Life};
/// assert_eq!(basquin_cycles(150e6, 600e6, 200e6, 0.9).unwrap(), Life::NoFailureExpected);
/// let Life::Cycles(n) = basquin_cycles(540e6, 600e6, 200e6, 0.9).unwrap() else { panic!() };
/// assert!((n - 1e3).abs() < 1e-6);
/// ```
pub fn basquin_cycles(sa_reversed: f64, sut: f64, se: f64, f: f64) -> Result<Life, Error> {
    Ok(match cycles_eval(&[sa_reversed, sut, se, f])? {
        Some(ev) => Life::Cycles(ev.value),
        None => Life::NoFailureExpected,
    })
}

/// The low-level form of `basquin_cycles`: correlated inputs and the gradient of `N`.
///
/// # Errors
/// `Unavailable` with the reason `no failure expected` when the stress is below `se`, and the errors of the
/// other `_propagate` forms.
pub fn basquin_cycles_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    let Some(ev) = cycles_eval(values)? else {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "no failure expected",
        }));
    };
    finish_s(
        &ev,
        values,
        std_devs,
        correlation,
        &[] as &[(f64, f64); 0],
        &[(3, F_LOW, 1.0, "f")],
    )
}

/// The form of `basquin_cycles` with standard deviations (inputs independent).
///
/// # Errors
/// As the `_propagate` form.
pub fn basquin_cycles_u(
    sa_reversed: Measured<f64>,
    sut: Measured<f64>,
    se: Measured<f64>,
    f: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    basquin_cycles_propagate(
        &[sa_reversed.value(), sut.value(), se.value(), f.value()],
        &[
            sa_reversed.std_dev(),
            sut.std_dev(),
            se.std_dev(),
            f.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

// ----------------------------------------------------------- safety factors

#[derive(Clone, Copy)]
enum Line {
    Goodman,
    Soderberg,
    Gerber,
    Elliptic,
}

/// Safety factor on a line with `1/n = D(A, B)`, `A = sa/se`, `B = sm/st` (`sm` below 0 taken as 0).
fn line_eval(line: Line, v: &[f64; 4]) -> Result<Eval<4>, Error> {
    check_finite(v, &["sa", "sm", "se", "strength"])?;
    if v[0] < 0.0 {
        return Err(Error::OutOfRange { argument: "sa" });
    }
    positive(v[2], "se")?;
    positive(v[3], "strength")?;
    let sm = v[1].max(0.0);
    let (a, b) = (v[0] / v[2], sm / v[3]);
    let (d, dda, ddb) = match line {
        Line::Goodman | Line::Soderberg => (a + b, 1.0, 1.0),
        Line::Gerber => {
            let s = libm::sqrt(a * a + 4.0 * b * b);
            if s == 0.0 {
                (0.0, 0.0, 0.0)
            } else {
                ((a + s) / 2.0, (1.0 + a / s) / 2.0, 2.0 * b / s)
            }
        }
        Line::Elliptic => {
            let r = libm::sqrt(a * a + b * b);
            if r == 0.0 {
                (0.0, 0.0, 0.0)
            } else {
                (r, a / r, b / r)
            }
        }
    };
    if d <= 0.0 {
        return Ok(eval_of(f64::INFINITY, [f64::NAN; 4]));
    }
    let n = 1.0 / d;
    let n2 = n * n;
    let mean_active = if v[1] > 0.0 { 1.0 } else { 0.0 };
    let g = [
        -n2 * dda / v[2],
        -n2 * ddb / v[3] * mean_active,
        n2 * dda * v[0] / (v[2] * v[2]),
        n2 * ddb * sm / (v[3] * v[3]),
    ];
    let mut ev = eval_of(n, g);
    ev.seams[0] = (v[1], [0.0, 1.0, 0.0, 0.0], "sm");
    Ok(ev)
}

fn langer_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    check_finite(v, &["sa", "sm", "sy"])?;
    if v[0] < 0.0 {
        return Err(Error::OutOfRange { argument: "sa" });
    }
    positive(v[2], "sy")?;
    let t = v[0] + v[1].abs();
    if t <= 0.0 {
        return Ok(eval_of(f64::INFINITY, [f64::NAN; 3]));
    }
    let n = v[2] / t;
    let sign = if v[1] < 0.0 { -1.0 } else { 1.0 };
    let mut ev = eval_of(n, [-n / t, -n / t * sign, 1.0 / t]);
    ev.seams[0] = (v[1], [0.0, 1.0, 0.0], "sm");
    Ok(ev)
}

/// Safety factor on the modified Goodman line: `1/n = sa/se + sm/sut`.
///
/// Stresses in Pa. A mean stress below 0 gets no credit (`sm` is taken as 0). The result is
/// `SafetyFactor::NoLoad` when there is no stress.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `sa` below 0 or a strength that is not above 0.
///
/// ```
/// use ricemath_machdesign::fatigue::modified_goodman;
/// use ricemath_machdesign::stress::SafetyFactor;
/// let SafetyFactor::Finite(n) = modified_goodman(100e6, 150e6, 200e6, 600e6).unwrap() else { panic!() };
/// assert!((n - 4.0 / 3.0).abs() < 1e-12);
/// ```
pub fn modified_goodman(sa: f64, sm: f64, se: f64, sut: f64) -> Result<SafetyFactor, Error> {
    Ok(into_factor(
        line_eval(Line::Goodman, &[sa, sm, se, sut])?.value,
    ))
}

/// Safety factor on the Soderberg line: `1/n = sa/se + sm/sy`.
///
/// Stresses in Pa. A mean stress below 0 gets no credit (`sm` is taken as 0).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `sa` below 0 or a strength that is not above 0.
///
/// ```
/// use ricemath_machdesign::fatigue::soderberg;
/// use ricemath_machdesign::stress::SafetyFactor;
/// let SafetyFactor::Finite(n) = soderberg(100e6, 150e6, 200e6, 450e6).unwrap() else { panic!() };
/// assert!((n - 1.2).abs() < 1e-12);
/// ```
pub fn soderberg(sa: f64, sm: f64, se: f64, sy: f64) -> Result<SafetyFactor, Error> {
    Ok(into_factor(
        line_eval(Line::Soderberg, &[sa, sm, se, sy])?.value,
    ))
}

/// Safety factor on the Gerber parabola: `n sa/se + (n sm/sut)^2 = 1`, solved as
/// `n = 2 / (A + sqrt(A^2 + 4 B^2))` with `A = sa/se` and `B = sm/sut` (no loss of digits when `sm` is near 0).
///
/// Stresses in Pa. A mean stress below 0 gets no credit (`sm` is taken as 0).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `sa` below 0 or a strength that is not above 0.
///
/// ```
/// use ricemath_machdesign::fatigue::gerber;
/// use ricemath_machdesign::stress::SafetyFactor;
/// let SafetyFactor::Finite(n) = gerber(100e6, 150e6, 200e6, 600e6).unwrap() else { panic!() };
/// assert!((n - 1.656_854_249_49).abs() < 1e-9);
/// ```
pub fn gerber(sa: f64, sm: f64, se: f64, sut: f64) -> Result<SafetyFactor, Error> {
    Ok(into_factor(
        line_eval(Line::Gerber, &[sa, sm, se, sut])?.value,
    ))
}

/// Safety factor on the ellipse: `(n sa/se)^2 + (n sm/sy)^2 = 1`.
///
/// Stresses in Pa. A mean stress below 0 gets no credit (`sm` is taken as 0).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `sa` below 0 or a strength that is not above 0.
///
/// ```
/// use ricemath_machdesign::fatigue::elliptic;
/// use ricemath_machdesign::stress::SafetyFactor;
/// let SafetyFactor::Finite(n) = elliptic(100e6, 150e6, 200e6, 450e6).unwrap() else { panic!() };
/// assert!((n - 1.664_100_588_68).abs() < 1e-9);
/// ```
pub fn elliptic(sa: f64, sm: f64, se: f64, sy: f64) -> Result<SafetyFactor, Error> {
    Ok(into_factor(
        line_eval(Line::Elliptic, &[sa, sm, se, sy])?.value,
    ))
}

/// Safety factor against yield in the first cycle (Langer): `n = sy / (sa + |sm|)`. Stresses in Pa.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for `sa` below 0 or `sy` that is not above 0.
///
/// ```
/// use ricemath_machdesign::fatigue::langer_first_cycle;
/// use ricemath_machdesign::stress::SafetyFactor;
/// let SafetyFactor::Finite(n) = langer_first_cycle(100e6, 150e6, 450e6).unwrap() else { panic!() };
/// assert!((n - 1.8).abs() < 1e-12);
/// ```
pub fn langer_first_cycle(sa: f64, sm: f64, sy: f64) -> Result<SafetyFactor, Error> {
    Ok(into_factor(langer_eval(&[sa, sm, sy])?.value))
}

macro_rules! safety_forms {
    ($plain:ident, $u:ident, $prop:ident, $eval:expr, $n:literal, [$($a:ident),+]) => {
        #[doc = concat!("The low-level form of `", stringify!($plain), "`: correlated inputs and the gradient.")]
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Unavailable` (no load) and the plain errors.
        pub fn $prop(
            values: &[f64; $n],
            std_devs: &[f64; $n],
            correlation: Option<&[[f64; $n]; $n]>,
        ) -> Result<Propagated<f64, $n>, UncertainError> {
            let ev = $eval(values)?;
            finish(&ev, std_devs, correlation)
        }

        #[doc = concat!("The form of `", stringify!($plain), "` with standard deviations (inputs independent).")]
        ///
        /// # Errors
        /// As the `_propagate` form.
        pub fn $u($($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            $prop(&[$($a.value()),+], &[$($a.std_dev()),+], None).map(|p| p.output)
        }
    };
}

safety_forms!(
    modified_goodman,
    modified_goodman_u,
    modified_goodman_propagate,
    |v: &[f64; 4]| line_eval(Line::Goodman, v),
    4,
    [sa, sm, se, sut]
);
safety_forms!(
    soderberg,
    soderberg_u,
    soderberg_propagate,
    |v: &[f64; 4]| line_eval(Line::Soderberg, v),
    4,
    [sa, sm, se, sy]
);
safety_forms!(
    gerber,
    gerber_u,
    gerber_propagate,
    |v: &[f64; 4]| line_eval(Line::Gerber, v),
    4,
    [sa, sm, se, sut]
);
safety_forms!(
    elliptic,
    elliptic_u,
    elliptic_propagate,
    |v: &[f64; 4]| line_eval(Line::Elliptic, v),
    4,
    [sa, sm, se, sy]
);
safety_forms!(
    langer_first_cycle,
    langer_first_cycle_u,
    langer_first_cycle_propagate,
    langer_eval,
    3,
    [sa, sm, sy]
);

// ------------------------------------------------------------ Miner damage

fn miner_check(applied: &[f64], to_failure: &[f64]) -> Result<(), Error> {
    if applied.len() != to_failure.len() {
        return Err(Error::OutOfRange {
            argument: "to_failure",
        });
    }
    for (&n, &big) in applied.iter().zip(to_failure) {
        if !n.is_finite() {
            return Err(Error::NotFinite {
                argument: "applied",
            });
        }
        if n < 0.0 {
            return Err(Error::OutOfRange {
                argument: "applied",
            });
        }
        positive(big, "to_failure")?;
    }
    Ok(())
}

/// Palmgren-Miner damage `D = sum n_i / N_i` (a definition). The two slices have the same length; each
/// `applied` is 0 or more and each `to_failure` is above 0. The limit on `D` is the choice of the caller.
///
/// # Errors
/// `OutOfRange` for slices of different length or a value outside its range; `NotFinite`.
///
/// ```
/// use ricemath_machdesign::fatigue::palmgren_miner_damage;
/// let d = palmgren_miner_damage(&[1e4, 5e4], &[1e5, 1e6]).unwrap();
/// assert!((d - 0.15).abs() < 1e-12);
/// ```
pub fn palmgren_miner_damage(applied: &[f64], to_failure: &[f64]) -> Result<f64, Error> {
    miner_check(applied, to_failure)?;
    let mut d = 0.0;
    for (n, big) in applied.iter().zip(to_failure) {
        d += n / big;
    }
    Ok(d)
}

/// The form of `palmgren_miner_damage` with standard deviations (inputs independent, exact derivatives
/// `1/N_i` and `-n_i/N_i^2`). The slices have no `_propagate` form because their length is not known.
///
/// # Errors
/// As `palmgren_miner_damage`, and `BadStdDev`-free: a `Measured` is already checked.
pub fn palmgren_miner_damage_u(
    applied: &[Measured<f64>],
    to_failure: &[Measured<f64>],
) -> Result<Uncertain<f64>, UncertainError> {
    if applied.len() != to_failure.len() {
        return Err(Error::OutOfRange {
            argument: "to_failure",
        }
        .into());
    }
    let mut d = 0.0;
    let mut var = 0.0;
    for (n, big) in applied.iter().zip(to_failure) {
        miner_check(&[n.value()], &[big.value()])?;
        d += n.value() / big.value();
        let (g1, g2) = (1.0 / big.value(), -n.value() / (big.value() * big.value()));
        var +=
            (g1 * n.std_dev()) * (g1 * n.std_dev()) + (g2 * big.std_dev()) * (g2 * big.std_dev());
    }
    Ok(Uncertain {
        value: d,
        std_dev: libm::sqrt(var),
        warning: None,
    })
}
