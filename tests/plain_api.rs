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
        stress_transform_2d(80500000.0, -20300000.0, 30100000.0, 0.6);
        stress_transform_2d(74865000.0, -18879000.0, 27993000.0, 0.558);
        mohr_circle_2d(80500000.0, -20300000.0, 30100000.0);
        mohr_circle_2d(74865000.0, -18879000.0, 27993000.0);
        stress_invariants_3d(&tensor([80500000.0, -20300000.0, 30100000.0, 25200000.0, -10100000.0, 15300000.0]));
        stress_invariants_3d(&tensor([74865000.0, -18879000.0, 27993000.0, 23436000.0, -9393000.0, 14229000.0]));
        principal_stresses_3d(&tensor([80500000.0, -20300000.0, 30100000.0, 25200000.0, -10100000.0, 15300000.0]));
        principal_stresses_3d(&tensor([74865000.0, -18879000.0, 27993000.0, 23436000.0, -9393000.0, 14229000.0]));
        octahedral_shear_stress(80500000.0, 20300000.0, -30100000.0);
        octahedral_shear_stress(74865000.0, 18879000.0, -27993000.0);
        von_mises_stress(&tensor([80500000.0, -20300000.0, 30100000.0, 25200000.0, -10100000.0, 15300000.0]));
        von_mises_stress(&tensor([74865000.0, -18879000.0, 27993000.0, 23436000.0, -9393000.0, 14229000.0]));
        tresca_stress(80500000.0, 20300000.0, -30100000.0);
        tresca_stress(74865000.0, 18879000.0, -27993000.0);
        von_mises_safety_factor(&tensor([80500000.0, -20300000.0, 30100000.0, 25200000.0, -10100000.0, 15300000.0]), 350000000.0);
        von_mises_safety_factor(&tensor([74865000.0, -18879000.0, 27993000.0, 23436000.0, -9393000.0, 14229000.0]), 325500000.0);
        tresca_safety_factor(80500000.0, 20300000.0, -30100000.0, 350000000.0);
        tresca_safety_factor(74865000.0, 18879000.0, -27993000.0, 325500000.0);
        max_normal_stress_safety_factor(80500000.0, -30100000.0, 200000000.0, 600000000.0);
        max_normal_stress_safety_factor(74865000.0, -27993000.0, 186000000.0, 558000000.0);
        coulomb_mohr_safety_factor(80500000.0, -30100000.0, 200000000.0, 600000000.0);
        coulomb_mohr_safety_factor(74865000.0, -27993000.0, 186000000.0, 558000000.0);
        modified_mohr_safety_factor(80500000.0, -30100000.0, 200000000.0, 600000000.0);
        modified_mohr_safety_factor(74865000.0, -27993000.0, 186000000.0, 558000000.0);
        endurance_limit_estimate(520500000.0);
        endurance_limit_estimate(484065000.0);
        endurance_limit_estimate_with(&settings, 520500000.0);
        endurance_limit_estimate_with(&settings, 484065000.0);
        size_factor(&SizeFactor::NASA_RP1123, 0.0273);
        size_factor(&SizeFactor::NASA_RP1123, 0.025389000000000002);
        surface_factor(520500000.0, 4.51, -0.265);
        surface_factor(484065000.0, 4.1943, -0.24645000000000003);
        marin_endurance_limit(260500000.0, &factors([0.87, 0.91, 1.0, 1.0, 0.897, 1.0]));
        marin_endurance_limit(242265000.0, &factors([0.8091, 0.8463, 0.93, 0.93, 0.83421, 0.93]));
        basquin_strength(100000.0, 520500000.0, 260500000.0, 0.9);
        basquin_strength(93000.0, 484065000.0, 242265000.0, 0.8370000000000001);
        basquin_cycles(330500000.0, 520500000.0, 260500000.0, 0.9);
        basquin_cycles(307365000.0, 484065000.0, 242265000.0, 0.8370000000000001);
        modified_goodman(100500000.0, 80500000.0, 260500000.0, 520500000.0);
        modified_goodman(93465000.0, 74865000.0, 242265000.0, 484065000.0);
    }
    .to_vec()
}

