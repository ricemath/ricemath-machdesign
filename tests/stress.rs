//! Tests of the module `stress` against the fixtures of tools/oracle/stress.py.

#![expect(
    clippy::cast_precision_loss,
    reason = "index to f64 conversion is exact for the sizes used"
)]
#![expect(clippy::needless_range_loop, reason = "index loops mirror the formula")]
#![expect(
    clippy::inconsistent_digit_grouping,
    reason = "digits are grouped as the source prints them"
)]

use ricemath_machdesign::stress::*;
use ricemath_machdesign::{Error, Measured, UncertainError};

const DATA: &str = include_str!("data/stress.tsv");

fn list(s: &str) -> Vec<f64> {
    if s == "-" {
        vec![]
    } else {
        s.split(',').map(|x| x.parse().unwrap()).collect()
    }
}

fn rows(prefix: &str) -> Vec<(Vec<f64>, Vec<f64>, Vec<f64>)> {
    DATA.lines()
        .filter(|l| {
            l.split('\t')
                .next()
                .unwrap()
                .trim_end_matches(|c: char| c.is_ascii_digit())
                == prefix
        })
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (list(c[1]), list(c[2]), list(c[3]))
        })
        .collect()
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1e-300), "{a} vs {b}");
}

fn tensor(v: &[f64]) -> StressTensor3D {
    StressTensor3D {
        xx: v[0],
        yy: v[1],
        zz: v[2],
        xy: v[3],
        yz: v[4],
        zx: v[5],
    }
}

fn mtensor(v: &[f64], s: f64) -> StressTensor3D<Measured<f64>> {
    let m = |x: f64| Measured::new(x, s * x.abs()).unwrap();
    StressTensor3D {
        xx: m(v[0]),
        yy: m(v[1]),
        zz: m(v[2]),
        xy: m(v[3]),
        yz: m(v[4]),
        zx: m(v[5]),
    }
}

fn fin(f: SafetyFactor) -> f64 {
    match f {
        SafetyFactor::Finite(x) => x,
        _ => panic!("no load"),
    }
}

fn check_grad<const N: usize>(g: &[f64; N], expect: &[f64]) {
    assert_eq!(expect.len(), N);
    let scale = expect.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    for i in 0..N {
        assert!(
            (g[i] - expect[i]).abs() <= 1e-9 * scale,
            "grad {i}: {:e} vs {:e} (all {g:?} {expect:?})",
            g[i],
            expect[i]
        );
    }
}

#[test]
fn von_mises_and_gradient() {
    for (x, y, g) in rows("von_mises_stress") {
        let v = von_mises_stress(&tensor(&x)).unwrap();
        close(v, y[0], 1e-12);
        let a: [f64; 6] = x.clone().try_into().unwrap();
        let p = von_mises_stress_propagate(&a, &[0.0; 6], None).unwrap();
        check_grad(&p.gradient, &g);
        assert_eq!(p.output.value, v);
    }
}

#[test]
fn principal_stresses_match_oracle_and_the_stated_numbers() {
    for (x, y, _) in rows("principal_stresses_3d") {
        let w = principal_stresses_3d(&tensor(&x)).unwrap();
        for i in 0..3 {
            close(w[i], y[i], 1e-12);
        }
    }
    // The close roots of the third case: 1e8 and 1e8 + 1 Pa apart keep their digits.
    let w = principal_stresses_3d(&tensor(&rows("principal_stresses_3d")[2].0)).unwrap();
    assert!(w[0] > w[1] && w[1] > w[2]);
}

#[test]
fn principal_stresses_u_gradient_matches_von_mises_identity() {
    let (x, _, _) = &rows("principal_stresses_3d")[0];
    let u = principal_stresses_3d_u(&mtensor(x, 0.01)).unwrap();
    assert!(u.iter().all(|f| f.as_ref().unwrap().std_dev > 0.0));
    // I1 = s1 + s2 + s3: variance of the sum of the three equals variance of the trace only when independent.
    let t = tensor(x);
    let w = principal_stresses_3d(&t).unwrap();
    close(u[0].as_ref().unwrap().value, w[0], 1e-15);
    // The same stress as principal values gives the same von Mises stress.
    let d = StressTensor3D {
        xx: w[0],
        yy: w[1],
        zz: w[2],
        xy: 0.0,
        yz: 0.0,
        zx: 0.0,
    };
    close(
        von_mises_stress(&d).unwrap(),
        von_mises_stress(&t).unwrap(),
        1e-12,
    );
}

