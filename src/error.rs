//! The error type of the library.

use core::fmt;

/// The plain error of a function of this library.
///
/// Each variant names the argument that caused it.
///
/// ```
/// use ricemath_machdesign::Error;
/// let e = Error::OutOfRange { argument: "diameter" };
/// assert_eq!(e.to_string(), "argument `diameter` is outside its range");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is outside the range where the formula holds.
    OutOfRange {
        /// Name of the argument.
        argument: &'static str,
    },
    /// A result is not finite (NaN or infinite). Also used for an input that is not finite.
    NotFinite {
        /// Name of the argument that leads to the result.
        argument: &'static str,
    },
    /// A value in a `Settings` record is not finite or is outside its range.
    BadSetting {
        /// Key of the setting, as `Settings::get` reads it.
        key: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::OutOfRange { argument } => {
                write!(f, "argument `{argument}` is outside its range")
            }
            Error::NotFinite { argument } => {
                write!(f, "result is not finite for argument `{argument}`")
            }
            Error::BadSetting { key } => {
                write!(f, "setting `{key}` is not finite or is outside its range")
            }
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for Error {}
