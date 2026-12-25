//! Tests of the batch calls: each element has the bits of the plain function.

use ricemath_machdesign::batch::*;
use ricemath_machdesign::{BatchError, Error, Settings, bolt, drive, fatigue, spring, stress};

const STRESS: &str = include_str!("data/stress.tsv");
const CBS: &str = include_str!("data/mach_cbs.tsv");
const DRIVE: &str = include_str!("data/mach_drive.tsv");
const FATIGUE: &str = include_str!("data/fatigue.tsv");

fn rows(data: &str, name: &str) -> Vec<Vec<f64>> {
    let r: Vec<Vec<f64>> = data
        .lines()
        .filter(|l| {
            l.split('\t')
                .next()
                .unwrap()
                .trim_end_matches(|c: char| c.is_ascii_digit())
                == name
        })
        .map(|l| {
            l.split('\t')
                .nth(1)
                .unwrap()
                .split(',')
                .map(|x| x.parse().unwrap())
                .collect()
        })
        .collect();
    assert!(!r.is_empty(), "no fixture rows for {name}");
    r
}

type Plain = fn(&[f64]) -> Result<f64, Error>;
type Batch = fn(&[&[f64]], &mut [f64]) -> Result<Option<(usize, Error)>, BatchError>;

struct Case {
    name: &'static str,
    data: &'static str,
    fixture: &'static str,
    plain: Plain,
    batch: Batch,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            name: "octahedral_shear_stress",
            data: STRESS,
            fixture: "octahedral_shear_stress",
            plain: |x| stress::octahedral_shear_stress(x[0], x[1], x[2]),
            batch: |c, o| octahedral_shear_stress_batch(c[0], c[1], c[2], o),
        },
        Case {
            name: "tresca_stress",
            data: STRESS,
            fixture: "tresca_stress",
            plain: |x| stress::tresca_stress(x[0], x[1], x[2]),
            batch: |c, o| tresca_stress_batch(c[0], c[1], c[2], o),
        },
        Case {
            name: "helical_spring_stress",
            data: CBS,
            fixture: "spring_stress",
            plain: |x| spring::helical_spring_stress(x[0], x[1], x[2]),
            batch: |c, o| helical_spring_stress_batch(c[0], c[1], c[2], o),
        },
        Case {
            name: "helical_spring_rate",
            data: CBS,
            fixture: "spring_rate",
            plain: |x| spring::helical_spring_rate(x[0], x[1], x[2], x[3]),
            batch: |c, o| helical_spring_rate_batch(c[0], c[1], c[2], c[3], o),
        },
        Case {
            name: "bolt_torque",
            data: CBS,
            fixture: "bolt_torque",
            plain: |x| bolt::bolt_torque(x[0], x[1], x[2]),
            batch: |c, o| bolt_torque_batch(c[0], c[1], c[2], o),
        },
        Case {
            name: "gear_tooth_bending_stress",
            data: DRIVE,
            fixture: "gear_bending",
            plain: |x| drive::gear_tooth_bending_stress(x[0], x[1], x[2], x[3], x[4]),
            batch: |c, o| gear_tooth_bending_stress_batch(c[0], c[1], c[2], c[3], c[4], o),
        },
        Case {
            name: "endurance_limit_estimate",
            data: FATIGUE,
            fixture: "endurance_limit_estimate",
            plain: |x| fatigue::endurance_limit_estimate_with(&Settings::DEFAULT, x[0]),
            batch: |c, o| endurance_limit_estimate_batch(&Settings::DEFAULT, c[0], o),
        },
    ]
}

/// Columns of length `n`: the fixture rows repeat.
fn columns(fix: &[Vec<f64>], n: usize) -> Vec<Vec<f64>> {
    (0..fix[0].len())
        .map(|k| (0..n).map(|i| fix[i % fix.len()][k]).collect())
        .collect()
}

