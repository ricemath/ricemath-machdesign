//! Formulas for machine design: failure criteria, fatigue, contact, bolts, springs, shafts and joints with uncertainty.
//!
//! This library holds the short formulas of machine design: stress states and failure criteria, fatigue
//! life, Hertz contact, bolted joints, springs, shafts, gears, bearings, cracks, press fits, welds,
//! power screws and clutches.
//!
//! Three rules make it different from code that is written again for each paper:
//!
//! 1. A function holds only the form of a formula. Each number that a paper measured, fitted or chose is a
//!    setting with a citation, and the caller can change it.
//! 2. Each number is measured (a value and a standard deviation) or exact, and each result can carry its
//!    standard deviation.
//! 3. The library is `no_std`, does not allocate memory and has one dependency (`libm`).
//!
//! Status: in development. The first functions are not yet in this version.
//!
//! For a target without the standard library, disable the default `std` feature in `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! ricemath-machdesign = { path = "../ricemath-machdesign", default-features = false }
//! ```
//!
//! The `std` feature implements `std::error::Error` for the error types; without it, the crate uses `no_std`.
//! The optional `simd` feature enables SIMD kernels for batch calls.
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

pub mod batch;
pub mod bolt;
pub mod config;
pub mod contact;
pub mod drive;
mod dual;
pub mod error;
pub mod exact;
pub mod fatigue;
pub mod fracture;
pub mod joint;
pub mod settings;
pub mod spring;
pub mod stress;
pub mod uncertain;

pub use batch::BatchError;
pub use config::{ConfigError, ConfigErrorKind};
pub use error::Error;
pub use settings::{Constants, SettingInfo, Settings, named_set_value};
pub use uncertain::{
    Budget, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    WarningKind, linear_from_log10, log10_from_linear,
};

// All transcendental mathematics of this library goes through `libm`.
use libm as _;
