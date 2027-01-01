//! Repository-only Go settings replay; the packaged crate omits go/ and tools/.
use std::path::Path;
use std::process::Command;

#[test]
fn go_settings_replay_and_language_names() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("go").is_dir() || !root.join("tools").is_dir() {
        eprintln!("skipped: Go settings replay needs the repository folders");
        return;
    }
    let table = std::fs::read_to_string(root.join("docs/language-coverage.md")).unwrap();
    for (name, go) in [
        ("settings_apply_yaml", "Settings.ApplyYaml"),
        ("settings_default", "DefaultSettings"),
        ("settings_fingerprint", "Settings.Fingerprint"),
        ("settings_get", "Settings.Get"),
        ("settings_info", "DescribeSettings"),
        ("settings_info_count", "len(DescribeSettings())"),
        ("settings_set", "Settings.Set"),
        ("settings_set_fraction", "Settings.SetFraction"),
        ("settings_set_named", "Settings.SetNamed"),
        ("settings_validate", "Settings.Validate"),
        ("settings_yaml", "Settings.Yaml"),
    ] {
        assert!(
            table.contains(&format!("| go | {name} | the name is {go} |")),
            "{name}"
        );
    }
    let out = Command::new("go")
        .args(["test", "-race", "-count=1", "./..."])
        .env(
            "RM_GO_SETTINGS_YAML",
            ricemath_machdesign::Settings::DEFAULT.yaml().to_string(),
        )
        .env(
            "RM_GO_SETTINGS_FINGERPRINT",
            ricemath_machdesign::Settings::DEFAULT
                .fingerprint()
                .to_string(),
        )
        .env("GOPROXY", "off")
        .env("GOTOOLCHAIN", "local")
        .current_dir(root.join("go"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
