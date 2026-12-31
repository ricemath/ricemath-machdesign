//! The C calls of drive, fracture and joint give the bits of the Rust calls on the rows of the
//! reference files in tests/data, refuse one bad input each, and follow the settings.

use core::ptr::{null, null_mut};

type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
use ricemath_machdesign as rm;
use ricemath_machdesign::drive::BearingKind;
use ricemath_machdesign::joint::Weld;
use ricemath_machdesign::{Measured, Settings};
use ricemath_machdesign_capi::*;

const DRIVE: &str = include_str!("../../tests/data/mach_drive.tsv");
const FRACTURE: &str = include_str!("../../tests/data/mach_fracture.tsv");
const JOINT: &str = include_str!("../../tests/data/mach_joint.tsv");
const SENT: f64 = -777.0;
const SENT_I: i32 = -777;

struct Out {
    f: [f64; 10],
    i: [i32; 2],
}

fn out() -> Out {
    Out {
        f: [SENT; 10],
        i: [SENT_I; 2],
    }
}

type Res = Result<(Vec<f64>, Vec<i32>), rm::Error>;

fn list(s: &str) -> TestResult<Vec<f64>> {
    s.split(',')
        .map(|x| x.parse().map_err(Into::into))
        .collect()
}

fn rows(data: &str, prefix: &str) -> TestResult<Vec<(Vec<f64>, f64)>> {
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
            Ok((list(input)?, output.parse()?))
        })
        .collect()
}

fn one(v: f64) -> (Vec<f64>, Vec<i32>) {
    (vec![v], vec![])
}

