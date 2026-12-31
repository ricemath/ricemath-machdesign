//! Tests of the module `drive` against the fixtures of `tools/oracle/mach_drive.py`.

use ricemath_machdesign::drive::*;
use ricemath_machdesign::{Error, Measured, Propagated, Settings};

const DATA: &str = include_str!("data/mach_drive.tsv");

fn rows(name: &str) -> Vec<(Vec<f64>, f64, Vec<f64>)> {
    DATA.lines()
        .filter(|l| {
            l.split('\t')
                .next()
                .unwrap()
                .trim_end_matches(|c: char| c.is_ascii_digit())
                == name
        })
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let list = |s: &str| {
                s.split(',')
                    .map(|x| x.parse::<f64>().unwrap())
                    .collect::<Vec<_>>()
            };
            (list(c[1]), c[2].parse().unwrap(), list(c[3]))
        })
        .collect()
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1e-300), "{a} vs {b}");
}

/// Value and gradient of each fixture row against the plain call and the `_propagate` form.
fn check<const N: usize>(
    name: &str,
    count: usize,
    plain: impl Fn(&[f64; N]) -> f64,
    prop: impl Fn(&[f64; N]) -> Propagated<f64, N>,
) {
    let r = rows(name);
    assert_eq!(r.len(), count, "{name}");
    for (x, value, grad) in r {
        let x: [f64; N] = x.try_into().unwrap();
        let got = plain(&x);
        close(got, value, 1e-12);
        let p = prop(&x);
        assert_eq!(p.output.value.to_bits(), got.to_bits(), "{name}");
        assert_eq!(p.output.std_dev, 0.0);
        let scale = grad.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        for i in 0..N {
            if grad[i].abs() < 1e-12 * scale {
                assert!(p.gradient[i].abs() <= 1e-9 * scale, "{name}[{i}]");
            } else {
                close(p.gradient[i], grad[i], 1e-8);
            }
        }
    }
}

#[test]
fn shaft_values_and_derivatives() {
    let z = [0.0; 9];
    check::<9>(
        "shaft_goodman",
        2,
        |x| {
            shaft_diameter_de_goodman(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]).unwrap()
        },
        |x| shaft_diameter_de_goodman_propagate(x, &z, None).unwrap(),
    );
    check::<9>(
        "shaft_elliptic",
        2,
        |x| {
            shaft_diameter_de_elliptic(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8])
                .unwrap()
        },
        |x| shaft_diameter_de_elliptic_propagate(x, &z, None).unwrap(),
    );
    check::<9>(
        "shaft_safety_goodman",
        2,
        |x| {
            shaft_safety_factor_de_goodman(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8])
                .unwrap()
        },
        |x| shaft_safety_factor_de_goodman_propagate(x, &z, None).unwrap(),
    );
    check::<9>(
        "shaft_safety_elliptic",
        2,
        |x| {
            shaft_safety_factor_de_elliptic(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8])
                .unwrap()
        },
        |x| shaft_safety_factor_de_elliptic_propagate(x, &z, None).unwrap(),
    );
}

#[test]
fn shaft_given_numbers_and_round_trip() {
    let g = shaft_diameter_de_goodman(100.0, 0.0, 0.0, 150.0, 200e6, 600e6, 1.8, 1.4, 2.0).unwrap();
    close(g, 0.029_047_695_225_4, 1e-11);
    let e =
        shaft_diameter_de_elliptic(100.0, 0.0, 0.0, 150.0, 200e6, 450e6, 1.8, 1.4, 2.0).unwrap();
    close(e, 0.027_188_607_584_7, 1e-11);
    let n =
        shaft_safety_factor_de_goodman(g, 100.0, 0.0, 0.0, 150.0, 200e6, 600e6, 1.8, 1.4).unwrap();
    close(n, 2.0, 1e-12);
    let n =
        shaft_safety_factor_de_elliptic(e, 100.0, 0.0, 0.0, 150.0, 200e6, 450e6, 1.8, 1.4).unwrap();
    close(n, 2.0, 1e-12);
}