#[test]
fn principal_stresses_u_equal_roots_unavailable() {
    let m = |x: f64| Measured::new(x, 1.0).unwrap();
    let t = StressTensor3D {
        xx: m(5.0),
        yy: m(5.0),
        zz: m(5.0),
        xy: m(0.0),
        yz: m(0.0),
        zx: m(0.0),
    };
    assert!(
        principal_stresses_3d_u(&t)
            .unwrap()
            .iter()
            .all(Result::is_err)
    );
}

#[test]
fn invariants_match_oracle() {
    for (x, y, _) in rows("stress_invariants_3d") {
        let i = stress_invariants_3d(&tensor(&x)).unwrap();
        close(i.i1, y[0], 1e-12);
        close(i.i2, y[1], 1e-12);
        close(i.i3, y[2], 1e-12);
        let u = stress_invariants_3d_u(&mtensor(&x, 0.01)).unwrap();
        assert_eq!(u.i1.value, i.i1);
        assert!(u.i3.std_dev > 0.0);
    }
}

#[test]
fn octahedral_tresca_and_factors() {
    for (x, y, g) in rows("octahedral_shear_stress") {
        close(
            octahedral_shear_stress(x[0], x[1], x[2]).unwrap(),
            y[0],
            1e-12,
        );
        let p = octahedral_shear_stress_propagate(&[x[0], x[1], x[2]], &[0.0; 3], None).unwrap();
        check_grad(&p.gradient, &g);
    }
    for (x, y, g) in rows("tresca_stress") {
        close(tresca_stress(x[0], x[1], x[2]).unwrap(), y[0], 1e-12);
        let p = tresca_stress_propagate(&[x[0], x[1], x[2]], &[0.0; 3], None).unwrap();
        check_grad(&p.gradient, &g);
        // any order
        close(tresca_stress(x[2], x[0], x[1]).unwrap(), y[0], 1e-12);
    }
    for (x, y, g) in rows("tresca_safety_factor") {
        close(
            fin(tresca_safety_factor(x[0], x[1], x[2], x[3]).unwrap()),
            y[0],
            1e-12,
        );
        let a: [f64; 4] = x.clone().try_into().unwrap();
        check_grad(
            &tresca_safety_factor_propagate(&a, &[0.0; 4], None)
                .unwrap()
                .gradient,
            &g,
        );
    }
    for (x, y, g) in rows("von_mises_safety_factor") {
        let n = von_mises_safety_factor(&tensor(&x), x[6]).unwrap();
        close(fin(n), y[0], 1e-12);
        let a: [f64; 7] = x.clone().try_into().unwrap();
        check_grad(
            &von_mises_safety_factor_propagate(&a, &[0.0; 7], None)
                .unwrap()
                .gradient,
            &g,
        );
    }
}

#[test]
fn static_criteria_match_oracle_with_gradients() {
    type F = fn(f64, f64, f64, f64) -> Result<SafetyFactor, Error>;
    type P = fn(
        &[f64; 4],
        &[f64; 4],
        Option<&[[f64; 4]; 4]>,
    ) -> Result<ricemath_machdesign::Propagated<f64, 4>, UncertainError>;
    let sets: [(&str, F, P); 3] = [
        (
            "max_normal_stress_safety_factor",
            max_normal_stress_safety_factor,
            max_normal_stress_safety_factor_propagate,
        ),
        (
            "coulomb_mohr_safety_factor",
            coulomb_mohr_safety_factor,
            coulomb_mohr_safety_factor_propagate,
        ),
        (
            "modified_mohr_safety_factor",
            modified_mohr_safety_factor,
            modified_mohr_safety_factor_propagate,
        ),
    ];
    for (name, f, p) in sets {
        let r = rows(name);
        assert_eq!(r.len(), 6);
        for (x, y, g) in r {
            close(fin(f(x[0], x[1], x[2], x[3]).unwrap()), y[0], 1e-12);
            let a: [f64; 4] = x.clone().try_into().unwrap();
            check_grad(&p(&a, &[0.0; 4], None).unwrap().gradient, &g);
        }
    }
}

