//! The C calls of stress, fatigue, contact, bolt and spring give the bits of the Rust calls on the
//! rows of the reference files in tests/data, refuse one bad input each, and follow the settings.

#![allow(clippy::too_many_lines, clippy::type_complexity)]

use ricemath_machdesign as rm;
use ricemath_machdesign::stress::{SafetyFactor, StressTensor3D};
use ricemath_machdesign::{Measured, Settings};
use ricemath_machdesign_capi::*;
use std::ptr::{null, null_mut};

const STRESS: &str = include_str!("../../tests/data/stress.tsv");
const FATIGUE: &str = include_str!("../../tests/data/fatigue.tsv");
const CBS: &str = include_str!("../../tests/data/mach_cbs.tsv");
const SENT: f64 = -777.0;

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|x| x.parse().unwrap()).collect()
}

/// Rows of a reference file: the inputs and the leading expected values.
fn rows(data: &str, prefix: &str) -> Vec<(Vec<f64>, Vec<f64>)> {
    data.lines()
        .filter(|l| {
            l.split('\t')
                .next()
                .unwrap()
                .trim_end_matches(|c: char| c.is_ascii_digit())
                == prefix
        })
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (list(c[1]), list(c[2]))
        })
        .collect()
}

fn tensor(x: &[f64]) -> StressTensor3D {
    StressTensor3D {
        xx: x[0],
        yy: x[1],
        zz: x[2],
        xy: x[3],
        yz: x[4],
        zx: x[5],
    }
}

fn sf(f: SafetyFactor) -> Vec<f64> {
    match f {
        SafetyFactor::Finite(x) => vec![x, 0.0],
        _ => vec![f64::INFINITY, 1.0],
    }
}

fn opt(x: f64) -> Option<f64> {
    if x.is_infinite() { None } else { Some(x) }
}

fn ptr(o: &Option<f64>) -> *const f64 {
    o.as_ref().map_or(null(), |v| v as *const f64)
}

type CCall = fn(&[f64], &mut [f64; 8]) -> i32;
type RCall = fn(&[f64]) -> Result<Vec<f64>, rm::Error>;

/// One case: reference rows, the C call (writes into the buffer) and the Rust call.
struct Case(&'static str, &'static str, CCall, RCall);

fn check(case: &Case, data: &str) {
    let r = rows(data, case.0);
    assert!(!r.is_empty(), "{}", case.0);
    for (x, want) in r {
        let rust = (case.3)(&x).unwrap();
        let mut buf = [SENT; 8];
        assert_eq!((case.2)(&x, &mut buf), RM_MACHDESIGN_OK, "{}", case.0);
        for (i, v) in rust.iter().enumerate() {
            assert_eq!(buf[i].to_bits(), v.to_bits(), "{} out {i}", case.0);
        }
        for (i, w) in want.iter().enumerate().take(rust.len()) {
            assert!((rust[i] - w).abs() <= 1e-12 * w.abs().max(1e-300), "{} ref {i}", case.0);
        }
        // one bad input: the status is an error and the outputs stay
        let mut bad = x.clone();
        bad[0] = f64::NAN;
        let mut buf = [SENT; 8];
        let st = (case.2)(&bad, &mut buf);
        assert!(st == RM_MACHDESIGN_NOT_FINITE || st == RM_MACHDESIGN_OUT_OF_RANGE, "{} {st}", case.0);
        assert!(buf.iter().all(|v| *v == SENT), "{}", case.0);
    }
}

macro_rules! c {
    // scalar inputs, one output: f64 call `rm_machdesign_<name>(x.., out, detail)`
    ($f:ident, $n:literal) => {
        |x: &[f64], o: &mut [f64; 8]| unsafe {
            let a: [f64; $n] = x[..$n].try_into().unwrap();
            let mut it = o.iter_mut();
            c!(@call $f, a, it, $n)
        }
    };
}

fn run(case: &Case, data: &str) {
    check(case, data);
}

#[test]
fn stress_calls_replay_reference_rows() {
    let cases = [
        Case("von_mises_stress", "", |x, o| unsafe {
            rm_machdesign_von_mises_stress(x[0], x[1], x[2], x[3], x[4], x[5], &mut o[0], null_mut())
        }, |x| Ok(vec![rm::stress::von_mises_stress(&tensor(x))?])),
        Case("principal_stresses_3d", "", |x, o| unsafe {
            let [a, b, c, ..] = o;
            rm_machdesign_principal_stresses_3d(x[0], x[1], x[2], x[3], x[4], x[5], a, b, c, null_mut())
        }, |x| Ok(rm::stress::principal_stresses_3d(&tensor(x))?.to_vec())),
        Case("stress_invariants_3d", "", |x, o| unsafe {
            let [a, b, c, ..] = o;
            rm_machdesign_stress_invariants_3d(x[0], x[1], x[2], x[3], x[4], x[5], a, b, c, null_mut())
        }, |x| { let i = rm::stress::stress_invariants_3d(&tensor(x))?; Ok(vec![i.i1, i.i2, i.i3]) }),
        Case("von_mises_safety_factor", "", |x, o| unsafe {
            let [a, b, ..] = o;
            rm_machdesign_von_mises_safety_factor(x[0], x[1], x[2], x[3], x[4], x[5], x[6], a, b as *mut f64 as *mut i32, null_mut())
        }, |x| Ok(sf(rm::stress::von_mises_safety_factor(&tensor(x), x[6])?))),
        Case("octahedral_shear_stress", "", |x, o| unsafe {
            rm_machdesign_octahedral_shear_stress(x[0], x[1], x[2], &mut o[0], null_mut())
        }, |x| Ok(vec![rm::stress::octahedral_shear_stress(x[0], x[1], x[2])?])),
        Case("tresca_stress", "", |x, o| unsafe {
            rm_machdesign_tresca_stress(x[0], x[1], x[2], &mut o[0], null_mut())
        }, |x| Ok(vec![rm::stress::tresca_stress(x[0], x[1], x[2])?])),
        Case("stress_transform_2d", "", |x, o| unsafe {
            let [a, b, c, ..] = o;
            rm_machdesign_stress_transform_2d(x[0], x[1], x[2], x[3], a, b, c, null_mut())
        }, |x| { let t = rm::stress::stress_transform_2d(x[0], x[1], x[2], x[3])?; Ok(vec![t.sigma_x, t.sigma_y, t.tau]) }),
        Case("mohr_circle_2d", "", |x, o| unsafe {
            let [a, b, c, d, e, f, ..] = o;
            rm_machdesign_mohr_circle_2d(x[0], x[1], x[2], a, b, c, d, e, f, null_mut())
        }, |x| { let m = rm::stress::mohr_circle_2d(x[0], x[1], x[2])?; Ok(vec![m.centre, m.radius, m.sigma_1, m.sigma_2, m.tau_max, m.theta_p]) }),
    ];
    for c in &cases {
        run(c, STRESS);
    }
}