fn calls_2() -> Vec<(&'static str, String)> {
    let settings = Settings::default();
    pins! {
        soderberg(100500000.0, 80500000.0, 260500000.0, 420500000.0);
        soderberg(93465000.0, 74865000.0, 242265000.0, 391065000.0);
        gerber(100500000.0, 80500000.0, 260500000.0, 520500000.0);
        gerber(93465000.0, 74865000.0, 242265000.0, 484065000.0);
        elliptic(100500000.0, 80500000.0, 260500000.0, 420500000.0);
        elliptic(93465000.0, 74865000.0, 242265000.0, 391065000.0);
        langer_first_cycle(100500000.0, 80500000.0, 420500000.0);
        langer_first_cycle(93465000.0, 74865000.0, 391065000.0);
        palmgren_miner_damage(&[10000.0, 25000.0], &[100000.0, 550000.0]);
        palmgren_miner_damage(&[9300.0, 23250.0], &[93000.0, 511500.0]);
        bolt_stiffness(0.000113, 8.4e-05, 207000000000.0, 0.0213, 0.0127);
        bolt_stiffness(0.00010509, 7.812e-05, 192510000000.0, 0.019809, 0.011811);
        clamped_member_stiffness(0.0122, 0.0183, &[(0.0131, 207000000000.0), (0.0117, 207000000000.0)]);
        clamped_member_stiffness(0.011346000000000002, 0.017019000000000003, &[(0.012183000000000001, 192510000000.0), (0.010881, 192510000000.0)]);
        clamped_member_stiffness_with(&settings, 0.0122, 0.0183, &[(0.0131, 207000000000.0), (0.0117, 207000000000.0)]);
        clamped_member_stiffness_with(&settings, 0.011346000000000002, 0.017019000000000003, &[(0.012183000000000001, 192510000000.0), (0.010881, 192510000000.0)]);
        bolted_joint(810000000.0, 2400000000.0, 25000.0, 11000.0, 8.4e-05, 550000000.0, 4);
        bolted_joint(753300000.0, 2232000000.0, 23250.0, 10230.0, 7.812e-05, 511500000.0, 4);
        bolt_torque(0.2, 0.0122, 25100.0);
        bolt_torque(0.18600000000000003, 0.011346000000000002, 23343.0);
        hertz_sphere_contact(503.5, 207000000000.0, 0.292, Some(0.0513), 193000000000.0, 0.283, Some(0.0817));
        hertz_sphere_contact(468.25500000000005, 192510000000.0, 0.27156, Some(0.047709), 179490000000.0, 0.26319, Some(0.07598099999999999));
        hertz_cylinder_contact(503.5, 207000000000.0, 0.292, Some(0.0513), 193000000000.0, 0.283, Some(0.0817), 0.0313);
        hertz_cylinder_contact(468.25500000000005, 192510000000.0, 0.27156, Some(0.047709), 179490000000.0, 0.26319, Some(0.07598099999999999), 0.029109000000000003);
        helical_spring_direct_shear_factor(7.3);
        helical_spring_direct_shear_factor(6.789000000000001);
        helical_spring_stress(55.3, 0.0231, 0.0031);
        helical_spring_stress(51.429, 0.021483, 0.002883);
        helical_spring_stress_k(55.3, 0.0231, 0.0031, 1.19);
        helical_spring_stress_k(51.429, 0.021483, 0.002883, 1.1067);
        helical_spring_rate(79300000000.0, 0.0031, 0.0231, 8.5);
        helical_spring_rate(73749000000.0, 0.002883, 0.021483, 7.905);
        helical_spring_active_coils(EndType::Squared, 10.5);
        helical_spring_active_coils(EndType::Squared, 9.765);
        helical_spring_solid_length(EndType::SquaredGround, 0.0031, 10.5);
        helical_spring_solid_length(EndType::SquaredGround, 0.002883, 9.765);
        helical_spring_surge_frequency(EndHold::BothHeld, 79300000000.0, 0.0031, 0.0231, 8.5, 7850.0);
        helical_spring_surge_frequency(EndHold::BothHeld, 73749000000.0, 0.002883, 0.021483, 7.905, 7300.5);
        shaft_diameter_de_goodman(120.5, 10.3, 30.1, 95.3, 280000000.0, 560000000.0, 1.7, 1.5, 1.8);
        shaft_diameter_de_goodman(112.06500000000001, 9.579, 27.993000000000002, 88.629, 260400000.0, 520800000.0, 1.581, 1.395, 1.6740000000000002);
    }
    .to_vec()
}

