//! The C calls with uncertainty: replay of the reference files with the bits of the Rust call, warnings,
//! cases that are not available, exact inputs, and the table against the public functions of the crate.

use ricemath_machdesign::{bolt, drive, fatigue, fracture, joint, spring, stress};
use ricemath_machdesign_capi::*;
use std::collections::BTreeSet;
use std::fs;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn detail() -> rm_machdesign_detail {
    rm_machdesign_detail {
        kind: -1,
        argument: core::ptr::null(),
        argument_len: 0,
        reason: core::ptr::null(),
        reason_len: 0,
        line: 0,
        start: 0,
        end: 0,
    }
}

fn blank() -> rm_machdesign_uncertain {
    rm_machdesign_uncertain {
        value: -1.0,
        std_dev: -1.0,
        warning_kind: -1,
        warning_input: core::ptr::null(),
        warning_input_len: 0,
    }
}

fn rows(data: &str, name: &str) -> TestResult<Vec<Vec<f64>>> {
    data.lines()
        .filter(|l| {
            l.split('\t')
                .next()
                .is_some_and(|id| id.trim_end_matches(|c: char| c.is_ascii_digit()) == name)
        })
        .map(|l| {
            l.split('\t')
                .nth(1)
                .ok_or("missing fixture input")?
                .split(',')
                .map(|x| x.parse().map_err(Into::into))
                .collect()
        })
        .collect()
}

/// A correlation matrix that is not the identity: 0.3 between each pair of the first two inputs.
fn corr(n: usize) -> TestResult<Vec<f64>> {
    let mut m = vec![0.0; n * n];
    for i in 0..n {
        *m.get_mut(i * n + i).ok_or("short correlation matrix")? = 1.0;
    }
    if n > 1 {
        *m.get_mut(1).ok_or("short correlation matrix")? = 0.3;
        *m.get_mut(n).ok_or("short correlation matrix")? = 0.3;
    }
    Ok(m)
}

macro_rules! replay {
    ($data:expr, $row:literal, $m:ident, $name:ident, $n:literal, $c_u:ident, $c_p:ident) => {{
        let r = rows($data, $row)?;
        assert!(!r.is_empty(), "{}", $row);
        for x in r {
            let v: [f64; $n] = x.clone().try_into().unwrap();
            let z = [0.0; $n];
            let sd: [f64; $n] = core::array::from_fn(|i| v[i].abs() * 0.01);
            let mut c = corr($n)?;
            let c2: [[f64; $n]; $n] =
                core::array::from_fn(|i| core::array::from_fn(|j| c[i * $n + j]));
            // exact inputs, no correlation
            let mut out = blank();
            let mut g = [0.0; $n];
            let mut d = detail();
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            let st = unsafe {
                $c_p(
                    v.as_ptr(),
                    z.as_ptr(),
                    core::ptr::null(),
                    &mut out,
                    g.as_mut_ptr(),
                    &mut d,
                )
            };
            let want = $m::$name(&v, &z, None);
            check(st, &out, &g, want, &d, $row);
            // correlated inputs
            let mut out = blank();
            let mut g = [0.0; $n];
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            let st = unsafe {
                $c_p(
                    v.as_ptr(),
                    sd.as_ptr(),
                    c.as_ptr(),
                    &mut out,
                    g.as_mut_ptr(),
                    &mut d,
                )
            };
            let want = $m::$name(&v, &sd, Some(&c2));
            check(st, &out, &g, want, &d, $row);
            c.clear();
            // the _u call: independent inputs
            let m: Vec<rm_machdesign_measured> = (0..$n)
                .map(|i| rm_machdesign_measured {
                    value: v[i],
                    std_dev: sd[i],
                })
                .collect();
            let mut out = blank();
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            let st = unsafe { $c_u(m.as_ptr(), &mut out, &mut d) };
            let want = $m::$name(&v, &sd, None);
            let mut g2 = [0.0; $n];
            if let Ok(p) = &want {
                g2 = p.gradient;
            }
            check(st, &out, &g2, want, &d, $row);
        }
    }};
}

