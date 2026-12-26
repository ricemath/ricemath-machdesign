//! Tests of the modules `contact`, `bolt` and `spring` against the fixtures of `tools/oracle/mach_cbs.py`.

#![expect(clippy::std_instead_of_core, reason = "the test uses the standard library")]

#![expect(clippy::cast_precision_loss, reason = "index to f64 conversion is exact for the sizes used")]

use ricemath_machdesign::bolt::*;
use ricemath_machdesign::contact::*;
use ricemath_machdesign::spring::*;
use ricemath_machdesign::{Error, Measured, Settings, UncertainError};

const DATA: &str = include_str!("data/mach_cbs.tsv");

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

/// Compare a value and a gradient with a fixture row (gradient to 1e-9 of the entry or of the largest entry).
fn check_row(name: &str, x: &[f64], value: f64, grad: &[f64], got: f64, g: &[f64]) {
    close(got, value, 1e-12);
    let scale = grad.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for i in 0..x.len().min(g.len()) {
        if x[i].is_infinite() {
            assert_eq!(g[i], 0.0, "{name}[{i}]");
        } else if grad[i].abs() < 1e-12 * scale {
            assert!(
                g[i].abs() <= 1e-9 * scale,
                "{name}[{i}]: {} vs {}",
                g[i],
                grad[i]
            );
        } else {
            close(g[i], grad[i], 1e-8);
        }
    }
}

fn d(x: f64) -> Option<f64> {
    if x.is_infinite() { None } else { Some(x) }
}

#[test]
fn sphere_values_and_derivatives() {
    let a = rows("hertz_sphere_a");
    let p = rows("hertz_sphere_p");
    let ap = rows("hertz_sphere_approach");
    assert_eq!(a.len(), 3);
    for k in 0..3 {
        let (x, va, ga) = &a[k];
        let x7: [f64; 7] = x.clone().try_into().unwrap();
        let h = hertz_sphere_contact(x[0], x[1], x[2], d(x[3]), x[4], x[5], d(x[6])).unwrap();
        let r = hertz_sphere_contact_propagate(&x7, &[0.0; 7], None).unwrap();
        check_row("a", x, *va, ga, h.a, &r.a.gradient);
        check_row("p", x, p[k].1, &p[k].2, h.p_max, &r.p_max.gradient);
        check_row(
            "approach",
            x,
            ap[k].1,
            &ap[k].2,
            h.approach,
            &r.approach.gradient,
        );
        assert_eq!(r.a.output.value.to_bits(), h.a.to_bits());
    }
    let h = hertz_sphere_contact(1000.0, 200e9, 0.3, Some(0.02), 200e9, 0.3, Some(0.02)).unwrap();
    close(h.a, 0.000_324_357_705_836, 1e-11);
    close(h.p_max, 4_538_297_337.47, 1e-10);
}

#[test]
fn cylinder_values_and_derivatives() {
    let b = rows("hertz_cylinder_b");
    let p = rows("hertz_cylinder_p");
    assert_eq!(b.len(), 2);
    for k in 0..2 {
        let (x, vb, gb) = &b[k];
        let x8: [f64; 8] = x.clone().try_into().unwrap();
        let h =
            hertz_cylinder_contact(x[0], x[1], x[2], d(x[3]), x[4], x[5], d(x[6]), x[7]).unwrap();
        let r = hertz_cylinder_contact_propagate(&x8, &[0.0; 8], None).unwrap();
        check_row("b", x, *vb, gb, h.b, &r.b.gradient);
        check_row("p", x, p[k].1, &p[k].2, h.p_max, &r.p_max.gradient);
    }
    let h = hertz_cylinder_contact(5000.0, 200e9, 0.3, Some(0.04), 200e9, 0.3, Some(0.04), 0.05)
        .unwrap();
    close(h.b, 0.000_107_640_512_155, 1e-11);
    close(h.p_max, 591_431_385.47, 1e-10);
}

#[test]
fn contact_errors() {
    let f = |d1, d2| hertz_sphere_contact(1.0, 1e9, 0.3, d1, 1e9, 0.3, d2);
    assert_eq!(f(None, None), Err(Error::OutOfRange { argument: "d1" }));
    assert!(f(Some(0.0), Some(1.0)).is_err());
    assert!(f(Some(0.02), Some(-0.01)).is_err()); // the socket is tighter than the ball
    assert!(f(Some(0.02), Some(-0.03)).is_ok());
    assert!(f(Some(f64::NAN), None).is_err());
    assert!(hertz_sphere_contact(-1.0, 1e9, 0.3, Some(1.0), 1e9, 0.3, None).is_err());
    assert!(hertz_sphere_contact(1.0, 1e9, 0.7, Some(1.0), 1e9, 0.3, None).is_err());
    assert!(hertz_cylinder_contact(1.0, 1e9, 0.3, Some(1.0), 1e9, 0.3, None, 0.0).is_err());
}

