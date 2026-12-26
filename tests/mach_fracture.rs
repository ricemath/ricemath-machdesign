//! Tests of the module `fracture` against the fixtures of `tools/oracle/mach_fracture.py`.

#![expect(clippy::cast_precision_loss, reason = "index to f64 conversion is exact for the sizes used")]
#![expect(clippy::too_many_lines, reason = "long table-like function")]

use ricemath_machdesign::fracture::*;
use ricemath_machdesign::{Error, Measured, Propagated};

const DATA: &str = include_str!("data/mach_fracture.tsv");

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
fn notch_values_and_derivatives() {
    check::<2>(
        "notch_factor",
        2,
        |x| fatigue_notch_factor(x[0], x[1]).unwrap(),
        |x| fatigue_notch_factor_propagate(x, &[0.0; 2], None).unwrap(),
    );
    check::<2>(
        "peterson",
        2,
        |x| notch_sensitivity_peterson(x[0], x[1]).unwrap(),
        |x| notch_sensitivity_peterson_propagate(x, &[0.0; 2], None).unwrap(),
    );
    check::<2>(
        "neuber",
        2,
        |x| notch_sensitivity_neuber(x[0], x[1]).unwrap(),
        |x| notch_sensitivity_neuber_propagate(x, &[0.0; 2], None).unwrap(),
    );
}

#[test]
fn crack_values_and_derivatives() {
    check::<3>(
        "intensity",
        2,
        |x| mode_i_stress_intensity(x[0], x[1], x[2]).unwrap(),
        |x| mode_i_stress_intensity_propagate(x, &[0.0; 3], None).unwrap(),
    );
    check::<3>(
        "critical",
        2,
        |x| critical_crack_length(x[0], x[1], x[2]).unwrap(),
        |x| critical_crack_length_propagate(x, &[0.0; 3], None).unwrap(),
    );
    check::<2>(
        "c_si",
        2,
        |x| paris_c_to_si(x[0], x[1]).unwrap(),
        |x| paris_c_to_si_propagate(x, &[0.0; 2], None).unwrap(),
    );
    check::<6>(
        "paris",
        5,
        |x| paris_cycles(x[0], x[1], x[2], x[3], x[4], x[5]).unwrap(),
        |x| paris_cycles_propagate(x, &[0.0; 6], None).unwrap(),
    );
}

#[test]
fn multiaxial_values_and_derivatives() {
    check::<4>(
        "sines",
        2,
        |x| sines_criterion(x[0], x[1], x[2], x[3]).unwrap(),
        |x| sines_criterion_propagate(x, &[0.0; 4], None).unwrap(),
    );
    check::<4>(
        "crossland",
        2,
        |x| crossland_criterion(x[0], x[1], x[2], x[3]).unwrap(),
        |x| crossland_criterion_propagate(x, &[0.0; 4], None).unwrap(),
    );
    check::<1>(
        "sines_beta",
        1,
        |x| sines_beta(x[0]).unwrap(),
        |x| sines_beta_propagate(x, &[0.0; 1], None).unwrap(),
    );
    check::<2>(
        "crossland_alpha",
        2,
        |x| crossland_alpha(x[0], x[1]).unwrap(),
        |x| crossland_alpha_propagate(x, &[0.0; 2], None).unwrap(),
    );
}

#[test]
fn given_numbers() {
    close(
        mode_i_stress_intensity(100e6, 1e-3, 1.12).unwrap(),
        6_277_590.162_37,
        1e-11,
    );
    close(
        critical_crack_length(50e6, 100e6, 1.12).unwrap(),
        0.063_438_673_107_4,
        1e-11,
    );
    // 1e-8 mm per cycle with MPa sqrt(m) is 1e-11 m per cycle with MPa sqrt(m): 1e-29 in SI
    let c = paris_c_to_si(1e-8, 3.0).unwrap();
    close(c, 1e-29, 1e-12);
    close(
        paris_cycles(1e-3, 1e-2, 100e6, 1.12, c, 3.0).unwrap(),
        552_793.057_331,
        1e-11,
    );
}

#[test]
fn paris_is_stable_near_two() {
    // The value at m = 2 is the logarithmic form. The result depends on m with the slope d, so a step of 1e-7
    // in m changes it by d 1e-7 (a relative 1.6e-6 here); the change must follow that slope to 1e-9.
    let at = |m| paris_cycles(1e-3, 1e-2, 100e6, 1.12, 1e-23, m).unwrap();
    let d = paris_cycles_propagate(&[1e-3, 1e-2, 100e6, 1.12, 1e-23, 2.0], &[0.0; 6], None)
        .unwrap()
        .gradient[5];
    close(at(2.000_000_1), at(2.0) + d * 1e-7, 1e-9);
    close(at(1.999_999_9), at(2.0) - d * 1e-7, 1e-9);
    let exact = (10.0_f64).ln() / (1e-23 * (1.12 * 100e6) * (1.12 * 100e6) * std::f64::consts::PI);
    close(at(2.0), exact, 1e-14);
    for m in [1.999_999_999_9, 2.000_000_000_1, 2.0 + 1e-14, 2.0 - 1e-14] {
        close(at(m), at(2.0), 1e-8);
    }
    // the derivative with respect to m is continuous through 2
    let g = |m| {
        paris_cycles_propagate(&[1e-3, 1e-2, 100e6, 1.12, 1e-23, m], &[0.0; 6], None)
            .unwrap()
            .gradient[5]
    };
    close(g(2.0), g(2.000_000_01), 1e-6);
    close(g(2.0), g(1.999_999_99), 1e-6);
}