fn check<const N: usize>(
    st: i32,
    out: &rm_machdesign_uncertain,
    g: &[f64; N],
    want: Result<ricemath_machdesign::Propagated<f64, N>, ricemath_machdesign::UncertainError>,
    d: &rm_machdesign_detail,
    row: &str,
) {
    if let Ok(p) = want {
        assert_eq!(st, RM_MACHDESIGN_OK, "{row}");
        assert_eq!(out.value.to_bits(), p.output.value.to_bits(), "{row}");
        assert_eq!(out.std_dev.to_bits(), p.output.std_dev.to_bits(), "{row}");
        for i in 0..N {
            assert_eq!(g[i].to_bits(), p.gradient[i].to_bits(), "{row}[{i}]");
        }
        assert_eq!(
            out.warning_kind != RM_MACHDESIGN_WARNING_NONE,
            p.output.warning.is_some(),
            "{row}"
        );
    } else {
        assert!(st != RM_MACHDESIGN_OK, "{row}");
        assert_eq!(d.kind, st);
        assert_eq!(out.warning_kind, -1, "outputs stay as they were");
    }
}

const DRIVE: &str = include_str!("../../tests/data/mach_drive.tsv");
const FRACTURE: &str = include_str!("../../tests/data/mach_fracture.tsv");
const JOINT: &str = include_str!("../../tests/data/mach_joint.tsv");
const STRESS: &str = include_str!("../../tests/data/stress.tsv");

#[test]
fn drive_rows_have_the_bits_of_the_rust_call() -> TestResult {
    replay!(
        DRIVE,
        "shaft_goodman",
        drive,
        shaft_diameter_de_goodman_propagate,
        9,
        rm_machdesign_shaft_diameter_de_goodman_u,
        rm_machdesign_shaft_diameter_de_goodman_propagate
    );
    replay!(
        DRIVE,
        "shaft_elliptic",
        drive,
        shaft_diameter_de_elliptic_propagate,
        9,
        rm_machdesign_shaft_diameter_de_elliptic_u,
        rm_machdesign_shaft_diameter_de_elliptic_propagate
    );
    replay!(
        DRIVE,
        "shaft_safety_goodman",
        drive,
        shaft_safety_factor_de_goodman_propagate,
        9,
        rm_machdesign_shaft_safety_factor_de_goodman_u,
        rm_machdesign_shaft_safety_factor_de_goodman_propagate
    );
    replay!(
        DRIVE,
        "shaft_safety_elliptic",
        drive,
        shaft_safety_factor_de_elliptic_propagate,
        9,
        rm_machdesign_shaft_safety_factor_de_elliptic_u,
        rm_machdesign_shaft_safety_factor_de_elliptic_propagate
    );
    replay!(
        DRIVE,
        "gear_bending",
        drive,
        gear_tooth_bending_stress_propagate,
        5,
        rm_machdesign_gear_tooth_bending_stress_u,
        rm_machdesign_gear_tooth_bending_stress_propagate
    );
    Ok(())
}

#[test]
fn drive_rows_have_the_bits_of_the_rust_call_more() -> TestResult {
    replay!(
        DRIVE,
        "gear_contact",
        drive,
        gear_tooth_contact_stress_propagate,
        7,
        rm_machdesign_gear_tooth_contact_stress_u,
        rm_machdesign_gear_tooth_contact_stress_propagate
    );
    replay!(
        DRIVE,
        "elastic",
        drive,
        elastic_coefficient_propagate,
        4,
        rm_machdesign_elastic_coefficient_u,
        rm_machdesign_elastic_coefficient_propagate
    );
    replay!(
        DRIVE,
        "bearing_load",
        drive,
        bearing_equivalent_radial_load_propagate,
        5,
        rm_machdesign_bearing_equivalent_radial_load_u,
        rm_machdesign_bearing_equivalent_radial_load_propagate
    );
    replay!(
        DRIVE,
        "bearing_life",
        drive,
        bearing_l10_life_propagate,
        3,
        rm_machdesign_bearing_l10_life_u,
        rm_machdesign_bearing_l10_life_propagate
    );
    replay!(
        DRIVE,
        "bearing_hours",
        drive,
        bearing_l10_hours_propagate,
        4,
        rm_machdesign_bearing_l10_hours_u,
        rm_machdesign_bearing_l10_hours_propagate
    );
    Ok(())
}

