//! Repository coverage checks; the published crate omits language packages.
use std::{fs, path::Path};

#[test]
fn matlab_task_functions_have_no_gap() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("matlab").is_dir() {
        eprintln!("skipped: MATLAB package is not in this crate");
        return;
    }
    let gaps = fs::read_to_string(root.join("tools/language_gaps/matlab.txt")).unwrap();
    for name in [
        "bolt_torque_batch",
        "bolted_joint",
        "clamped_member_stiffness",
        "clamped_member_stiffness_with",
        "endurance_limit_estimate_batch",
        "endurance_limit_estimate_with",
        "fillet_weld_group_stress",
        "gear_tooth_bending_stress_batch",
        "helical_spring_rate_batch",
        "helical_spring_stress_batch",
        "hertz_cylinder_contact",
        "hertz_sphere_contact",
        "marin_endurance_limit",
        "octahedral_shear_stress_batch",
        "palmgren_miner_damage",
        "paris_cycles_with_geometry",
        "settings_fingerprint",
        "settings_set_fraction",
        "tresca_stress_batch",
    ] {
        assert!(!gaps.lines().any(|line| line == name), "MATLAB gap: {name}");
    }
}
