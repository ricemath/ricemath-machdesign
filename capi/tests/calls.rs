//! The C calls of stress, fatigue, contact, bolt and spring give the bits of the Rust calls on the
//! rows of the reference files in tests/data, refuse one bad input each, and follow the settings.

use core::ptr::{null, null_mut};

type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
use ricemath_machdesign as rm;
use ricemath_machdesign::fatigue::MarinFactors;
use ricemath_machdesign::settings::SizeFactor;
use ricemath_machdesign::spring::{EndHold, EndType};
use ricemath_machdesign::stress::{SafetyFactor, StressTensor3D};
use ricemath_machdesign::{Measured, Settings};
use ricemath_machdesign_capi::*;

const STRESS: &str = include_str!("../../tests/data/stress.tsv");
const FATIGUE: &str = include_str!("../../tests/data/fatigue.tsv");
const CBS: &str = include_str!("../../tests/data/mach_cbs.tsv");
const SENT: f64 = -777.0;
const SENT_I: i32 = -777;

/// Output buffers of a C call: doubles and integers.
struct Out {
    f: [f64; 8],
    i: [i32; 6],
}

fn out() -> Out {
    Out {
        f: [SENT; 8],
        i: [SENT_I; 6],
    }
}

/// What the Rust call gives: the doubles and the integers in the order of the C outputs.
type Res = Result<(Vec<f64>, Vec<i32>), rm::Error>;

fn list(s: &str) -> TestResult<Vec<f64>> {
    s.split(',')
        .map(|x| x.parse().map_err(Into::into))
        .collect()
}

fn rows(data: &str, prefix: &str) -> TestResult<Vec<(Vec<f64>, Vec<f64>)>> {
    data.lines()
        .filter(|l| {
            l.split('\t')
                .next()
                .is_some_and(|id| id.trim_end_matches(|c: char| c.is_ascii_digit()) == prefix)
        })
        .map(|l| {
            let mut columns = l.split('\t');
            let _ = columns.next();
            let input = columns.next().ok_or("missing fixture input")?;
            let output = columns.next().ok_or("missing fixture output")?;
            Ok((list(input)?, list(output)?))
        })
        .collect()
}

fn tensor(x: &[f64]) -> Result<StressTensor3D, rm::Error> {
    let [xx, yy, zz, xy, yz, zx, ..] = x else {
        return Err(rm::Error::OutOfRange {
            argument: "tensor fixture",
        });
    };
    Ok(StressTensor3D {
        xx: *xx,
        yy: *yy,
        zz: *zz,
        xy: *xy,
        yz: *yz,
        zx: *zx,
    })
}

fn sf(f: SafetyFactor) -> (Vec<f64>, Vec<i32>) {
    match f {
        SafetyFactor::Finite(x) => (vec![x], vec![0]),
        _ => (vec![f64::INFINITY], vec![1]),
    }
}

fn f1(v: f64) -> (Vec<f64>, Vec<i32>) {
    (vec![v], vec![])
}

fn opt(x: f64) -> Option<f64> {
    if x.is_infinite() { None } else { Some(x) }
}

fn ptr(o: Option<&f64>) -> *const f64 {
    o.map_or(null(), core::ptr::from_ref)
}