#[test]
fn fracture_rows_have_the_bits_of_the_rust_call() -> TestResult {
    replay!(
        FRACTURE,
        "notch_factor",
        fracture,
        fatigue_notch_factor_propagate,
        2,
        rm_machdesign_fatigue_notch_factor_u,
        rm_machdesign_fatigue_notch_factor_propagate
    );
    replay!(
        FRACTURE,
        "peterson",
        fracture,
        notch_sensitivity_peterson_propagate,
        2,
        rm_machdesign_notch_sensitivity_peterson_u,
        rm_machdesign_notch_sensitivity_peterson_propagate
    );
    replay!(
        FRACTURE,
        "neuber",
        fracture,
        notch_sensitivity_neuber_propagate,
        2,
        rm_machdesign_notch_sensitivity_neuber_u,
        rm_machdesign_notch_sensitivity_neuber_propagate
    );
    replay!(
        FRACTURE,
        "intensity",
        fracture,
        mode_i_stress_intensity_propagate,
        3,
        rm_machdesign_mode_i_stress_intensity_u,
        rm_machdesign_mode_i_stress_intensity_propagate
    );
    replay!(
        FRACTURE,
        "critical",
        fracture,
        critical_crack_length_propagate,
        3,
        rm_machdesign_critical_crack_length_u,
        rm_machdesign_critical_crack_length_propagate
    );
    Ok(())
}

#[test]
fn fracture_rows_have_the_bits_of_the_rust_call_more() -> TestResult {
    replay!(
        FRACTURE,
        "c_si",
        fracture,
        paris_c_to_si_propagate,
        2,
        rm_machdesign_paris_c_to_si_u,
        rm_machdesign_paris_c_to_si_propagate
    );
    replay!(
        FRACTURE,
        "paris",
        fracture,
        paris_cycles_propagate,
        6,
        rm_machdesign_paris_cycles_u,
        rm_machdesign_paris_cycles_propagate
    );
    replay!(
        FRACTURE,
        "sines",
        fracture,
        sines_criterion_propagate,
        4,
        rm_machdesign_sines_criterion_u,
        rm_machdesign_sines_criterion_propagate
    );
    replay!(
        FRACTURE,
        "crossland",
        fracture,
        crossland_criterion_propagate,
        4,
        rm_machdesign_crossland_criterion_u,
        rm_machdesign_crossland_criterion_propagate
    );
    replay!(
        FRACTURE,
        "sines_beta",
        fracture,
        sines_beta_propagate,
        1,
        rm_machdesign_sines_beta_u,
        rm_machdesign_sines_beta_propagate
    );
    replay!(
        FRACTURE,
        "crossland_alpha",
        fracture,
        crossland_alpha_propagate,
        2,
        rm_machdesign_crossland_alpha_u,
        rm_machdesign_crossland_alpha_propagate
    );
    Ok(())
}

#[test]
fn joint_rows_have_the_bits_of_the_rust_call() -> TestResult {
    replay!(
        JOINT,
        "rect_rn",
        joint,
        neutral_radius_rectangle_propagate,
        2,
        rm_machdesign_neutral_radius_rectangle_u,
        rm_machdesign_neutral_radius_rectangle_propagate
    );
    replay!(
        JOINT,
        "circle_rn",
        joint,
        neutral_radius_circle_propagate,
        2,
        rm_machdesign_neutral_radius_circle_u,
        rm_machdesign_neutral_radius_circle_propagate
    );
    replay!(
        JOINT,
        "trap_rn",
        joint,
        neutral_radius_trapezoid_propagate,
        4,
        rm_machdesign_neutral_radius_trapezoid_u,
        rm_machdesign_neutral_radius_trapezoid_propagate
    );
    replay!(
        JOINT,
        "t_rn",
        joint,
        neutral_radius_t_section_propagate,
        5,
        rm_machdesign_neutral_radius_t_section_u,
        rm_machdesign_neutral_radius_t_section_propagate
    );
    replay!(
        JOINT,
        "rect_e",
        joint,
        curved_beam_eccentricity_rectangle_propagate,
        2,
        rm_machdesign_curved_beam_eccentricity_rectangle_u,
        rm_machdesign_curved_beam_eccentricity_rectangle_propagate
    );
    replay!(
        JOINT,
        "circle_e",
        joint,
        curved_beam_eccentricity_circle_propagate,
        2,
        rm_machdesign_curved_beam_eccentricity_circle_u,
        rm_machdesign_curved_beam_eccentricity_circle_propagate
    );
    Ok(())
}