#[test]
fn bolt_stiffness_and_torque() {
    for (x, v, g) in rows("bolt_stiffness") {
        let x5: [f64; 5] = x.clone().try_into().unwrap();
        let k = bolt_stiffness(x[0], x[1], x[2], x[3], x[4]).unwrap();
        let p = bolt_stiffness_propagate(&x5, &[0.0; 5], None).unwrap();
        check_row("kb", &x, v, &g, k, &p.gradient);
    }
    for (x, v, g) in rows("bolt_torque") {
        let t = bolt_torque(x[0], x[1], x[2]).unwrap();
        let p = bolt_torque_propagate(&[x[0], x[1], x[2]], &[0.0; 3], None).unwrap();
        check_row("T", &x, v, &g, t, &p.gradient);
    }
    assert!(bolt_stiffness(1.0, 1.0, 1.0, 0.0, 0.0).is_err());
    assert!(bolt_torque(0.0, 1.0, 1.0).is_err());
}

fn layers_of(x: &[f64]) -> Vec<(f64, f64)> {
    let n = (x.len() - 2) / 2;
    (0..n).map(|i| (x[2 + i], x[2 + n + i])).collect()
}

#[test]
fn clamped_members_against_integration() {
    let data = rows("clamped");
    assert_eq!(data.len(), 3);
    for (x, v, g) in data {
        let layers = layers_of(&x);
        let n = layers.len();
        let km = clamped_member_stiffness(x[0], x[1], &layers).unwrap();
        let mut vals = [1.0; CLAMPED_INPUTS];
        vals[0] = x[0];
        vals[1] = x[1];
        for (i, (t, e)) in layers.iter().enumerate() {
            vals[2 + i] = *t;
            vals[2 + MAX_LAYERS + i] = *e;
        }
        let p = clamped_member_stiffness_propagate(
            &Settings::DEFAULT,
            n,
            &vals,
            &[0.0; CLAMPED_INPUTS],
            None,
        )
        .unwrap();
        close(km, v, 1e-12);
        // fixture order: d, dw, t0.., e0..; crate order: d, dw, t0..t7, e0..e7
        let mut mapped = vec![p.gradient[0], p.gradient[1]];
        mapped.extend((0..n).map(|i| p.gradient[2 + i]));
        mapped.extend((0..n).map(|i| p.gradient[2 + MAX_LAYERS + i]));
        check_row("km", &x, v, &g, km, &mapped);
        for i in n..MAX_LAYERS {
            assert_eq!(p.gradient[2 + i], 0.0);
            assert_eq!(p.gradient[2 + MAX_LAYERS + i], 0.0);
        }
    }
}

#[test]
fn clamped_layer_cut_in_two_gives_the_same_stiffness() {
    let whole = clamped_member_stiffness(0.01, 0.015, &[(0.03, 200e9)]).unwrap();
    for cut in [0.01, 0.015, 0.02] {
        let two =
            clamped_member_stiffness(0.01, 0.015, &[(cut, 200e9), (0.03 - cut, 200e9)]).unwrap();
        close(two, whole, 1e-12);
    }
    let three =
        clamped_member_stiffness(0.01, 0.015, &[(0.01, 200e9), (0.01, 200e9), (0.01, 200e9)])
            .unwrap();
    close(three, whole, 1e-12);
}