#[test]
fn shaft_errors_and_zero_loads() {
    let f = |ma, ta, se, n| shaft_diameter_de_goodman(ma, 0.0, ta, 0.0, se, 600e6, 1.0, 1.0, n);
    assert_eq!(
        f(0.0, 0.0, 200e6, 2.0),
        Err(Error::OutOfRange { argument: "loads" })
    );
    assert_eq!(
        f(1.0, 0.0, -1.0, 2.0),
        Err(Error::OutOfRange { argument: "se" })
    );
    assert_eq!(
        f(1.0, 0.0, 200e6, 0.0),
        Err(Error::OutOfRange { argument: "n" })
    );
    assert_eq!(
        f(f64::NAN, 0.0, 200e6, 2.0),
        Err(Error::NotFinite { argument: "ma" })
    );
    // only the mean load: the derivative at the zero pair is 0 and the value is finite
    let p = shaft_diameter_de_goodman_propagate(
        &[0.0, 10.0, 0.0, 0.0, 200e6, 600e6, 1.0, 1.0, 2.0],
        &[0.0; 9],
        None,
    )
    .unwrap();
    assert!(p.output.value > 0.0 && p.gradient[0] == 0.0);
    assert!(
        shaft_safety_factor_de_elliptic(0.01, 0.0, 0.0, 0.0, 0.0, 200e6, 450e6, 1.0, 1.0).is_err()
    );
    assert!(shaft_diameter_de_elliptic(1.0, 0.0, 0.0, 0.0, 200e6, 0.0, 1.0, 1.0, 2.0).is_err());
}

#[test]
fn gear_values_and_derivatives() {
    let z7 = [0.0; 7];
    check::<5>(
        "gear_bending",
        1,
        |x| gear_tooth_bending_stress(x[0], x[1], x[2], x[3], x[4]).unwrap(),
        |x| gear_tooth_bending_stress_propagate(x, &[0.0; 5], None).unwrap(),
    );
    check::<7>(
        "gear_contact",
        2,
        |x| gear_tooth_contact_stress(x[0], x[1], x[2], x[3], x[4], x[5], x[6]).unwrap(),
        |x| gear_tooth_contact_stress_propagate(x, &z7, None).unwrap(),
    );
    check::<4>(
        "elastic",
        2,
        |x| elastic_coefficient(x[0], x[1], x[2], x[3]).unwrap(),
        |x| elastic_coefficient_propagate(x, &[0.0; 4], None).unwrap(),
    );
    let ze = elastic_coefficient(200e9, 0.3, 200e9, 0.3).unwrap();
    close(ze, 187_027.025_779, 1e-10);
    let s =
        gear_tooth_contact_stress(1000.0, 0.02, 0.05, 0.1, 20f64.to_radians(), ze, 1.0).unwrap();
    close(s, 571_407_905.107, 1e-11);
}

#[test]
fn gear_errors() {
    let pa = 20f64.to_radians();
    let c = |d1, d2, a| gear_tooth_contact_stress(1000.0, 0.02, d1, d2, a, 187e3, 1.0);
    assert!(c(0.05, 0.1, pa).is_ok());
    assert!(c(0.05, -0.1, pa).is_ok()); // internal gear
    assert_eq!(
        c(0.05, -0.04, pa),
        Err(Error::OutOfRange { argument: "d2" })
    );
    assert_eq!(c(0.05, 0.0, pa), Err(Error::OutOfRange { argument: "d2" }));
    assert_eq!(
        c(0.05, 0.1, 0.0),
        Err(Error::OutOfRange {
            argument: "pressure_angle"
        })
    );
    assert_eq!(
        c(0.05, 0.1, 1.6),
        Err(Error::OutOfRange {
            argument: "pressure_angle"
        })
    );
    assert!(gear_tooth_bending_stress(1.0, 0.0, 1.0, 1.0, 1.0).is_err());
    assert!(gear_tooth_bending_stress(1.0, 1.0, 1.0, f64::INFINITY, 1.0).is_err());
    assert!(elastic_coefficient(1e9, 0.6, 1e9, 0.3).is_err());
    assert!(elastic_coefficient(1e9, -1.0, 1e9, 0.3).is_err());
    assert!(elastic_coefficient(0.0, 0.3, 1e9, 0.3).is_err());
}