/// Replay `prefix` of `data`: C bits equal Rust bits, Rust equals the reference at index `at`,
/// and a NaN first input gives an error status that leaves the outputs as they were.
fn replay(
    data: &str,
    prefix: &str,
    at: usize,
    c: impl Fn(&[f64], &mut Out) -> i32,
    r: impl Fn(&[f64]) -> Res,
) -> TestResult {
    let found = rows(data, prefix)?;
    assert!(!found.is_empty(), "{prefix}");
    for (x, want) in found {
        let (rf, ri) = r(&x).map_err(|e| format!("{e:?}"))?;
        let mut o = out();
        assert_eq!(c(&x, &mut o), RM_MACHDESIGN_OK, "{prefix}");
        for (k, v) in rf.iter().enumerate() {
            assert_eq!(
                o.f.get(k).ok_or("missing C output")?.to_bits(),
                v.to_bits(),
                "{prefix} out {k}"
            );
        }
        for (k, v) in ri.iter().enumerate() {
            assert_eq!(*o.i.get(k).ok_or("missing C flag")?, *v, "{prefix} int {k}");
        }
        let w = *want.first().ok_or("missing fixture result")?;
        assert!(
            (rf.get(at).ok_or("missing Rust output")? - w).abs() <= 1e-12 * w.abs().max(1e-300),
            "{prefix}: {} vs {w}",
            rf.get(at).ok_or("missing Rust output")?
        );
        let mut bad = x.clone();
        *bad.first_mut().ok_or("missing first input")? = f64::NAN;
        let mut o = out();
        let st = c(&bad, &mut o);
        assert!(
            st == RM_MACHDESIGN_NOT_FINITE || st == RM_MACHDESIGN_OUT_OF_RANGE,
            "{prefix}: {st}"
        );
        assert!(
            o.f.iter().all(|v| v.to_bits() == SENT.to_bits()) && o.i.iter().all(|v| *v == SENT_I),
            "{prefix}"
        );
    }
    Ok(())
}

#[test]
fn stress_calls_replay_reference_rows() -> TestResult {
    let d = null_mut();
    replay(
        STRESS,
        "von_mises_stress",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_von_mises_stress(x[0], x[1], x[2], x[3], x[4], x[5], &raw mut o.f[0], d)
        },
        |x| Ok(f1(rm::stress::von_mises_stress(&tensor(x)?)?)),
    )?;
    replay(
        STRESS,
        "principal_stresses_3d",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            let [a, b, c, ..] = &mut o.f;
            rm_machdesign_principal_stresses_3d(x[0], x[1], x[2], x[3], x[4], x[5], a, b, c, d)
        },
        |x| {
            Ok((
                rm::stress::principal_stresses_3d(&tensor(x)?)?.to_vec(),
                vec![],
            ))
        },
    )?;
    replay(
        STRESS,
        "stress_invariants_3d",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            let [a, b, c, ..] = &mut o.f;
            rm_machdesign_stress_invariants_3d(x[0], x[1], x[2], x[3], x[4], x[5], a, b, c, d)
        },
        |x| {
            let i = rm::stress::stress_invariants_3d(&tensor(x)?)?;
            Ok((vec![i.i1, i.i2, i.i3], vec![]))
        },
    )?;
    replay(
        STRESS,
        "von_mises_safety_factor",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_von_mises_safety_factor(
                x[0],
                x[1],
                x[2],
                x[3],
                x[4],
                x[5],
                x[6],
                &raw mut o.f[0],
                &raw mut o.i[0],
                d,
            )
        },
        |x| Ok(sf(rm::stress::von_mises_safety_factor(&tensor(x)?, x[6])?)),
    )?;
    Ok(())
}

#[test]
fn stress_calls_replay_reference_rows_2() -> TestResult {
    let d = null_mut();
    replay(
        STRESS,
        "octahedral_shear_stress",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_octahedral_shear_stress(x[0], x[1], x[2], &raw mut o.f[0], d)
        },
        |x| Ok(f1(rm::stress::octahedral_shear_stress(x[0], x[1], x[2])?)),
    )?;
    replay(
        STRESS,
        "tresca_stress",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe { rm_machdesign_tresca_stress(x[0], x[1], x[2], &raw mut o.f[0], d) },
        |x| Ok(f1(rm::stress::tresca_stress(x[0], x[1], x[2])?)),
    )?;
    replay(
        STRESS,
        "tresca_safety_factor",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_tresca_safety_factor(
                x[0],
                x[1],
                x[2],
                x[3],
                &raw mut o.f[0],
                &raw mut o.i[0],
                d,
            )
        },
        |x| {
            Ok(sf(rm::stress::tresca_safety_factor(
                x[0], x[1], x[2], x[3],
            )?))
        },
    )?;
    replay(
        STRESS,
        "stress_transform_2d",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            let [a, b, c, ..] = &mut o.f;
            rm_machdesign_stress_transform_2d(x[0], x[1], x[2], x[3], a, b, c, d)
        },
        |x| {
            let t = rm::stress::stress_transform_2d(x[0], x[1], x[2], x[3])?;
            Ok((vec![t.sigma_x, t.sigma_y, t.tau], vec![]))
        },
    )?;
    replay(
        STRESS,
        "mohr_circle_2d",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            let [a, b, c, e, f, g, ..] = &mut o.f;
            rm_machdesign_mohr_circle_2d(x[0], x[1], x[2], a, b, c, e, f, g, d)
        },
        |x| {
            let m = rm::stress::mohr_circle_2d(x[0], x[1], x[2])?;
            Ok((
                vec![
                    m.centre, m.radius, m.sigma_1, m.sigma_2, m.tau_max, m.theta_p,
                ],
                vec![],
            ))
        },
    )?;
    Ok(())
}