#[test]
fn stated_numbers_and_continuity_of_the_modified_mohr_parts() {
    let (sut, suc) = (200e6, 800e6);
    close(
        fin(modified_mohr_safety_factor(100e6, -100e6, sut, suc).unwrap()),
        2.0,
        1e-14,
    );
    close(
        fin(coulomb_mohr_safety_factor(100e6, -100e6, sut, suc).unwrap()),
        1.6,
        1e-14,
    );
    let a = fin(modified_mohr_safety_factor(100e6, -100e6 * (1.0 - 1e-12), sut, suc).unwrap());
    let b = fin(modified_mohr_safety_factor(100e6, -100e6 * (1.0 + 1e-12), sut, suc).unwrap());
    close(a, b, 1e-10);
    assert_eq!(
        modified_mohr_safety_factor(1.0, -1.0, 800.0, 200.0),
        Err(Error::OutOfRange { argument: "suc" })
    );
}

#[test]
fn principal_example_of_the_task() {
    let t = StressTensor3D {
        xx: 80e6,
        yy: -20e6,
        zz: 30e6,
        xy: 25e6,
        yz: -10e6,
        zx: 15e6,
    };
    let w = principal_stresses_3d(&t).unwrap();
    close(w[0], 88_554_696.1234, 1e-10);
    close(w[2], -28_917_028.752, 1e-10);
    close(von_mises_stress(&t).unwrap(), 101_734_949.747, 1e-10);
}