/// Replay `prefix` of `data`: C bits equal Rust bits, Rust equals the reference value at output
/// `at`, and a NaN first input gives an error status that leaves the outputs as they were.
fn replay(
    data: &str,
    prefix: &str,
    at: usize,
    c: impl Fn(&[f64], &mut Out) -> i32,
    r: impl Fn(&[f64]) -> Res,
) -> TestResult {
    let found = rows(data, prefix)?;
    assert!(!found.is_empty(), "{prefix}");
    for (x, w) in found {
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
        assert!(
            (rf.get(at).ok_or("missing Rust output")? - w).abs() <= 1e-9 * w.abs().max(1e-300),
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

/// A call with `n` doubles in and one double out.
macro_rules! scalar {
    ($data:expr, $prefix:expr, $c:ident, $rust:path, [$($i:tt),*]) => {
        replay($data, $prefix, 0,
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            |x, o| unsafe { $c($(x[$i],)* &mut o.f[0], null_mut()) },
            |x| Ok(one($rust($(x[$i]),*)?)))?
    };
}

#[test]
fn drive_calls_replay_reference_rows() -> TestResult {
    scalar!(
        DRIVE,
        "shaft_goodman",
        rm_machdesign_shaft_diameter_de_goodman,
        rm::drive::shaft_diameter_de_goodman,
        [0, 1, 2, 3, 4, 5, 6, 7, 8]
    );
    scalar!(
        DRIVE,
        "shaft_elliptic",
        rm_machdesign_shaft_diameter_de_elliptic,
        rm::drive::shaft_diameter_de_elliptic,
        [0, 1, 2, 3, 4, 5, 6, 7, 8]
    );
    scalar!(
        DRIVE,
        "shaft_safety_goodman",
        rm_machdesign_shaft_safety_factor_de_goodman,
        rm::drive::shaft_safety_factor_de_goodman,
        [0, 1, 2, 3, 4, 5, 6, 7, 8]
    );
    scalar!(
        DRIVE,
        "shaft_safety_elliptic",
        rm_machdesign_shaft_safety_factor_de_elliptic,
        rm::drive::shaft_safety_factor_de_elliptic,
        [0, 1, 2, 3, 4, 5, 6, 7, 8]
    );
    scalar!(
        DRIVE,
        "gear_bending",
        rm_machdesign_gear_tooth_bending_stress,
        rm::drive::gear_tooth_bending_stress,
        [0, 1, 2, 3, 4]
    );
    scalar!(
        DRIVE,
        "gear_contact",
        rm_machdesign_gear_tooth_contact_stress,
        rm::drive::gear_tooth_contact_stress,
        [0, 1, 2, 3, 4, 5, 6]
    );
    scalar!(
        DRIVE,
        "elastic",
        rm_machdesign_elastic_coefficient,
        rm::drive::elastic_coefficient,
        [0, 1, 2, 3]
    );
    scalar!(
        DRIVE,
        "bearing_life",
        rm_machdesign_bearing_l10_life,
        rm::drive::bearing_l10_life,
        [0, 1, 2]
    );
    Ok(())
}

#[test]
fn drive_calls_replay_reference_rows_2() -> TestResult {
    scalar!(
        DRIVE,
        "bearing_hours",
        rm_machdesign_bearing_l10_hours,
        rm::drive::bearing_l10_hours,
        [0, 1, 2, 3]
    );
    replay(
        DRIVE,
        "bearing_load",
        0,
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        |x, o| unsafe {
            rm_machdesign_bearing_equivalent_radial_load(
                x[0],
                x[1],
                x[2],
                x[3],
                x[4],
                &raw mut o.f[0],
                &raw mut o.i[0],
                null_mut(),
            )
        },
        |x| {
            let r = rm::drive::bearing_equivalent_radial_load(x[0], x[1], x[2], x[3], x[4])?;
            Ok((vec![r.load], vec![i32::from(r.floored)]))
        },
    )?;
    // a load below V Fr is raised and flagged
    let (mut v, mut fl) = (SENT, SENT_I);
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_bearing_equivalent_radial_load(
                1000.0,
                0.0,
                0.1,
                1.0,
                1.0,
                &raw mut v,
                &raw mut fl,
                null_mut(),
            )
        },
        0
    );
    assert_eq!((v, fl), (1000.0, 1));
    Ok(())
}

#[test]
fn bearing_with_calls_follow_the_settings_as_in_rust() {
    let d = null_mut();
    let mut b = [0u8; 512];
    let al = rm_machdesign_settings_align();
    let off = b.as_ptr().align_offset(al);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let blk = b.as_mut_ptr().wrapping_add(off);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    assert_eq!(unsafe { rm_machdesign_settings_default(blk, d) }, 0);
    let mut s = Settings::DEFAULT;
    let (mut base, mut base_h, mut v, mut h) = (SENT, SENT, SENT, SENT);
    let kind = RM_MACHDESIGN_BEARING_BALL;
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_bearing_l10_life_with(blk, kind, 5000.0, 1000.0, &raw mut base, d) },
        0
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_bearing_l10_hours_with(
                blk,
                kind,
                5000.0,
                1000.0,
                25.0,
                &raw mut base_h,
                d,
            )
        },
        0
    );
    let rust = rm::drive::bearing_l10_life_with(&s, BearingKind::Ball, 5000.0, 1000.0).unwrap();
    assert_eq!(base.to_bits(), rust.to_bits());
    let key = b"bearing_exponent_ball";
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_settings_set(blk, key.as_ptr(), key.len(), 3.5, 0.0, d) },
        0
    );
    s.set("bearing_exponent_ball", Measured::exact(3.5))
        .unwrap();
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_bearing_l10_life_with(blk, kind, 5000.0, 1000.0, &raw mut v, d) },
        0
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_bearing_l10_hours_with(blk, kind, 5000.0, 1000.0, 25.0, &raw mut h, d)
        },
        0
    );
    let r = rm::drive::bearing_l10_life_with(&s, BearingKind::Ball, 5000.0, 1000.0).unwrap();
    let rh =
        rm::drive::bearing_l10_hours_with(&s, BearingKind::Ball, 5000.0, 1000.0, 25.0).unwrap();
    assert_eq!((v.to_bits(), h.to_bits()), (r.to_bits(), rh.to_bits()));
    assert!(v.to_bits() != base.to_bits() && h.to_bits() != base_h.to_bits());
    // the roller exponent is not changed
    let mut roller = SENT;
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_bearing_l10_life_with(
                blk,
                RM_MACHDESIGN_BEARING_ROLLER,
                5000.0,
                1000.0,
                &raw mut roller,
                d,
            )
        },
        0
    );
    let rr = rm::drive::bearing_l10_life_with(&s, BearingKind::Roller, 5000.0, 1000.0).unwrap();
    assert_eq!(roller.to_bits(), rr.to_bits());
}

