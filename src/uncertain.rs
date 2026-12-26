//! Types for measured and exact numbers, results with a standard deviation, and budgets.
//! The rules are in `spec/uncertainty.md`.

use crate::error::Error;
use core::fmt;

/// A number with its standard deviation. A standard deviation of 0 means an exact number.
///
/// ```
/// use ricemath_machdesign::Measured;
/// let g = Measured::new(6.6743e-11, 1.5e-15).unwrap();
/// assert_eq!(g.value(), 6.6743e-11);
/// assert_eq!(Measured::exact(3.0).std_dev(), 0.0);
/// assert!(Measured::new(1.0, -1.0).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl Measured<f64> {
    /// A measured number. The standard deviation must be finite and not negative.
    ///
    /// # Errors
    /// `BadStdDev` with an empty `input` when `std_dev` is negative, infinite or NaN.
    ///
    /// ```
    /// use ricemath_machdesign::Measured;
    /// assert!(Measured::new(2.0, 0.1).is_ok());
    /// ```
    pub fn new(value: f64, std_dev: f64) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= 0.0 {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (standard deviation 0).
    ///
    /// ```
    /// use ricemath_machdesign::Measured;
    /// const C: Measured<f64> = Measured::exact(299_792_458.0);
    /// assert_eq!(C.std_dev(), 0.0);
    /// ```
    #[must_use]
    pub const fn exact(value: f64) -> Self {
        Self {
            value,
            std_dev: 0.0,
        }
    }

    /// The nominal value.
    ///
    /// ```
    /// use ricemath_machdesign::Measured;
    /// assert_eq!(Measured::exact(1.5).value(), 1.5);
    /// ```
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    /// The standard deviation.
    ///
    /// ```
    /// use ricemath_machdesign::Measured;
    /// assert_eq!(Measured::new(1.0, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    #[must_use]
    pub const fn std_dev(&self) -> f64 {
        self.std_dev
    }

    /// A measured number with no check: for the constant tables of the library.
    pub(crate) const fn raw(value: f64, std_dev: f64) -> Self {
        Self { value, std_dev }
    }
}

/// The kind of a warning on a result.
///
/// ```
/// use ricemath_machdesign::WarningKind;
/// assert_ne!(WarningKind::NearLimit, WarningKind::OutsideCalibration);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
    /// An input is outside the range where the calibration set was fitted.
    OutsideCalibration,
}

/// A warning on a result, with the name of the input.
///
/// ```
/// use ricemath_machdesign::{Warning, WarningKind};
/// let w = Warning { kind: WarningKind::NearLimit, input: "load" };
/// assert_eq!(w.to_string(), "near_limit: load");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
            WarningKind::OutsideCalibration => write!(f, "outside_calibration: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
///
/// ```
/// use ricemath_machdesign::Uncertain;
/// let u = Uncertain { value: 2.0, std_dev: 0.5, warning: None };
/// assert_eq!(u.to_string(), "2 +/- 0.5");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The nominal value (the same bits as the plain call).
    pub value: T,
    /// The standard deviation of the result.
    pub std_dev: T,
    /// A warning, when one applies.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// One output of a function with more outputs that cannot be given at this point.
///
/// ```
/// use ricemath_machdesign::Unavailable;
/// assert_eq!(Unavailable { reason: "seam" }.to_string(), "unavailable: seam");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why the output is not available.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
///
/// ```
/// use ricemath_machdesign::{Field, Uncertain};
/// let f: Field<f64> = Ok(Uncertain { value: 1.0, std_dev: 0.0, warning: None });
/// assert!(f.is_ok());
/// ```
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of a form with uncertainty.
///
/// ```
/// use ricemath_machdesign::{Error, UncertainError};
/// let e: UncertainError = Error::OutOfRange { argument: "x" }.into();
/// assert!(matches!(e, UncertainError::Plain(_)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// Name of the input (empty when not known).
        input: &'static str,
    },
    /// A correlation matrix is refused.
    BadCorrelation {
        /// Why (for example "is not symmetric").
        reason: &'static str,
    },
    /// The result is not available.
    Unavailable(Unavailable),
    /// The plain error of the library.
    Plain(Error),
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        UncertainError::Plain(e)
    }
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UncertainError::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            UncertainError::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            UncertainError::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            UncertainError::Unavailable(u) => write!(f, "{u}"),
            UncertainError::Plain(e) => write!(f, "{e}"),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for UncertainError {}