fn run(c: &Case, cols: &[Vec<f64>], n: usize) -> (Vec<f64>, Option<(usize, Error)>) {
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = vec![1.0; n];
    let r = (c.batch)(&refs, &mut out).unwrap();
    (out, r)
}

#[test]
fn each_element_has_the_bits_of_the_plain_function() {
    for c in cases() {
        let fix = rows(c.data, c.fixture);
        for n in [0usize, 1, 63, 64, 65, 200] {
            let cols = columns(&fix, n);
            let (out, r) = run(&c, &cols, n);
            assert_eq!(r, None, "{} n={n}", c.name);
            for i in 0..n {
                let x: Vec<f64> = cols.iter().map(|col| col[i]).collect();
                let want = (c.plain)(&x).unwrap();
                assert_eq!(out[i].to_bits(), want.to_bits(), "{} n={n} i={i}", c.name);
            }
        }
    }
}

#[test]
fn a_bad_element_gets_nan_and_the_others_stay() {
    for case in cases() {
        let fix = rows(case.data, case.fixture);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0e300] {
            let count = 130;
            let mut cols = columns(&fix, count);
            let last = cols.len() - 1;
            cols[last][70] = bad;
            let args: Vec<f64> = cols.iter().map(|col| col[70]).collect();
            let want = (case.plain)(&args);
            let (out, r) = run(&case, &cols, count);
            for i in (0..count).filter(|&i| i != 70) {
                let args: Vec<f64> = cols.iter().map(|col| col[i]).collect();
                assert_eq!(
                    out[i].to_bits(),
                    (case.plain)(&args).unwrap().to_bits(),
                    "{} i={i}",
                    case.name
                );
            }
            match want {
                Ok(v) => {
                    assert_eq!(r, None);
                    assert_eq!(out[70].to_bits(), v.to_bits());
                }
                Err(e) => {
                    assert_eq!(r, Some((70, e)), "{}", case.name);
                    assert!(out[70].is_nan());
                }
            }
        }
        // NaN must always be an error and always be reported.
        let mut cols = columns(&fix, 10);
        cols[0][3] = f64::NAN;
        cols[0][5] = f64::NAN;
        let (out, r) = run(&case, &cols, 10);
        assert_eq!(r.map(|e| e.0), Some(3), "{}", case.name);
        assert!(out[3].is_nan() && out[5].is_nan());
    }
}

#[test]
fn a_wrong_length_is_a_typed_error() {
    for c in cases() {
        let fix = rows(c.data, c.fixture);
        let mut cols = columns(&fix, 5);
        let last = cols.len() - 1;
        cols[last].pop();
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = [7.0; 5];
        let e = (c.batch)(&refs, &mut out).unwrap_err();
        assert!(
            matches!(
                e,
                BatchError::LengthMismatch {
                    expected: 5,
                    found: 4,
                    ..
                }
            ),
            "{}",
            c.name
        );
        assert_eq!(out, [7.0; 5], "nothing is written");
        assert_ne!(e.to_string(), "");
    }
}

#[test]
fn a_short_result_slice_is_a_length_error() {
    let mut out = [0.0; 1];
    let e = tresca_stress_batch(&[1.0, 2.0], &[1.0, 2.0], &[1.0, 2.0], &mut out).unwrap_err();
    assert!(matches!(
        e,
        BatchError::LengthMismatch {
            argument: "s1",
            expected: 1,
            found: 2
        }
    ));
}

#[test]
fn a_bad_setting_gives_an_error_for_each_element() {
    let mut s = Settings::DEFAULT;
    s.endurance_limit.ratio = ricemath_machdesign::Measured::new(-1.0, 0.0).unwrap();
    let mut out = [0.0; 3];
    let r = endurance_limit_estimate_batch(&s, &[600e6; 3], &mut out).unwrap();
    assert_eq!(r.map(|e| e.0), Some(0));
    assert!(out.iter().all(|v| v.is_nan()));
}

#[test]
fn the_kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}
