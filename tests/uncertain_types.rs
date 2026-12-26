//! Tests of the types of `spec/uncertainty.md` section 1 and of the error type.

#![expect(clippy::std_instead_of_core, reason = "the test uses the standard library")]

use ricemath_machdesign::{
    Budget, Error, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    WarningKind, linear_from_log10, log10_from_linear,
};

#[test]
fn measured_checks_the_standard_deviation() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            Measured::new(1.0, bad).unwrap_err(),
            UncertainError::BadStdDev { input: "" }
        );
    }
    assert_eq!(
        Measured::new(f64::NAN, 0.0).unwrap().std_dev(),
        0.0,
        "the value is not checked"
    );
    assert_eq!(Measured::exact(2.0), Measured::new(2.0, 0.0).unwrap());
}

#[test]
fn display_forms() {
    let w = Warning {
        kind: WarningKind::OutsideCalibration,
        input: "diameter",
    };
    assert_eq!(w.to_string(), "outside_calibration: diameter");
    let u = Uncertain {
        value: 1.5,
        std_dev: 0.25,
        warning: Some(w),
    };
    assert_eq!(
        u.to_string(),
        "1.5 +/- 0.25 (warning: outside_calibration: diameter)"
    );
    assert_eq!(
        Unavailable {
            reason: "square root at 0"
        }
        .to_string(),
        "unavailable: square root at 0"
    );
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadStdDev { input: "load" }.to_string(),
        "std_dev of input `load` is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadCorrelation {
            reason: "is not symmetric"
        }
        .to_string(),
        "correlation matrix is not symmetric"
    );
    assert_eq!(
        UncertainError::Unavailable(Unavailable { reason: "r" }).to_string(),
        "unavailable: r"
    );
    let plain = Error::NotFinite { argument: "x" };
    assert_eq!(UncertainError::from(plain).to_string(), plain.to_string());
    assert!(
        Error::OutOfRange { argument: "d" }
            .to_string()
            .contains("`d`")
    );
    assert!(
        Error::NotFinite { argument: "d" }
            .to_string()
            .contains("`d`")
    );
}

#[test]
fn error_types_are_std_errors() {
    fn is_error<E: std::error::Error>(_: &E) {}
    is_error(&Error::OutOfRange { argument: "a" });
    is_error(&UncertainError::BadStdDev { input: "" });
}

#[test]
fn log10_helpers() {
    let (v, lo, hi) = linear_from_log10(Measured::new(3.0, 0.0).unwrap());
    assert_eq!((v, lo, hi), (1000.0, 1000.0, 1000.0));
    let (v, lo, hi) = linear_from_log10(Measured::new(0.0, 1.0).unwrap());
    assert_eq!((v, lo, hi), (1.0, 0.1, 10.0));
    let m = log10_from_linear(Measured::new(10.0, 1.0).unwrap()).unwrap();
    assert_eq!(m.value(), 1.0);
    assert!((m.std_dev() - 0.1 / core::f64::consts::LN_10).abs() < 1e-16);
    assert_eq!(
        log10_from_linear(Measured::exact(0.0)).unwrap_err(),
        Error::OutOfRange { argument: "value" }
    );
    assert_eq!(
        log10_from_linear(Measured::exact(f64::NAN)).unwrap_err(),
        Error::NotFinite { argument: "value" }
    );
}

#[test]
fn propagated_and_budget_hold_their_parts() {
    let u = Uncertain {
        value: 1.0,
        std_dev: 0.5,
        warning: None,
    };
    let p: Propagated<f64, 2> = Propagated {
        output: u,
        gradient: [1.0, -2.0],
    };
    assert_eq!(p.gradient[1], -2.0);
    let b = Budget {
        value: 1.0,
        from_inputs: 3.0,
        from_settings: 0.0,
        scatter: 4.0,
        total: 5.0,
        warning: None,
    };
    assert_eq!(
        b.total * b.total,
        b.from_inputs * b.from_inputs + b.scatter * b.scatter
    );
}
