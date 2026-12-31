//! Tests of the module `fatigue` against the fixtures of tools/oracle/fatigue.py.

use ricemath_machdesign::fatigue::*;
use ricemath_machdesign::settings::SizeFactor;
use ricemath_machdesign::stress::SafetyFactor;
use ricemath_machdesign::{Error, Measured, Settings, UncertainError, WarningKind};

const DATA: &str = include_str!("data/fatigue.tsv");
const M: f64 = 1e6;

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|x| x.parse().unwrap()).collect()
}

fn rows(prefix: &str) -> Vec<(Vec<f64>, f64, Vec<f64>)> {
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
            (list(c[1]), c[2].parse().unwrap(), list(c[3]))
        })
        .collect()
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1e-300), "{a} vs {b}");
}

fn fin(f: SafetyFactor) -> f64 {
    match f {
        SafetyFactor::Finite(x) => x,
        _ => panic!("no load"),
    }
}

/// Check the value of the plain call and the value and gradient of the propagate form against the fixture.
fn check<const N: usize>(
    name: &str,
    plain: impl Fn(&[f64; N]) -> f64,
    prop: impl Fn(&[f64; N]) -> (f64, [f64; N]),
) {
    let data = rows(name);
    assert!(!data.is_empty(), "{name}");
    for (x, value, grad) in data {
        let x: [f64; N] = x.try_into().unwrap();
        close(plain(&x), value, 1e-12);
        let (v, g) = prop(&x);
        assert_eq!(v.to_bits(), plain(&x).to_bits(), "{name}: bits");
        // Tolerance 1e-9 of the largest entry (an exact 0 can come out as a rounding residue). An input
        // that is 0 is a kink of the oracle's central difference; its entry is not compared.
        let scale = grad.iter().fold(0.0_f64, |m, g| m.max(g.abs()));
        for i in 0..N {
            if grad[i].abs() < 1e-14 * value.abs() {
                // The exact entry is 0 (for example the strength at 10^6 cycles is `se`): rounding residue only.
                assert!(g[i].abs() <= 1e-12 * value.abs(), "{name}[{i}]: {}", g[i]);
            } else if x[i] != 0.0 {
                assert!(
                    (g[i] - grad[i]).abs() <= 1e-9 * scale,
                    "{name}[{i}]: {} vs {}",
                    g[i],
                    grad[i]
                );
            }
        }
    }
}

#[test]
fn endurance_limit_estimate_matches_oracle() {
    check::<1>(
        "endurance_limit_estimate",
        |x| endurance_limit_estimate(x[0]).unwrap(),
        |x| {
            let p =
                endurance_limit_estimate_propagate(&Settings::DEFAULT, x, &[1e6], None).unwrap();
            (p.output.value, p.gradient)
        },
    );
}

#[test]
fn size_factor_matches_oracle() {
    let set = SizeFactor::NASA_RP1123;
    check::<1>(
        "size_factor",
        |x| size_factor(&set, x[0]).unwrap(),
        |x| {
            let p = size_factor_propagate(&set, x, &[1e-4], None).unwrap();
            (p.output.value, p.gradient)
        },
    );
}

#[test]
fn surface_factor_matches_oracle() {
    check::<3>(
        "surface_factor",
        |x| surface_factor(x[0], x[1], x[2]).unwrap(),
        |x| {
            let p = surface_factor_propagate(x, &[1e6, 0.01, 0.001], None).unwrap();
            (p.output.value, p.gradient)
        },
    );
}