#[test]
fn stress_calls_replay_reference_rows_3() -> TestResult {
    let d = null_mut();
    replay(
        STRESS,
        "max_normal_stress_safety_factor",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_max_normal_stress_safety_factor(
                x[0],
                x[1],
                x[2],
                x[3],
                &raw mut o.f[0],
                &raw mut o.i[0],
                d,
            )
        },
        |x| {
            Ok(sf(rm::stress::max_normal_stress_safety_factor(
                x[0], x[1], x[2], x[3],
            )?))
        },
    )?;
    replay(
        STRESS,
        "coulomb_mohr_safety_factor",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_coulomb_mohr_safety_factor(
                x[0],
                x[1],
                x[2],
                x[3],
                &raw mut o.f[0],
                &raw mut o.i[0],
                d,
            )
        },
        |x| {
            Ok(sf(rm::stress::coulomb_mohr_safety_factor(
                x[0], x[1], x[2], x[3],
            )?))
        },
    )?;
    replay(
        STRESS,
        "modified_mohr_safety_factor",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_modified_mohr_safety_factor(
                x[0],
                x[1],
                x[2],
                x[3],
                &raw mut o.f[0],
                &raw mut o.i[0],
                d,
            )
        },
        |x| {
            Ok(sf(rm::stress::modified_mohr_safety_factor(
                x[0], x[1], x[2], x[3],
            )?))
        },
    )?;
    Ok(())
}

#[test]
fn stress_calls_replay_reference_rows_4() {
    let d = null_mut();
    // no load: the factor is infinity and the flag is 1
    let mut o = out();
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_tresca_safety_factor(
            0.0,
            0.0,
            0.0,
            250e6,
            &raw mut o.f[0],
            &raw mut o.i[0],
            d,
        )
    };
    assert_eq!((st, o.f[0], o.i[0]), (0, f64::INFINITY, 1));
}

#[test]
fn fatigue_calls_replay_reference_rows() -> TestResult {
    let d = null_mut();
    replay(
        FATIGUE,
        "endurance_limit_estimate",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe { rm_machdesign_endurance_limit_estimate(x[0], &raw mut o.f[0], d) },
        |x| Ok(f1(rm::fatigue::endurance_limit_estimate(x[0])?)),
    )?;
    let mut b = [0u8; 512];
    let blk = settings_block(&mut b);
    replay(
        FATIGUE,
        "endurance_limit_estimate",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_endurance_limit_estimate_with(blk, x[0], &raw mut o.f[0], d)
        },
        |x| {
            Ok(f1(rm::fatigue::endurance_limit_estimate_with(
                &Settings::DEFAULT,
                x[0],
            )?))
        },
    )?;
    replay(
        FATIGUE,
        "size_factor",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_size_factor(b"nasa_rp1123".as_ptr(), 11, x[0], &raw mut o.f[0], d)
        },
        |x| {
            Ok(f1(rm::fatigue::size_factor(
                &SizeFactor::NASA_RP1123,
                x[0],
            )?))
        },
    )?;
    replay(
        FATIGUE,
        "surface_factor",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe { rm_machdesign_surface_factor(x[0], x[1], x[2], &raw mut o.f[0], d) },
        |x| Ok(f1(rm::fatigue::surface_factor(x[0], x[1], x[2])?)),
    )?;
    Ok(())
}