#[test]
fn joint_rows_have_the_bits_of_the_rust_call_more() -> TestResult {
    replay!(
        JOINT,
        "fit_p",
        joint,
        interference_fit_pressure_propagate,
        8,
        rm_machdesign_interference_fit_pressure_u,
        rm_machdesign_interference_fit_pressure_propagate
    );
    replay!(
        JOINT,
        "screw_raise",
        joint,
        power_screw_raise_torque_propagate,
        7,
        rm_machdesign_power_screw_raise_torque_u,
        rm_machdesign_power_screw_raise_torque_propagate
    );
    replay!(
        JOINT,
        "screw_lower",
        joint,
        power_screw_lower_torque_propagate,
        7,
        rm_machdesign_power_screw_lower_torque_u,
        rm_machdesign_power_screw_lower_torque_propagate
    );
    replay!(
        JOINT,
        "screw_eff",
        joint,
        power_screw_efficiency_propagate,
        3,
        rm_machdesign_power_screw_efficiency_u,
        rm_machdesign_power_screw_efficiency_propagate
    );
    replay!(
        JOINT,
        "clutch_wear",
        joint,
        clutch_torque_uniform_wear_propagate,
        5,
        rm_machdesign_clutch_torque_uniform_wear_u,
        rm_machdesign_clutch_torque_uniform_wear_propagate
    );
    replay!(
        JOINT,
        "clutch_pressure",
        joint,
        clutch_torque_uniform_pressure_propagate,
        5,
        rm_machdesign_clutch_torque_uniform_pressure_u,
        rm_machdesign_clutch_torque_uniform_pressure_propagate
    );
    Ok(())
}

#[test]
fn stress_rows_have_the_bits_of_the_rust_call() -> TestResult {
    replay!(
        STRESS,
        "von_mises_stress",
        stress,
        von_mises_stress_propagate,
        6,
        rm_machdesign_von_mises_stress_u,
        rm_machdesign_von_mises_stress_propagate
    );
    replay!(
        STRESS,
        "von_mises_safety_factor",
        stress,
        von_mises_safety_factor_propagate,
        7,
        rm_machdesign_von_mises_safety_factor_u,
        rm_machdesign_von_mises_safety_factor_propagate
    );
    replay!(
        STRESS,
        "octahedral_shear_stress",
        stress,
        octahedral_shear_stress_propagate,
        3,
        rm_machdesign_octahedral_shear_stress_u,
        rm_machdesign_octahedral_shear_stress_propagate
    );
    replay!(
        STRESS,
        "tresca_stress",
        stress,
        tresca_stress_propagate,
        3,
        rm_machdesign_tresca_stress_u,
        rm_machdesign_tresca_stress_propagate
    );
    Ok(())
}

#[test]
fn stress_rows_have_the_bits_of_the_rust_call_more() -> TestResult {
    replay!(
        STRESS,
        "tresca_safety_factor",
        stress,
        tresca_safety_factor_propagate,
        4,
        rm_machdesign_tresca_safety_factor_u,
        rm_machdesign_tresca_safety_factor_propagate
    );
    replay!(
        STRESS,
        "max_normal_stress_safety_factor",
        stress,
        max_normal_stress_safety_factor_propagate,
        4,
        rm_machdesign_max_normal_stress_safety_factor_u,
        rm_machdesign_max_normal_stress_safety_factor_propagate
    );
    replay!(
        STRESS,
        "coulomb_mohr_safety_factor",
        stress,
        coulomb_mohr_safety_factor_propagate,
        4,
        rm_machdesign_coulomb_mohr_safety_factor_u,
        rm_machdesign_coulomb_mohr_safety_factor_propagate
    );
    replay!(
        STRESS,
        "modified_mohr_safety_factor",
        stress,
        modified_mohr_safety_factor_propagate,
        4,
        rm_machdesign_modified_mohr_safety_factor_u,
        rm_machdesign_modified_mohr_safety_factor_propagate
    );
    Ok(())
}

