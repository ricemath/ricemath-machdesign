//! Curved beams, press fits, fillet weld groups, power screws and clutches.
//!
//! Units are SI: forces in N, moments and torques in N m, lengths in m, stresses and moduli in Pa. Angles are in
//! radians. All formulas are derived again from the definitions (see the expansion note of this module); none
//! uses a fitted number, so no function here has a setting.
//!
//! When not to use this module: a weld with fatigue load or poor access, a press fit that heats up or runs near
//! yield, a thick curved beam with a shear load, and a clutch with a thermal load: use the applicable code.

#![expect(clippy::manual_midpoint, reason = "the form of the formula is kept")]

use crate::dual::{Dual, forms1};
use crate::error::Error;
use crate::stress::{Eval, finish, not_nan};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::PI;

/// Argument rule: 0 any finite value, 1 at least 0, 2 above 0.
fn chk(values: &[f64], names: &[&'static str], rule: &[u8]) -> Result<(), Error> {
    for ((v, n), r) in values.iter().zip(names).zip(rule) {
        if !v.is_finite() {
            return Err(Error::NotFinite { argument: n });
        }
        if (*r == 1 && *v < 0.0) || (*r == 2 && *v <= 0.0) {
            return Err(Error::OutOfRange { argument: n });
        }
    }
    Ok(())
}

fn out_of_range(argument: &'static str) -> Error {
    Error::OutOfRange { argument }
}

/// Generates the `_propagate` and `_u` forms of a function with several outputs and no setting.
macro_rules! forms_n {
    ($eval:ident, $s:ident { $($f:ident),+ }, $u:ident, $prop:ident, $n:literal, [$($a:ident),+], $what:literal) => {
        #[doc = concat!("The low-level form of ", $what, ": correlated inputs and one gradient for each output.")]
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
        pub fn $prop(
            values: &[f64; $n],
            std_devs: &[f64; $n],
            correlation: Option<&[[f64; $n]; $n]>,
        ) -> Result<$s<Propagated<f64, $n>>, UncertainError> {
            let [$($f),+] = $eval(values)?;
            Ok($s { $($f: finish(&$f, std_devs, correlation)?),+ })
        }

        #[doc = concat!("The form of ", $what, " with standard deviations (inputs independent).")]
        ///
        /// # Errors
        /// As the `_propagate` form.
        pub fn $u($($a: Measured<f64>),+) -> Result<$s<Uncertain<f64>>, UncertainError> {
            let p = $prop(&[$($a.value()),+], &[$($a.std_dev()),+], None)?;
            Ok($s { $($f: p.$f.output),+ })
        }
    };
}

// ------------------------------------------------------------ curved beams

/// The result of `curved_beam_stress`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvedBeamStress<T = f64> {
    /// Bending plus axial stress at the inner fibre, Pa.
    pub inner: T,
    /// Bending plus axial stress at the outer fibre, Pa.
    pub outer: T,
}

const CB_NAMES: [&str; 7] = ["moment", "force", "area", "r_c", "e", "r_i", "r_o"];

fn curved_eval(v: &[f64; 7]) -> Result<[Eval<7>; 2], Error> {
    chk(v, &CB_NAMES, &[0, 0, 2, 2, 2, 2, 2])?;
    if v[5] >= v[6] {
        return Err(out_of_range("r_o"));
    }
    if v[4] >= v[3] || v[3] - v[4] <= v[5] || v[3] - v[4] >= v[6] {
        return Err(out_of_range("e"));
    }
    let x: [Dual<7>; 7] = Dual::vars(v);
    let (m, f, a, rc, e, ri, ro) = (x[0], x[1], x[2], x[3], x[4], x[5], x[6]);
    let rn = rc - e;
    let inner = m * (rn - ri) / (a * e * ri) + f / a;
    let outer = m * (rn - ro) / (a * e * ro) + f / a;
    Ok([inner.eval(), outer.eval()])
}

/// Stress at the inner and outer fibre of a curved beam (Winkler theory).
///
/// `sigma_i = M (r_n - r_i)/(A e r_i) + F/A` and `sigma_o = M (r_n - r_o)/(A e r_o) + F/A`, with `r_n = r_c - e`.
/// A moment that makes the beam straighter is positive. `area` in m^2, `r_c` (radius of the centroid) in m,
/// `e` (the eccentricity `r_c - r_n`) in m, `r_i` and `r_o` in m. Give `e` from `curved_beam_eccentricity_rectangle`
/// or `curved_beam_eccentricity_circle`: they avoid the loss of digits of the difference `r_c - r_n`. Range:
/// `0 < r_i < r_n < r_o`, `0 < e < r_c`. `force` is the normal force through the centroid, positive in tension.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::curved_beam_stress;
/// // rectangle 0.02 m wide, 0.02 m high, inner radius 0.05 m
/// let e = ricemath_machdesign::joint::curved_beam_eccentricity_rectangle(0.05, 0.02).unwrap();
/// let s = curved_beam_stress(100.0, 0.0, 4.0e-4, 0.06, e, 0.05, 0.07).unwrap();
/// assert!(s.inner > 0.0 && s.outer < 0.0);
/// ```
pub fn curved_beam_stress(
    moment: f64,
    force: f64,
    area: f64,
    r_c: f64,
    e: f64,
    r_i: f64,
    r_o: f64,
) -> Result<CurvedBeamStress, Error> {
    let [i, o] = curved_eval(&[moment, force, area, r_c, e, r_i, r_o])?;
    not_nan(&[i.value, o.value])?;
    Ok(CurvedBeamStress {
        inner: i.value,
        outer: o.value,
    })
}
forms_n!(
    curved_eval,
    CurvedBeamStress { inner, outer },
    curved_beam_stress_u,
    curved_beam_stress_propagate,
    7,
    [moment, force, area, r_c, e, r_i, r_o],
    "`curved_beam_stress`"
);