#[test]
fn bearing_with_calls_refuse_bad_inputs() {
    let d = null_mut();
    let mut b = [0u8; 512];
    let off = b.as_ptr().align_offset(rm_machdesign_settings_align());
    let blk = b.as_mut_ptr().wrapping_add(off);
    // SAFETY: the buffer is large enough and aligned for Settings.
    assert_eq!(unsafe { rm_machdesign_settings_default(blk, d) }, 0);
    let kind = RM_MACHDESIGN_BEARING_BALL;
    // invalid inputs: kind, settings, a number
    let mut u = SENT;
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_bearing_l10_life_with(blk, 9, 5000.0, 1000.0, &raw mut u, d) },
        RM_MACHDESIGN_BAD_ARGUMENT
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_bearing_l10_life_with(null(), kind, 5000.0, 1000.0, &raw mut u, d) },
        RM_MACHDESIGN_NULL_POINTER
    );
    assert_ne!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_bearing_l10_hours_with(blk, kind, 5000.0, 1000.0, f64::NAN, &raw mut u, d)
        },
        0
    );
    assert_eq!(u.to_bits(), SENT.to_bits());
}

#[test]
fn fracture_calls_replay_reference_rows() -> TestResult {
    scalar!(
        FRACTURE,
        "notch_factor",
        rm_machdesign_fatigue_notch_factor,
        rm::fracture::fatigue_notch_factor,
        [0, 1]
    );
    scalar!(
        FRACTURE,
        "peterson",
        rm_machdesign_notch_sensitivity_peterson,
        rm::fracture::notch_sensitivity_peterson,
        [0, 1]
    );
    scalar!(
        FRACTURE,
        "neuber",
        rm_machdesign_notch_sensitivity_neuber,
        rm::fracture::notch_sensitivity_neuber,
        [0, 1]
    );
    scalar!(
        FRACTURE,
        "intensity",
        rm_machdesign_mode_i_stress_intensity,
        rm::fracture::mode_i_stress_intensity,
        [0, 1, 2]
    );
    scalar!(
        FRACTURE,
        "critical",
        rm_machdesign_critical_crack_length,
        rm::fracture::critical_crack_length,
        [0, 1, 2]
    );
    scalar!(
        FRACTURE,
        "c_si",
        rm_machdesign_paris_c_to_si,
        rm::fracture::paris_c_to_si,
        [0, 1]
    );
    scalar!(
        FRACTURE,
        "paris",
        rm_machdesign_paris_cycles,
        rm::fracture::paris_cycles,
        [0, 1, 2, 3, 4, 5]
    );
    scalar!(
        FRACTURE,
        "sines",
        rm_machdesign_sines_criterion,
        rm::fracture::sines_criterion,
        [0, 1, 2, 3]
    );
    scalar!(
        FRACTURE,
        "crossland",
        rm_machdesign_crossland_criterion,
        rm::fracture::crossland_criterion,
        [0, 1, 2, 3]
    );
    scalar!(
        FRACTURE,
        "sines_beta",
        rm_machdesign_sines_beta,
        rm::fracture::sines_beta,
        [0]
    );
    scalar!(
        FRACTURE,
        "crossland_alpha",
        rm_machdesign_crossland_alpha,
        rm::fracture::crossland_alpha,
        [0, 1]
    );
    Ok(())
}

extern "C" fn y_const(_a: f64) -> f64 {
    1.12
}

extern "C" fn y_edge(a: f64) -> f64 {
    1.12 + 2.0 * a
}

#[test]
fn paris_with_geometry_follows_the_callback_as_in_rust() {
    let d = null_mut();
    let (mut a, mut b) = (SENT, SENT);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_paris_cycles_with_geometry(
            1e-3,
            1e-2,
            1e8,
            1e-32,
            3.0,
            null(),
            64,
            Some(y_const),
            &raw mut a,
            d,
        )
    };
    assert_eq!(st, 0);
    let r =
        rm::fracture::paris_cycles_with_geometry(1e-3, 1e-2, 1e8, 1e-32, 3.0, None, 64, |_| 1.12)
            .unwrap();
    assert_eq!(a.to_bits(), r.to_bits());
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_paris_cycles_with_geometry(
            1e-3,
            1e-2,
            1e8,
            1e-32,
            3.0,
            null(),
            64,
            Some(y_edge),
            &raw mut b,
            d,
        )
    };
    assert_eq!(st, 0);
    let r = rm::fracture::paris_cycles_with_geometry(1e-3, 1e-2, 1e8, 1e-32, 3.0, None, 64, |x| {
        1.12 + 2.0 * x
    })
    .unwrap();
    assert_eq!(b.to_bits(), r.to_bits());
    assert_ne!(a, b);
}