#[test]
fn marin_reference_rows() -> TestResult {
    let d = null_mut();
    replay(
        FATIGUE,
        "marin_endurance_limit",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            let p = &x[1..7];
            rm_machdesign_marin_endurance_limit(
                x[0],
                &raw const p[0],
                &raw const p[1],
                &raw const p[2],
                &raw const p[3],
                &raw const p[4],
                &raw const p[5],
                &raw mut o.f[0],
                o.i.as_mut_ptr(),
                d,
            )
        },
        |x| {
            let f = MarinFactors {
                surface: Some(x[1]),
                size: Some(x[2]),
                load: Some(x[3]),
                temperature: Some(x[4]),
                reliability: Some(x[5]),
                miscellaneous: Some(x[6]),
            };
            let r = rm::fatigue::marin_endurance_limit(x[0], &f)?;
            Ok((
                vec![r.value],
                r.used.iter().map(|u| i32::from(*u)).collect(),
            ))
        },
    )?;
    Ok(())
}

#[test]
fn fatigue_calls_replay_reference_rows_2() -> TestResult {
    let d = null_mut();
    replay(
        FATIGUE,
        "basquin_strength",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_basquin_strength(x[0], x[1], x[2], x[3], &raw mut o.f[0], d)
        },
        |x| Ok(f1(rm::fatigue::basquin_strength(x[0], x[1], x[2], x[3])?)),
    )?;
    replay(
        FATIGUE,
        "basquin_cycles",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_basquin_cycles(
                x[0],
                x[1],
                x[2],
                x[3],
                &raw mut o.f[0],
                &raw mut o.i[0],
                d,
            )
        },
        |x| {
            Ok(match rm::fatigue::basquin_cycles(x[0], x[1], x[2], x[3])? {
                rm::fatigue::Life::Cycles(n) => (vec![n], vec![0]),
                _ => (vec![f64::INFINITY], vec![1]),
            })
        },
    )?;
    replay(
        FATIGUE,
        "modified_goodman",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_modified_goodman(
                x[0],
                x[1],
                x[2],
                x[3],
                &raw mut o.f[0],
                &raw mut o.i[0],
                d,
            )
        },
        |x| Ok(sf(rm::fatigue::modified_goodman(x[0], x[1], x[2], x[3])?)),
    )?;
    replay(
        FATIGUE,
        "soderberg",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_soderberg(x[0], x[1], x[2], x[3], &raw mut o.f[0], &raw mut o.i[0], d)
        },
        |x| Ok(sf(rm::fatigue::soderberg(x[0], x[1], x[2], x[3])?)),
    )?;
    replay(
        FATIGUE,
        "gerber",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_gerber(x[0], x[1], x[2], x[3], &raw mut o.f[0], &raw mut o.i[0], d)
        },
        |x| Ok(sf(rm::fatigue::gerber(x[0], x[1], x[2], x[3])?)),
    )?;
    replay(
        FATIGUE,
        "elliptic",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_elliptic(x[0], x[1], x[2], x[3], &raw mut o.f[0], &raw mut o.i[0], d)
        },
        |x| Ok(sf(rm::fatigue::elliptic(x[0], x[1], x[2], x[3])?)),
    )?;
    Ok(())
}