/// The result of a `_propagate` form with one output.
///
/// ```
/// use ricemath_machdesign::{Propagated, Uncertain};
/// let p = Propagated { output: Uncertain { value: 1.0, std_dev: 0.1, warning: None }, gradient: [2.0] };
/// assert_eq!(p.gradient[0], 2.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The result.
    pub output: Uncertain<T>,
    /// The partial derivative of the result for each input.
    pub gradient: [T; N],
}

/// The result of a `_budget` form: three parts and their total.
///
/// ```
/// use ricemath_machdesign::Budget;
/// let b = Budget { value: 1.0, from_inputs: 3.0, from_settings: 0.0, scatter: 4.0, total: 5.0, warning: None };
/// assert_eq!(b.total, 5.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Budget<T> {
    /// The nominal value.
    pub value: T,
    /// Standard deviation from the inputs of the caller.
    pub from_inputs: T,
    /// Standard deviation from the coefficients and the other settings.
    pub from_settings: T,
    /// Intrinsic scatter of the relation.
    pub scatter: T,
    /// Square root of the sum of the squares of the three parts.
    pub total: T,
    /// A warning, when one applies.
    pub warning: Option<Warning>,
}

/// Change a value in log10 (with a standard deviation in dex) to linear form.
/// Gives the value, and the bounds at one standard deviation in log10 (lower, upper).
///
/// ```
/// use ricemath_machdesign::{linear_from_log10, Measured};
/// let (v, lo, hi) = linear_from_log10(Measured::new(2.0, 0.3010299956639812).unwrap());
/// assert!((v - 100.0).abs() < 1e-9 && (lo - 50.0).abs() < 1e-8 && (hi - 200.0).abs() < 1e-7);
/// ```
#[must_use]
pub fn linear_from_log10(value_dex: Measured<f64>) -> (f64, f64, f64) {
    let v = value_dex.value;
    let s = value_dex.std_dev;
    (
        libm::pow(10.0, v),
        libm::pow(10.0, v - s),
        libm::pow(10.0, v + s),
    )
}

/// Change a linear value with a standard deviation to log10 form (first order:
/// `std_dev / (value ln 10)` in dex).
///
/// # Errors
/// `OutOfRange` for `value` when it is not above 0, `NotFinite` when it is not finite.
///
/// ```
/// use ricemath_machdesign::{log10_from_linear, Measured};
/// let m = log10_from_linear(Measured::new(100.0, 0.0).unwrap()).unwrap();
/// assert!((m.value() - 2.0).abs() < 1e-15 && m.std_dev() == 0.0);
/// ```
pub fn log10_from_linear(value: Measured<f64>) -> Result<Measured<f64>, Error> {
    let v = value.value;
    if !v.is_finite() {
        return Err(Error::NotFinite { argument: "value" });
    }
    if v <= 0.0 {
        return Err(Error::OutOfRange { argument: "value" });
    }
    Ok(Measured::raw(
        libm::log10(v),
        value.std_dev / (v * core::f64::consts::LN_10),
    ))
}

/// Square root of the sum of the squares of the three parts of a budget.
#[expect(dead_code, reason = "used by some feature sets only")]
pub(crate) fn budget_total(from_inputs: f64, from_settings: f64, scatter: f64) -> f64 {
    libm::sqrt(from_inputs * from_inputs + from_settings * from_settings + scatter * scatter)
}

/// Scatter part of a budget for a result in log10: the scatter in dex.
#[expect(dead_code, reason = "used by some feature sets only")]
pub(crate) fn scatter_part_log10(scatter_dex: f64) -> f64 {
    scatter_dex
}

/// Scatter part of a budget for a linear result: `ln(10) * value * scatter` (first order).
#[expect(dead_code, reason = "used by some feature sets only")]
pub(crate) fn scatter_part_linear(value: f64, scatter_dex: f64) -> f64 {
    core::f64::consts::LN_10 * libm::fabs(value) * scatter_dex
}

/// Make a `Budget` from its parts.
#[expect(dead_code, reason = "used by some feature sets only")]
pub(crate) fn make_budget(
    value: f64,
    from_inputs: f64,
    from_settings: f64,
    scatter: f64,
    warning: Option<Warning>,
) -> Budget<f64> {
    Budget {
        value,
        from_inputs,
        from_settings,
        scatter,
        total: budget_total(from_inputs, from_settings, scatter),
        warning,
    }
}