#[test]
fn clamped_settings_and_errors() {
    let l = [(0.02, 200e9)];
    let base = clamped_member_stiffness(0.01, 0.015, &l).unwrap();
    let mut s = Settings::DEFAULT;
    s.set("cone_half_angle", Measured::exact(45.0_f64.to_radians()))
        .unwrap();
    let wide = clamped_member_stiffness_with(&s, 0.01, 0.015, &l).unwrap();
    assert!(wide > base);
    s.cone_half_angle = Measured::exact(1.5);
    assert_eq!(
        clamped_member_stiffness_with(&s, 0.01, 0.015, &l),
        Err(Error::BadSetting {
            key: "cone_half_angle"
        })
    );
    assert!(clamped_member_stiffness(0.01, 0.01, &l).is_err());
    assert!(clamped_member_stiffness(0.01, 0.015, &[]).is_err());
    assert!(clamped_member_stiffness(0.01, 0.015, &[(0.01, 1e11); 9]).is_err());
    assert!(clamped_member_stiffness(0.01, 0.015, &[(-0.01, 1e11)]).is_err());
    // the standard deviation of the cone angle is in the result
    let mut s = Settings::DEFAULT;
    s.set("cone_half_angle_sd", Measured::exact(0.05)).unwrap();
    let m = |v: f64| Measured::new(v, 0.0).unwrap();
    let u = clamped_member_stiffness_u(&s, m(0.01), m(0.015), &[(m(0.02), m(200e9))]).unwrap();
    assert!(u.std_dev > 0.0);
    let u0 = clamped_member_stiffness_u(
        &Settings::DEFAULT,
        m(0.01),
        m(0.015),
        &[(m(0.02), m(200e9))],
    )
    .unwrap();
    assert_eq!(u0.std_dev, 0.0);
}

