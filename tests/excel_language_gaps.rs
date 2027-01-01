//! Office.js coverage is checked only when repository tooling is available.
use std::{fs, path::Path, process::Command};

#[test]
fn excel_task_operations_have_no_gap() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("excel").is_dir() || !root.join("tools/check_language_functions.py").is_file() {
        eprintln!("skipped: Excel sources and coverage checker are absent from this package");
        return;
    }
    let gaps = fs::read_to_string(root.join("tools/language_gaps/excel.txt")).unwrap_or_default();
    for name in [
        "bolt_torque_batch", "endurance_limit_estimate_batch", "gear_tooth_bending_stress_batch",
        "helical_spring_rate_batch", "helical_spring_stress_batch", "octahedral_shear_stress_batch",
        "paris_cycles_with_geometry", "settings_apply_yaml", "settings_fingerprint", "settings_info",
        "settings_info_count", "settings_set", "settings_set_fraction", "settings_set_named",
        "settings_validate", "tresca_stress_batch",
    ] {
        assert!(!gaps.lines().any(|line| line == name), "Excel gap: {name}");
    }
    let table = fs::read_to_string(root.join("docs/language-coverage.md"))
        .expect("repository coverage table must be readable");
    assert!(!table.contains("<<<<<<<"), "coverage merge must be resolved");
    let source = fs::read_to_string(root.join("excel/src/index.ts"))
        .expect("Excel entry point must be readable");
    assert!(source.contains("SETTINGS_INFO_COUNT: () => SETTING_METADATA.len"),
        "metadata count must count C setting records, not expanded description rows");
    let output = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root).output().expect("repository coverage checker must run");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