fn calls_3() -> Vec<(&'static str, String)> {
    let settings = Settings::default();
    pins! {
        shaft_diameter_de_elliptic(120.5, 10.3, 30.1, 95.3, 280000000.0, 460000000.0, 1.7, 1.5, 1.8);
        shaft_diameter_de_elliptic(112.06500000000001, 9.579, 27.993000000000002, 88.629, 260400000.0, 427800000.0, 1.581, 1.395, 1.6740000000000002);
        shaft_safety_factor_de_goodman(0.0313, 120.5, 10.3, 30.1, 95.3, 280000000.0, 560000000.0, 1.7, 1.5);
        shaft_safety_factor_de_goodman(0.029109000000000003, 112.06500000000001, 9.579, 27.993000000000002, 88.629, 260400000.0, 520800000.0, 1.581, 1.395);
        shaft_safety_factor_de_elliptic(0.0313, 120.5, 10.3, 30.1, 95.3, 280000000.0, 460000000.0, 1.7, 1.5);
        shaft_safety_factor_de_elliptic(0.029109000000000003, 112.06500000000001, 9.579, 27.993000000000002, 88.629, 260400000.0, 427800000.0, 1.581, 1.395);
        gear_tooth_bending_stress(1530.0, 0.0253, 0.0053, 0.331, 1.3);
        gear_tooth_bending_stress(1422.9, 0.023529, 0.004929, 0.30783000000000005, 1.209);
        gear_tooth_contact_stress(1530.0, 0.0253, 0.0513, 0.1017, 0.349, 191.0, 1.3);
        gear_tooth_contact_stress(1422.9, 0.023529, 0.047709, 0.094581, 0.32456999999999997, 177.63, 1.209);
        elastic_coefficient(207000000000.0, 0.292, 193000000000.0, 0.283);
        elastic_coefficient(192510000000.0, 0.27156, 179490000000.0, 0.26319);
        bearing_equivalent_radial_load(3100.0, 1300.0, 0.56, 1.63, 1.0);
        bearing_equivalent_radial_load(2883.0, 1209.0, 0.5208, 1.5159, 0.93);
        bearing_l10_life(29100.0, 4130.0, 3.0);
        bearing_l10_life(27063.0, 3840.9, 2.79);
        bearing_l10_life_with(&settings, BearingKind::Roller, 29100.0, 4130.0);
        bearing_l10_life_with(&settings, BearingKind::Roller, 27063.0, 3840.9);
        bearing_l10_hours(29100.0, 4130.0, 3.0, 1730.5);
        bearing_l10_hours(27063.0, 3840.9, 2.79, 1609.365);
        bearing_l10_hours_with(&settings, BearingKind::Ball, 29100.0, 4130.0, 1730.5);
        bearing_l10_hours_with(&settings, BearingKind::Ball, 27063.0, 3840.9, 1609.365);
        fatigue_notch_factor(2.43, 0.83);
        fatigue_notch_factor(2.2599000000000005, 0.7719);
        notch_sensitivity_peterson(0.0013, 0.00051);
        notch_sensitivity_peterson(0.001209, 0.00047430000000000004);
        notch_sensitivity_neuber(0.0013, 0.00051);
        notch_sensitivity_neuber(0.001209, 0.00047430000000000004);
        mode_i_stress_intensity(150500000.0, 0.0033, 1.12);
        mode_i_stress_intensity(139965000.0, 0.003069, 1.0416);
        critical_crack_length(50500000.0, 150500000.0, 1.12);
        critical_crack_length(46965000.0, 139965000.0, 1.0416);
        paris_c_to_si(3.1e-11, 3.3);
        paris_c_to_si(2.8830000000000005e-11, 3.069);
        paris_cycles(0.0013, 0.0113, 150500000.0, 1.12, 3.1e-11, 3.3);
        paris_cycles(0.001209, 0.010509, 139965000.0, 1.0416, 2.8830000000000005e-11, 3.069);
        paris_cycles_with_geometry(0.0013, 0.0113, 150500000.0, 3.1e-11, 3.3, Some(50000000.0), 64, |x| 1.12 + 0.1 * x);
        paris_cycles_with_geometry(0.001209, 0.010509, 139965000.0, 2.8830000000000005e-11, 3.069, Some(46500000.0), 64, |x| 1.12 + 0.1 * x);
        sines_criterion(50500000.0, 30500000.0, 0.31, 150000000.0);
        sines_criterion(46965000.0, 28365000.0, 0.2883, 139500000.0);
    }
    .to_vec()
}

