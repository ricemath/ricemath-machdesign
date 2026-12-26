//! Batch calls: one slice for each input, results written into a slice of the caller.
//!
//! Each `<name>_batch` gives for each element the same bits as the plain function `<name>`. The call
//! does not allocate memory. When the lengths differ it returns [`BatchError`] and writes nothing. An
//! element with an invalid input gets NaN in the result; the call goes on and returns
//! `Ok(Some((index, error)))` with the first such index and the error of the plain function. When all
//! elements are valid it returns `Ok(None)`.
//!
//! ```
//! use ricemath_machdesign::batch::tresca_stress_batch;
//! let (s1, s2, s3) = ([-10.0, 5.0], [30.0, 1.0], [5.0, 2.0]);
//! let mut out = [0.0; 2];
//! assert_eq!(tresca_stress_batch(&s1, &s2, &s3, &mut out), Ok(None));
//! assert_eq!(out, [40.0, 4.0]);
//! ```

mod kernel;

use crate::{Error, Settings, bolt, drive, fatigue, spring, stress};
use core::fmt;

/// The first invalid element of a batch call: its index and the error of the plain function.
pub type Elements = Option<(usize, Error)>;

/// The error of a batch call for slices of different lengths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice has another length than the result slice.
    LengthMismatch {
        /// Name of the argument.
        argument: &'static str,
        /// Length of the result slice.
        expected: usize,
        /// Length of the input slice.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BatchError::LengthMismatch {
                argument,
                expected,
                found,
            } => write!(
                f,
                "slice `{argument}` has length {found}, the result slice has length {expected}"
            ),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for BatchError {}

/// Name of the kernel that the batch calls use: `"scalar"`.
///
/// ```
/// assert_eq!(ricemath_machdesign::batch::batch_kernel(), "scalar");
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::NAME
}

/// Batch form of [`stress::octahedral_shear_stress`].
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has another length than `out`.
///
/// ```
/// use ricemath_machdesign::batch::octahedral_shear_stress_batch;
/// let mut out = [0.0; 1];
/// assert_eq!(octahedral_shear_stress_batch(&[1.0], &[1.0], &[1.0], &mut out), Ok(None));
/// assert_eq!(out, [0.0]);
/// ```
pub fn octahedral_shear_stress_batch(
    s1: &[f64],
    s2: &[f64],
    s3: &[f64],
    out: &mut [f64],
) -> Result<Elements, BatchError> {
    kernel::run(["s1", "s2", "s3"], [s1, s2, s3], out, |x| {
        stress::octahedral_shear_stress(x[0], x[1], x[2])
    })
}

/// Batch form of [`stress::tresca_stress`].
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has another length than `out`.
///
/// ```
/// use ricemath_machdesign::batch::tresca_stress_batch;
/// let mut out = [0.0; 1];
/// assert_eq!(tresca_stress_batch(&[-10.0], &[30.0], &[5.0], &mut out), Ok(None));
/// assert_eq!(out, [40.0]);
/// ```
pub fn tresca_stress_batch(
    s1: &[f64],
    s2: &[f64],
    s3: &[f64],
    out: &mut [f64],
) -> Result<Elements, BatchError> {
    kernel::run(["s1", "s2", "s3"], [s1, s2, s3], out, |x| {
        stress::tresca_stress(x[0], x[1], x[2])
    })
}

/// Batch form of [`spring::helical_spring_stress`].
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has another length than `out`.
///
/// ```
/// use ricemath_machdesign::{batch::helical_spring_stress_batch, spring::helical_spring_stress};
/// let mut out = [0.0; 1];
/// assert_eq!(helical_spring_stress_batch(&[100.0], &[0.016], &[0.002], &mut out), Ok(None));
/// assert_eq!(out[0].to_bits(), helical_spring_stress(100.0, 0.016, 0.002).unwrap().to_bits());
/// ```
pub fn helical_spring_stress_batch(
    force: &[f64],
    d_mean: &[f64],
    d: &[f64],
    out: &mut [f64],
) -> Result<Elements, BatchError> {
    kernel::run(["force", "d_mean", "d"], [force, d_mean, d], out, |x| {
        spring::helical_spring_stress(x[0], x[1], x[2])
    })
}