#[test]
fn bolted_joint_values_and_derivatives() {
    let names = ["c", "sep", "stress", "proof", "load"];
    let data: Vec<_> = [
        "bolted_joint_c",
        "bolted_joint_sep",
        "bolted_joint_stress",
        "bolted_joint_proof",
        "bolted_joint_load",
    ]
    .iter()
    .map(|n| rows(n))
    .collect();
    let x = data[0][0].0.clone();
    let x6: [f64; 6] = x.clone().try_into().unwrap();
    let j = bolted_joint(x[0], x[1], x[2], x[3], x[4], x[5], 2).unwrap();
    let r = bolted_joint_propagate(2, &x6, &[0.0; 6], None).unwrap();
    let got = [
        (j.c, r.c.gradient),
        (j.separation_factor, r.separation_factor.gradient),
        (j.bolt_stress, r.bolt_stress.gradient),
        (j.proof_factor, r.proof_factor.gradient),
        (j.load_factor, r.load_factor.gradient),
    ];
    for k in 0..5 {
        let (_, v, g) = &data[k][0];
        check_row(names[k], &x, *v, g, got[k].0, &got[k].1);
    }
    // no outside load: the factors are infinite and there is no uncertainty
    let j0 = bolted_joint(1e9, 3e9, 1e4, 0.0, 1e-4, 6e8, 1).unwrap();
    assert!(j0.separation_factor.is_infinite() && j0.load_factor.is_infinite());
    assert!(matches!(
        bolted_joint_propagate(1, &[1e9, 3e9, 1e4, 0.0, 1e-4, 6e8], &[0.0; 6], None),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(bolted_joint(1e9, 3e9, 1e4, 1.0, 1e-4, 6e8, 0).is_err());
    assert!(bolted_joint(1e9, 3e9, -1.0, 1.0, 1e-4, 6e8, 1).is_err());
    // the load of 2 bolts is half for each bolt
    let a = bolted_joint(1e9, 3e9, 1e4, 4e3, 1e-4, 6e8, 2).unwrap();
    let b = bolted_joint(1e9, 3e9, 1e4, 2e3, 1e-4, 6e8, 1).unwrap();
    assert_eq!(a, b);
}

#[test]
fn spring_values_and_derivatives() {
    for (x, v, g) in rows("spring_direct_shear_factor") {
        let f = helical_spring_direct_shear_factor(x[0]).unwrap();
        let p = helical_spring_direct_shear_factor_propagate(&[x[0]], &[0.0], None).unwrap();
        check_row("K", &x, v, &g, f, &p.gradient);
    }
    assert_eq!(helical_spring_direct_shear_factor(8.0).unwrap(), 1.0625);
    for (x, v, g) in rows("spring_stress") {
        let f = helical_spring_stress(x[0], x[1], x[2]).unwrap();
        let p = helical_spring_stress_propagate(&[x[0], x[1], x[2]], &[0.0; 3], None).unwrap();
        check_row("tau", &x, v, &g, f, &p.gradient);
    }
    for (x, v, g) in rows("spring_stress_k") {
        let f = helical_spring_stress_k(x[0], x[1], x[2], x[3]).unwrap();
        let p =
            helical_spring_stress_k_propagate(&[x[0], x[1], x[2], x[3]], &[0.0; 4], None).unwrap();
        check_row("tau_k", &x, v, &g, f, &p.gradient);
    }
    for (x, v, g) in rows("spring_rate") {
        let f = helical_spring_rate(x[0], x[1], x[2], x[3]).unwrap();
        let p = helical_spring_rate_propagate(&[x[0], x[1], x[2], x[3]], &[0.0; 4], None).unwrap();
        check_row("rate", &x, v, &g, f, &p.gradient);
        close(f, 3906.25, 1e-14);
    }
    for (name, hold) in [
        ("spring_surge_both", EndHold::BothHeld),
        ("spring_surge_one", EndHold::OneFree),
    ] {
        for (x, v, g) in rows(name) {
            let f = helical_spring_surge_frequency(hold, x[0], x[1], x[2], x[3], x[4]).unwrap();
            let p = helical_spring_surge_frequency_propagate(
                hold,
                &[x[0], x[1], x[2], x[3], x[4]],
                &[0.0; 5],
                None,
            )
            .unwrap();
            check_row(name, &x, v, &g, f, &p.gradient);
        }
    }
    let f = helical_spring_surge_frequency(EndHold::BothHeld, 80e9, 0.002, 0.016, 10.0, 7850.0)
        .unwrap();
    close(f, 280.676_032_733, 1e-11);
}

#[test]
fn spring_ends() {
    let cases = [
        (EndType::Plain, 10.0, 10.0, 0.022),
        (EndType::PlainGround, 9.0, 10.0, 0.020),
        (EndType::Squared, 8.0, 10.0, 0.022),
        (EndType::SquaredGround, 8.0, 10.0, 0.020),
    ];
    for (end, active, nt, solid) in cases {
        close(helical_spring_active_coils(end, nt).unwrap(), active, 1e-15);
        close(
            helical_spring_solid_length(end, 0.002, nt).unwrap(),
            solid,
            1e-14,
        );
        let p = helical_spring_solid_length_propagate(end, &[0.002, nt], &[0.0; 2], None).unwrap();
        close(p.gradient[0], solid / 0.002, 1e-12);
        let a = helical_spring_active_coils_propagate(end, &[nt], &[0.0], None).unwrap();
        assert_eq!(a.gradient[0], 1.0);
    }
    assert!(helical_spring_active_coils(EndType::Squared, 2.0).is_err());
    assert!(helical_spring_solid_length(EndType::Plain, 0.0, 5.0).is_err());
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

/// Standard deviation of `f` over 20000 draws with relative scatter `rel` of each input.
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
fn monte_carlo_contact() {
    let x = [1000.0, 200e9, 0.3, 0.02, 200e9, 0.3, 0.02];
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let u = hertz_sphere_contact_u(
        m(x[0]),
        m(x[1]),
        m(x[2]),
        Some(m(x[3])),
        m(x[4]),
        m(x[5]),
        Some(m(x[6])),
    )
    .unwrap();
    let sd = mc(&x, 0.01, 11, |y| {
        hertz_sphere_contact(y[0], y[1], y[2], Some(y[3]), y[4], y[5], Some(y[6]))
            .unwrap()
            .p_max
    });
    assert!(
        (u.p_max.std_dev - sd).abs() < 0.03 * sd,
        "{} vs {sd}",
        u.p_max.std_dev
    );
}

#[test]
fn monte_carlo_bolt() {
    let x = [1.2e9, 3.5e9, 20000.0, 12000.0, 0.8e-4, 600e6];
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let u = bolted_joint_u(m(x[0]), m(x[1]), m(x[2]), m(x[3]), m(x[4]), m(x[5]), 2).unwrap();
    let sd = mc(&x, 0.01, 12, |y| {
        bolted_joint(y[0], y[1], y[2], y[3], y[4], y[5], 2)
            .unwrap()
            .bolt_stress
    });
    assert!(
        (u.bolt_stress.std_dev - sd).abs() < 0.03 * sd,
        "{} vs {sd}",
        u.bolt_stress.std_dev
    );
}

#[test]
fn monte_carlo_spring() {
    let x = [80e9, 0.002, 0.016, 10.0, 7850.0];
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let u = helical_spring_surge_frequency_u(
        EndHold::BothHeld,
        m(x[0]),
        m(x[1]),
        m(x[2]),
        m(x[3]),
        m(x[4]),
    )
    .unwrap();
    let sd = mc(&x, 0.01, 13, |y| {
        helical_spring_surge_frequency(EndHold::BothHeld, y[0], y[1], y[2], y[3], y[4]).unwrap()
    });
    assert!((u.std_dev - sd).abs() < 0.03 * sd, "{} vs {sd}", u.std_dev);
}