#[test]
fn marin_matches_oracle_and_lists_the_factors() {
    for (x, value, grad) in rows("marin_endurance_limit") {
        let f = MarinFactors {
            surface: Some(x[1]),
            size: Some(x[2]),
            load: Some(x[3]),
            temperature: Some(x[4]),
            reliability: Some(x[5]),
            miscellaneous: Some(x[6]),
        };
        let r = marin_endurance_limit(x[0], &f).unwrap();
        close(r.value, value, 1e-12);
        assert_eq!(r.used, [true; 6]);
        let v: [f64; 7] = x.try_into().unwrap();
        let p = marin_endurance_limit_propagate(
            &v,
            &[1e6, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01],
            None,
            &[true; 6],
        )
        .unwrap();
        for i in 0..7 {
            close(p.gradient[i], grad[i], 1e-9);
        }
    }
    let f = MarinFactors {
        surface: Some(0.8),
        size: Some(0.9),
        ..MarinFactors::default()
    };
    let r = marin_endurance_limit(300.0 * M, &f).unwrap();
    close(r.value, 216.0 * M, 1e-12);
    assert_eq!(r.used, [true, true, false, false, false, false]);
    assert_eq!(MARIN_NAMES[1], "size");
    let bad = MarinFactors {
        load: Some(1.6),
        ..MarinFactors::default()
    };
    assert_eq!(
        marin_endurance_limit(1.0, &bad),
        Err(Error::OutOfRange { argument: "load" })
    );
    let bad = MarinFactors {
        load: Some(0.0),
        ..MarinFactors::default()
    };
    assert!(marin_endurance_limit(1.0, &bad).is_err());
}

#[test]
fn basquin_matches_oracle() {
    check::<4>(
        "basquin_strength",
        |x| basquin_strength(x[0], x[1], x[2], x[3]).unwrap(),
        |x| {
            let p = basquin_strength_propagate(x, &[1.0, 1e6, 1e6, 0.01], None).unwrap();
            (p.output.value, p.gradient)
        },
    );
    check::<4>(
        "basquin_cycles",
        |x| match basquin_cycles(x[0], x[1], x[2], x[3]).unwrap() {
            Life::Cycles(n) => n,
            _ => panic!("no failure"),
        },
        |x| {
            let p = basquin_cycles_propagate(x, &[1e6, 1e6, 1e6, 0.01], None).unwrap();
            (p.output.value, p.gradient)
        },
    );
}

#[test]
fn planner_numbers_of_the_basquin_line() {
    close(
        basquin_strength(1e3, 600.0 * M, 200.0 * M, 0.9).unwrap(),
        540.0 * M,
        1e-12,
    );
    close(
        basquin_strength(1e6, 600.0 * M, 200.0 * M, 0.9).unwrap(),
        200.0 * M,
        1e-12,
    );
    // a = (f Sut)^2 / Se = 1458 MPa and b = -0.143787921386 give the strength at 10^4 cycles.
    let s = basquin_strength(1e4, 600.0 * M, 200.0 * M, 0.9).unwrap();
    close(s, 1458.0 * M * 1e4_f64.powf(-0.143_787_921_386), 1e-9);
}

#[test]
fn basquin_limits_and_outcomes() {
    assert_eq!(
        basquin_cycles(150.0 * M, 600.0 * M, 200.0 * M, 0.9),
        Ok(Life::NoFailureExpected)
    );
    assert_eq!(
        basquin_cycles(600.0 * M, 600.0 * M, 200.0 * M, 0.9),
        Err(Error::OutOfRange { argument: "sa" })
    );
    assert_eq!(
        basquin_strength(999.0, 600.0 * M, 200.0 * M, 0.9),
        Err(Error::OutOfRange { argument: "cycles" })
    );
    assert_eq!(
        basquin_strength(1e7, 600.0 * M, 200.0 * M, 0.9),
        Err(Error::OutOfRange { argument: "cycles" })
    );
    assert_eq!(
        basquin_strength(1e4, 600.0 * M, 200.0 * M, 0.4),
        Err(Error::OutOfRange { argument: "f" })
    );
    assert_eq!(
        basquin_strength(1e4, 600.0 * M, 200.0 * M, f64::NAN),
        Err(Error::NotFinite { argument: "f" })
    );
    let u = basquin_cycles_u(
        Measured::exact(150.0 * M),
        Measured::exact(600.0 * M),
        Measured::exact(200.0 * M),
        Measured::exact(0.9),
    );
    assert!(matches!(u, Err(UncertainError::Unavailable(_))));
    let w = basquin_strength_u(
        Measured::new(1500.0, 300.0).unwrap(),
        Measured::exact(600.0 * M),
        Measured::exact(200.0 * M),
        Measured::exact(0.9),
    )
    .unwrap();
    assert_eq!(w.warning.unwrap().kind, WarningKind::NearLimit);
}