fn rect_rn(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    chk(v, &["r_i", "h"], &[2, 2])?;
    let x: [Dual<2>; 2] = Dual::vars(v);
    let (ri, h) = (x[0], x[1]);
    Ok((h / ((ri + h) / ri).ln()).eval())
}

/// Neutral radius of a rectangular curved beam, `r_n = h / ln(r_o / r_i)` with `r_o = r_i + h`.
///
/// `r_i` is the inner radius and `h` the depth of the section, both in m and above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::neutral_radius_rectangle;
/// let rn = neutral_radius_rectangle(0.05, 0.02).unwrap();
/// assert!((rn - 0.0594402682398).abs() < 1e-12);
/// ```
pub fn neutral_radius_rectangle(r_i: f64, h: f64) -> Result<f64, Error> {
    Ok(rect_rn(&[r_i, h])?.scalar()?)
}
forms1!(
    rect_rn,
    neutral_radius_rectangle_u,
    neutral_radius_rectangle_propagate,
    2,
    [r_i, h],
    "`neutral_radius_rectangle`"
);

fn circle_rn(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    chk(v, &["r_c", "radius"], &[2, 2])?;
    if v[1] >= v[0] {
        return Err(out_of_range("radius"));
    }
    let x: [Dual<2>; 2] = Dual::vars(v);
    let (rc, r) = (x[0], x[1]);
    // R^2 / (2 (r_c - s)) with s = sqrt(r_c^2 - R^2) equals (r_c + s)/2 and has no cancellation.
    Ok(((rc + (rc * rc - r * r).sqrt()) / Dual::k(2.0)).eval())
}

/// Neutral radius of a circular curved beam, `r_n = R^2 / (2 (r_c - sqrt(r_c^2 - R^2)))`.
///
/// The code uses the equal form `(r_c + sqrt(r_c^2 - R^2))/2`, which does not lose digits for a large `r_c`.
/// `r_c` is the radius of the centroid and `radius` the radius of the section, both in m, with `0 < radius < r_c`.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::neutral_radius_circle;
/// let rn = neutral_radius_circle(0.05, 0.02).unwrap();
/// assert!((rn - 0.0479128784748).abs() < 1e-12);
/// ```
pub fn neutral_radius_circle(r_c: f64, radius: f64) -> Result<f64, Error> {
    Ok(circle_rn(&[r_c, radius])?.scalar()?)
}
forms1!(
    circle_rn,
    neutral_radius_circle_u,
    neutral_radius_circle_propagate,
    2,
    [r_c, radius],
    "`neutral_radius_circle`"
);

fn trap_rn(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    chk(v, &["r_i", "h", "b_i", "b_o"], &[2, 2, 1, 1])?;
    if v[2] + v[3] <= 0.0 {
        return Err(out_of_range("b_i"));
    }
    let x: [Dual<4>; 4] = Dual::vars(v);
    let (ri, h, bi, bo) = (x[0], x[1], x[2], x[3]);
    let s = (bo - bi) / h;
    let area = h * (bi + bo) / Dual::k(2.0);
    let integral = (bi - s * ri) * ((ri + h) / ri).ln() + s * h;
    Ok((area / integral).eval())
}

/// Neutral radius of a trapezoid section, `r_n = A / integral(dA/r)`.
///
/// The width goes linearly from `b_i` at the inner radius `r_i` to `b_o` at `r_i + h`. With `w(r) = b_i + s (r - r_i)`,
/// `s = (b_o - b_i)/h`: `A = h (b_i + b_o)/2` and `integral = (b_i - s r_i) ln(r_o/r_i) + s h`.
/// All lengths in m; `r_i` and `h` above 0, `b_i` and `b_o` at least 0 and not both 0 (a triangle has one of them 0).
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::{neutral_radius_rectangle, neutral_radius_trapezoid};
/// let a = neutral_radius_trapezoid(0.05, 0.02, 0.01, 0.01).unwrap();
/// assert!((a - neutral_radius_rectangle(0.05, 0.02).unwrap()).abs() < 1e-12);
/// ```
pub fn neutral_radius_trapezoid(r_i: f64, h: f64, b_i: f64, b_o: f64) -> Result<f64, Error> {
    Ok(trap_rn(&[r_i, h, b_i, b_o])?.scalar()?)
}
forms1!(
    trap_rn,
    neutral_radius_trapezoid_u,
    neutral_radius_trapezoid_propagate,
    4,
    [r_i, h, b_i, b_o],
    "`neutral_radius_trapezoid`"
);

