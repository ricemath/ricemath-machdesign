//! Tests of the module `joint` against the fixtures of `tools/oracle/mach_joint.py`.

#![expect(clippy::unreadable_literal, reason = "digits are copied from the source")]
#![expect(clippy::cast_precision_loss, reason = "index to f64 conversion is exact for the sizes used")]
#![expect(clippy::too_many_lines, reason = "long table-like function")]
#![expect(clippy::similar_names, reason = "formula symbols differ by one letter")]

use ricemath_machdesign::joint::*;
use ricemath_machdesign::{Error, Measured, UncertainError};

const DATA: &str = include_str!("data/mach_joint.tsv");

/// Rows `prefix0`, `prefix1`, ... : (inputs, value, gradient).
fn rows(prefix: &str) -> Vec<(Vec<f64>, f64, Vec<f64>)> {
    let list = |s: &str| {
        s.split(',')
            .map(|x| x.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    let mut out = Vec::new();
    for k in 0.. {
        let id = format!("{prefix}{k}");
        let Some(l) = DATA.lines().find(|l| l.split('\t').next() == Some(&id)) else {
            break;
        };
        let c: Vec<&str> = l.split('\t').collect();
        out.push((list(c[1]), c[2].parse().unwrap(), list(c[3])));
    }
    assert!(!out.is_empty(), "no rows for {prefix}");
    out
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1e-300), "{a} vs {b}");
}