#[test]
fn bearing_values_and_derivatives() {
    check::<5>(
        "bearing_load",
        1,
        |x| {
            bearing_equivalent_radial_load(x[0], x[1], x[2], x[3], x[4])
                .unwrap()
                .load
        },
        |x| bearing_equivalent_radial_load_propagate(x, &[0.0; 5], None).unwrap(),
    );
    check::<3>(
        "bearing_life",
        3,
        |x| bearing_l10_life(x[0], x[1], x[2]).unwrap(),
        |x| bearing_l10_life_propagate(x, &[0.0; 3], None).unwrap(),
    );
    check::<4>(
        "bearing_hours",
        2,
        |x| bearing_l10_hours(x[0], x[1], x[2], x[3]).unwrap(),
        |x| bearing_l10_hours_propagate(x, &[0.0; 4], None).unwrap(),
    );
    assert_eq!(bearing_l10_life(5000.0, 1000.0, 3.0).unwrap(), 125.0);
    let s = Settings::DEFAULT;
    close(
        bearing_l10_life_with(&s, BearingKind::Ball, 5000.0, 1000.0).unwrap(),
        125.0,
        1e-13,
    );
    close(
        bearing_l10_life_with(&s, BearingKind::Roller, 5000.0, 1000.0).unwrap(),
        213.746_993_335,
        1e-11,
    );
    close(
        bearing_l10_hours_with(&s, BearingKind::Ball, 5000.0, 1000.0, 25.0).unwrap(),
        125.0e6 / 3600.0 / 25.0,
        1e-13,
    );
}

#[test]
fn bearing_load_floor_and_settings() {
    let p = bearing_equivalent_radial_load(1000.0, 10.0, 0.4, 1.0, 1.2).unwrap();
    assert!(p.floored);
    assert_eq!(p.load, 1200.0);
    let p = bearing_equivalent_radial_load(1000.0, 500.0, 0.56, 1.5, 1.0).unwrap();
    assert!(!p.floored);
    close(p.load, 1310.0, 1e-14);
    assert!(bearing_equivalent_radial_load(-1.0, 0.0, 1.0, 1.0, 1.0).is_err());
    assert!(bearing_equivalent_radial_load(1.0, 0.0, 1.0, 1.0, 0.0).is_err());
    // near the bound the result carries the warning
    let u = bearing_equivalent_radial_load_u(
        Measured::new(1000.0, 10.0).unwrap(),
        Measured::new(100.0, 1.0).unwrap(),
        Measured::exact(0.9),
        Measured::exact(1.0),
        Measured::exact(1.0),
    )
    .unwrap();
    assert!(u.warning.is_some());
    // exponent from the settings
    let mut s = Settings::DEFAULT;
    s.set("bearing_exponent_roller", Measured::new(4.0, 0.1).unwrap())
        .unwrap();
    close(
        bearing_l10_life_with(&s, BearingKind::Roller, 2.0, 1.0).unwrap(),
        16.0,
        1e-13,
    );
    let u = bearing_l10_life_with_u(
        &s,
        BearingKind::Roller,
        Measured::exact(2.0),
        Measured::exact(1.0),
    )
    .unwrap();
    close(u.std_dev, 16.0 * 2f64.ln() * 0.1, 1e-12);
    assert!(
        s.set("bearing_exponent_ball", Measured::exact(2.0))
            .is_err()
    );
    assert!(bearing_l10_life(0.0, 1.0, 3.0).is_err());
    assert!(bearing_l10_hours(1.0, 1.0, 3.0, 0.0).is_err());
}

// ------------------------------------------------------------ Monte Carlo

struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((f64::from(u32::try_from(self.0 >> 43).unwrap()) * 4_294_967_296.0
            + f64::from(u32::try_from((self.0 >> 11) & 0xffff_ffff).unwrap()))
            + 0.5)
            / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (2.0 * core::f64::consts::PI * v).cos()
    }
}