fn t_rn(v: &[f64; 5]) -> Result<Eval<5>, Error> {
    chk(
        v,
        &[
            "r_i",
            "flange_width",
            "flange_thickness",
            "web_thickness",
            "web_height",
        ],
        &[2, 2, 2, 2, 2],
    )?;
    let x: [Dual<5>; 5] = Dual::vars(v);
    let (ri, bf, tf, tw, hw) = (x[0], x[1], x[2], x[3], x[4]);
    let r1 = ri + tf;
    let area = bf * tf + tw * hw;
    let integral = bf * (r1 / ri).ln() + tw * ((r1 + hw) / r1).ln();
    Ok((area / integral).eval())
}

/// Neutral radius of a T section, `r_n = A / integral(dA/r)`, as the sum over its two rectangles.
///
/// The flange (width `flange_width`, thickness `flange_thickness`) is at the inner radius `r_i`; the web
/// (thickness `web_thickness`, height `web_height`) goes outward from the flange. For a T with the flange outside,
/// use the section mirrored with `r_i` the inner radius of the web. All lengths in m and above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::neutral_radius_t_section;
/// let rn = neutral_radius_t_section(0.05, 0.03, 0.005, 0.005, 0.02).unwrap();
/// assert!(rn > 0.05 && rn < 0.075);
/// ```
pub fn neutral_radius_t_section(
    r_i: f64,
    flange_width: f64,
    flange_thickness: f64,
    web_thickness: f64,
    web_height: f64,
) -> Result<f64, Error> {
    Ok(t_rn(&[
        r_i,
        flange_width,
        flange_thickness,
        web_thickness,
        web_height,
    ])?
    .scalar()?)
}
forms1!(
    t_rn,
    neutral_radius_t_section_u,
    neutral_radius_t_section_propagate,
    5,
    [
        r_i,
        flange_width,
        flange_thickness,
        web_thickness,
        web_height
    ],
    "`neutral_radius_t_section`"
);

/// Terms of the series of atanh(x) - x, enough for x below `SERIES_LIMIT`.
const SERIES_TERMS: i32 = 24;
const SERIES_LIMIT: f64 = 0.3; // exact-ok: switch between the series and the closed form of the eccentricity

fn rect_e(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    chk(v, &["r_i", "h"], &[2, 2])?;
    let x: [Dual<2>; 2] = Dual::vars(v);
    let (ri, h) = (x[0], x[1]);
    let rc = ri + h / Dual::k(2.0);
    let t = h / (Dual::k(2.0) * rc);
    if t.v < SERIES_LIMIT {
        // e = r_c (atanh t - t) / atanh t, with atanh t - t = t^3/3 + t^5/5 + ...
        let t2 = t * t;
        let mut power = t * t2;
        let mut w = Dual::<2>::k(0.0);
        for k in 1..=SERIES_TERMS {
            w = w + power / Dual::k(f64::from(2 * k + 1));
            power = power * t2;
        }
        Ok((rc * w / (t + w)).eval())
    } else {
        Ok((rc - h / ((ri + h) / ri).ln()).eval())
    }
}

/// Eccentricity `e = r_c - r_n` of a rectangular curved beam, without loss of digits for a large radius.
///
/// With `t = h/(2 r_c)`: `e = r_c (atanh t - t)/atanh t`. The series of `atanh t - t` is used for `t < 0.3`.
/// `r_i` and `h` in m, above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::curved_beam_eccentricity_rectangle;
/// let e = curved_beam_eccentricity_rectangle(100.0, 0.02).unwrap();
/// assert!((e / 3.33300008e-7 - 1.0).abs() < 1e-3);
/// ```
pub fn curved_beam_eccentricity_rectangle(r_i: f64, h: f64) -> Result<f64, Error> {
    Ok(rect_e(&[r_i, h])?.scalar()?)
}
forms1!(
    rect_e,
    curved_beam_eccentricity_rectangle_u,
    curved_beam_eccentricity_rectangle_propagate,
    2,
    [r_i, h],
    "`curved_beam_eccentricity_rectangle`"
);

fn circle_e(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    chk(v, &["r_c", "radius"], &[2, 2])?;
    if v[1] >= v[0] {
        return Err(out_of_range("radius"));
    }
    let x: [Dual<2>; 2] = Dual::vars(v);
    let (rc, r) = (x[0], x[1]);
    // e = r_c - (r_c + s)/2 = R^2 / (2 (r_c + s)), s = sqrt(r_c^2 - R^2).
    let s = (rc * rc - r * r).sqrt();
    Ok((r * r / (Dual::k(2.0) * (rc + s))).eval())
}