#[test]
fn crossland_and_sines_calibrate_to_one() {
    let (t, f) = (200e6, 300e6);
    let alpha = crossland_alpha(t, f).unwrap();
    // pure bending amplitude f, and pure torsion amplitude t
    let bend = crossland_criterion(f / 3.0_f64.sqrt(), f / 3.0, alpha, t).unwrap();
    let tors = crossland_criterion(t, 0.0, alpha, t).unwrap();
    close(bend, 1.0, 1e-12);
    close(tors, 1.0, 1e-12);
    // Sines: bending gives tau_oct_a = sqrt(2) f / 3 and no mean stress
    let n = sines_criterion(2.0_f64.sqrt() * f / 3.0, 0.0, 0.3, sines_beta(f).unwrap()).unwrap();
    close(n, 1.0, 1e-12);
    // the mean stress lowers the factor by 3 alpha sigma_h_mean (Sines) and alpha sigma_h_max (Crossland)
    let a = sines_criterion(10.0, 4.0, 0.5, 30.0).unwrap();
    close(a, 30.0 / (10.0 + 3.0 * 0.5 * 4.0), 1e-14);
    let b = crossland_criterion(10.0, 4.0, 0.5, 30.0).unwrap();
    close(b, 30.0 / (10.0 + 0.5 * 4.0), 1e-14);
}

#[test]
fn geometry_form() {
    let c = 1e-23;
    let plain = paris_cycles(1e-3, 1e-2, 100e6, 1.12, c, 2.5).unwrap();
    for k in [1, 2, 7] {
        let n = paris_cycles_with_geometry(1e-3, 1e-2, 100e6, c, 2.5, None, k, |_| 1.12).unwrap();
        close(n, plain, 1e-12);
    }
    // a Y that depends on a: the result converges with the number of intervals
    let y = |a: f64| 1.12 + 20.0 * a;
    let coarse = paris_cycles_with_geometry(1e-3, 1e-2, 100e6, c, 3.0, None, 1, y).unwrap();
    let fine = paris_cycles_with_geometry(1e-3, 1e-2, 100e6, c, 3.0, None, 32, y).unwrap();
    close(coarse, fine, 1e-9);
    let up = paris_cycles(1e-3, 1e-2, 100e6, 1.12 + 20.0 * 1e-2, c, 3.0).unwrap();
    let low = paris_cycles(1e-3, 1e-2, 100e6, 1.12 + 20.0 * 1e-3, c, 3.0).unwrap();
    assert!(fine > up && fine < low);
}

#[test]
fn geometry_refuses_critical_length() {
    let ok = paris_cycles_with_geometry(1e-3, 1e-2, 100e6, 1e-23, 3.0, Some(50e6), 4, |_| 1.12);
    assert!(ok.is_ok());
    // critical length 0.0634 m for K_Ic = 50 MPa sqrt(m), Y = 1.12 and 100 MPa
    let bad = paris_cycles_with_geometry(1e-3, 0.07, 100e6, 1e-23, 3.0, Some(50e6), 4, |_| 1.12);
    assert_eq!(bad, Err(Error::OutOfRange { argument: "af" }));
    let at = 0.063_438_673_107_4 * (1.0 + 1e-9);
    let bad = paris_cycles_with_geometry(1e-3, at, 100e6, 1e-23, 3.0, Some(50e6), 4, |_| 1.12);
    assert_eq!(bad, Err(Error::OutOfRange { argument: "af" }));
    // without KIc the same call is allowed
    assert!(paris_cycles_with_geometry(1e-3, 0.07, 100e6, 1e-23, 3.0, None, 4, |_| 1.12).is_ok());
}