fn mc(x: &[f64], rel: f64, seed: u64, f: impl Fn(&[f64]) -> f64) -> f64 {
    let mut rng = Rng(seed);
    let n = 20_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let y: Vec<f64> = x.iter().map(|v| v * (1.0 + rel * rng.normal())).collect();
        let r = f(&y);
        s += r;
        s2 += r * r;
    }
    let m = s / f64::from(n);
    ((s2 / f64::from(n) - m * m) * f64::from(n) / f64::from(n - 1)).sqrt()
}

#[test]
fn monte_carlo_drive() {
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let x = [100.0, 40.0, 60.0, 150.0, 200e6, 600e6, 1.8, 1.4, 2.0];
    let u = shaft_diameter_de_goodman_u(
        m(x[0]),
        m(x[1]),
        m(x[2]),
        m(x[3]),
        m(x[4]),
        m(x[5]),
        m(x[6]),
        m(x[7]),
        m(x[8]),
    )
    .unwrap();
    let sd = mc(&x, 0.01, 21, |y| {
        shaft_diameter_de_goodman(y[0], y[1], y[2], y[3], y[4], y[5], y[6], y[7], y[8]).unwrap()
    });
    assert!((u.std_dev - sd).abs() < 0.03 * sd, "{} vs {sd}", u.std_dev);

    let x = [
        1000.0,
        0.02,
        0.05,
        0.1,
        0.349_065_850_398_866,
        187_027.0,
        1.2,
    ];
    let u = gear_tooth_contact_stress_u(
        m(x[0]),
        m(x[1]),
        m(x[2]),
        m(x[3]),
        m(x[4]),
        m(x[5]),
        m(x[6]),
    )
    .unwrap();
    let sd = mc(&x, 0.01, 22, |y| {
        gear_tooth_contact_stress(y[0], y[1], y[2], y[3], y[4], y[5], y[6]).unwrap()
    });
    assert!((u.std_dev - sd).abs() < 0.03 * sd, "{} vs {sd}", u.std_dev);

    let x = [31500.0, 4200.0, 3.2];
    let u = bearing_l10_life_u(m(x[0]), m(x[1]), m(x[2])).unwrap();
    let sd = mc(&x, 0.01, 23, |y| {
        bearing_l10_life(y[0], y[1], y[2]).unwrap()
    });
    assert!((u.std_dev - sd).abs() < 0.03 * sd, "{} vs {sd}", u.std_dev);
}

#[test]
fn bearing_hours_with_settings_has_a_form_with_std_dev() {
    let mut s = Settings::DEFAULT;
    s.set("bearing_exponent_roller", Measured::new(4.0, 0.1).unwrap())
        .unwrap();
    let u = bearing_l10_hours_with_u(
        &s,
        BearingKind::Roller,
        Measured::exact(2.0),
        Measured::exact(1.0),
        Measured::exact(1.0),
    )
    .unwrap();
    let plain = bearing_l10_hours_with(&s, BearingKind::Roller, 2.0, 1.0, 1.0).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    // dL/da = L ln 2, analytic
    close(u.std_dev, plain * 2f64.ln() * 0.1, 1e-9);
    // all inputs: relative variance from the log derivative
    let u = bearing_l10_hours_with_u(
        &s,
        BearingKind::Roller,
        Measured::new(2.0, 0.02).unwrap(),
        Measured::new(1.0, 0.01).unwrap(),
        Measured::new(1.0, 0.05).unwrap(),
    )
    .unwrap();
    let (a, c, p, n) = (4.0_f64, 0.01_f64, 0.01_f64, 0.05_f64);
    let rel = ((a * c).powi(2) + (a * p).powi(2) + n.powi(2) + (2f64.ln() * 0.1).powi(2)).sqrt();
    close(u.std_dev, plain * rel, 1e-9);
    assert!(
        bearing_l10_hours_with_u(
            &s,
            BearingKind::Roller,
            Measured::exact(0.0),
            Measured::exact(1.0),
            Measured::exact(1.0)
        )
        .is_err()
    );
}