#[test]
fn fatigue_calls_replay_reference_rows_3() -> TestResult {
    let d = null_mut();
    replay(
        FATIGUE,
        "langer_first_cycle",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_langer_first_cycle(x[0], x[1], x[2], &raw mut o.f[0], &raw mut o.i[0], d)
        },
        |x| Ok(sf(rm::fatigue::langer_first_cycle(x[0], x[1], x[2])?)),
    )?;

    // Palmgren-Miner: slices, empty slice, length mismatch, null pointer with a length
    let (a, t) = ([1e4, 5e4], [1e5, 1e6]);
    let mut v = SENT;
    let st =
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_palmgren_miner_damage(a.as_ptr(), 2, t.as_ptr(), 2, &raw mut v, d) };
    assert_eq!(st, 0);
    assert_eq!(
        v.to_bits(),
        rm::fatigue::palmgren_miner_damage(&a, &t)
            .unwrap()
            .to_bits()
    );
    let mut v = SENT;
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_palmgren_miner_damage(null(), 0, null(), 0, &raw mut v, d) },
        0
    );
    assert_eq!(v, 0.0);
    let mut v = SENT;
    assert!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_palmgren_miner_damage(a.as_ptr(), 2, t.as_ptr(), 1, &raw mut v, d) }
            != 0
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_palmgren_miner_damage(null(), 2, t.as_ptr(), 2, &raw mut v, d) },
        RM_MACHDESIGN_NULL_POINTER
    );
    assert_eq!(v.to_bits(), SENT.to_bits());
    // Marin: a null factor is not used
    let (mut v, mut used) = (SENT, [SENT_I; 6]);
    let (s, z) = (0.8, 0.9);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_marin_endurance_limit(
            300e6,
            &raw const s,
            &raw const z,
            null(),
            null(),
            null(),
            null(),
            &raw mut v,
            used.as_mut_ptr(),
            d,
        )
    };
    assert_eq!((st, used), (0, [1, 1, 0, 0, 0, 0]));
    assert!((v - 216e6).abs() < 1e-3);
    // size factor: a wrong key is the status of an unknown set
    let mut v = SENT;
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe { rm_machdesign_size_factor(b"nope".as_ptr(), 4, 0.0076, &raw mut v, d) };
    assert_eq!((st, v), (RM_MACHDESIGN_CONFIG_UNKNOWN_SET, SENT));
    Ok(())
}

#[test]
fn contact_calls_replay_reference_rows() -> TestResult {
    let d = null_mut();
    for (name, at) in [
        ("hertz_sphere_a", 0),
        ("hertz_sphere_p", 1),
        ("hertz_sphere_approach", 2),
    ] {
        replay(
            CBS,
            name,
            at,
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            |x, o| unsafe {
                let (d1, d2) = (opt(x[3]), opt(x[6]));
                let [a, b, c, ..] = &mut o.f;
                rm_machdesign_hertz_sphere_contact(
                    x[0],
                    x[1],
                    x[2],
                    ptr(d1.as_ref()),
                    x[4],
                    x[5],
                    ptr(d2.as_ref()),
                    a,
                    b,
                    c,
                    d,
                )
            },
            |x| {
                let h = rm::contact::hertz_sphere_contact(
                    x[0],
                    x[1],
                    x[2],
                    opt(x[3]),
                    x[4],
                    x[5],
                    opt(x[6]),
                )?;
                Ok((vec![h.a, h.p_max, h.approach], vec![]))
            },
        )?;
    }
    Ok(())
}

#[test]
fn cylinder_calls_replay_reference_rows() -> TestResult {
    let d = null_mut();
    for (name, at) in [("hertz_cylinder_b", 0), ("hertz_cylinder_p", 1)] {
        replay(
            CBS,
            name,
            at,
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            |x, o| unsafe {
                let (d1, d2) = (opt(x[3]), opt(x[6]));
                let [a, b, ..] = &mut o.f;
                rm_machdesign_hertz_cylinder_contact(
                    x[0],
                    x[1],
                    x[2],
                    ptr(d1.as_ref()),
                    x[4],
                    x[5],
                    ptr(d2.as_ref()),
                    x[7],
                    a,
                    b,
                    d,
                )
            },
            |x| {
                let h = rm::contact::hertz_cylinder_contact(
                    x[0],
                    x[1],
                    x[2],
                    opt(x[3]),
                    x[4],
                    x[5],
                    opt(x[6]),
                    x[7],
                )?;
                Ok((vec![h.b, h.p_max], vec![]))
            },
        )?;
    }
    // both diameters null: an error, outputs stay
    let (mut a, mut b, mut c) = (SENT, SENT, SENT);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_hertz_sphere_contact(
            1.0,
            1e9,
            0.3,
            null(),
            1e9,
            0.3,
            null(),
            &raw mut a,
            &raw mut b,
            &raw mut c,
            d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_OUT_OF_RANGE);
    assert_eq!((a, b, c), (SENT, SENT, SENT));
    Ok(())
}

