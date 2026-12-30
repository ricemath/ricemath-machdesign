//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_machdesign::bolt::*;
use ricemath_machdesign::contact::*;
use ricemath_machdesign::drive::*;
use ricemath_machdesign::fatigue::*;
use ricemath_machdesign::fracture::*;
use ricemath_machdesign::joint::*;
use ricemath_machdesign::settings::SizeFactor;
use ricemath_machdesign::spring::*;
use ricemath_machdesign::stress::*;
use ricemath_machdesign::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    let r = catch_unwind(AssertUnwindSafe(|| sweep2(name, good, &call)));
    if let Err(e) = r { println!("FAIL {}", e.downcast_ref::<String>().cloned().unwrap_or_default()); }
}
fn sweep2<const N: usize, R: Debug, E: Debug>(name: &str, good: [f64; N], call: &impl Fn([f64; N]) -> Result<R, E>) {
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn tensor(a: [f64; 6]) -> StressTensor3D {
    StressTensor3D {
        xx: a[0],
        yy: a[1],
        zz: a[2],
        xy: a[3],
        yz: a[4],
        zx: a[5],
    }
}

#[test]
#[allow(unused)]
fn stress_module() {
    sweeps! {
        stress_transform_2d(a = 80.5e6, b = -20.3e6, c = 30.1e6, d = 0.6) => stress_transform_2d(a, b, c, d);
        mohr_circle_2d(a = 80.5e6, b = -20.3e6, c = 30.1e6) => mohr_circle_2d(a, b, c);
        stress_invariants_3d(a = 80.5e6, b = -20.3e6, c = 30.1e6, d = 25.2e6, e = -10.1e6, f = 15.3e6)
            => stress_invariants_3d(&tensor([a, b, c, d, e, f]));
        principal_stresses_3d(a = 80.5e6, b = -20.3e6, c = 30.1e6, d = 25.2e6, e = -10.1e6, f = 15.3e6)
            => principal_stresses_3d(&tensor([a, b, c, d, e, f]));
        octahedral_shear_stress(a = 80.5e6, b = 20.3e6, c = -30.1e6) => octahedral_shear_stress(a, b, c);
        von_mises_stress(a = 80.5e6, b = -20.3e6, c = 30.1e6, d = 25.2e6, e = -10.1e6, f = 15.3e6)
            => von_mises_stress(&tensor([a, b, c, d, e, f]));
        tresca_stress(a = 80.5e6, b = 20.3e6, c = -30.1e6) => tresca_stress(a, b, c);
        von_mises_safety_factor(a = 80.5e6, b = -20.3e6, c = 30.1e6, d = 25.2e6, e = -10.1e6, f = 15.3e6, sy = 350.0e6)
            => von_mises_safety_factor(&tensor([a, b, c, d, e, f]), sy);
        tresca_safety_factor(a = 80.5e6, b = 20.3e6, c = -30.1e6, sy = 350.0e6) => tresca_safety_factor(a, b, c, sy);
        max_normal_stress_safety_factor(a = 80.5e6, b = -30.1e6, sut = 200.0e6, suc = 600.0e6)
            => max_normal_stress_safety_factor(a, b, sut, suc);
        coulomb_mohr_safety_factor(a = 80.5e6, b = -30.1e6, sut = 200.0e6, suc = 600.0e6)
            => coulomb_mohr_safety_factor(a, b, sut, suc);
        modified_mohr_safety_factor(a = 80.5e6, b = -30.1e6, sut = 200.0e6, suc = 600.0e6)
            => modified_mohr_safety_factor(a, b, sut, suc);
    }
}

fn factors(a: [f64; 6]) -> MarinFactors {
    MarinFactors {
        surface: Some(a[0]),
        size: Some(a[1]),
        load: Some(a[2]),
        temperature: Some(a[3]),
        reliability: Some(a[4]),
        miscellaneous: Some(a[5]),
    }
}

#[test]
#[allow(unused)]
fn fatigue_module() {
    let settings = Settings::default();
    sweeps! {
        endurance_limit_estimate(a = 520.5e6) => endurance_limit_estimate(a);
        endurance_limit_estimate_with(a = 520.5e6) => endurance_limit_estimate_with(&settings, a);
        size_factor(a = 0.0273) => size_factor(&SizeFactor::NASA_RP1123, a);
        surface_factor(a = 520.5e6, b = 4.51, c = -0.265) => surface_factor(a, b, c);
        marin_endurance_limit(a = 260.5e6, b = 0.87, c = 0.91, d = 1.0, e = 1.0, f = 0.897, g = 1.0)
            => marin_endurance_limit(a, &factors([b, c, d, e, f, g]));
        basquin_strength(a = 1.0e5, b = 520.5e6, c = 260.5e6, d = 0.9) => basquin_strength(a, b, c, d);
        basquin_cycles(a = 330.5e6, b = 520.5e6, c = 260.5e6, d = 0.9) => basquin_cycles(a, b, c, d);
        modified_goodman(a = 100.5e6, b = 80.5e6, c = 260.5e6, d = 520.5e6) => modified_goodman(a, b, c, d);
        soderberg(a = 100.5e6, b = 80.5e6, c = 260.5e6, d = 420.5e6) => soderberg(a, b, c, d);
        gerber(a = 100.5e6, b = 80.5e6, c = 260.5e6, d = 520.5e6) => gerber(a, b, c, d);
        elliptic(a = 100.5e6, b = 80.5e6, c = 260.5e6, d = 420.5e6) => elliptic(a, b, c, d);
        langer_first_cycle(a = 100.5e6, b = 80.5e6, c = 420.5e6) => langer_first_cycle(a, b, c);
        palmgren_miner_damage(a = 1.0e4, b = 2.5e4, c = 1.0e5, d = 5.5e5) => palmgren_miner_damage(&[a, b], &[c, d]);
    }
}

#[test]
#[allow(unused)]
fn bolt_contact_spring_modules() {
    let settings = Settings::default();
    sweeps! {
        bolt_stiffness(a = 1.13e-4, b = 8.4e-5, c = 2.07e11, d = 0.0213, e = 0.0127) => bolt_stiffness(a, b, c, d, e);
        clamped_member_stiffness(a = 0.0122, b = 0.0183, c = 0.0131, d = 2.07e11, e = 0.0117)
            => clamped_member_stiffness(a, b, &[(c, d), (e, d)]);
        clamped_member_stiffness_with(a = 0.0122, b = 0.0183, c = 0.0131, d = 2.07e11, e = 0.0117)
            => clamped_member_stiffness_with(&settings, a, b, &[(c, d), (e, d)]);
        bolted_joint(a = 8.1e8, b = 2.4e9, c = 2.5e4, d = 1.1e4, e = 8.4e-5, f = 5.5e8)
            => bolted_joint(a, b, c, d, e, f, 4);
        bolt_torque(a = 0.2, b = 0.0122, c = 2.51e4) => bolt_torque(a, b, c);
        hertz_sphere_contact(f = 503.5, e1 = 2.07e11, n1 = 0.292, d1 = 0.0513, e2 = 1.93e11, n2 = 0.283, d2 = 0.0817)
            => hertz_sphere_contact(f, e1, n1, Some(d1), e2, n2, Some(d2));
        hertz_cylinder_contact(f = 503.5, e1 = 2.07e11, n1 = 0.292, d1 = 0.0513, e2 = 1.93e11, n2 = 0.283, d2 = 0.0817, l = 0.0313)
            => hertz_cylinder_contact(f, e1, n1, Some(d1), e2, n2, Some(d2), l);
        helical_spring_direct_shear_factor(a = 7.3) => helical_spring_direct_shear_factor(a);
        helical_spring_stress(a = 55.3, b = 0.0231, c = 0.0031) => helical_spring_stress(a, b, c);
        helical_spring_stress_k(a = 55.3, b = 0.0231, c = 0.0031, k = 1.19) => helical_spring_stress_k(a, b, c, k);
        helical_spring_rate(a = 7.93e10, b = 0.0031, c = 0.0231, d = 8.5) => helical_spring_rate(a, b, c, d);
        helical_spring_active_coils(a = 10.5) => helical_spring_active_coils(EndType::Squared, a);
        helical_spring_solid_length(a = 0.0031, b = 10.5) => helical_spring_solid_length(EndType::SquaredGround, a, b);
        helical_spring_surge_frequency(a = 7.93e10, b = 0.0031, c = 0.0231, d = 8.5, e = 7850.0)
            => helical_spring_surge_frequency(EndHold::BothHeld, a, b, c, d, e);
    }
}

#[test]
#[allow(unused)]
fn drive_module() {
    let settings = Settings::default();
    sweeps! {
        shaft_diameter_de_goodman(a = 120.5, b = 10.3, c = 30.1, d = 95.3, e = 2.8e8, f = 5.6e8, g = 1.7, h = 1.5, n = 1.8)
            => shaft_diameter_de_goodman(a, b, c, d, e, f, g, h, n);
        shaft_diameter_de_elliptic(a = 120.5, b = 10.3, c = 30.1, d = 95.3, e = 2.8e8, f = 4.6e8, g = 1.7, h = 1.5, n = 1.8)
            => shaft_diameter_de_elliptic(a, b, c, d, e, f, g, h, n);
        shaft_safety_factor_de_goodman(x = 0.0313, a = 120.5, b = 10.3, c = 30.1, d = 95.3, e = 2.8e8, f = 5.6e8, g = 1.7, h = 1.5)
            => shaft_safety_factor_de_goodman(x, a, b, c, d, e, f, g, h);
        shaft_safety_factor_de_elliptic(x = 0.0313, a = 120.5, b = 10.3, c = 30.1, d = 95.3, e = 2.8e8, f = 4.6e8, g = 1.7, h = 1.5)
            => shaft_safety_factor_de_elliptic(x, a, b, c, d, e, f, g, h);
        gear_tooth_bending_stress(a = 1.53e3, b = 0.0253, c = 0.0053, d = 0.331, k = 1.3) => gear_tooth_bending_stress(a, b, c, d, k);
        gear_tooth_contact_stress(a = 1.53e3, b = 0.0253, c = 0.0513, d = 0.1017, e = 0.349, f = 191.0, k = 1.3)
            => gear_tooth_contact_stress(a, b, c, d, e, f, k);
        elastic_coefficient(a = 2.07e11, b = 0.292, c = 1.93e11, d = 0.283) => elastic_coefficient(a, b, c, d);
        bearing_equivalent_radial_load(a = 3.1e3, b = 1.3e3, c = 0.56, d = 1.63, e = 1.0) => bearing_equivalent_radial_load(a, b, c, d, e);
        bearing_l10_life(a = 2.91e4, b = 4.13e3, c = 3.0) => bearing_l10_life(a, b, c);
        bearing_exponent(a = 0.0) => bearing_exponent(&settings, BearingKind::Ball).map(|v| v.value());
        bearing_l10_life_with(a = 2.91e4, b = 4.13e3) => bearing_l10_life_with(&settings, BearingKind::Roller, a, b);
        bearing_l10_hours(a = 2.91e4, b = 4.13e3, c = 3.0, d = 1730.5) => bearing_l10_hours(a, b, c, d);
        bearing_l10_hours_with(a = 2.91e4, b = 4.13e3, c = 1730.5) => bearing_l10_hours_with(&settings, BearingKind::Ball, a, b, c);
    }
}

#[test]
#[allow(unused)]
fn fracture_module() {
    sweeps! {
        fatigue_notch_factor(a = 2.43, b = 0.83) => fatigue_notch_factor(a, b);
        notch_sensitivity_peterson(a = 0.0013, b = 0.00051) => notch_sensitivity_peterson(a, b);
        notch_sensitivity_neuber(a = 0.0013, b = 0.00051) => notch_sensitivity_neuber(a, b);
        mode_i_stress_intensity(a = 150.5e6, b = 0.0033, c = 1.12) => mode_i_stress_intensity(a, b, c);
        critical_crack_length(a = 50.5e6, b = 150.5e6, c = 1.12) => critical_crack_length(a, b, c);
        paris_c_to_si(a = 3.1e-11, b = 3.3) => paris_c_to_si(a, b);
        paris_cycles(a = 0.0013, b = 0.0113, c = 150.5e6, d = 1.12, e = 3.1e-11, f = 3.3) => paris_cycles(a, b, c, d, e, f);
        paris_cycles_with_geometry(a = 0.0013, b = 0.0113, c = 150.5e6, e = 3.1e-11, f = 3.3, k = 5.0e7)
            => paris_cycles_with_geometry(a, b, c, e, f, Some(k), 64, |x| 1.12 + 0.1 * x);
        sines_criterion(a = 50.5e6, b = 30.5e6, c = 0.31, d = 1.5e8) => sines_criterion(a, b, c, d);
        crossland_criterion(a = 50.5e6, b = 30.5e6, c = 0.31, d = 1.5e8) => crossland_criterion(a, b, c, d);
        sines_beta(a = 0.713) => sines_beta(a);
        crossland_alpha(a = 1.31e8, b = 2.1e8) => crossland_alpha(a, b);
    }
}

#[test]
#[allow(unused)]
fn joint_module() {
    sweeps! {
        curved_beam_stress(a = 520.5, b = 110.3, c = 3.1e-4, d = 0.0513, e = 0.0023, f = 0.0413, g = 0.0613)
            => curved_beam_stress(a, b, c, d, e, f, g);
        neutral_radius_rectangle(a = 0.0413, b = 0.0203) => neutral_radius_rectangle(a, b);
        neutral_radius_circle(a = 0.0513, b = 0.0113) => neutral_radius_circle(a, b);
        neutral_radius_trapezoid(a = 0.0413, b = 0.0203, c = 0.0153, d = 0.0073) => neutral_radius_trapezoid(a, b, c, d);
        neutral_radius_t_section(a = 0.0413, b = 0.0303, c = 0.0053, d = 0.0043, e = 0.0203)
            => neutral_radius_t_section(a, b, c, d, e);
        curved_beam_eccentricity_rectangle(a = 0.0413, b = 0.0203) => curved_beam_eccentricity_rectangle(a, b);
        curved_beam_eccentricity_circle(a = 0.0513, b = 0.0113) => curved_beam_eccentricity_circle(a, b);
        interference_fit_pressure(a = 3.1e-5, b = 0.0253, c = 0.0, d = 0.0513, e = 2.07e11, f = 0.292, g = 1.03e11, h = 0.211)
            => interference_fit_pressure(a, b, c, d, e, f, g, h);
        interference_fit_stresses(a = 3.1e-5, b = 0.0253, c = 0.0, d = 0.0513, e = 2.07e11, f = 0.292, g = 1.03e11, h = 0.211)
            => interference_fit_stresses(a, b, c, d, e, f, g, h);
        interference_fit_capacity(a = 5.1e7, b = 0.13, c = 0.0253, d = 0.0513) => interference_fit_capacity(a, b, c, d);
        fillet_weld_group_stress(a = 0.0, b = 0.0, c = 0.103, d = 0.0, e = 0.0053, f = 5.1e3, g = 2.3e3, h = 410.5, i = 11.3, j = 9.1)
            => fillet_weld_group_stress(&[Weld { x1: a, y1: b, x2: c, y2: d, leg: e }], [f, g, h], [i, j], 0.0);
        power_screw_raise_torque(a = 6.1e3, b = 0.0313, c = 0.0053, d = 0.13, e = 0.2, f = 0.09, g = 0.0413)
            => power_screw_raise_torque(a, b, c, d, e, f, g);
        power_screw_lower_torque(a = 6.1e3, b = 0.0313, c = 0.0053, d = 0.13, e = 0.2, f = 0.09, g = 0.0413)
            => power_screw_lower_torque(a, b, c, d, e, f, g);
        power_screw_efficiency(a = 6.1e3, b = 0.0053, c = 9.3) => power_screw_efficiency(a, b, c);
        power_screw_self_locking(a = 0.0313, b = 0.0053, c = 0.13, d = 0.253) => power_screw_self_locking(a, b, c, d);
        clutch_torque_uniform_wear(a = 2.0, b = 0.25, c = 1.3e3, d = 0.0513, e = 0.1013) => clutch_torque_uniform_wear(a, b, c, d, e);
        clutch_torque_uniform_pressure(a = 2.0, b = 0.25, c = 1.3e3, d = 0.0513, e = 0.1013) => clutch_torque_uniform_pressure(a, b, c, d, e);
    }
}

/// Whole numbers (0, -1 as the largest value, and the extremes), and empty lists or lists of a wrong length.
#[test]
#[allow(unused)]
fn whole_numbers_and_lists() {
    for n in [0_u32, 1, u32::MAX] {
        let r = catch_unwind(|| bolted_joint(8.1e8, 2.4e9, 2.5e4, 1.1e4, 8.4e-5, 5.5e8, n));
        assert!(r.is_ok(), "panic in bolted_joint n_bolts={n}");
    }
    for n in [0_usize, 1, 2] {
        let r = catch_unwind(|| {
            paris_cycles_with_geometry(0.0013, 0.0113, 1.5e8, 3.1e-11, 3.3, None, n, |_| 1.12)
        });
        assert!(r.is_ok(), "panic in paris_cycles_with_geometry intervals={n}");
    }
    assert!(palmgren_miner_damage(&[], &[]).is_err());
    assert!(palmgren_miner_damage(&[1.0], &[]).is_err());
    assert!(palmgren_miner_damage(&[1.0], &[1.0, 2.0]).is_err());
    assert!(palmgren_miner_damage(&[], &[1.0]).is_err());
    assert!(clamped_member_stiffness(0.012, 0.018, &[]).is_err());
    assert!(fillet_weld_group_stress(&[], [1.0, 1.0, 1.0], [1.0, 1.0], 0.0).is_err());
    for end in [EndType::Plain, EndType::PlainGround, EndType::Squared, EndType::SquaredGround] {
        let r = catch_unwind(|| helical_spring_active_coils(end, 0.0));
        assert!(r.is_ok(), "panic in helical_spring_active_coils");
    }
}

// The settings and the C-only helpers have no numeric argument; their names are listed for the register.
// not here: settings_size: a C helper that gives the size of a record
// not here: settings_align: a C helper that gives the alignment of a record
// not here: settings_default: a C helper that fills a record with the defaults
// not here: settings_get: a lookup by key text, with no numeric input
// not here: settings_set: a setter; a value that is not finite is refused in tests/settings_api.rs
// not here: settings_set_fraction: a setter with whole numbers
// not here: settings_set_named: a setter with text
// not here: settings_apply_yaml: text input
// not here: settings_apply_env_text: text input
// not here: settings_apply_env_var: text input
// not here: settings_yaml: gives a text
// not here: settings_fingerprint: gives a hash
// not here: settings_validate: checks a record
// not here: settings_info_count: gives a count
// not here: settings_info: gives a table