/// Batch form of [`spring::helical_spring_rate`].
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has another length than `out`.
///
/// ```
/// use ricemath_machdesign::{batch::helical_spring_rate_batch, spring::helical_spring_rate};
/// let mut out = [0.0; 1];
/// assert_eq!(helical_spring_rate_batch(&[79e9], &[0.002], &[0.016], &[10.0], &mut out), Ok(None));
/// assert_eq!(out[0].to_bits(), helical_spring_rate(79e9, 0.002, 0.016, 10.0).unwrap().to_bits());
/// ```
pub fn helical_spring_rate_batch(
    g: &[f64],
    d: &[f64],
    d_mean: &[f64],
    na: &[f64],
    out: &mut [f64],
) -> Result<Elements, BatchError> {
    kernel::run(["g", "d", "d_mean", "na"], [g, d, d_mean, na], out, |x| {
        spring::helical_spring_rate(x[0], x[1], x[2], x[3])
    })
}

/// Batch form of [`bolt::bolt_torque`].
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has another length than `out`.
///
/// ```
/// use ricemath_machdesign::batch::bolt_torque_batch;
/// let mut out = [0.0; 1];
/// assert_eq!(bolt_torque_batch(&[0.2], &[0.01], &[10e3], &mut out), Ok(None));
/// assert!((out[0] - 20.0).abs() < 1e-12);
/// ```
pub fn bolt_torque_batch(
    k: &[f64],
    d: &[f64],
    force: &[f64],
    out: &mut [f64],
) -> Result<Elements, BatchError> {
    kernel::run(["k", "d", "force"], [k, d, force], out, |x| {
        bolt::bolt_torque(x[0], x[1], x[2])
    })
}

/// Batch form of [`drive::gear_tooth_bending_stress`].
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has another length than `out`.
///
/// ```
/// use ricemath_machdesign::batch::gear_tooth_bending_stress_batch;
/// let mut out = [0.0; 1];
/// let r = gear_tooth_bending_stress_batch(&[1000.0], &[0.02], &[0.004], &[0.3], &[1.2], &mut out);
/// assert_eq!(r, Ok(None));
/// assert_eq!(out, [50e6]);
/// ```
pub fn gear_tooth_bending_stress_batch(
    wt: &[f64],
    b: &[f64],
    m: &[f64],
    y: &[f64],
    k: &[f64],
    out: &mut [f64],
) -> Result<Elements, BatchError> {
    kernel::run(["wt", "b", "m", "y", "k"], [wt, b, m, y, k], out, |x| {
        drive::gear_tooth_bending_stress(x[0], x[1], x[2], x[3], x[4])
    })
}

/// Batch form of [`fatigue::endurance_limit_estimate_with`]; the plain call `endurance_limit_estimate`
/// is the same with `Settings::DEFAULT`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has another length than `out`. A setting that is outside
/// its range gives `Error::BadSetting` for each element.
///
/// ```
/// use ricemath_machdesign::{Settings, batch::endurance_limit_estimate_batch};
/// let mut out = [0.0; 2];
/// let r = endurance_limit_estimate_batch(&Settings::DEFAULT, &[600e6, 2000e6], &mut out);
/// assert_eq!(r, Ok(None));
/// assert_eq!(out, [300e6, 700e6]);
/// ```
pub fn endurance_limit_estimate_batch(
    settings: &Settings,
    sut: &[f64],
    out: &mut [f64],
) -> Result<Elements, BatchError> {
    kernel::run(["sut"], [sut], out, |x| {
        fatigue::endurance_limit_estimate_with(settings, x[0])
    })
}