fn settings_block(b: &mut [u8; 512]) -> *mut u8 {
    // an aligned view into the buffer: the block needs the alignment of the settings record
    let al = rm_machdesign_settings_align();
    let off = b.as_ptr().align_offset(al);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let p = b.as_mut_ptr().wrapping_add(off);
    assert!(off + rm_machdesign_settings_size() <= 512);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    assert_eq!(unsafe { rm_machdesign_settings_default(p, null_mut()) }, 0);
    p
}

#[test]
fn bolt_calls_replay_reference_rows() -> TestResult {
    let d = null_mut();
    replay(
        CBS,
        "bolt_stiffness",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_bolt_stiffness(x[0], x[1], x[2], x[3], x[4], &raw mut o.f[0], d)
        },
        |x| Ok(f1(rm::bolt::bolt_stiffness(x[0], x[1], x[2], x[3], x[4])?)),
    )?;
    replay(
        CBS,
        "bolt_torque",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe { rm_machdesign_bolt_torque(x[0], x[1], x[2], &raw mut o.f[0], d) },
        |x| Ok(f1(rm::bolt::bolt_torque(x[0], x[1], x[2])?)),
    )?;
    for (name, at) in [
        ("bolted_joint_c", 0),
        ("bolted_joint_sep", 1),
        ("bolted_joint_stress", 2),
        ("bolted_joint_proof", 3),
        ("bolted_joint_load", 4),
    ] {
        replay(
            CBS,
            name,
            at,
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            |x, o| unsafe {
                let [a, b, c, e, f, ..] = &mut o.f;
                rm_machdesign_bolted_joint(x[0], x[1], x[2], x[3], x[4], x[5], 2, a, b, c, e, f, d)
            },
            |x| {
                let j = rm::bolt::bolted_joint(x[0], x[1], x[2], x[3], x[4], x[5], 2)?;
                Ok((
                    vec![
                        j.c,
                        j.separation_factor,
                        j.bolt_stress,
                        j.proof_factor,
                        j.load_factor,
                    ],
                    vec![],
                ))
            },
        )?;
    }
    Ok(())
}

#[test]
fn clamped_calls_replay_reference_rows() -> TestResult {
    let d = null_mut();
    // clamped members: the fixture is d, d_w, t0.., e0..
    let mut bk = [0u8; 512];
    let blk = settings_block(&mut bk);
    for (x, want) in rows(CBS, "clamped")? {
        let n = (x.len() - 2) / 2;
        let (t, e) = (&x[2..2 + n], &x[2 + n..]);
        let layers: Vec<(f64, f64)> = t.iter().copied().zip(e.iter().copied()).collect();
        let rust = rm::bolt::clamped_member_stiffness(x[0], x[1], &layers).unwrap();
        let mut v = SENT;
        assert_eq!(
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            unsafe {
                rm_machdesign_clamped_member_stiffness(
                    x[0],
                    x[1],
                    t.as_ptr(),
                    e.as_ptr(),
                    n,
                    &raw mut v,
                    d,
                )
            },
            0
        );
        assert_eq!(v.to_bits(), rust.to_bits());
        assert!((rust - want[0]).abs() <= 1e-12 * want[0]);
        let mut w = SENT;
        assert_eq!(
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            unsafe {
                rm_machdesign_clamped_member_stiffness_with(
                    blk,
                    x[0],
                    x[1],
                    t.as_ptr(),
                    e.as_ptr(),
                    n,
                    &raw mut w,
                    d,
                )
            },
            0
        );
        assert_eq!(w.to_bits(), rust.to_bits());
    }
    Ok(())
}
#[test]
fn clamped_calls_refuse_invalid_layers() -> TestResult {
    let d = null_mut();
    for (x, _) in rows(CBS, "clamped")? {
        let n = (x.len() - 2) / 2;
        let (t, e) = (&x[2..2 + n], &x[2 + n..]);
        // no layer, and more than 8 layers: errors, output stays
        let mut v = SENT;
        assert!(
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            unsafe {
                rm_machdesign_clamped_member_stiffness(
                    x[0],
                    x[1],
                    t.as_ptr(),
                    e.as_ptr(),
                    0,
                    &raw mut v,
                    d,
                )
            } != 0
        );
        assert!(
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            unsafe {
                rm_machdesign_clamped_member_stiffness(
                    x[0],
                    x[1],
                    t.as_ptr(),
                    e.as_ptr(),
                    9,
                    &raw mut v,
                    d,
                )
            } != 0
        );
        assert!(
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            unsafe {
                rm_machdesign_clamped_member_stiffness(
                    f64::NAN,
                    x[1],
                    t.as_ptr(),
                    e.as_ptr(),
                    n,
                    &raw mut v,
                    d,
                )
            } != 0
        );
        assert_eq!(v.to_bits(), SENT.to_bits());
    }
    Ok(())
}