#[test]
fn safety_factors_match_oracle() {
    macro_rules! line {
        ($name:literal, $plain:ident, $prop:ident) => {
            check::<4>(
                $name,
                |x| fin($plain(x[0], x[1], x[2], x[3]).unwrap()),
                |x| {
                    let p = $prop(x, &[1e6, 1e6, 1e6, 1e6], None).unwrap();
                    (p.output.value, p.gradient)
                },
            );
        };
    }
    line!(
        "modified_goodman",
        modified_goodman,
        modified_goodman_propagate
    );
    line!("soderberg", soderberg, soderberg_propagate);
    line!("gerber", gerber, gerber_propagate);
    line!("elliptic", elliptic, elliptic_propagate);
    check::<3>(
        "langer_first_cycle",
        |x| fin(langer_first_cycle(x[0], x[1], x[2]).unwrap()),
        |x| {
            let p = langer_first_cycle_propagate(x, &[1e6, 1e6, 1e6], None).unwrap();
            (p.output.value, p.gradient)
        },
    );
}

#[test]
fn planner_numbers_of_the_safety_factors() {
    let (sa, sm, se, sut, sy) = (100.0 * M, 150.0 * M, 200.0 * M, 600.0 * M, 450.0 * M);
    close(
        fin(modified_goodman(sa, sm, se, sut).unwrap()),
        1.333_333_333_33,
        1e-10,
    );
    close(fin(soderberg(sa, sm, se, sy).unwrap()), 1.2, 1e-12);
    close(
        fin(gerber(sa, sm, se, sut).unwrap()),
        1.656_854_249_49,
        1e-10,
    );
    close(
        fin(elliptic(sa, sm, se, sy).unwrap()),
        1.664_100_588_68,
        1e-10,
    );
    close(fin(langer_first_cycle(sa, sm, sy).unwrap()), 1.8, 1e-12);
}

#[test]
fn compression_gets_no_credit_except_for_langer() {
    let (sa, se, sut, sy) = (100.0 * M, 200.0 * M, 600.0 * M, 450.0 * M);
    close(
        fin(modified_goodman(sa, -80.0 * M, se, sut).unwrap()),
        2.0,
        1e-12,
    );
    close(fin(soderberg(sa, -80.0 * M, se, sy).unwrap()), 2.0, 1e-12);
    close(fin(gerber(sa, -80.0 * M, se, sut).unwrap()), 2.0, 1e-12);
    close(fin(elliptic(sa, -80.0 * M, se, sy).unwrap()), 2.0, 1e-12);
    close(
        fin(langer_first_cycle(sa, -80.0 * M, sy).unwrap()),
        2.5,
        1e-12,
    );
}

#[test]
fn gerber_keeps_its_digits_for_a_small_mean_stress() {
    let n = fin(gerber(100.0 * M, 1e-9, 200.0 * M, 600.0 * M).unwrap());
    close(n, 2.0, 1e-15);
}

#[test]
fn no_load_and_errors_of_the_lines() {
    assert_eq!(
        modified_goodman(0.0, 0.0, 1.0, 1.0),
        Ok(SafetyFactor::NoLoad)
    );
    assert_eq!(gerber(0.0, -5.0, 1.0, 1.0), Ok(SafetyFactor::NoLoad));
    assert_eq!(langer_first_cycle(0.0, 0.0, 1.0), Ok(SafetyFactor::NoLoad));
    assert!(matches!(
        elliptic_u(
            Measured::exact(0.0),
            Measured::exact(0.0),
            Measured::exact(1.0),
            Measured::exact(1.0)
        ),
        Err(UncertainError::Unavailable(_))
    ));
    assert_eq!(
        soderberg(-1.0, 0.0, 1.0, 1.0),
        Err(Error::OutOfRange { argument: "sa" })
    );
    assert_eq!(
        soderberg(1.0, 0.0, 0.0, 1.0),
        Err(Error::OutOfRange { argument: "se" })
    );
    assert_eq!(
        gerber(1.0, f64::NAN, 1.0, 1.0),
        Err(Error::NotFinite { argument: "sm" })
    );
}