#[test]
fn paris_geometry_refuses_bad_inputs() {
    let d = null_mut();
    // kic given: an end length at or above the critical length is refused as in Rust
    let kic = 5e7;
    let rust =
        rm::fracture::paris_cycles_with_geometry(1e-3, 0.5, 1e8, 1e-32, 3.0, Some(kic), 64, |_| {
            1.12
        });
    let mut c = SENT;
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_paris_cycles_with_geometry(
            1e-3,
            0.5,
            1e8,
            1e-32,
            3.0,
            &raw const kic,
            64,
            Some(y_const),
            &raw mut c,
            d,
        )
    };
    assert!(rust.is_err() && st != 0 && c.to_bits() == SENT.to_bits());
    // null callback, bad number
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_paris_cycles_with_geometry(
            1e-3,
            1e-2,
            1e8,
            1e-32,
            3.0,
            null(),
            64,
            None,
            &raw mut c,
            d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_NULL_POINTER);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_paris_cycles_with_geometry(
            f64::NAN,
            1e-2,
            1e8,
            1e-32,
            3.0,
            null(),
            64,
            Some(y_const),
            &raw mut c,
            d,
        )
    };
    assert_ne!(st, 0);
    assert_eq!(c.to_bits(), SENT.to_bits());
}

#[test]
fn joint_calls_replay_reference_rows() -> TestResult {
    scalar!(
        JOINT,
        "rect_rn",
        rm_machdesign_neutral_radius_rectangle,
        rm::joint::neutral_radius_rectangle,
        [0, 1]
    );
    scalar!(
        JOINT,
        "circle_rn",
        rm_machdesign_neutral_radius_circle,
        rm::joint::neutral_radius_circle,
        [0, 1]
    );
    scalar!(
        JOINT,
        "trap_rn",
        rm_machdesign_neutral_radius_trapezoid,
        rm::joint::neutral_radius_trapezoid,
        [0, 1, 2, 3]
    );
    scalar!(
        JOINT,
        "t_rn",
        rm_machdesign_neutral_radius_t_section,
        rm::joint::neutral_radius_t_section,
        [0, 1, 2, 3, 4]
    );
    scalar!(
        JOINT,
        "rect_e",
        rm_machdesign_curved_beam_eccentricity_rectangle,
        rm::joint::curved_beam_eccentricity_rectangle,
        [0, 1]
    );
    scalar!(
        JOINT,
        "circle_e",
        rm_machdesign_curved_beam_eccentricity_circle,
        rm::joint::curved_beam_eccentricity_circle,
        [0, 1]
    );
    scalar!(
        JOINT,
        "fit_p",
        rm_machdesign_interference_fit_pressure,
        rm::joint::interference_fit_pressure,
        [0, 1, 2, 3, 4, 5, 6, 7]
    );
    scalar!(
        JOINT,
        "screw_raise",
        rm_machdesign_power_screw_raise_torque,
        rm::joint::power_screw_raise_torque,
        [0, 1, 2, 3, 4, 5, 6]
    );
    Ok(())
}

