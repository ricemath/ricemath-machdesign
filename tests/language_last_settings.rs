//! Settings gaps must stay closed in the repository; the package omits language folders.
use std::{fs, path::Path, process::Command};

#[test]
fn last_settings_gaps_are_closed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        eprintln!("skipped: language folders and checker are absent from the package");
        return;
    }
    let result = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .expect("run the repository language checker");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for (language, functions) in [
        (
            "cobol",
            &[
                "settings_get",
                "settings_set_fraction",
                "settings_set_named",
            ][..],
        ),
        ("fortran", &["settings_info", "settings_info_count"][..]),
        ("java", &["settings_apply_yaml"][..]),
        ("python", &["settings_validate"][..]),
        (
            "wasm",
            &[
                "settings_apply_yaml",
                "settings_info",
                "settings_info_count",
            ][..],
        ),
    ] {
        let path = root.join(format!("tools/language_gaps/{language}.txt"));
        let gaps = if path.is_file() {
            fs::read_to_string(path).expect("read gap list")
        } else {
            String::new()
        };
        for function in functions {
            assert!(
                !gaps.lines().any(|line| line == *function),
                "{language}: {function}"
            );
        }
    }
}