fn check(name: &str, x: &[f64], value: f64, grad: &[f64], got: f64, g: &[f64]) {
    close(got, value, 1e-12);
    let scale = grad.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for i in 0..x.len() {
        if grad[i].abs() < 1e-12 * scale {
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

fn a<const N: usize>(x: &[f64]) -> [f64; N] {
    x.try_into().unwrap()
}

fn zero<const N: usize>() -> [f64; N] {
    [0.0; N]
}

#[test]
fn neutral_radius_and_eccentricity() {
    for (x, v, g) in rows("rect_rn") {
        let p = neutral_radius_rectangle_propagate(&a(&x), &zero(), None).unwrap();
        check(
            "rect_rn",
            &x,
            v,
            &g,
            neutral_radius_rectangle(x[0], x[1]).unwrap(),
            &p.gradient,
        );
    }
    for (x, v, g) in rows("circle_rn") {
        let p = neutral_radius_circle_propagate(&a(&x), &zero(), None).unwrap();
        check(
            "circle_rn",
            &x,
            v,
            &g,
            neutral_radius_circle(x[0], x[1]).unwrap(),
            &p.gradient,
        );
    }
    for (x, v, g) in rows("trap_rn") {
        let p = neutral_radius_trapezoid_propagate(&a(&x), &zero(), None).unwrap();
        let got = neutral_radius_trapezoid(x[0], x[1], x[2], x[3]).unwrap();
        check("trap_rn", &x, v, &g, got, &p.gradient);
    }
    for (x, v, g) in rows("t_rn") {
        let p = neutral_radius_t_section_propagate(&a(&x), &zero(), None).unwrap();
        let got = neutral_radius_t_section(x[0], x[1], x[2], x[3], x[4]).unwrap();
        check("t_rn", &x, v, &g, got, &p.gradient);
    }
    // The eccentricity: a small difference, also for a large radius (the series branch and the closed branch).
    for (x, v, g) in rows("rect_e") {
        let p = curved_beam_eccentricity_rectangle_propagate(&a(&x), &zero(), None).unwrap();
        check(
            "rect_e",
            &x,
            v,
            &g,
            curved_beam_eccentricity_rectangle(x[0], x[1]).unwrap(),
            &p.gradient,
        );
    }
    for (x, v, g) in rows("circle_e") {
        let p = curved_beam_eccentricity_circle_propagate(&a(&x), &zero(), None).unwrap();
        check(
            "circle_e",
            &x,
            v,
            &g,
            curved_beam_eccentricity_circle(x[0], x[1]).unwrap(),
            &p.gradient,
        );
    }
    // The task value.
    close(
        neutral_radius_rectangle(0.05, 0.02).unwrap(),
        0.0594402682398,
        1e-11,
    );
    // A trapezoid with equal widths is a rectangle.
    close(
        neutral_radius_trapezoid(0.05, 0.02, 0.01, 0.01).unwrap(),
        neutral_radius_rectangle(0.05, 0.02).unwrap(),
        1e-13,
    );
    // The u form has the value of the plain form.
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let u = neutral_radius_rectangle_u(m(0.05), m(0.02)).unwrap();
    assert_eq!(u.value, neutral_radius_rectangle(0.05, 0.02).unwrap());
    assert!(u.std_dev > 0.0);
}

#[test]
fn curved_beam_stress_values_and_limit() {
    for (k, (x, v, g)) in rows("curved_inner").into_iter().enumerate() {
        assert_eq!(k, 0);
        let p = curved_beam_stress_propagate(&a(&x), &zero(), None).unwrap();
        let plain = curved_beam_stress(x[0], x[1], x[2], x[3], x[4], x[5], x[6]).unwrap();
        check("curved_inner", &x, v, &g, plain.inner, &p.inner.gradient);
    }
    for (x, v, g) in rows("curved_outer") {
        let p = curved_beam_stress_propagate(&a(&x), &zero(), None).unwrap();
        let plain = curved_beam_stress(x[0], x[1], x[2], x[3], x[4], x[5], x[6]).unwrap();
        check("curved_outer", &x, v, &g, plain.outer, &p.outer.gradient);
    }
    // Large radius: the stress goes to M c / I = 6 M / (b h^2) at both fibres.
    let (b, h, ri, mom) = (0.02, 0.02, 1000.0, 100.0);
    let e = curved_beam_eccentricity_rectangle(ri, h).unwrap();
    let s = curved_beam_stress(mom, 0.0, b * h, ri + h / 2.0, e, ri, ri + h).unwrap();
    let flex = 6.0 * mom / (b * h * h);
    close(s.inner, flex, 2e-3);
    close(s.outer, -flex, 2e-3);
    // An axial force adds F/A.
    let t = curved_beam_stress(mom, 40.0, b * h, ri + h / 2.0, e, ri, ri + h).unwrap();
    close(t.inner - s.inner, 40.0 / (b * h), 1e-9);
    // Errors.
    assert!(curved_beam_stress(1.0, 0.0, 1e-4, 0.06, 0.07, 0.05, 0.07).is_err());
    assert!(curved_beam_stress(1.0, 0.0, 1e-4, 0.06, 0.001, 0.07, 0.05).is_err());
    assert!(curved_beam_stress(1.0, 0.0, 0.0, 0.06, 0.001, 0.05, 0.07).is_err());
    assert!(matches!(
        curved_beam_stress(f64::NAN, 0.0, 1e-4, 0.06, 0.001, 0.05, 0.07),
        Err(Error::NotFinite { .. })
    ));
}

#[test]
fn interference_fit_values() {
    for (x, v, g) in rows("fit_p") {
        let p = interference_fit_pressure_propagate(&a(&x), &zero(), None).unwrap();
        let got =
            interference_fit_pressure(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]).unwrap();
        check("fit_p", &x, v, &g, got, &p.output_gradient());
    }
    for i in 0..5 {
        for (x, v, g) in rows(&format!("fit_s{i}")) {
            let p = interference_fit_stresses_propagate(&a(&x), &zero(), None).unwrap();
            let r =
                interference_fit_stresses(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]).unwrap();
            let (got, grad) = match i {
                0 => (r.pressure, p.pressure.gradient),
                1 => (r.hub_contact_hoop, p.hub_contact_hoop.gradient),
                2 => (r.hub_outer_hoop, p.hub_outer_hoop.gradient),
                3 => (r.shaft_contact_hoop, p.shaft_contact_hoop.gradient),
                _ => (r.shaft_bore_hoop, p.shaft_bore_hoop.gradient),
            };
            check("fit_s", &x, v, &g, got, &grad);
        }
    }
    close(
        interference_fit_pressure(20e-6, 0.025, 0.0, 0.05, 200e9, 0.3, 200e9, 0.3).unwrap(),
        60.0e6,
        1e-12,
    );
    for i in 0..2 {
        for (x, v, g) in rows(&format!("cap{i}")) {
            let p = interference_fit_capacity_propagate(&a(&x), &zero(), None).unwrap();
            let r = interference_fit_capacity(x[0], x[1], x[2], x[3]).unwrap();
            let (got, grad) = if i == 0 {
                (r.axial_force, p.axial_force.gradient)
            } else {
                (r.torque, p.torque.gradient)
            };
            check("cap", &x, v, &g, got, &grad);
        }
    }
    // Errors: the contact radius must be inside the hub and outside the bore.
    let bad = |r, ri, ro| interference_fit_pressure(20e-6, r, ri, ro, 200e9, 0.3, 200e9, 0.3);
    assert!(bad(0.05, 0.0, 0.05).is_err());
    assert!(bad(0.025, 0.025, 0.05).is_err());
    assert!(bad(0.025, -0.001, 0.05).is_err());
    assert!(interference_fit_pressure(20e-6, 0.025, 0.0, 0.05, 200e9, 0.7, 200e9, 0.3).is_err());
    assert!(interference_fit_capacity(60e6, -0.1, 0.025, 0.04).is_err());
}

trait OutGrad {
    fn output_gradient(&self) -> Vec<f64>;
}
impl<const N: usize> OutGrad for ricemath_machdesign::Propagated<f64, N> {
    fn output_gradient(&self) -> Vec<f64> {
        self.gradient.to_vec()
    }
}

#[test]
fn power_screws() {
    for (x, v, g) in rows("screw_raise") {
        let p = power_screw_raise_torque_propagate(&a(&x), &zero(), None).unwrap();
        let got = power_screw_raise_torque(x[0], x[1], x[2], x[3], x[4], x[5], x[6]).unwrap();
        check("raise", &x, v, &g, got, &p.gradient);
    }
    for (x, v, g) in rows("screw_lower") {
        let p = power_screw_lower_torque_propagate(&a(&x), &zero(), None).unwrap();
        let got = power_screw_lower_torque(x[0], x[1], x[2], x[3], x[4], x[5], x[6]).unwrap();
        check("lower", &x, v, &g, got, &p.gradient);
    }
    for (x, v, g) in rows("screw_eff") {
        let p = power_screw_efficiency_propagate(&a(&x), &zero(), None).unwrap();
        check(
            "eff",
            &x,
            v,
            &g,
            power_screw_efficiency(x[0], x[1], x[2]).unwrap(),
            &p.gradient,
        );
    }
    let al = 14.5_f64.to_radians();
    close(
        power_screw_raise_torque(5000.0, 0.023, 0.004, 0.12, al, 0.0, 0.0).unwrap(),
        10.3813430722,
        1e-11,
    );
    assert!(power_screw_self_locking(0.023, 0.004, 0.12, al).unwrap());
    assert!(!power_screw_self_locking(0.03, 0.006, 0.05, 0.0).unwrap());
    // Square thread with little friction overhauls: the lowering torque is negative.
    assert!(power_screw_lower_torque(3000.0, 0.03, 0.006, 0.05, 0.0, 0.0, 0.0).unwrap() < 0.0);
    // A screw that cannot turn: pi d - mu l s <= 0.
    assert!(matches!(
        power_screw_raise_torque(1000.0, 0.01, 0.5, 20.0, 0.0, 0.0, 0.0),
        Err(Error::OutOfRange { argument: "mu" })
    ));
    assert!(power_screw_raise_torque(1000.0, 0.01, 0.002, 0.1, 1.6, 0.0, 0.0).is_err());
    assert!(power_screw_raise_torque(0.0, 0.01, 0.002, 0.1, 0.0, 0.0, 0.0).is_err());
    assert!(power_screw_efficiency(1.0, 0.1, 0.0).is_err());
}

#[test]
fn clutches() {
    for (x, v, g) in rows("clutch_wear") {
        let p = clutch_torque_uniform_wear_propagate(&a(&x), &zero(), None).unwrap();
        check(
            "wear",
            &x,
            v,
            &g,
            clutch_torque_uniform_wear(x[0], x[1], x[2], x[3], x[4]).unwrap(),
            &p.gradient,
        );
    }
    for (x, v, g) in rows("clutch_pressure") {
        let p = clutch_torque_uniform_pressure_propagate(&a(&x), &zero(), None).unwrap();
        check(
            "pressure",
            &x,
            v,
            &g,
            clutch_torque_uniform_pressure(x[0], x[1], x[2], x[3], x[4]).unwrap(),
            &p.gradient,
        );
    }
    // r_i = r_o works.
    let (x, v, _) = rows("clutch_pressure_equal").remove(0);
    close(
        clutch_torque_uniform_pressure(x[0], x[1], x[2], x[3], x[4]).unwrap(),
        v,
        1e-13,
    );
    close(
        clutch_torque_uniform_wear(2.0, 0.3, 1000.0, 0.05, 0.1).unwrap(),
        45.0,
        1e-13,
    );
    close(
        clutch_torque_uniform_pressure(2.0, 0.3, 1000.0, 0.05, 0.1).unwrap(),
        46.6666666667,
        1e-11,
    );
    assert!(clutch_torque_uniform_wear(2.0, 0.3, 1000.0, 0.1, 0.05).is_err());
    assert!(clutch_torque_uniform_pressure(0.0, 0.3, 1000.0, 0.05, 0.1).is_err());
    assert!(clutch_torque_uniform_pressure(2.0, 0.3, 1000.0, 0.0, 0.0).is_err());
}

fn weld_row(row: &[f64]) -> (Vec<Weld>, [f64; 3], [f64; 2], f64) {
    let welds = row[6..]
        .chunks(5)
        .map(|c| Weld {
            x1: c[0],
            y1: c[1],
            x2: c[2],
            y2: c[3],
            leg: c[4],
        })
        .collect();
    (welds, [row[0], row[1], row[2]], [row[3], row[4]], row[5])
}

#[test]
fn weld_groups() {
    for (x, v, _) in rows("weld") {
        let (w, f, m, t) = weld_row(&x);
        let s = fillet_weld_group_stress(&w, f, m, t).unwrap();
        close(s.max_stress, v, 1e-11);
    }
    // A square group of four equal welds under torsion: the four corners carry the same stress.
    let (x, _, _) = rows("weld").remove(0);
    let (w, f, m, t) = weld_row(&x);
    let s = fillet_weld_group_stress(&w, f, m, t).unwrap();
    close(s.centroid.0, 0.05, 1e-12);
    close(s.centroid.1, 0.05, 1e-12);
    let expected = t * libm_sqrt(2.0) * 0.05 / (s.i_xx + s.i_yy);
    close(s.max_stress, expected, 1e-12);
    for corner in [(0.0, 0.0), (0.1, 0.0), (0.1, 0.1), (0.0, 0.1)] {
        // Moving the load point of a corner check: the torsion stress at each corner has the same length.
        let (dx, dy) = (corner.0 - s.centroid.0, corner.1 - s.centroid.1);
        close(
            t * (dx * dx + dy * dy).sqrt() / (s.i_xx + s.i_yy),
            expected,
            1e-12,
        );
    }
    // One straight weld under a shear force: F / (h L / sqrt 2).
    let one = [Weld {
        x1: 0.0,
        y1: 0.0,
        x2: 0.1,
        y2: 0.0,
        leg: 0.006,
    }];
    let s = fillet_weld_group_stress(&one, [0.0, 1000.0, 0.0], [0.0, 0.0], 0.0).unwrap();
    close(s.max_stress, 1000.0 * libm_sqrt(2.0) / (0.006 * 0.1), 1e-12);
    // Errors.
    assert!(fillet_weld_group_stress(&[], [0.0; 3], [0.0; 2], 0.0).is_err());
    let zero_len = [Weld {
        x1: 0.0,
        y1: 0.0,
        x2: 0.0,
        y2: 0.0,
        leg: 0.006,
    }];
    assert!(fillet_weld_group_stress(&zero_len, [1.0, 0.0, 0.0], [0.0; 2], 0.0).is_err());
    let no_leg = [Weld {
        x1: 0.0,
        y1: 0.0,
        x2: 0.1,
        y2: 0.0,
        leg: 0.0,
    }];
    assert!(fillet_weld_group_stress(&no_leg, [1.0, 0.0, 0.0], [0.0; 2], 0.0).is_err());
    assert!(fillet_weld_group_stress(&one, [0.0; 3], [5.0, 0.0], 0.0).is_err());
}

fn libm_sqrt(x: f64) -> f64 {
    x.sqrt()
}

#[test]
fn uncertainty_forms_report_errors() {
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    assert!(matches!(
        power_screw_efficiency_u(m(1.0), m(0.1), m(0.0)),
        Err(UncertainError::Plain(_))
    ));
    let bad = [-1.0, 0.0, 0.0];
    assert!(matches!(
        power_screw_efficiency_propagate(&[1.0, 0.1, 1.0], &bad, None),
        Err(UncertainError::BadStdDev { .. })
    ));
    let r = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        neutral_radius_rectangle_propagate(&[0.05, 0.02], &[0.0, 0.0], Some(&r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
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

/// Standard deviation of `f` over 20000 draws; inputs `i` and `j` have the correlation `rho`.
fn mc(x: &[f64], rel: f64, seed: u64, pair: (usize, usize, f64), f: impl Fn(&[f64]) -> f64) -> f64 {
    let mut rng = Rng(seed);
    let n = 20_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let mut z: Vec<f64> = x.iter().map(|_| rng.normal()).collect();
        z[pair.1] = pair.2 * z[pair.0] + (1.0 - pair.2 * pair.2).sqrt() * z[pair.1];
        let y: Vec<f64> = x.iter().zip(&z).map(|(v, z)| v * (1.0 + rel * z)).collect();
        let r = f(&y);
        s += r;
        s2 += r * r;
    }
    let m = s / f64::from(n);
    ((s2 / f64::from(n) - m * m) * f64::from(n) / f64::from(n - 1)).sqrt()
}

#[test]
fn monte_carlo_fit_independent() {
    let x = [20e-6, 0.025, 0.0, 0.05, 200e9, 0.3, 200e9, 0.3];
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let u = interference_fit_pressure_u(
        m(x[0]),
        m(x[1]),
        m(x[2]),
        m(x[3]),
        m(x[4]),
        m(x[5]),
        m(x[6]),
        m(x[7]),
    )
    .unwrap();
    let sd = mc(&x, 0.01, 21, (0, 1, 0.0), |y| {
        interference_fit_pressure(y[0], y[1], y[2], y[3], y[4], y[5], y[6], y[7]).unwrap()
    });
    assert!((u.std_dev - sd).abs() < 0.03 * sd, "{} vs {sd}", u.std_dev);
}

#[test]
fn monte_carlo_screw_independent() {
    let x = [5000.0, 0.023, 0.004, 0.12, 0.25, 0.1, 0.04];
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let u = power_screw_raise_torque_u(
        m(x[0]),
        m(x[1]),
        m(x[2]),
        m(x[3]),
        m(x[4]),
        m(x[5]),
        m(x[6]),
    )
    .unwrap();
    let sd = mc(&x, 0.01, 22, (0, 1, 0.0), |y| {
        power_screw_raise_torque(y[0], y[1], y[2], y[3], y[4], y[5], y[6]).unwrap()
    });
    assert!((u.std_dev - sd).abs() < 0.03 * sd, "{} vs {sd}", u.std_dev);
}

#[test]
fn monte_carlo_clutch_correlated() {
    let x = [2.0, 0.3, 1000.0, 0.05, 0.1];
    let s: [f64; 5] = [0.0, 0.003, 10.0, 0.0025, 0.005];
    let mut r = [[0.0; 5]; 5];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[3][4] = 0.8;
    r[4][3] = 0.8;
    let p = clutch_torque_uniform_pressure_propagate(&x, &s, Some(&r)).unwrap();
    // Draw with the stated standard deviations and correlation.
    let mut rng = Rng(25);
    let n = 20_000;
    let (mut s1, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let z: Vec<f64> = (0..5).map(|_| rng.normal()).collect();
        let ri = x[3] + s[3] * z[3];
        let ro = x[4] + s[4] * (0.8 * z[3] + 0.6 * z[4]);
        let v =
            clutch_torque_uniform_pressure(x[0], x[1] + s[1] * z[1], x[2] + s[2] * z[2], ri, ro)
                .unwrap();
        s1 += v;
        s2 += v * v;
    }
    let m = s1 / f64::from(n);
    let sd3 = ((s2 / f64::from(n) - m * m) * f64::from(n) / f64::from(n - 1)).sqrt();
    assert!(
        (p.output.std_dev - sd3).abs() < 0.03 * sd3,
        "{} vs {sd3}",
        p.output.std_dev
    );
}