/// Eccentricity `e = r_c - r_n` of a circular curved beam, without loss of digits: `R^2 / (2 (r_c + s))`.
///
/// `s = sqrt(r_c^2 - R^2)`. `r_c` and `radius` in m, with `0 < radius < r_c`.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::curved_beam_eccentricity_circle;
/// let e = curved_beam_eccentricity_circle(1000.0, 0.01).unwrap();
/// assert!((e / 2.5e-8 - 1.0).abs() < 1e-6);
/// ```
pub fn curved_beam_eccentricity_circle(r_c: f64, radius: f64) -> Result<f64, Error> {
    Ok(circle_e(&[r_c, radius])?.scalar()?)
}
forms1!(
    circle_e,
    curved_beam_eccentricity_circle_u,
    curved_beam_eccentricity_circle_propagate,
    2,
    [r_c, radius],
    "`curved_beam_eccentricity_circle`"
);

// ------------------------------------------------------------ press fits

/// The result of `interference_fit_stresses`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitStresses<T = f64> {
    /// Contact pressure, Pa. The radial stress at the contact is minus this value in both parts.
    pub pressure: T,
    /// Hoop stress of the hub at the contact (tension), Pa.
    pub hub_contact_hoop: T,
    /// Hoop stress of the hub at its outer free face (tension), Pa.
    pub hub_outer_hoop: T,
    /// Hoop stress of the shaft at the contact (compression, negative), Pa.
    pub shaft_contact_hoop: T,
    /// Hoop stress of the shaft at its bore free face (compression, negative; equal to the contact value for a solid shaft), Pa.
    pub shaft_bore_hoop: T,
}

/// The result of `interference_fit_capacity`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitCapacity<T = f64> {
    /// Axial force that slips the fit, N.
    pub axial_force: T,
    /// Torque that slips the fit, N m.
    pub torque: T,
}

const FIT_NAMES: [&str; 8] = ["delta", "r", "r_i", "r_o", "e_i", "nu_i", "e_o", "nu_o"];

fn fit_check(v: &[f64; 8]) -> Result<(), Error> {
    chk(v, &FIT_NAMES, &[2, 2, 1, 2, 2, 0, 2, 0])?;
    if v[2] >= v[1] {
        return Err(out_of_range("r_i"));
    }
    if v[3] <= v[1] {
        return Err(out_of_range("r_o"));
    }
    for (nu, name) in [(v[5], "nu_i"), (v[7], "nu_o")] {
        if nu <= -1.0 || nu > 0.5 {
            return Err(out_of_range(name));
        }
    }
    Ok(())
}

fn pressure_dual(x: &[Dual<8>; 8]) -> Dual<8> {
    let (delta, r, ri, ro, ei, nui, eo, nuo) = (x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]);
    let (r2, ri2, ro2) = (r * r, ri * ri, ro * ro);
    let hub = ((ro2 + r2) / (ro2 - r2) + nuo) / eo;
    let shaft = ((r2 + ri2) / (r2 - ri2) - nui) / ei;
    delta / (r * (hub + shaft))
}

fn pressure_eval(v: &[f64; 8]) -> Result<Eval<8>, Error> {
    fit_check(v)?;
    Ok(pressure_dual(&Dual::vars(v)).eval())
}

/// Contact pressure of an interference fit (Lame): `p = delta / (r (((r_o^2 + r^2)/(r_o^2 - r^2) + nu_o)/E_o + ((r^2 + r_i^2)/(r^2 - r_i^2) - nu_i)/E_i))`.
///
/// `delta` is the **radial** interference in m (many tables give the diametral one: divide it by 2). `r` is the
/// contact radius, `r_i` the bore radius of the inner part (0 for a solid shaft) and `r_o` the outer radius of the
/// hub, all in m, with `0 <= r_i < r < r_o`. `e_i`, `e_o` in Pa above 0 (inner part, outer part), `nu` above -1
/// and at most 0.5. Both parts are elastic, of the same length and with plane stress in the axial direction.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::interference_fit_pressure;
/// let p = interference_fit_pressure(20e-6, 0.025, 0.0, 0.05, 200e9, 0.3, 200e9, 0.3).unwrap();
/// assert!((p - 60.0e6).abs() < 1.0);
/// ```
pub fn interference_fit_pressure(
    delta: f64,
    r: f64,
    r_i: f64,
    r_o: f64,
    e_i: f64,
    nu_i: f64,
    e_o: f64,
    nu_o: f64,
) -> Result<f64, Error> {
    Ok(pressure_eval(&[delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o])?.scalar()?)
}
forms1!(
    pressure_eval,
    interference_fit_pressure_u,
    interference_fit_pressure_propagate,
    8,
    [delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o],
    "`interference_fit_pressure`"
);

fn stresses_eval(v: &[f64; 8]) -> Result<[Eval<8>; 5], Error> {
    fit_check(v)?;
    let x: [Dual<8>; 8] = Dual::vars(v);
    let p = pressure_dual(&x);
    let (r, ri, ro) = (x[1], x[2], x[3]);
    let (r2, ri2, ro2) = (r * r, ri * ri, ro * ro);
    let two = Dual::<8>::k(2.0);
    let hub_c = p * (ro2 + r2) / (ro2 - r2);
    let hub_o = two * p * r2 / (ro2 - r2);
    let sh_c = Dual::<8>::k(0.0) - p * (r2 + ri2) / (r2 - ri2);
    let sh_b = Dual::<8>::k(0.0) - two * p * r2 / (r2 - ri2);
    let sh_b = if v[2] == 0.0 { sh_c } else { sh_b };
    Ok([
        p.eval(),
        hub_c.eval(),
        hub_o.eval(),
        sh_c.eval(),
        sh_b.eval(),
    ])
}