#[test]
fn joint_calls_replay_reference_rows_2() -> TestResult {
    scalar!(
        JOINT,
        "screw_lower",
        rm_machdesign_power_screw_lower_torque,
        rm::joint::power_screw_lower_torque,
        [0, 1, 2, 3, 4, 5, 6]
    );
    scalar!(
        JOINT,
        "screw_eff",
        rm_machdesign_power_screw_efficiency,
        rm::joint::power_screw_efficiency,
        [0, 1, 2]
    );
    scalar!(
        JOINT,
        "clutch_wear",
        rm_machdesign_clutch_torque_uniform_wear,
        rm::joint::clutch_torque_uniform_wear,
        [0, 1, 2, 3, 4]
    );
    scalar!(
        JOINT,
        "clutch_pressure",
        rm_machdesign_clutch_torque_uniform_pressure,
        rm::joint::clutch_torque_uniform_pressure,
        [0, 1, 2, 3, 4]
    );
    for (prefix, at) in [("curved_inner", 0), ("curved_outer", 1)] {
        replay(
            JOINT,
            prefix,
            at,
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            |x, o| unsafe {
                let (a, b) = o.f.split_at_mut(1);
                rm_machdesign_curved_beam_stress(
                    x[0],
                    x[1],
                    x[2],
                    x[3],
                    x[4],
                    x[5],
                    x[6],
                    &raw mut a[0],
                    &raw mut b[0],
                    null_mut(),
                )
            },
            |x| {
                let r = rm::joint::curved_beam_stress(x[0], x[1], x[2], x[3], x[4], x[5], x[6])?;
                Ok((vec![r.inner, r.outer], vec![]))
            },
        )?;
    }
    // cap0 holds the axial force and cap1 the torque
    Ok(())
}

#[test]
fn joint_calls_replay_reference_rows_3() -> TestResult {
    for (id, at) in [("cap0", 0), ("cap1", 1)] {
        let data: String = JOINT
            .lines()
            .filter(|l| l.starts_with(id))
            .flat_map(|l| [l, "\n"])
            .collect();
        replay(
            &data,
            "cap",
            at,
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            |x, o| unsafe {
                let (a, b) = o.f.split_at_mut(1);
                rm_machdesign_interference_fit_capacity(
                    x[0],
                    x[1],
                    x[2],
                    x[3],
                    &raw mut a[0],
                    &raw mut b[0],
                    null_mut(),
                )
            },
            |x| {
                let r = rm::joint::interference_fit_capacity(x[0], x[1], x[2], x[3])?;
                Ok((vec![r.axial_force, r.torque], vec![]))
            },
        )?;
    }
    // fit_s{k}{n}: output k of case n
    for k in 0..5 {
        let data: String = JOINT
            .lines()
            .filter(|l| l.starts_with(&format!("fit_s{k}")))
            .flat_map(|l| [l, "\n"])
            .collect();
        replay(
            &data,
            "fit_s",
            k,
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            |x, o| unsafe {
                let p = o.f.as_mut_ptr();
                rm_machdesign_interference_fit_stresses(
                    x[0],
                    x[1],
                    x[2],
                    x[3],
                    x[4],
                    x[5],
                    x[6],
                    x[7],
                    p,
                    p.wrapping_add(1),
                    p.wrapping_add(2),
                    p.wrapping_add(3),
                    p.wrapping_add(4),
                    null_mut(),
                )
            },
            |x| {
                let r = rm::joint::interference_fit_stresses(
                    x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7],
                )?;
                Ok((
                    vec![
                        r.pressure,
                        r.hub_contact_hoop,
                        r.hub_outer_hoop,
                        r.shaft_contact_hoop,
                        r.shaft_bore_hoop,
                    ],
                    vec![],
                ))
            },
        )?;
    }
    Ok(())
}

fn welds_of(row: &[f64]) -> TestResult<Vec<Weld>> {
    row.get(6..)
        .ok_or("short weld fixture")?
        .chunks(5)
        .map(|chunk| {
            let [x1, y1, x2, y2, leg] = chunk else {
                return Err("short weld record".into());
            };
            Ok(Weld {
                x1: *x1,
                y1: *y1,
                x2: *x2,
                y2: *y2,
                leg: *leg,
            })
        })
        .collect()
}

fn c_welds(w: &[Weld]) -> Vec<rm_machdesign_weld> {
    w.iter()
        .map(|w| rm_machdesign_weld {
            x1_m: w.x1,
            y1_m: w.y1,
            x2_m: w.x2,
            y2_m: w.y2,
            leg_m: w.leg,
        })
        .collect()
}