#[test]
fn spring_calls_replay_reference_rows() -> TestResult {
    let d = null_mut();
    replay(
        CBS,
        "spring_direct_shear_factor",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_helical_spring_direct_shear_factor(x[0], &raw mut o.f[0], d)
        },
        |x| Ok(f1(rm::spring::helical_spring_direct_shear_factor(x[0])?)),
    )?;
    replay(
        CBS,
        "spring_stress",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe { rm_machdesign_helical_spring_stress(x[0], x[1], x[2], &raw mut o.f[0], d) },
        |x| Ok(f1(rm::spring::helical_spring_stress(x[0], x[1], x[2])?)),
    )?;
    replay(
        CBS,
        "spring_stress_k",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_helical_spring_stress_k(x[0], x[1], x[2], x[3], &raw mut o.f[0], d)
        },
        |x| {
            Ok(f1(rm::spring::helical_spring_stress_k(
                x[0], x[1], x[2], x[3],
            )?))
        },
    )?;
    replay(
        CBS,
        "spring_rate",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_helical_spring_rate(x[0], x[1], x[2], x[3], &raw mut o.f[0], d)
        },
        |x| Ok(f1(rm::spring::helical_spring_rate(x[0], x[1], x[2], x[3])?)),
    )?;
    for (name, code, hold) in [
        (
            "spring_surge_both",
            RM_MACHDESIGN_HOLD_BOTH_HELD,
            EndHold::BothHeld,
        ),
        (
            "spring_surge_one",
            RM_MACHDESIGN_HOLD_ONE_FREE,
            EndHold::OneFree,
        ),
    ] {
        replay(
            CBS,
            name,
            0,
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            |x, o| unsafe {
                rm_machdesign_helical_spring_surge_frequency(
                    code,
                    x[0],
                    x[1],
                    x[2],
                    x[3],
                    x[4],
                    &raw mut o.f[0],
                    d,
                )
            },
            |x| {
                Ok(f1(rm::spring::helical_spring_surge_frequency(
                    hold, x[0], x[1], x[2], x[3], x[4],
                )?))
            },
        )?;
    }
    // end types (no reference file): same bits as Rust; a wrong code is a bad argument
    Ok(())
}

#[test]
fn spring_calls_replay_reference_rows_2() {
    let d = null_mut();
    for (code, end) in [
        (RM_MACHDESIGN_END_PLAIN, EndType::Plain),
        (RM_MACHDESIGN_END_PLAIN_GROUND, EndType::PlainGround),
        (RM_MACHDESIGN_END_SQUARED, EndType::Squared),
        (RM_MACHDESIGN_END_SQUARED_GROUND, EndType::SquaredGround),
    ] {
        let (mut na, mut len) = (SENT, SENT);
        assert_eq!(
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            unsafe { rm_machdesign_helical_spring_active_coils(code, 10.0, &raw mut na, d) },
            0
        );
        assert_eq!(
            na.to_bits(),
            rm::spring::helical_spring_active_coils(end, 10.0)
                .unwrap()
                .to_bits()
        );
        assert_eq!(
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            unsafe {
                rm_machdesign_helical_spring_solid_length(code, 0.002, 10.0, &raw mut len, d)
            },
            0
        );
        assert_eq!(
            len.to_bits(),
            rm::spring::helical_spring_solid_length(end, 0.002, 10.0)
                .unwrap()
                .to_bits()
        );
    }
    let mut v = SENT;
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_helical_spring_active_coils(9, 10.0, &raw mut v, d) },
        RM_MACHDESIGN_BAD_ARGUMENT
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_helical_spring_solid_length(-1, 0.002, 10.0, &raw mut v, d) },
        RM_MACHDESIGN_BAD_ARGUMENT
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_helical_spring_surge_frequency(
                5, 80e9, 0.002, 0.016, 10.0, 7850.0, &raw mut v, d,
            )
        },
        RM_MACHDESIGN_BAD_ARGUMENT
    );
    assert!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_helical_spring_active_coils(RM_MACHDESIGN_END_SQUARED, 2.0, &raw mut v, d)
        } != 0
    );
    assert_eq!(v.to_bits(), SENT.to_bits());
}