/// Stresses of an interference fit at the contact and at the free faces of both parts.
///
/// Arguments and range as `interference_fit_pressure`. Hub: `sigma_t = p (r_o^2 + r^2)/(r_o^2 - r^2)` at the contact
/// and `2 p r^2/(r_o^2 - r^2)` at the outer face. Shaft: `-p (r^2 + r_i^2)/(r^2 - r_i^2)` at the contact and
/// `-2 p r^2/(r^2 - r_i^2)` at the bore. For a solid shaft (`r_i = 0`) the field `shaft_bore_hoop` holds the contact
/// value, because the stress in a solid shaft is the same everywhere.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::interference_fit_stresses;
/// let s = interference_fit_stresses(20e-6, 0.025, 0.0, 0.05, 200e9, 0.3, 200e9, 0.3).unwrap();
/// assert!((s.hub_contact_hoop - 100.0e6).abs() < 1.0);
/// ```
pub fn interference_fit_stresses(
    delta: f64,
    r: f64,
    r_i: f64,
    r_o: f64,
    e_i: f64,
    nu_i: f64,
    e_o: f64,
    nu_o: f64,
) -> Result<FitStresses, Error> {
    let [
        pressure,
        hub_contact_hoop,
        hub_outer_hoop,
        shaft_contact_hoop,
        shaft_bore_hoop,
    ] = stresses_eval(&[delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o])?;
    not_nan(&[
        pressure.value,
        hub_contact_hoop.value,
        hub_outer_hoop.value,
        shaft_contact_hoop.value,
        shaft_bore_hoop.value,
    ])?;
    Ok(FitStresses {
        pressure: pressure.value,
        hub_contact_hoop: hub_contact_hoop.value,
        hub_outer_hoop: hub_outer_hoop.value,
        shaft_contact_hoop: shaft_contact_hoop.value,
        shaft_bore_hoop: shaft_bore_hoop.value,
    })
}
forms_n!(
    stresses_eval,
    FitStresses {
        pressure,
        hub_contact_hoop,
        hub_outer_hoop,
        shaft_contact_hoop,
        shaft_bore_hoop
    },
    interference_fit_stresses_u,
    interference_fit_stresses_propagate,
    8,
    [delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o],
    "`interference_fit_stresses`"
);

fn capacity_eval(v: &[f64; 4]) -> Result<[Eval<4>; 2], Error> {
    chk(v, &["pressure", "mu", "r", "length"], &[2, 1, 2, 2])?;
    let x: [Dual<4>; 4] = Dual::vars(v);
    let (p, mu, r, l) = (x[0], x[1], x[2], x[3]);
    let base = Dual::k(2.0 * PI) * mu * p * r * l;
    Ok([base.eval(), (base * r).eval()])
}

/// Slip capacity of an interference fit: axial force `2 pi mu p r L` and torque `2 pi mu p r^2 L`.
///
/// `pressure` in Pa above 0, `mu` the friction coefficient (at least 0), `r` the contact radius and `length` the
/// contact length, both in m and above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::interference_fit_capacity;
/// let c = interference_fit_capacity(60e6, 0.15, 0.025, 0.04).unwrap();
/// assert!((c.axial_force - 56548.667764616).abs() < 1e-6);
/// ```
pub fn interference_fit_capacity(
    pressure: f64,
    mu: f64,
    r: f64,
    length: f64,
) -> Result<FitCapacity, Error> {
    let [f, t] = capacity_eval(&[pressure, mu, r, length])?;
    not_nan(&[f.value, t.value])?;
    Ok(FitCapacity {
        axial_force: f.value,
        torque: t.value,
    })
}
forms_n!(
    capacity_eval,
    FitCapacity {
        axial_force,
        torque
    },
    interference_fit_capacity_u,
    interference_fit_capacity_propagate,
    4,
    [pressure, mu, r, length],
    "`interference_fit_capacity`"
);

// ------------------------------------------------------------ fillet welds

/// One fillet weld: a line in the plane of the group, with its leg size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weld {
    /// First end, x in m.
    pub x1: f64,
    /// First end, y in m.
    pub y1: f64,
    /// Second end, x in m.
    pub x2: f64,
    /// Second end, y in m.
    pub y2: f64,
    /// Leg size `h` in m. The throat is `h / sqrt(2)`.
    pub leg: f64,
}

/// The result of `fillet_weld_group_stress`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeldGroupStress {
    /// Centroid `(x, y)` of the throat areas, m.
    pub centroid: (f64, f64),
    /// Throat area of the group, m^2.
    pub area: f64,
    /// Second moment of the throat area about the x axis through the centroid, m^4.
    pub i_xx: f64,
    /// Second moment about the y axis through the centroid, m^4.
    pub i_yy: f64,
    /// Product of inertia about the centroid, m^4.
    pub i_xy: f64,
    /// Largest combined stress at an end point, Pa.
    pub max_stress: f64,
    /// The end point `(x, y)` where it occurs, m.
    pub point: (f64, f64),
    /// Index of the weld that has this end point.
    pub weld: usize,
}