#[test]
fn weld_group_replays_reference_rows_and_refuses_bad_input() -> TestResult {
    let d = null_mut();
    for (x, w) in rows(JOINT, "weld")? {
        let welds = welds_of(&x)?;
        let cw = c_welds(&welds);
        let r = rm::joint::fillet_weld_group_stress(&welds, [x[0], x[1], x[2]], [x[3], x[4]], x[5])
            .unwrap();
        let mut f = [SENT; 9];
        let mut idx = SENT_I;
        let p = f.as_mut_ptr();
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        let st = unsafe {
            rm_machdesign_fillet_weld_group_stress(
                cw.as_ptr(),
                cw.len(),
                x[0],
                x[1],
                x[2],
                x[3],
                x[4],
                x[5],
                p,
                p.wrapping_add(1),
                p.wrapping_add(2),
                p.wrapping_add(3),
                p.wrapping_add(4),
                p.wrapping_add(5),
                p.wrapping_add(6),
                p.wrapping_add(7),
                p.wrapping_add(8),
                &raw mut idx,
                d,
            )
        };
        assert_eq!(st, 0);
        let want = [
            r.centroid.0,
            r.centroid.1,
            r.area,
            r.i_xx,
            r.i_yy,
            r.i_xy,
            r.max_stress,
            r.point.0,
            r.point.1,
        ];
        for (a, b) in f.iter().zip(want) {
            assert_eq!(a.to_bits(), b.to_bits());
        }
        assert_eq!(usize::try_from(idx).unwrap(), r.weld);
        assert!((r.max_stress - w).abs() <= 1e-9 * w.abs());
    }
    Ok(())
}
#[test]
fn weld_group_refuses_bad_input() -> TestResult {
    for (x, _) in rows(JOINT, "weld")? {
        let welds = welds_of(&x)?;
        let cw = c_welds(&welds);
        // a NaN force, an empty list and a null list are refused; the outputs stay
        let mut g = [SENT; 9];
        let mut i2 = SENT_I;
        let q = g.as_mut_ptr();
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        let call = |wp: *const rm_machdesign_weld, n: usize, fx: f64, q: *mut f64, i2: &mut i32| unsafe {
            rm_machdesign_fillet_weld_group_stress(
                wp,
                n,
                fx,
                x[1],
                x[2],
                x[3],
                x[4],
                x[5],
                q,
                q.wrapping_add(1),
                q.wrapping_add(2),
                q.wrapping_add(3),
                q.wrapping_add(4),
                q.wrapping_add(5),
                q.wrapping_add(6),
                q.wrapping_add(7),
                q.wrapping_add(8),
                i2,
                null_mut(),
            )
        };
        assert_eq!(
            call(cw.as_ptr(), cw.len(), f64::NAN, q, &mut i2),
            RM_MACHDESIGN_NOT_FINITE
        );
        assert_eq!(
            call(cw.as_ptr(), 0, x[0], q, &mut i2),
            RM_MACHDESIGN_OUT_OF_RANGE
        );
        assert_eq!(
            call(null(), 1, x[0], q, &mut i2),
            RM_MACHDESIGN_NULL_POINTER
        );
        assert!(g.iter().all(|v| v.to_bits() == SENT.to_bits()) && i2 == SENT_I);
    }
    Ok(())
}

#[test]
fn self_locking_and_clutch_refuse_bad_input() {
    let d = null_mut();
    let mut v = SENT_I;
    for (mu, want) in [(0.5, true), (0.001, false)] {
        let r =
            rm::joint::power_screw_self_locking(0.023, 0.004, mu, 0.253_072_741_539_177_8).unwrap();
        assert_eq!(r, want);
        assert_eq!(
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            unsafe {
                rm_machdesign_power_screw_self_locking(
                    0.023,
                    0.004,
                    mu,
                    0.253_072_741_539_177_8,
                    &raw mut v,
                    d,
                )
            },
            0
        );
        assert_eq!(v, i32::from(r));
    }
    v = SENT_I;
    assert_ne!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe {
            rm_machdesign_power_screw_self_locking(f64::NAN, 0.004, 0.1, 0.25, &raw mut v, d)
        },
        0
    );
    assert_eq!(
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_power_screw_self_locking(0.023, 0.004, 0.1, 0.25, null_mut(), d) },
        RM_MACHDESIGN_NULL_POINTER
    );
    assert_eq!(v, SENT_I);
}