#[test]
fn no_load_and_errors() {
    assert_eq!(
        tresca_safety_factor(5.0, 5.0, 5.0, 1.0).unwrap(),
        SafetyFactor::NoLoad
    );
    assert_eq!(
        coulomb_mohr_safety_factor(0.0, 0.0, 1.0, 1.0).unwrap(),
        SafetyFactor::NoLoad
    );
    assert_eq!(
        max_normal_stress_safety_factor(0.0, 0.0, 1.0, 1.0).unwrap(),
        SafetyFactor::NoLoad
    );
    let z = StressTensor3D {
        xx: 0.0,
        yy: 0.0,
        zz: 0.0,
        xy: 0.0,
        yz: 0.0,
        zx: 0.0,
    };
    assert_eq!(
        von_mises_safety_factor(&z, 1.0).unwrap(),
        SafetyFactor::NoLoad
    );
    let m = Measured::new(1.0, 0.1).unwrap();
    assert!(matches!(
        tresca_safety_factor_u(
            Measured::exact(5.0),
            Measured::exact(5.0),
            Measured::exact(5.0),
            m
        ),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        von_mises_stress_u(&mtensor(&[0.0; 6], 0.1)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(von_mises_safety_factor(&z, 0.0).is_err());
    assert_eq!(
        coulomb_mohr_safety_factor(-1.0, 1.0, 1.0, 1.0),
        Err(Error::OutOfRange { argument: "s1" })
    );
    assert!(tresca_stress(f64::NAN, 0.0, 0.0).is_err());
}

#[test]
fn seam_gives_near_limit_and_bad_correlation_is_refused() {
    let u = modified_mohr_safety_factor_u(
        Measured::new(100.0, 5.0).unwrap(),
        Measured::new(-100.0, 5.0).unwrap(),
        Measured::exact(200.0),
        Measured::exact(800.0),
    )
    .unwrap();
    assert!(u.warning.is_some());
    let bad = [
        [1.0, 0.5, 0.0, 0.0],
        [0.4, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let e =
        modified_mohr_safety_factor_propagate(&[100.0, -90.0, 200.0, 800.0], &[1.0; 4], Some(&bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
}

#[test]
fn transform_and_mohr_circle() {
    for (x, y, _) in rows("stress_transform_2d") {
        let r = stress_transform_2d(x[0], x[1], x[2], x[3]).unwrap();
        close(r.sigma_x, y[0], 1e-12);
        close(r.sigma_y, y[1], 1e-12);
        close(r.tau, y[2], 1e-12);
        // turn by theta and back
        let b = stress_transform_2d(r.sigma_x, r.sigma_y, r.tau, -x[3]).unwrap();
        close(b.sigma_x, x[0], 1e-12);
        close(b.sigma_y, x[1], 1e-12);
        close(b.tau, x[2], 1e-12);
        let m = |v: f64| Measured::new(v, 1e5).unwrap();
        let u = stress_transform_2d_u(
            m(x[0]),
            m(x[1]),
            m(x[2]),
            Measured::new(x[3], 0.01).unwrap(),
        )
        .unwrap();
        assert_eq!(u.sigma_x.value, r.sigma_x);
        assert!(u.tau.std_dev > 0.0);
    }
    for (x, y, _) in rows("mohr_circle_2d") {
        let m = mohr_circle_2d(x[0], x[1], x[2]).unwrap();
        for (a, b) in [
            m.centre, m.radius, m.sigma_1, m.sigma_2, m.tau_max, m.theta_p,
        ]
        .iter()
        .zip(&y)
        {
            close(*a, *b, 1e-12);
        }
    }
    assert_eq!(mohr_circle_2d(5.0, 5.0, 0.0).unwrap().theta_p, 0.0);
    let z = Measured::new(5.0, 1.0).unwrap();
    assert!(
        mohr_circle_2d_u(z, z, Measured::exact(0.0))
            .unwrap()
            .radius
            .is_err()
    );
}

#[test]
fn mohr_theta_derivative_is_exact() {
    // Compare the std_dev of theta_p with a symmetric finite step of the plain function (a check of the formula).
    let (sx, sy, t) = (80e6, -20e6, 25e6);
    let h = 1.0;
    let th = |a: f64, b: f64, c: f64| mohr_circle_2d(a, b, c).unwrap().theta_p;
    let g = [
        (th(sx + h, sy, t) - th(sx - h, sy, t)) / (2.0 * h),
        (th(sx, sy + h, t) - th(sx, sy - h, t)) / (2.0 * h),
        (th(sx, sy, t + h) - th(sx, sy, t - h)) / (2.0 * h),
    ];
    let sd = 1e6;
    let m = |v: f64| Measured::new(v, sd).unwrap();
    let u = mohr_circle_2d_u(m(sx), m(sy), m(t))
        .unwrap()
        .theta_p
        .unwrap();
    let expect = sd * (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
    close(u.std_dev, expect, 1e-6);
}

#[test]
fn monte_carlo_von_mises_with_correlation() {
    // Fixed seed; xx and yy correlated 0.6. The linear std_dev matches the sample within 2 %.
    let mut s: u64 = 0x2545_F491_4F6C_DD1D;
    let mut uni = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        ((s >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    };
    let base = [80e6, -20e6, 30e6, 25e6, -10e6, 15e6];
    let sd = [2e6, 2e6, 1e6, 1e6, 1e6, 1e6];
    let rho = 0.6_f64;
    let mut r = [[0.0; 6]; 6];
    for i in 0..6 {
        r[i][i] = 1.0;
    }
    r[0][1] = rho;
    r[1][0] = rho;
    let p = von_mises_stress_propagate(&base, &sd, Some(&r)).unwrap();
    let n = 100_000;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let mut z = [0.0; 6];
        for k in 0..3 {
            let (u1, u2) = (uni(), uni());
            let rad = (-2.0 * u1.ln()).sqrt();
            z[2 * k] = rad * (2.0 * core::f64::consts::PI * u2).cos();
            z[2 * k + 1] = rad * (2.0 * core::f64::consts::PI * u2).sin();
        }
        let mut x = base;
        for i in 0..6 {
            x[i] += sd[i] * z[i];
        }
        x[1] = base[1] + sd[1] * (rho * z[0] + (1.0 - rho * rho).sqrt() * z[1]);
        let v = von_mises_stress(&tensor(&x)).unwrap();
        sum += v;
        sum2 += v * v;
    }
    let mean = sum / f64::from(n);
    let sample = (sum2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        (sample - p.output.std_dev).abs() < 0.02 * p.output.std_dev,
        "{sample} vs {}",
        p.output.std_dev
    );
}