/// Stress in a group of fillet welds, from the throat as a line (`h/sqrt(2)`) of the section of each weld.
///
/// The group lies in the x-y plane. `force = [fx, fy, fz]` acts at the centroid (the caller moves it there): `fx` and
/// `fy` are in the plane, `fz` is perpendicular to it. `moment = [mx, my]` bends the plane (the normal stress is
/// `a x + b y` with the product of inertia taken into account). `torsion` is the moment about the z axis through the
/// centroid. At an end point with offsets `(dx, dy)` from the centroid the shear components are
/// `fx/A - T dy/J`, `fy/A + T dx/J` and the perpendicular component is `fz/A + sigma_bending`; the stress is the length
/// of this vector. It is largest at an end point, because the vector is a linear function of the position.
/// Lengths in m, forces in N, moments in N m. There is no `_u` form: a list of any length goes in (reason in `docs/number-forms-reasons.tsv`).
///
/// # Errors
/// `NotFinite`, `OutOfRange` for a weld of length 0 or a leg that is not above 0, an empty list, or a moment with welds
/// on one line (no second moment in one direction).
///
/// ```
/// use ricemath_machdesign::joint::{Weld, fillet_weld_group_stress};
/// let w = [Weld { x1: 0.0, y1: 0.0, x2: 0.1, y2: 0.0, leg: 0.006 }];
/// let s = fillet_weld_group_stress(&w, [0.0, 1000.0, 0.0], [0.0, 0.0], 0.0).unwrap();
/// assert!((s.max_stress - 1000.0 / (0.006 / 2f64.sqrt() * 0.1)).abs() < 1.0);
/// ```
pub fn fillet_weld_group_stress(
    welds: &[Weld],
    force: [f64; 3],
    moment: [f64; 2],
    torsion: f64,
) -> Result<WeldGroupStress, Error> {
    if welds.is_empty() {
        return Err(out_of_range("welds"));
    }
    chk(&force, &["fx", "fy", "fz"], &[0, 0, 0])?;
    chk(&moment, &["mx", "my"], &[0, 0])?;
    chk(&[torsion], &["torsion"], &[0])?;
    let k = 1.0 / libm::sqrt(2.0);
    // Per weld: length, throat area, mid point.
    let (mut a, mut sx, mut sy) = (0.0, 0.0, 0.0);
    for w in welds {
        chk(
            &[w.x1, w.y1, w.x2, w.y2],
            &["x1", "y1", "x2", "y2"],
            &[0, 0, 0, 0],
        )?;
        chk(&[w.leg], &["leg"], &[2])?;
        let len = libm::hypot(w.x2 - w.x1, w.y2 - w.y1);
        if len <= 0.0 {
            return Err(out_of_range("length"));
        }
        let area = w.leg * k * len;
        a += area;
        sx += area * (w.x1 + w.x2) / 2.0;
        sy += area * (w.y1 + w.y2) / 2.0;
    }
    let (cx, cy) = (sx / a, sy / a);
    let (mut ixx, mut iyy, mut ixy) = (0.0, 0.0, 0.0);
    for w in welds {
        let (dx, dy) = (w.x2 - w.x1, w.y2 - w.y1);
        let area = w.leg * k * libm::hypot(dx, dy);
        let (mx, my) = ((w.x1 + w.x2) / 2.0 - cx, (w.y1 + w.y2) / 2.0 - cy);
        ixx += area * (my * my + dy * dy / 12.0);
        iyy += area * (mx * mx + dx * dx / 12.0);
        ixy += area * (mx * my + dx * dy / 12.0);
    }
    let j = ixx + iyy;
    let det = ixx * iyy - ixy * ixy;
    let bending = moment[0] != 0.0 || moment[1] != 0.0;
    let line_guard = 1e-12 * ixx * iyy; // exact-ok: guard against welds on one line
    if bending && det <= line_guard {
        return Err(out_of_range("moment"));
    }
    let (ca, cb) = if bending {
        (
            (-ixy * moment[0] - ixx * moment[1]) / det,
            (ixy * moment[1] + iyy * moment[0]) / det,
        )
    } else {
        (0.0, 0.0)
    };
    let mut best = (-1.0, (0.0, 0.0), 0);
    for (i, w) in welds.iter().enumerate() {
        for (x, y) in [(w.x1, w.y1), (w.x2, w.y2)] {
            let (dx, dy) = (x - cx, y - cy);
            let tx = force[0] / a - torsion * dy / j;
            let ty = force[1] / a + torsion * dx / j;
            let tz = force[2] / a + ca * dx + cb * dy;
            let s = libm::sqrt(tx * tx + ty * ty + tz * tz);
            if s > best.0 {
                best = (s, (x, y), i);
            }
        }
    }
    if !best.0.is_finite() || best.0 < 0.0 {
        return Err(Error::NotFinite { argument: "result" });
    }
    not_nan(&[cx, cy, a, ixx, iyy, ixy])?;
    Ok(WeldGroupStress {
        centroid: (cx, cy),
        area: a,
        i_xx: ixx,
        i_yy: iyy,
        i_xy: ixy,
        max_stress: best.0,
        point: best.1,
        weld: best.2,
    })
}

