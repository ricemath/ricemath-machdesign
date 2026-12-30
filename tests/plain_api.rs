//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_machdesign::batch::batch_kernel;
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
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that changes a copy of the default settings, and returns the result and the copy.
fn changed<R>(call: impl FnOnce(&mut Settings) -> R) -> (R, Settings) {
    let mut settings = Settings::default();
    (call(&mut settings), settings)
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

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn calls_1() -> Vec<(&'static str, String)> {
    let settings = Settings::default();
    pins! {
        stress_transform_2d(8.05e7, -2.03e7, 3.01e7, 0.6);
        stress_transform_2d(7.486e7, -1.888e7, 2.799e7, 0.558);
        mohr_circle_2d(8.05e7, -2.03e7, 3.01e7);
        mohr_circle_2d(7.486e7, -1.888e7, 2.799e7);
        stress_invariants_3d(&tensor([8.05e7, -2.03e7, 3.01e7, 2.52e7, -1.01e7, 1.53e7]));
        stress_invariants_3d(&tensor([7.486e7, -1.888e7, 2.799e7, 2.344e7, -9.393e6, 1.423e7]));
        principal_stresses_3d(&tensor([8.05e7, -2.03e7, 3.01e7, 2.52e7, -1.01e7, 1.53e7]));
        principal_stresses_3d(&tensor([7.486e7, -1.888e7, 2.799e7, 2.344e7, -9.393e6, 1.423e7]));
        octahedral_shear_stress(8.05e7, 2.03e7, -3.01e7);
        octahedral_shear_stress(7.486e7, 1.888e7, -2.799e7);
        von_mises_stress(&tensor([8.05e7, -2.03e7, 3.01e7, 2.52e7, -1.01e7, 1.53e7]));
        von_mises_stress(&tensor([7.486e7, -1.888e7, 2.799e7, 2.344e7, -9.393e6, 1.423e7]));
        tresca_stress(8.05e7, 2.03e7, -3.01e7);
        tresca_stress(7.486e7, 1.888e7, -2.799e7);
        von_mises_safety_factor(&tensor([8.05e7, -2.03e7, 3.01e7, 2.52e7, -1.01e7, 1.53e7]), 3.5e8);
        von_mises_safety_factor(&tensor([7.486e7, -1.888e7, 2.799e7, 2.344e7, -9.393e6, 1.423e7]), 3.255e8);
        tresca_safety_factor(8.05e7, 2.03e7, -3.01e7, 3.5e8);
        tresca_safety_factor(7.486e7, 1.888e7, -2.799e7, 3.255e8);
        max_normal_stress_safety_factor(8.05e7, -3.01e7, 2e8, 6e8);
        max_normal_stress_safety_factor(7.486e7, -2.799e7, 1.86e8, 5.58e8);
        coulomb_mohr_safety_factor(8.05e7, -3.01e7, 2e8, 6e8);
        coulomb_mohr_safety_factor(7.486e7, -2.799e7, 1.86e8, 5.58e8);
        modified_mohr_safety_factor(8.05e7, -3.01e7, 2e8, 6e8);
        modified_mohr_safety_factor(7.486e7, -2.799e7, 1.86e8, 5.58e8);
        endurance_limit_estimate(5.205e8);
        endurance_limit_estimate(4.841e8);
        endurance_limit_estimate_with(&settings, 5.205e8);
        endurance_limit_estimate_with(&settings, 4.841e8);
        size_factor(&SizeFactor::NASA_RP1123, 0.0273);
        size_factor(&SizeFactor::NASA_RP1123, 0.02539);
        surface_factor(5.205e8, 4.51, -0.265);
        surface_factor(4.841e8, 4.194, -0.2465);
        marin_endurance_limit(2.605e8, &factors([0.87, 0.91, 1.0, 1.0, 0.897, 1.0]));
        marin_endurance_limit(2.423e8, &factors([0.8091, 0.8463, 0.93, 0.93, 0.8342, 0.93]));
        basquin_strength(1e5, 5.205e8, 2.605e8, 0.9);
        basquin_strength(93000.0, 4.841e8, 2.423e8, 0.837);
        basquin_cycles(3.305e8, 5.205e8, 2.605e8, 0.9);
        basquin_cycles(3.074e8, 4.841e8, 2.423e8, 0.837);
        modified_goodman(1.005e8, 8.05e7, 2.605e8, 5.205e8);
        modified_goodman(9.346e7, 7.486e7, 2.423e8, 4.841e8);
    }
    .to_vec()
}

fn calls_2() -> Vec<(&'static str, String)> {
    let settings = Settings::default();
    pins! {
        soderberg(1.005e8, 8.05e7, 2.605e8, 4.205e8);
        soderberg(9.346e7, 7.486e7, 2.423e8, 3.911e8);
        gerber(1.005e8, 8.05e7, 2.605e8, 5.205e8);
        gerber(9.346e7, 7.486e7, 2.423e8, 4.841e8);
        elliptic(1.005e8, 8.05e7, 2.605e8, 4.205e8);
        elliptic(9.346e7, 7.486e7, 2.423e8, 3.911e8);
        langer_first_cycle(1.005e8, 8.05e7, 4.205e8);
        langer_first_cycle(9.346e7, 7.486e7, 3.911e8);
        palmgren_miner_damage(&[10000.0, 25000.0], &[1e5, 5.5e5]);
        palmgren_miner_damage(&[9300.0, 23250.0], &[93000.0, 5.115e5]);
        bolt_stiffness(1.13e-4, 8.4e-5, 2.07e11, 0.0213, 0.0127);
        bolt_stiffness(1.051e-4, 7.812e-5, 1.925e11, 0.01981, 0.01181);
        clamped_member_stiffness(0.0122, 0.0183, &[(0.0131, 2.07e11), (0.0117, 2.07e11)]);
        clamped_member_stiffness(0.01135, 0.01702, &[(0.01218, 1.925e11), (0.01088, 1.925e11)]);
        clamped_member_stiffness_with(&settings, 0.0122, 0.0183, &[(0.0131, 2.07e11), (0.0117, 2.07e11)]);
        clamped_member_stiffness_with(&settings, 0.01135, 0.01702, &[(0.01218, 1.925e11), (0.01088, 1.925e11)]);
        bolted_joint(8.1e8, 2.4e9, 25000.0, 11000.0, 8.4e-5, 5.5e8, 4);
        bolted_joint(7.533e8, 2.232e9, 23250.0, 10230.0, 7.812e-5, 5.115e8, 4);
        bolt_torque(0.2, 0.0122, 25100.0);
        bolt_torque(0.186, 0.01135, 23340.0);
        hertz_sphere_contact(503.5, 2.07e11, 0.292, Some(0.0513), 1.93e11, 0.283, Some(0.0817));
        hertz_sphere_contact(468.3, 1.925e11, 0.2716, Some(0.04771), 1.795e11, 0.2632, Some(0.07598));
        hertz_cylinder_contact(503.5, 2.07e11, 0.292, Some(0.0513), 1.93e11, 0.283, Some(0.0817), 0.0313);
        hertz_cylinder_contact(468.3, 1.925e11, 0.2716, Some(0.04771), 1.795e11, 0.2632, Some(0.07598), 0.02911);
        helical_spring_direct_shear_factor(7.3);
        helical_spring_direct_shear_factor(6.789);
        helical_spring_stress(55.3, 0.0231, 3.1e-3);
        helical_spring_stress(51.43, 0.02148, 2.883e-3);
        helical_spring_stress_k(55.3, 0.0231, 3.1e-3, 1.19);
        helical_spring_stress_k(51.43, 0.02148, 2.883e-3, 1.107);
        helical_spring_rate(7.93e10, 3.1e-3, 0.0231, 8.5);
        helical_spring_rate(7.375e10, 2.883e-3, 0.02148, 7.905);
        helical_spring_active_coils(EndType::Squared, 10.5);
        helical_spring_active_coils(EndType::Squared, 9.765);
        helical_spring_solid_length(EndType::SquaredGround, 3.1e-3, 10.5);
        helical_spring_solid_length(EndType::SquaredGround, 2.883e-3, 9.765);
        helical_spring_surge_frequency(EndHold::BothHeld, 7.93e10, 3.1e-3, 0.0231, 8.5, 7850.0);
        helical_spring_surge_frequency(EndHold::BothHeld, 7.375e10, 2.883e-3, 0.02148, 7.905, 7300.0);
        shaft_diameter_de_goodman(120.5, 10.3, 30.1, 95.3, 2.8e8, 5.6e8, 1.7, 1.5, 1.8);
        shaft_diameter_de_goodman(112.1, 9.579, 27.99, 88.63, 2.604e8, 5.208e8, 1.581, 1.395, 1.674);
    }
    .to_vec()
}

fn calls_3() -> Vec<(&'static str, String)> {
    let settings = Settings::default();
    pins! {
        shaft_diameter_de_elliptic(120.5, 10.3, 30.1, 95.3, 2.8e8, 4.6e8, 1.7, 1.5, 1.8);
        shaft_diameter_de_elliptic(112.1, 9.579, 27.99, 88.63, 2.604e8, 4.278e8, 1.581, 1.395, 1.674);
        shaft_safety_factor_de_goodman(0.0313, 120.5, 10.3, 30.1, 95.3, 2.8e8, 5.6e8, 1.7, 1.5);
        shaft_safety_factor_de_goodman(0.02911, 112.1, 9.579, 27.99, 88.63, 2.604e8, 5.208e8, 1.581, 1.395);
        shaft_safety_factor_de_elliptic(0.0313, 120.5, 10.3, 30.1, 95.3, 2.8e8, 4.6e8, 1.7, 1.5);
        shaft_safety_factor_de_elliptic(0.02911, 112.1, 9.579, 27.99, 88.63, 2.604e8, 4.278e8, 1.581, 1.395);
        gear_tooth_bending_stress(1530.0, 0.0253, 5.3e-3, 0.331, 1.3);
        gear_tooth_bending_stress(1423.0, 0.02353, 4.929e-3, 0.3078, 1.209);
        gear_tooth_contact_stress(1530.0, 0.0253, 0.0513, 0.1017, 0.349, 191.0, 1.3);
        gear_tooth_contact_stress(1423.0, 0.02353, 0.04771, 0.09458, 0.3246, 177.6, 1.209);
        elastic_coefficient(2.07e11, 0.292, 1.93e11, 0.283);
        elastic_coefficient(1.925e11, 0.2716, 1.795e11, 0.2632);
        bearing_equivalent_radial_load(3100.0, 1300.0, 0.56, 1.63, 1.0);
        bearing_equivalent_radial_load(2883.0, 1209.0, 0.5208, 1.516, 0.93);
        bearing_l10_life(29100.0, 4130.0, 3.0);
        bearing_l10_life(27060.0, 3841.0, 2.79);
        bearing_l10_life_with(&settings, BearingKind::Roller, 29100.0, 4130.0);
        bearing_l10_life_with(&settings, BearingKind::Roller, 27060.0, 3841.0);
        bearing_l10_hours(29100.0, 4130.0, 3.0, 1730.0);
        bearing_l10_hours(27060.0, 3841.0, 2.79, 1609.0);
        bearing_l10_hours_with(&settings, BearingKind::Ball, 29100.0, 4130.0, 1730.0);
        bearing_l10_hours_with(&settings, BearingKind::Ball, 27060.0, 3841.0, 1609.0);
        fatigue_notch_factor(2.43, 0.83);
        fatigue_notch_factor(2.26, 0.7719);
        notch_sensitivity_peterson(1.3e-3, 5.1e-4);
        notch_sensitivity_peterson(1.209e-3, 4.743e-4);
        notch_sensitivity_neuber(1.3e-3, 5.1e-4);
        notch_sensitivity_neuber(1.209e-3, 4.743e-4);
        mode_i_stress_intensity(1.505e8, 3.3e-3, 1.12);
        mode_i_stress_intensity(1.4e8, 3.069e-3, 1.042);
        critical_crack_length(5.05e7, 1.505e8, 1.12);
        critical_crack_length(4.696e7, 1.4e8, 1.042);
        paris_c_to_si(3.1e-11, 3.3);
        paris_c_to_si(2.883e-11, 3.069);
        paris_cycles(1.3e-3, 0.0113, 1.505e8, 1.12, 3.1e-11, 3.3);
        paris_cycles(1.209e-3, 0.01051, 1.4e8, 1.042, 2.883e-11, 3.069);
        paris_cycles_with_geometry(1.3e-3, 0.0113, 1.505e8, 3.1e-11, 3.3, Some(5e7), 64, |x| 1.12 + 0.1 * x);
        paris_cycles_with_geometry(1.209e-3, 0.01051, 1.4e8, 2.883e-11, 3.069, Some(4.65e7), 64, |x| 1.12 + 0.1 * x);
        sines_criterion(5.05e7, 3.05e7, 0.31, 1.5e8);
        sines_criterion(4.696e7, 2.836e7, 0.2883, 1.395e8);
    }
    .to_vec()
}

fn calls_4() -> Vec<(&'static str, String)> {
    pins! {
        crossland_criterion(5.05e7, 3.05e7, 0.31, 1.5e8);
        crossland_criterion(4.696e7, 2.836e7, 0.2883, 1.395e8);
        sines_beta(0.713);
        sines_beta(0.6631);
        crossland_alpha(1.31e8, 2.1e8);
        crossland_alpha(1.218e8, 1.953e8);
        curved_beam_stress(520.5, 110.3, 3.1e-4, 0.0513, 2.3e-3, 0.0413, 0.0613);
        curved_beam_stress(484.1, 102.6, 2.883e-4, 0.04771, 2.139e-3, 0.03841, 0.05701);
        neutral_radius_rectangle(0.0413, 0.0203);
        neutral_radius_rectangle(0.03841, 0.01888);
        neutral_radius_circle(0.0513, 0.0113);
        neutral_radius_circle(0.04771, 0.01051);
        neutral_radius_trapezoid(0.0413, 0.0203, 0.0153, 7.3e-3);
        neutral_radius_trapezoid(0.03841, 0.01888, 0.01423, 6.789e-3);
        neutral_radius_t_section(0.0413, 0.0303, 5.3e-3, 4.3e-3, 0.0203);
        neutral_radius_t_section(0.03841, 0.02818, 4.929e-3, 3.999e-3, 0.01888);
        curved_beam_eccentricity_rectangle(0.0413, 0.0203);
        curved_beam_eccentricity_rectangle(0.03841, 0.01888);
        curved_beam_eccentricity_circle(0.0513, 0.0113);
        curved_beam_eccentricity_circle(0.04771, 0.01051);
        interference_fit_pressure(3.1e-5, 0.0253, 0.0, 0.0513, 2.07e11, 0.292, 1.03e11, 0.211);
        interference_fit_pressure(2.883e-5, 0.02353, 0.0, 0.04771, 1.925e11, 0.2716, 9.579e10, 0.1962);
        interference_fit_stresses(3.1e-5, 0.0253, 0.0, 0.0513, 2.07e11, 0.292, 1.03e11, 0.211);
        interference_fit_stresses(2.883e-5, 0.02353, 0.0, 0.04771, 1.925e11, 0.2716, 9.579e10, 0.1962);
        interference_fit_capacity(5.1e7, 0.13, 0.0253, 0.0513);
        interference_fit_capacity(4.743e7, 0.1209, 0.02353, 0.04771);
        power_screw_raise_torque(6100.0, 0.0313, 5.3e-3, 0.13, 0.2, 0.09, 0.0413);
        power_screw_raise_torque(5673.0, 0.02911, 4.929e-3, 0.1209, 0.186, 0.0837, 0.03841);
        power_screw_lower_torque(6100.0, 0.0313, 5.3e-3, 0.13, 0.2, 0.09, 0.0413);
        power_screw_lower_torque(5673.0, 0.02911, 4.929e-3, 0.1209, 0.186, 0.0837, 0.03841);
        power_screw_efficiency(6100.0, 5.3e-3, 9.3);
        power_screw_efficiency(5673.0, 4.929e-3, 8.649);
        power_screw_self_locking(0.0313, 5.3e-3, 0.13, 0.253);
        power_screw_self_locking(0.02911, 4.929e-3, 0.1209, 0.2353);
        clutch_torque_uniform_wear(2.0, 0.25, 1300.0, 0.0513, 0.1013);
        clutch_torque_uniform_wear(1.86, 0.2325, 1209.0, 0.04771, 0.09421);
        clutch_torque_uniform_pressure(2.0, 0.25, 1300.0, 0.0513, 0.1013);
        clutch_torque_uniform_pressure(1.86, 0.2325, 1209.0, 0.04771, 0.09421);
        fillet_weld_group_stress(&[Weld { x1: 0.0, y1: 0.0, x2: 0.103, y2: 0.0, leg: 0.0053 }, Weld { x1: 0.0, y1: 0.0, x2: 0.0, y2: 0.0713, leg: 0.0053 }], [5.1e3, 2.3e3, 410.5], [11.3, 9.1], 0.0);
        fillet_weld_group_stress(&[Weld { x1: 0.0, y1: 0.0, x2: 0.103, y2: 0.0, leg: 0.0053 }, Weld { x1: 0.0, y1: 0.0, x2: 0.0, y2: 0.0713, leg: 0.0053 }], [4.7e3, 2.1e3, 381.7], [10.5, 8.5], 17.3);
    }
    .to_vec()
}

fn calls_5() -> Vec<(&'static str, String)> {
    pins! {
        Measured::new(2.07e11, 3.1e9);
        log10_from_linear(Measured::new(2.07e11, 3.1e9).unwrap());
        linear_from_log10(Measured::new(11.316, 0.0063).unwrap());
        batch_kernel();
        Settings::default().fingerprint();
        Settings::default().yaml().to_string();
        Settings::default().validate();
        Settings::default().get("cone_half_angle");
        Settings::info().len();
        named_set_value("codata2022", "speed_of_light");
        Settings::from_yaml("machdesign:\n  cone_half_angle: 0.5\n").map(|s| s.get("cone_half_angle"));
        changed(|s| s.set_fraction("cone_half_angle", 1, 3));
        changed(|s| s.set_named("size_factor", "nasa_rp1123"));
        changed(|s| s.set("bearing_exponent_ball", Measured::new(3.1, 0.0).unwrap()));
        changed(|s| s.apply_yaml("machdesign:\n  bearing_exponent_roller: 3.4\n"));
        changed(|s| s.apply_env_var("MACHDESIGN_CONE_HALF_ANGLE", "0.52"));
        SizeFactor::by_key("nasa_rp1123");
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [calls_1(), calls_2(), calls_3(), calls_4(), calls_5()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}

// not here: settings_size, settings_align, settings_default, settings_get, settings_set, settings_set_fraction,
// settings_set_named, settings_apply_yaml, settings_apply_env_text, settings_apply_env_var, settings_yaml,
// settings_fingerprint, settings_validate, settings_info_count, settings_info: the C names of the settings
// methods above (get, set, set_fraction, set_named, apply_yaml, apply_env_var, yaml, fingerprint, validate, info).