#[test]
fn the_seam_at_zero_mean_stress_gives_near_limit() {
    let u = modified_goodman_u(
        Measured::exact(100.0 * M),
        Measured::new(1.0 * M, 1.0 * M).unwrap(),
        Measured::exact(200.0 * M),
        Measured::exact(600.0 * M),
    )
    .unwrap();
    assert_eq!(u.warning.unwrap().input, "sm");
    let far = modified_goodman_u(
        Measured::exact(100.0 * M),
        Measured::new(100.0 * M, 1.0 * M).unwrap(),
        Measured::exact(200.0 * M),
        Measured::exact(600.0 * M),
    )
    .unwrap();
    assert!(far.warning.is_none());
}

#[test]
fn endurance_rule_has_a_seam_and_settings_variance() {
    assert_eq!(
        endurance_limit_estimate(1400.0 * M).unwrap().to_bits(),
        (700.0 * M).to_bits()
    );
    assert_eq!(
        endurance_limit_estimate(1e9).unwrap().to_bits(),
        (500.0 * M).to_bits()
    );
    assert_eq!(
        endurance_limit_estimate(0.0),
        Err(Error::OutOfRange { argument: "sut" })
    );
    let u = endurance_limit_estimate_u(
        &Settings::DEFAULT,
        Measured::new(1390.0 * M, 10.0 * M).unwrap(),
    )
    .unwrap();
    assert_eq!(u.warning.unwrap().input, "sut");
    // A setting with a standard deviation adds to the result: ratio 0.5 +/- 0.02 at 600 MPa gives 12 MPa.
    let mut s = Settings::DEFAULT;
    s.set("endurance_limit.ratio_sd", Measured::exact(0.02))
        .unwrap();
    let u = endurance_limit_estimate_u(&s, Measured::exact(600.0 * M)).unwrap();
    close(u.std_dev, 12.0 * M, 1e-12);
    assert_eq!(
        endurance_limit_estimate_with(&s, 600.0 * M)
            .unwrap()
            .to_bits(),
        (300.0 * M).to_bits()
    );
}

#[test]
fn size_factor_ranges_and_settings() {
    let set = SizeFactor::NASA_RP1123;
    assert_eq!(
        size_factor(&set, 0.0),
        Err(Error::OutOfRange {
            argument: "diameter"
        })
    );
    assert_eq!(
        size_factor(&set, 0.26),
        Err(Error::OutOfRange {
            argument: "diameter"
        })
    );
    // The two relations meet within 0.2 % at 50 mm.
    close(
        size_factor(&set, 0.05).unwrap(),
        size_factor(&set, 0.050_000_1).unwrap(),
        2e-3,
    );
    let u = size_factor_u(&set, Measured::new(0.0499, 0.001).unwrap()).unwrap();
    assert_eq!(u.warning.unwrap().input, "diameter");
    let mut s = Settings::DEFAULT;
    s.set("size_factor.exponent_sd", Measured::exact(0.01))
        .unwrap();
    let u = size_factor_u(&s.size_factor, Measured::exact(0.0076 * 2.0)).unwrap();
    // d(kb)/d(exponent) = kb ln 2
    let kb = size_factor(&s.size_factor, 0.0152).unwrap();
    close(u.std_dev, 0.01 * kb * 2f64.ln(), 1e-12);
}

#[test]
fn surface_factor_is_limited_to_one() {
    assert_eq!(surface_factor(100.0 * M, 1.58, -0.085).unwrap(), 1.0);
    assert_eq!(
        surface_factor(0.0, 1.0, 0.0),
        Err(Error::OutOfRange { argument: "sut" })
    );
    let u = surface_factor_u(
        Measured::exact(300.0 * M),
        Measured::exact(1.58),
        Measured::new(-0.085, 0.01).unwrap(),
    )
    .unwrap();
    assert!(u.std_dev > 0.0);
}

#[test]
fn miner_damage_sums_and_checks() {
    close(
        palmgren_miner_damage(&[1e4, 5e4], &[1e5, 1e6]).unwrap(),
        0.15,
        1e-12,
    );
    assert_eq!(palmgren_miner_damage(&[], &[]), Ok(0.0));
    assert!(palmgren_miner_damage(&[1.0], &[1.0, 2.0]).is_err());
    assert!(palmgren_miner_damage(&[1.0], &[0.0]).is_err());
    assert!(palmgren_miner_damage(&[-1.0], &[1.0]).is_err());
    let u = palmgren_miner_damage_u(
        &[Measured::new(1e4, 1e3).unwrap()],
        &[Measured::new(1e5, 1e4).unwrap()],
    )
    .unwrap();
    close(u.value, 0.1, 1e-12);
    // sqrt((1e3/1e5)^2 + (1e4 * 1e4 / 1e10)^2) = sqrt(1e-4 + 1e-4)
    close(u.std_dev, (2e-4_f64).sqrt(), 1e-12);
}