// ------------------------------------------------------------ power screws

const SCREW_NAMES: [&str; 7] = ["force", "d", "lead", "mu", "alpha", "collar_mu", "collar_d"];

fn screw_check(v: &[f64; 7]) -> Result<(), Error> {
    chk(v, &SCREW_NAMES, &[2, 2, 2, 1, 1, 1, 1])?;
    if v[4] >= PI / 2.0 {
        return Err(out_of_range("alpha"));
    }
    Ok(())
}

fn raise_eval(v: &[f64; 7]) -> Result<Eval<7>, Error> {
    screw_check(v)?;
    let x: [Dual<7>; 7] = Dual::vars(v);
    let (f, d, l, mu, al, mc, dc) = (x[0], x[1], x[2], x[3], x[4], x[5], x[6]);
    let s = al.cos().inv();
    let pi = Dual::<7>::k(PI);
    let den = pi * d - mu * l * s;
    if den.v <= 0.0 {
        return Err(out_of_range("mu"));
    }
    let two = Dual::<7>::k(2.0);
    Ok((f * d / two * (l + pi * mu * d * s) / den + f * mc * dc / two).eval())
}

fn lower_eval(v: &[f64; 7]) -> Result<Eval<7>, Error> {
    screw_check(v)?;
    let x: [Dual<7>; 7] = Dual::vars(v);
    let (f, d, l, mu, al, mc, dc) = (x[0], x[1], x[2], x[3], x[4], x[5], x[6]);
    let s = al.cos().inv();
    let pi = Dual::<7>::k(PI);
    let two = Dual::<7>::k(2.0);
    let den = pi * d + mu * l * s;
    Ok((f * d / two * (pi * mu * d * s - l) / den + f * mc * dc / two).eval())
}

/// Torque to raise a load with a power screw: `T = F d/2 (l + pi mu d s)/(pi d - mu l s) + F mu_c d_c/2`, `s = 1/cos(alpha)`.
///
/// `force` in N above 0; `d` the mean thread diameter in m; `lead` in m (the axial travel for one turn); `mu` the
/// thread friction coefficient (at least 0); `alpha` the thread half angle in rad (0 for a square thread, at most
/// below pi/2); `collar_mu` and `collar_d` the friction coefficient and mean diameter of the collar (0 for none).
/// Return value in N m.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range; `OutOfRange` for `mu` when the screw cannot turn
/// (`pi d - mu l s` at or below 0).
///
/// ```
/// use ricemath_machdesign::joint::power_screw_raise_torque;
/// let t = power_screw_raise_torque(5000.0, 0.023, 0.004, 0.12, 14.5_f64.to_radians(), 0.0, 0.0).unwrap();
/// assert!((t - 10.3813430722).abs() < 1e-9);
/// ```
pub fn power_screw_raise_torque(
    force: f64,
    d: f64,
    lead: f64,
    mu: f64,
    alpha: f64,
    collar_mu: f64,
    collar_d: f64,
) -> Result<f64, Error> {
    Ok(raise_eval(&[force, d, lead, mu, alpha, collar_mu, collar_d])?.scalar()?)
}
forms1!(
    raise_eval,
    power_screw_raise_torque_u,
    power_screw_raise_torque_propagate,
    7,
    [force, d, lead, mu, alpha, collar_mu, collar_d],
    "`power_screw_raise_torque`"
);

/// Torque to lower a load with a power screw: `T = F d/2 (pi mu d s - l)/(pi d + mu l s) + F mu_c d_c/2`.
///
/// Arguments as `power_screw_raise_torque`. A negative result means that the screw overhauls (the load turns it
/// without a torque) and the torque holds it back.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::power_screw_lower_torque;
/// let t = power_screw_lower_torque(5000.0, 0.023, 0.004, 0.12, 14.5_f64.to_radians(), 0.0, 0.0).unwrap();
/// assert!(t > 0.0);
/// ```
pub fn power_screw_lower_torque(
    force: f64,
    d: f64,
    lead: f64,
    mu: f64,
    alpha: f64,
    collar_mu: f64,
    collar_d: f64,
) -> Result<f64, Error> {
    Ok(lower_eval(&[force, d, lead, mu, alpha, collar_mu, collar_d])?.scalar()?)
}
forms1!(
    lower_eval,
    power_screw_lower_torque_u,
    power_screw_lower_torque_propagate,
    7,
    [force, d, lead, mu, alpha, collar_mu, collar_d],
    "`power_screw_lower_torque`"
);

fn efficiency_eval(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    chk(v, &["force", "lead", "torque"], &[2, 2, 2])?;
    let x: [Dual<3>; 3] = Dual::vars(v);
    Ok((x[0] * x[1] / (Dual::k(2.0 * PI) * x[2])).eval())
}