fn calls_4() -> Vec<(&'static str, String)> {
    pins! {
        crossland_criterion(50500000.0, 30500000.0, 0.31, 150000000.0);
        crossland_criterion(46965000.0, 28365000.0, 0.2883, 139500000.0);
        sines_beta(0.713);
        sines_beta(0.66309);
        crossland_alpha(131000000.0, 210000000.0);
        crossland_alpha(121830000.0, 195300000.0);
        curved_beam_stress(520.5, 110.3, 0.00031, 0.0513, 0.0023, 0.0413, 0.0613);
        curved_beam_stress(484.065, 102.57900000000001, 0.0002883, 0.047709, 0.0021390000000000003, 0.038409000000000006, 0.057009000000000004);
        neutral_radius_rectangle(0.0413, 0.0203);
        neutral_radius_rectangle(0.038409000000000006, 0.018879);
        neutral_radius_circle(0.0513, 0.0113);
        neutral_radius_circle(0.047709, 0.010509);
        neutral_radius_trapezoid(0.0413, 0.0203, 0.0153, 0.0073);
        neutral_radius_trapezoid(0.038409000000000006, 0.018879, 0.014229, 0.006789000000000001);
        neutral_radius_t_section(0.0413, 0.0303, 0.0053, 0.0043, 0.0203);
        neutral_radius_t_section(0.038409000000000006, 0.028179000000000003, 0.004929, 0.003999, 0.018879);
        curved_beam_eccentricity_rectangle(0.0413, 0.0203);
        curved_beam_eccentricity_rectangle(0.038409000000000006, 0.018879);
        curved_beam_eccentricity_circle(0.0513, 0.0113);
        curved_beam_eccentricity_circle(0.047709, 0.010509);
        interference_fit_pressure(3.1e-05, 0.0253, 0.0, 0.0513, 207000000000.0, 0.292, 103000000000.0, 0.211);
        interference_fit_pressure(2.8830000000000003e-05, 0.023529, 0.0, 0.047709, 192510000000.0, 0.27156, 95790000000.0, 0.19623000000000002);
        interference_fit_stresses(3.1e-05, 0.0253, 0.0, 0.0513, 207000000000.0, 0.292, 103000000000.0, 0.211);
        interference_fit_stresses(2.8830000000000003e-05, 0.023529, 0.0, 0.047709, 192510000000.0, 0.27156, 95790000000.0, 0.19623000000000002);
        interference_fit_capacity(51000000.0, 0.13, 0.0253, 0.0513);
        interference_fit_capacity(47430000.0, 0.12090000000000001, 0.023529, 0.047709);
        power_screw_raise_torque(6100.0, 0.0313, 0.0053, 0.13, 0.2, 0.09, 0.0413);
        power_screw_raise_torque(5673.0, 0.029109000000000003, 0.004929, 0.12090000000000001, 0.18600000000000003, 0.0837, 0.038409000000000006);
        power_screw_lower_torque(6100.0, 0.0313, 0.0053, 0.13, 0.2, 0.09, 0.0413);
        power_screw_lower_torque(5673.0, 0.029109000000000003, 0.004929, 0.12090000000000001, 0.18600000000000003, 0.0837, 0.038409000000000006);
        power_screw_efficiency(6100.0, 0.0053, 9.3);
        power_screw_efficiency(5673.0, 0.004929, 8.649000000000001);
        power_screw_self_locking(0.0313, 0.0053, 0.13, 0.253);
        power_screw_self_locking(0.029109000000000003, 0.004929, 0.12090000000000001, 0.23529000000000003);
        clutch_torque_uniform_wear(2.0, 0.25, 1300.0, 0.0513, 0.1013);
        clutch_torque_uniform_wear(1.86, 0.2325, 1209.0, 0.047709, 0.094209);
        clutch_torque_uniform_pressure(2.0, 0.25, 1300.0, 0.0513, 0.1013);
        clutch_torque_uniform_pressure(1.86, 0.2325, 1209.0, 0.047709, 0.094209);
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
