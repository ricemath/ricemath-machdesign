//! Tests of the module `exact`, `Settings::set_fraction`, the written text and the check script.

use ricemath_machdesign::exact::fraction;
use ricemath_machdesign::{ConfigErrorKind as K, Measured, Settings};
use std::fs;
use std::process::Command;

fn fixture() -> Vec<Vec<String>> {
    let path = format!(
        "{}/tests/fixtures/exact_numbers.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn bits_of(row: &[String]) -> u64 {
    u64::from_str_radix(&row[3], 16).unwrap()
}

#[test]
fn fraction_gives_the_bits_of_each_line() {
    let rows = fixture();
    assert_eq!(rows.len(), 15);
    for r in rows.iter().filter(|r| r[1] != "-") {
        let v = fraction(r[1].parse().unwrap(), r[2].parse().unwrap()).unwrap();
        assert_eq!(v.to_bits(), bits_of(r), "{}", r[0]);
    }
}

#[test]
fn default_constant_has_the_bits_of_its_line() {
    let rows = fixture();
    let r = rows
        .iter()
        .find(|r| r[0] == "stefan_boltzmann_constant")
        .unwrap();
    let v = Settings::DEFAULT
        .constants
        .stefan_boltzmann_constant
        .value();
    assert_eq!(v.to_bits(), bits_of(r));
}

#[test]
fn fraction_refuses_what_the_rule_says() {
    assert_eq!(fraction(1, 0), None);
    assert_eq!(fraction(1, -3), None);
    assert_eq!(fraction(i64::MIN, 1), None);
    assert_eq!(fraction(1, i64::MIN), None);
    assert_eq!(fraction(i64::MAX, 1), None);
    assert_eq!(fraction((1 << 53) + 1, 1), None);
    assert_eq!(fraction(1, (1 << 53) + 1), None);
    assert_eq!(fraction(1 << 53, 1 << 53), Some(1.0));
    assert_eq!(fraction(0, 5), Some(0.0));
}

#[test]
fn set_fraction_cases() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("constants.gravitational_constant", 1, 3)
        .unwrap();
    let g = s.constants.gravitational_constant;
    assert_eq!((g.value(), g.std_dev()), (1.0 / 3.0, 0.0));
    let before = s;
    for (key, n, d, kind) in [
        ("constants.speed_of_light", 1, 0, K::BadNumber),
        ("constants.speed_of_light", 1, -2, K::BadNumber),
        ("constants.speed_of_light", (1 << 53) + 1, 1, K::BadNumber),
        ("constants.nope", 1, 2, K::UnknownKey),
        ("constants.speed_of_light", -1, 3, K::OutOfRange),
        ("constants.speed_of_light", 0, 3, K::OutOfRange),
        ("constants.speed_of_light_sd", -1, 3, K::NegativeStdDev),
    ] {
        assert_eq!(
            s.set_fraction(key, n, d).unwrap_err().kind,
            kind,
            "{key} {n}/{d}"
        );
        assert_eq!(s, before);
    }
    s.set_fraction("constants.speed_of_light_sd", 1, 8).unwrap();
    assert_eq!(s.constants.speed_of_light.std_dev(), 0.125);
}

fn line_of(text: &str, key: &str) -> String {
    let l = text
        .lines()
        .find(|l| l.trim_start().starts_with(&format!("{key}: ")))
        .unwrap();
    l.split("   #").next().unwrap().trim().to_string()
}

#[test]
fn written_text_uses_short_fractions() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("constants.gravitational_constant", 1, 3)
        .unwrap();
    s.set_fraction("constants.speed_of_light", 743, 336)
        .unwrap();
    s.set_fraction("constants.planck_constant", 46, 25515)
        .unwrap();
    s.set("constants.boltzmann_constant", Measured::exact(0.1))
        .unwrap();
    s.set("constants.elementary_charge", Measured::exact(6.91))
        .unwrap();
    let text = s.yaml().to_string();
    assert_eq!(
        line_of(&text, "gravitational_constant"),
        "gravitational_constant: 1/3"
    );
    assert_eq!(line_of(&text, "speed_of_light"), "speed_of_light: 743/336");
    assert_eq!(
        line_of(&text, "planck_constant"),
        "planck_constant: 46/25515"
    );
    assert_eq!(
        line_of(&text, "boltzmann_constant"),
        "boltzmann_constant: 0.1"
    );
    assert_eq!(
        line_of(&text, "elementary_charge"),
        "elementary_charge: 6.91"
    );
    let back = Settings::from_yaml(&text).unwrap();
    assert_eq!(back, s);
    for key in [
        "gravitational_constant",
        "speed_of_light",
        "planck_constant",
    ] {
        let k = format!("constants.{key}");
        assert_eq!(
            back.get(&k).unwrap().value().to_bits(),
            s.get(&k).unwrap().value().to_bits()
        );
    }
}

#[test]
fn written_text_keeps_decimals_and_standard_deviations() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("constants.speed_of_light", -1, 5)
        .unwrap_err();
    let mut t = Settings::DEFAULT;
    t.set("constants.speed_of_light", Measured::exact(0.2))
        .unwrap();
    assert_eq!(
        line_of(&t.yaml().to_string(), "speed_of_light"),
        "speed_of_light: 0.2"
    );
    // A value with a standard deviation above 0 is written as before.
    s.set_fraction("constants.speed_of_light", 1, 3).unwrap();
    s.set_fraction("constants.speed_of_light_sd", 1, 8).unwrap();
    let text = s.yaml().to_string();
    assert_eq!(
        line_of(&text, "speed_of_light"),
        "speed_of_light: 0.3333333333333333"
    );
    assert_eq!(
        line_of(&text, "speed_of_light_sd"),
        "speed_of_light_sd: 0.125"
    );
    assert_eq!(Settings::from_yaml(&text).unwrap(), s);
}

#[test]
fn check_script_names_file_line_and_literal() {
    let root = std::env::temp_dir().join(format!("exact_check_{}", std::process::id()));
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/bad.rs"),
        "fn f() {\n    let a = 0.3333333333333333;\n}\n",
    )
    .unwrap();
    let run = |root: &std::path::Path| {
        Command::new("python3")
            .args([
                "-I",
                &format!(
                    "{}/tools/check_exact_numbers.py",
                    env!("CARGO_MANIFEST_DIR")
                ),
                "--root",
            ])
            .arg(root)
            .output()
            .unwrap()
    };
    let out = run(&root);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(!out.status.success());
    assert!(
        text.contains("src/bad.rs:2:") && text.contains("0.3333333333333333"),
        "{text}"
    );
    fs::write(root.join("src/bad.rs"), "fn f() {\n    let a = 0.5;\n}\n").unwrap();
    assert!(run(&root).status.success());
    fs::remove_dir_all(&root).unwrap();
}