/// Efficiency of a power screw, `e = F l/(2 pi T)`, with the torque `T` to raise the load.
///
/// `force` in N, `lead` in m, `torque` in N m, all above 0.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::power_screw_efficiency;
/// let e = power_screw_efficiency(5000.0, 0.004, 10.3813430722).unwrap();
/// assert!(e > 0.0 && e < 1.0);
/// ```
pub fn power_screw_efficiency(force: f64, lead: f64, torque: f64) -> Result<f64, Error> {
    Ok(efficiency_eval(&[force, lead, torque])?.scalar()?)
}
forms1!(
    efficiency_eval,
    power_screw_efficiency_u,
    power_screw_efficiency_propagate,
    3,
    [force, lead, torque],
    "`power_screw_efficiency`"
);

/// Self-locking test of a power screw: true when `pi mu d s >= lead`, `s = 1/cos(alpha)`.
///
/// `d` and `lead` in m above 0, `mu` at least 0, `alpha` in rad, from 0 up to below pi/2. The result is a flag and has no
/// `_u` or `_propagate` form.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::power_screw_self_locking;
/// assert!(power_screw_self_locking(0.023, 0.004, 0.12, 14.5_f64.to_radians()).unwrap());
/// ```
pub fn power_screw_self_locking(d: f64, lead: f64, mu: f64, alpha: f64) -> Result<bool, Error> {
    screw_check(&[1.0, d, lead, mu, alpha, 0.0, 0.0])?;
    Ok(PI * mu * d / libm::cos(alpha) >= lead)
}

// ------------------------------------------------------------ clutches

const CLUTCH_NAMES: [&str; 5] = ["faces", "mu", "force", "r_i", "r_o"];

fn clutch_check(v: &[f64; 5]) -> Result<(), Error> {
    chk(v, &CLUTCH_NAMES, &[2, 1, 2, 1, 2])?;
    if v[3] > v[4] {
        return Err(out_of_range("r_i"));
    }
    Ok(())
}

fn wear_eval(v: &[f64; 5]) -> Result<Eval<5>, Error> {
    clutch_check(v)?;
    let x: [Dual<5>; 5] = Dual::vars(v);
    Ok((x[0] * x[1] * x[2] * (x[3] + x[4]) / Dual::k(2.0)).eval())
}

fn pressure_clutch_eval(v: &[f64; 5]) -> Result<Eval<5>, Error> {
    clutch_check(v)?;
    let x: [Dual<5>; 5] = Dual::vars(v);
    let (ri, ro) = (x[3], x[4]);
    let shape = (ro * ro + ro * ri + ri * ri) / (ro + ri);
    Ok((Dual::k(2.0) / Dual::k(3.0) * x[0] * x[1] * x[2] * shape).eval())
}

/// Torque of a friction clutch with uniform wear: `T = N mu F (r_i + r_o)/2`.
///
/// `faces` is the number of friction surfaces `N` (a whole number, above 0, given as a real number so that it has a
/// gradient); `mu` at least 0; `force` the axial force in N above 0; `r_i` and `r_o` the radii of the friction
/// ring in m, with `0 <= r_i <= r_o` and `r_o > 0`. Result in N m.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::clutch_torque_uniform_wear;
/// let t = clutch_torque_uniform_wear(2.0, 0.3, 1000.0, 0.05, 0.1).unwrap();
/// assert!((t - 45.0).abs() < 1e-12);
/// ```
pub fn clutch_torque_uniform_wear(
    faces: f64,
    mu: f64,
    force: f64,
    r_i: f64,
    r_o: f64,
) -> Result<f64, Error> {
    Ok(wear_eval(&[faces, mu, force, r_i, r_o])?.scalar()?)
}
forms1!(
    wear_eval,
    clutch_torque_uniform_wear_u,
    clutch_torque_uniform_wear_propagate,
    5,
    [faces, mu, force, r_i, r_o],
    "`clutch_torque_uniform_wear`"
);

/// Torque of a friction clutch with uniform pressure: `T = (2/3) N mu F (r_o^2 + r_o r_i + r_i^2)/(r_o + r_i)`.
///
/// This equals `(2/3) N mu F (r_o^3 - r_i^3)/(r_o^2 - r_i^2)` and also works for `r_i = r_o`. Arguments as
/// `clutch_torque_uniform_wear`.
///
/// # Errors
/// `NotFinite`, or `OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_machdesign::joint::clutch_torque_uniform_pressure;
/// let t = clutch_torque_uniform_pressure(2.0, 0.3, 1000.0, 0.05, 0.1).unwrap();
/// assert!((t - 46.6666666667).abs() < 1e-9);
/// ```
pub fn clutch_torque_uniform_pressure(
    faces: f64,
    mu: f64,
    force: f64,
    r_i: f64,
    r_o: f64,
) -> Result<f64, Error> {
    Ok(pressure_clutch_eval(&[faces, mu, force, r_i, r_o])?.scalar()?)
}
forms1!(
    pressure_clutch_eval,
    clutch_torque_uniform_pressure_u,
    clutch_torque_uniform_pressure_propagate,
    5,
    [faces, mu, force, r_i, r_o],
    "`clutch_torque_uniform_pressure`"
);