#[test]
fn a_seam_gives_a_warning_field_and_no_error() -> TestResult {
    // The values of the Rust test `seam_gives_near_limit`: a 100 / -100 stress pair with standard deviation 5.
    let m = |value, std_dev| rm_machdesign_measured { value, std_dev };
    let inputs = [m(100.0, 5.0), m(-100.0, 5.0), m(200.0, 0.0), m(800.0, 0.0)];
    let mut out = blank();
    let mut d = detail();
    let st =
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_modified_mohr_safety_factor_u(inputs.as_ptr(), &raw mut out, &raw mut d) };
    assert_eq!(st, RM_MACHDESIGN_OK);
    assert_eq!(out.warning_kind, RM_MACHDESIGN_WARNING_NEAR_LIMIT);
    assert!(!out.warning_input.is_null() && out.warning_input_len > 0);
    // The seam at zero mean stress of the fatigue line.
    let inputs = [m(100e6, 0.0), m(1e6, 1e6), m(200e6, 0.0), m(600e6, 0.0)];
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe { rm_machdesign_modified_goodman_u(inputs.as_ptr(), &raw mut out, &raw mut d) };
    assert_eq!(st, RM_MACHDESIGN_OK);
    assert_eq!(out.warning_kind, RM_MACHDESIGN_WARNING_NEAR_LIMIT);
    // SAFETY: the successful C call returned a static string with this length.
    let name = unsafe { core::slice::from_raw_parts(out.warning_input, out.warning_input_len) };
    assert_eq!(name, b"sm");
    // Far from the seam: no warning.
    let inputs = [m(100e6, 0.0), m(100e6, 1e6), m(200e6, 0.0), m(600e6, 0.0)];
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe { rm_machdesign_modified_goodman_u(inputs.as_ptr(), &raw mut out, &raw mut d) };
    assert_eq!(st, RM_MACHDESIGN_OK);
    assert_eq!(out.warning_kind, RM_MACHDESIGN_WARNING_NONE);
    assert!(out.warning_input.is_null());
    Ok(())
}

#[test]
fn an_output_that_is_not_available_has_its_status_and_reason() -> TestResult {
    let v = [0.0; 6];
    let v7 = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 350e6];
    let _ = v;
    let s = [0.0; 7];
    let mut out = blank();
    let mut g = [5.0; 7];
    let mut d = detail();
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_von_mises_safety_factor_propagate(
            v7.as_ptr(),
            s.as_ptr(),
            core::ptr::null(),
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_UNAVAILABLE);
    assert_eq!(d.kind, RM_MACHDESIGN_UNAVAILABLE);
    // SAFETY: the successful C call returned a static string with this length.
    let reason = unsafe { core::slice::from_raw_parts(d.reason, d.reason_len) };
    assert_eq!(reason, b"no load");
    assert_eq!(out.warning_kind, -1, "the output stays as it was");
    assert_eq!(g, [5.0; 7]);
    Ok(())
}

