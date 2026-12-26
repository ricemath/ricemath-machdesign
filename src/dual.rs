//! Forward-mode derivatives: a value and its exact partial derivatives for each input.

#![expect(
    clippy::indexing_slicing,
    reason = "array indices are checked or fixed by the formula"
)]
#![expect(
    clippy::suspicious_arithmetic_impl,
    reason = "dual number rules use other operators"
)]

use crate::error::Error;
use crate::exact::ratio;
use crate::stress::{Eval, no_seam};
use core::ops::{Add, Div, Mul, Sub};

/// A value with its partial derivatives for `N` inputs.
#[derive(Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub(crate) v: f64,
    pub(crate) g: [f64; N],
}

impl<const N: usize> Dual<N> {
    /// A constant.
    pub(crate) fn k(v: f64) -> Self {
        Dual { v, g: [0.0; N] }
    }

    /// Input number `i` with value `v`.
    pub(crate) fn var(i: usize, v: f64) -> Self {
        let mut g = [0.0; N];
        g[i] = 1.0;
        Dual { v, g }
    }

    /// The inputs of a function as variables.
    pub(crate) fn vars(values: &[f64; N]) -> [Self; N] {
        core::array::from_fn(|i| Self::var(i, values[i]))
    }

    fn chain(self, value: f64, slope: f64) -> Self {
        Dual {
            v: value,
            g: core::array::from_fn(|i| slope * self.g[i]),
        }
    }

    pub(crate) fn ln(self) -> Self {
        self.chain(libm::log(self.v), 1.0 / self.v)
    }

    pub(crate) fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        self.chain(r, 0.5 / r)
    }

    pub(crate) fn pow(self, p: f64) -> Self {
        self.chain(libm::pow(self.v, p), p * libm::pow(self.v, p - 1.0))
    }

    pub(crate) fn sin(self) -> Self {
        self.chain(libm::sin(self.v), libm::cos(self.v))
    }

    pub(crate) fn cos(self) -> Self {
        self.chain(libm::cos(self.v), -libm::sin(self.v))
    }

    /// `self` to the power `e` (both with derivatives); `self` above 0.
    pub(crate) fn powd(self, e: Self) -> Self {
        let value = libm::pow(self.v, e.v);
        let dv = e.v * libm::pow(self.v, e.v - 1.0);
        let de = value * libm::log(self.v);
        Dual {
            v: value,
            g: core::array::from_fn(|i| dv * self.g[i] + de * e.g[i]),
        }
    }

    pub(crate) fn tan(self) -> Self {
        let c = libm::cos(self.v);
        self.chain(libm::tan(self.v), 1.0 / (c * c))
    }

    /// `expm1(x)/x` (1 at 0) with its exact derivative; stable near 0.
    pub(crate) fn expm1_over_x(self) -> Self {
        let x = self.v;
        if x == 0.0 {
            return self.chain(1.0, ratio(1, 2));
        }
        let g = libm::expm1(x) / x;
        let dg = if x.abs() < 0.05 {
            let c = [
                ratio(1, 2),
                ratio(1, 3),
                ratio(1, 8),
                ratio(1, 30),
                ratio(1, 144),
                ratio(1, 840),
                ratio(1, 5760),
            ];
            c.iter().rev().fold(0.0, |acc, k| acc * x + k)
        } else {
            (libm::exp(x) * (x - 1.0) + 1.0) / (x * x)
        };
        self.chain(g, dg)
    }

    pub(crate) fn inv(self) -> Self {
        Self::k(1.0) / self
    }

    pub(crate) fn eval(self) -> Eval<N> {
        Eval {
            value: self.v,
            grad: self.g,
            seams: no_seam(),
        }
    }
}

impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Dual {
            v: self.v + o.v,
            g: core::array::from_fn(|i| self.g[i] + o.g[i]),
        }
    }
}

impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Dual {
            v: self.v - o.v,
            g: core::array::from_fn(|i| self.g[i] - o.g[i]),
        }
    }
}

impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Dual {
            v: self.v * o.v,
            g: core::array::from_fn(|i| self.g[i] * o.v + self.v * o.g[i]),
        }
    }
}

impl<const N: usize> Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        Dual {
            v: self.v / o.v,
            g: core::array::from_fn(|i| (self.g[i] * o.v - self.v * o.g[i]) / (o.v * o.v)),
        }
    }
}

/// Each value is finite and above 0.
pub(crate) fn all_positive(values: &[f64], names: &[&'static str]) -> Result<(), Error> {
    for (v, n) in values.iter().zip(names) {
        if !v.is_finite() {
            return Err(Error::NotFinite { argument: n });
        }
        if *v <= 0.0 {
            return Err(Error::OutOfRange { argument: n });
        }
    }
    Ok(())
}

/// Generates the `_u` and `_propagate` forms of a function with one output and no setting.
macro_rules! forms1 {
    ($eval:ident, $u:ident, $prop:ident, $n:literal, [$($a:ident),+], $what:literal) => {
        #[doc = concat!("The low-level form of ", $what, ": correlated inputs and the gradient.")]
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Unavailable` and the plain errors.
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
pub(crate) use forms1;