fn sampler() -> impl FnMut() -> f64 {
    let mut s: u64 = 0x2545_F491_4F6C_DD1D;
    move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        ((f64::from(u32::try_from(s >> 43).unwrap()) * 4_294_967_296.0
            + f64::from(u32::try_from((s >> 11) & 0xffff_ffff).unwrap()))
            + 0.5)
            / 9_007_199_254_740_992.0
    }
}

fn normal_pair(uni: &mut impl FnMut() -> f64) -> (f64, f64) {
    let (u1, u2) = (uni(), uni());
    let r = (-2.0 * u1.ln()).sqrt();
    (
        r * (2.0 * core::f64::consts::PI * u2).cos(),
        r * (2.0 * core::f64::consts::PI * u2).sin(),
    )
}

fn sample_sd(n: u32, mut draw: impl FnMut() -> f64) -> f64 {
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let v = draw();
        sum += v;
        sum2 += v * v;
    }
    let mean = sum / f64::from(n);
    (sum2 / f64::from(n) - mean * mean).sqrt()
}

#[test]
fn monte_carlo_gerber_with_correlation() {
    // Fixed seed; sa and sm correlated 0.5. The linear std_dev matches the sample within 2 %.
    let base = [100.0 * M, 150.0 * M, 200.0 * M, 600.0 * M];
    let sd = [5.0 * M, 8.0 * M, 6.0 * M, 15.0 * M];
    let rho = 0.5_f64;
    let mut r = [[0.0; 4]; 4];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[0][1] = rho;
    r[1][0] = rho;
    let p = gerber_propagate(&base, &sd, Some(&r)).unwrap();
    let mut uni = sampler();
    let sample = sample_sd(100_000, || {
        let (z0, z1) = normal_pair(&mut uni);
        let (z2, z3) = normal_pair(&mut uni);
        let x = [
            base[0] + sd[0] * z0,
            base[1] + sd[1] * (rho * z0 + (1.0 - rho * rho).sqrt() * z1),
            base[2] + sd[2] * z2,
            base[3] + sd[3] * z3,
        ];
        fin(gerber(x[0], x[1], x[2], x[3]).unwrap())
    });
    assert!(
        (sample - p.output.std_dev).abs() < 0.02 * p.output.std_dev,
        "{sample} vs {}",
        p.output.std_dev
    );
}

#[test]
fn monte_carlo_basquin_cycles_and_size_factor() {
    let base = [300.0 * M, 600.0 * M, 200.0 * M, 0.9];
    let sd = [3.0 * M, 6.0 * M, 2.0 * M, 0.009];
    let p = basquin_cycles_propagate(&base, &sd, None).unwrap();
    let mut uni = sampler();
    let sample = sample_sd(100_000, || {
        let (z0, z1) = normal_pair(&mut uni);
        let (z2, z3) = normal_pair(&mut uni);
        let z = [z0, z1, z2, z3];
        let mut x = base;
        for i in 0..4 {
            x[i] += sd[i] * z[i];
        }
        match basquin_cycles(x[0], x[1], x[2], x[3]).unwrap() {
            Life::Cycles(n) => n,
            _ => panic!("no failure"),
        }
    });
    assert!(
        (sample - p.output.std_dev).abs() < 0.03 * p.output.std_dev,
        "{sample} vs {}",
        p.output.std_dev
    );
    let set = SizeFactor::NASA_RP1123;
    let q = size_factor_propagate(&set, &[0.02], &[0.0004], None).unwrap();
    let mut uni = sampler();
    let sample = sample_sd(100_000, || {
        let (z, _) = normal_pair(&mut uni);
        size_factor(&set, 0.02 + 0.0004 * z).unwrap()
    });
    // The set has exact coefficients, so only the input counts.
    assert!(
        (sample - q.output.std_dev).abs() < 0.02 * q.output.std_dev,
        "{sample} vs {}",
        q.output.std_dev
    );
}