#[test]
fn bad_standard_deviation_bad_correlation_and_null_pointers_have_statuses() -> TestResult {
    let v = [1.0e-4, 1.0e-4, 200e9, 0.01, 0.01];
    let mut s = [0.0; 5];
    s[0] = -1.0;
    let mut out = blank();
    let mut g = [0.0; 5];
    let mut d = detail();
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_bolt_stiffness_propagate(
            v.as_ptr(),
            s.as_ptr(),
            core::ptr::null(),
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_BAD_STD_DEV);
    let mut bad = corr(5)?;
    bad[1] = 0.5; // not symmetric
    let z = [0.0; 5];
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_bolt_stiffness_propagate(
            v.as_ptr(),
            z.as_ptr(),
            bad.as_ptr(),
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_BAD_CORRELATION);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_bolt_stiffness_propagate(
            core::ptr::null(),
            z.as_ptr(),
            core::ptr::null(),
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_NULL_POINTER);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_bolt_stiffness_propagate(
            v.as_ptr(),
            z.as_ptr(),
            core::ptr::null(),
            core::ptr::null_mut(),
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_NULL_POINTER);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe {
        rm_machdesign_bolt_stiffness_propagate(
            v.as_ptr(),
            z.as_ptr(),
            core::ptr::null(),
            &raw mut out,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_MACHDESIGN_NULL_POINTER);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe { rm_machdesign_bolt_stiffness_u(core::ptr::null(), &raw mut out, &raw mut d) };
    assert_eq!(st, RM_MACHDESIGN_NULL_POINTER);
    assert_eq!(out.warning_kind, -1);
    Ok(())
}

#[test]
fn an_exact_input_gives_the_value_of_the_plain_call() -> TestResult {
    let v = [1.0e-4, 1.0e-4, 200e9, 0.01, 0.01];
    let inputs: Vec<rm_machdesign_measured> = v
        .iter()
        .map(|&value| rm_machdesign_measured {
            value,
            std_dev: 0.0,
        })
        .collect();
    let mut out = blank();
    let mut d = detail();
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe { rm_machdesign_bolt_stiffness_u(inputs.as_ptr(), &raw mut out, &raw mut d) };
    assert_eq!(st, RM_MACHDESIGN_OK);
    let plain = bolt::bolt_stiffness(v[0], v[1], v[2], v[3], v[4]).unwrap();
    let mut c_plain = 0.0;
    let st =
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        unsafe { rm_machdesign_bolt_stiffness(v[0], v[1], v[2], v[3], v[4], &raw mut c_plain, &raw mut d) };
    assert_eq!(st, RM_MACHDESIGN_OK);
    assert_eq!(out.value.to_bits(), plain.to_bits());
    assert_eq!(c_plain.to_bits(), plain.to_bits());
    assert_eq!(out.std_dev, 0.0);
    Ok(())
}

/// Names `x` of each `x_propagate` that the source files of the crate define (a function or a macro argument).
fn crate_forms() -> TestResult<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for f in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../src"))? {
        let path = f?.path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text = fs::read_to_string(path)?;
        for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if let Some(n) = word.strip_suffix("_propagate") {
                if !n.is_empty() && n != "name" {
                    names.insert(n.to_string());
                }
            }
        }
    }
    Ok(names)
}

/// Forms with another shape: `tools/gen_capi_uncertain.py` names each one in `OPEN` with its reason.
fn open_forms() -> TestResult<BTreeSet<String>> {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tools/gen_capi_uncertain.py"
    ))?;
    let start = text.find("OPEN = {").ok_or("missing OPEN table")?;
    let body = &text[start
        ..text[start..]
            .find("\n}\n")
            .ok_or("missing end of OPEN table")?
            + start];
    Ok(body
        .lines()
        .skip(1)
        .filter_map(|l| l.trim().strip_prefix('"').and_then(|r| r.split('"').next()))
        .map(str::to_string)
        .collect())
}

#[test]
fn the_table_equals_the_public_forms_of_the_crate() -> TestResult {
    let table: BTreeSet<String> = UNCERTAIN_TABLE
        .iter()
        .map(|(n, _)| (*n).to_string())
        .collect();
    assert_eq!(
        table.len(),
        UNCERTAIN_TABLE.len(),
        "a name twice in the table"
    );
    let open = open_forms()?;
    assert!(table.is_disjoint(&open));
    let all = crate_forms()?;
    let known: BTreeSet<String> = table.union(&open).cloned().collect();
    let missing: Vec<_> = all.difference(&known).collect();
    assert!(
        missing.is_empty(),
        "forms not in the table and not open: {missing:?}"
    );
    // a name in the table or in OPEN that the crate does not have (a form without `_propagate` is allowed in OPEN)
    let gone: Vec<_> = table.difference(&all).collect();
    assert!(
        gone.is_empty(),
        "table names that the crate lacks: {gone:?}"
    );
    // each table form has both exports in the header
    let header = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/include/ricemath_machdesign.h"
    ))
    .unwrap();
    for n in &table {
        assert!(header.contains(&format!("rm_machdesign_{n}_u(")), "{n}_u");
        assert!(
            header.contains(&format!("rm_machdesign_{n}_propagate(")),
            "{n}_propagate"
        );
    }
    Ok(())
}

#[test]
fn the_unused_modules_are_linked() -> TestResult {
    // The module imports keep the replay macros short; this line keeps them used.
    let _ = (
        fatigue::modified_goodman,
        spring::helical_spring_stress,
        stress::tresca_stress,
    );
    Ok(())
}