#[test]
fn a_changed_setting_changes_a_with_call_as_in_rust() {
    let d = null_mut();
    let mut bk = [0u8; 512];
    let blk = settings_block(&mut bk);
    let mut s = Settings::DEFAULT;
    // endurance limit ratio
    let key = b"endurance_limit.ratio";
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_settings_set(blk, key.as_ptr(), key.len(), 0.4, 0.0, d) },
        0
    );
    s.set("endurance_limit.ratio", Measured::exact(0.4))
        .unwrap();
    let (mut c_val, mut base) = (SENT, SENT);
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_endurance_limit_estimate_with(blk, 600e6, &raw mut c_val, d) },
        0
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_endurance_limit_estimate(600e6, &raw mut base, d) },
        0
    );
    assert_eq!(
        c_val.to_bits(),
        rm::fatigue::endurance_limit_estimate_with(&s, 600e6)
            .unwrap()
            .to_bits()
    );
    assert_ne!(c_val, base);
}

#[test]
fn changed_cone_angle_follows_rust() {
    let d = null_mut();
    let mut bk = [0u8; 512];
    let blk = settings_block(&mut bk);
    let mut s = Settings::DEFAULT;
    // cone half angle
    let key = b"cone_half_angle";
    let angle = 45.0_f64.to_radians();
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_settings_set(blk, key.as_ptr(), key.len(), angle, 0.0, d) },
        0
    );
    s.set("cone_half_angle", Measured::exact(angle)).unwrap();
    let (t, e) = ([0.02], [200e9]);
    let (mut wide, mut base) = (SENT, SENT);
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_clamped_member_stiffness_with(
                blk,
                0.01,
                0.015,
                t.as_ptr(),
                e.as_ptr(),
                1,
                &raw mut wide,
                d,
            )
        },
        0
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_clamped_member_stiffness(
                0.01,
                0.015,
                t.as_ptr(),
                e.as_ptr(),
                1,
                &raw mut base,
                d,
            )
        },
        0
    );
    assert_eq!(
        wide.to_bits(),
        rm::bolt::clamped_member_stiffness_with(&s, 0.01, 0.015, &[(0.02, 200e9)])
            .unwrap()
            .to_bits()
    );
    assert!(wide > base);
}

#[test]
fn bad_and_null_settings_leave_output_unchanged() {
    let d = null_mut();
    let (t, e) = ([0.02], [200e9]);
    // a setting outside its range is refused as in Rust (BadSetting)
    let key = b"cone_half_angle";
    let mut bad = Settings::DEFAULT;
    bad.cone_half_angle = Measured::exact(1.5);
    let blk2 = core::ptr::from_mut(&mut bad).cast::<u8>();
    let mut v = SENT;
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_clamped_member_stiffness_with(
            blk2,
            0.01,
            0.015,
            t.as_ptr(),
            e.as_ptr(),
            1,
            &raw mut v,
            d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_BAD_SETTING);
    assert_eq!(v.to_bits(), SENT.to_bits());
    let _ = key;
    // null settings
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_endurance_limit_estimate_with(null(), 6e8, &raw mut v, d) },
        RM_MACHDESIGN_NULL_POINTER
    );
    assert_eq!(v.to_bits(), SENT.to_bits());
}