#[test]
fn errors() {
    assert_eq!(
        fatigue_notch_factor(0.9, 0.5),
        Err(Error::OutOfRange { argument: "kt" })
    );
    assert_eq!(
        fatigue_notch_factor(2.0, 1.5),
        Err(Error::OutOfRange { argument: "q" })
    );
    assert_eq!(
        notch_sensitivity_peterson(0.0, 1e-4),
        Err(Error::OutOfRange { argument: "r" })
    );
    assert_eq!(
        notch_sensitivity_peterson(1e-3, -1.0),
        Err(Error::OutOfRange { argument: "a" })
    );
    assert_eq!(notch_sensitivity_neuber(1e-3, 0.0), Ok(1.0));
    assert_eq!(
        notch_sensitivity_neuber(1e-3, f64::NAN),
        Err(Error::NotFinite { argument: "rho" })
    );
    assert_eq!(
        mode_i_stress_intensity(1.0, 0.0, 1.0),
        Err(Error::OutOfRange { argument: "a" })
    );
    assert_eq!(
        critical_crack_length(1.0, 0.0, 1.0),
        Err(Error::OutOfRange { argument: "sigma" })
    );
    assert_eq!(
        paris_cycles(1e-2, 1e-3, 1e8, 1.0, 1e-23, 3.0),
        Err(Error::OutOfRange { argument: "af" })
    );
    assert_eq!(
        paris_cycles(1e-3, 1e-2, 1e8, 1.0, 1e-23, f64::INFINITY),
        Err(Error::NotFinite { argument: "m" })
    );
    assert_eq!(
        paris_cycles_with_geometry(1e-3, 1e-2, 1e8, 1e-23, 3.0, None, 0, |_| 1.0),
        Err(Error::OutOfRange {
            argument: "intervals"
        })
    );
    assert_eq!(
        paris_cycles_with_geometry(1e-3, 1e-2, 1e8, 1e-23, 3.0, None, 2, |_| -1.0),
        Err(Error::OutOfRange { argument: "y" })
    );
    assert_eq!(
        sines_criterion(0.0, 0.0, 0.5, 1.0),
        Err(Error::OutOfRange { argument: "loads" })
    );
    assert_eq!(
        crossland_criterion(1.0, -4.0, 0.5, 1.0),
        Err(Error::OutOfRange { argument: "loads" })
    );
    assert_eq!(
        crossland_criterion(-1.0, 0.0, 0.5, 1.0),
        Err(Error::OutOfRange {
            argument: "sqrt_j2_a"
        })
    );
    assert_eq!(sines_beta(0.0), Err(Error::OutOfRange { argument: "f" }));
}

#[test]
fn neuber_zero_length_gradient_is_zero() {
    let p = notch_sensitivity_neuber_propagate(&[1e-3, 0.0], &[0.0; 2], None).unwrap();
    assert_eq!(p.gradient, [0.0, 0.0]);
}

// ------------------------------------------------------------ Monte Carlo

struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64 + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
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
fn monte_carlo_fracture() {
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();

    // 0.1 %: the result is steep in `m`, so a larger spread leaves the range of a first-order estimate
    let m1 = |v: f64| Measured::new(v, 0.001 * v).unwrap();
    let x = [1e-3, 1e-2, 100e6, 1.12, 1e-29, 3.0];
    let u = paris_cycles_u(m1(x[0]), m1(x[1]), m1(x[2]), m1(x[3]), m1(x[4]), m1(x[5])).unwrap();
    let sd = mc(&x, 0.001, 31, |y| {
        paris_cycles(y[0], y[1], y[2], y[3], y[4], y[5]).unwrap()
    });
    assert!((u.std_dev - sd).abs() < 0.03 * sd, "{} vs {sd}", u.std_dev);

    let x = [100e6, 1e-3, 1.12];
    let u = mode_i_stress_intensity_u(m(x[0]), m(x[1]), m(x[2])).unwrap();
    let sd = mc(&x, 0.01, 32, |y| {
        mode_i_stress_intensity(y[0], y[1], y[2]).unwrap()
    });
    assert!((u.std_dev - sd).abs() < 0.03 * sd, "{} vs {sd}", u.std_dev);

    // correlated inputs: tau_oct_a and sigma_h_mean with correlation 0.6
    let x = [100e6, 50e6, 0.4, 150e6];
    let r = [
        [1.0, 0.6, 0.0, 0.0],
        [0.6, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let s: [f64; 4] = core::array::from_fn(|i| 0.01 * x[i]);
    let p = sines_criterion_propagate(&x, &s, Some(&r)).unwrap();
    let mut rng = Rng(33);
    let n = 20_000;
    let (mut s1, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (z0, z1) = (rng.normal(), rng.normal());
        let w1 = 0.6 * z0 + 0.8 * z1;
        let v = sines_criterion(
            x[0] * (1.0 + 0.01 * z0),
            x[1] * (1.0 + 0.01 * w1),
            x[2] * (1.0 + 0.01 * rng.normal()),
            x[3] * (1.0 + 0.01 * rng.normal()),
        )
        .unwrap();
        s1 += v;
        s2 += v * v;
    }
    let mean = s1 / f64::from(n);
    let sd = ((s2 / f64::from(n) - mean * mean) * f64::from(n) / f64::from(n - 1)).sqrt();
    assert!(
        (p.output.std_dev - sd).abs() < 0.03 * sd,
        "{} vs {sd}",
        p.output.std_dev
    );
}
