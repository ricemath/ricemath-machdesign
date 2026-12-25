//! Tests of the access by name, the byte ranges of errors, the written text and the fingerprint.

use ricemath_machdesign::{ConfigErrorKind as K, Measured, Settings};

fn yaml_err(text: &str) -> (K, u32, &str) {
    let mut s = Settings::DEFAULT;
    let e = s.apply_yaml(text).unwrap_err();
    (e.kind, e.line, &text[e.start as usize..e.end as usize])
}

#[test]
fn error_ranges_name_the_key_or_the_value() {
    let p = "machdesign:\n  ";
    assert_eq!(
        yaml_err(&format!("{p}constants.gravity: 1\n")),
        (K::UnknownKey, 2, "constants.gravity")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants: codata1900\n")),
        (K::UnknownSet, 2, "codata1900")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants.speed_of_light: fast\n")),
        (K::BadNumber, 2, "fast")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants.speed_of_light: \"nan\"\n")),
        (K::BadNumber, 2, "\"nan\"")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants.speed_of_light: inf\n")),
        (K::BadNumber, 2, "inf")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants.speed_of_light: -5\n")),
        (K::OutOfRange, 2, "-5")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants.speed_of_light: 0\n")),
        (K::OutOfRange, 2, "0")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants.speed_of_light_sd: -1\n")),
        (K::NegativeStdDev, 2, "-1")
    );
    let dup = format!("{p}constants.speed_of_light: 1\n  constants.speed_of_light: 2\n");
    assert_eq!(
        yaml_err(&dup),
        (K::DuplicateKey, 3, "constants.speed_of_light")
    );
    assert_eq!(
        yaml_err("machdesign:\nmachdesign:\n"),
        (K::DuplicateSection, 2, "machdesign")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants: [a]\n")),
        (K::NotSupported, 2, "[a]")
    );
    assert_eq!(
        yaml_err(&format!("{p}constants: &a codata2022\n")),
        (K::NotSupported, 2, "&a codata2022")
    );
    assert_eq!(
        yaml_err("machdesign:\n  constants:\n    - a\n"),
        (K::NotSupported, 3, "- a")
    );
    assert_eq!(yaml_err("machdesign:\n\tx: 1\n").0, K::BadSyntax);
    assert_eq!(
        yaml_err(&format!("{p}constants: 'codata2022\n")).0,
        K::BadSyntax
    );
    assert_eq!(yaml_err(&format!("{p}constants:\n")).0, K::BadSyntax);
    assert_eq!(
        yaml_err("machdesign:\n  constants:\n    set: codata2022\n      deep: 1\n"),
        (K::TooDeep, 4, "deep: 1")
    );
    assert_eq!(yaml_err("---\n---\nmachdesign:\n").0, K::BadSyntax);
}

#[test]
fn errors_leave_the_settings_unchanged() {
    let mut s = Settings::DEFAULT;
    let before = s;
    assert!(
        s.apply_yaml("machdesign:\n  constants.speed_of_light: 3e8\n  bad: 1\n")
            .is_err()
    );
    assert_eq!(s, before);
    assert!(
        s.apply_env_text(
            "RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT=3e8\nRICEMATH_MACHDESIGN_X=1\n"
        )
        .is_err()
    );
    assert_eq!(s, before);
    assert!(
        s.apply_env_var("RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT", "-1")
            .is_err()
    );
    assert_eq!(s, before);
}

#[test]
fn yaml_accepts_blocks_and_in_any_order() {
    let text = "machdesign:\n  constants.gravitational_constant_sd: 1e-14\n  constants:\n    gravitational_constant: 6.7e-11\n    set: codata2022\n";
    let s = Settings::from_yaml(text).unwrap();
    let g = s.get("constants.gravitational_constant").unwrap();
    assert_eq!((g.value(), g.std_dev()), (6.7e-11, 1e-14));
    assert_eq!(Settings::from_yaml("").unwrap(), Settings::DEFAULT);
}

#[test]
fn env_var_and_env_text() {
    let mut s = Settings::DEFAULT;
    assert!(!s.apply_env_var("RICEMATH_OTHER_X", "1").unwrap());
    assert!(
        s.apply_env_var(
            "RICEMATH_MACHDESIGN_CONSTANTS__PLANCK_CONSTANT",
            " '7e-34' "
        )
        .unwrap()
    );
    assert_eq!(s.constants.planck_constant.value(), 7e-34);
    let e = s
        .apply_env_var("RICEMATH_MACHDESIGN_NOPE", "1")
        .unwrap_err();
    assert_eq!((e.kind, e.line), (K::UnknownKey, 0));
    let text = "RICEMATH_MACHDESIGN_CONSTANTS__PLANCK_CONSTANT=1\nRICEMATH_MACHDESIGN_CONSTANTS\n";
    let e = s.apply_env_text(text).unwrap_err();
    assert_eq!(
        (e.kind, e.line, &text[e.start as usize..e.end as usize]),
        (K::BadSyntax, 2, "RICEMATH_MACHDESIGN_CONSTANTS")
    );
}

#[test]
fn get_set_and_validate() {
    let mut s = Settings::DEFAULT;
    assert_eq!(s.get("constants.speed_of_light_sd").unwrap().value(), 0.0);
    assert!(s.get("constants").is_none());
    assert!(s.get("speed_of_light").is_none());
    s.set("constants.speed_of_light_sd", Measured::exact(5.0))
        .unwrap();
    assert_eq!(s.constants.speed_of_light.std_dev(), 5.0);
    assert_eq!(s.constants.speed_of_light.value(), 299_792_458.0);
    assert_eq!(
        s.set("constants.speed_of_light_sd", Measured::exact(-5.0))
            .unwrap_err()
            .kind,
        K::NegativeStdDev
    );
    assert_eq!(
        s.set("constants.speed_of_light", Measured::exact(f64::NAN))
            .unwrap_err()
            .kind,
        K::OutOfRange
    );
    assert_eq!(
        s.set("constants.nope", Measured::exact(1.0))
            .unwrap_err()
            .kind,
        K::UnknownKey
    );
    assert_eq!(
        s.set_named("constants", "x").unwrap_err().kind,
        K::UnknownSet
    );
    assert_eq!(
        s.set_named("nope", "codata2022").unwrap_err().kind,
        K::UnknownKey
    );
    s.set_named("constants", "codata2022").unwrap();
    assert_eq!(s, Settings::DEFAULT);
    assert!(s.validate().is_ok());
    s.constants.planck_constant = Measured::exact(0.0);
    assert_eq!(s.validate().unwrap_err().kind, K::OutOfRange);
    s.constants.planck_constant = Measured::exact(f64::INFINITY);
    assert!(s.validate().is_err());
}

#[test]
fn written_text_gives_the_same_settings_back() {
    let d = Settings::DEFAULT;
    assert_eq!(Settings::from_yaml(&d.yaml().to_string()).unwrap(), d);
    let mut c = d;
    c.set(
        "constants.speed_of_light",
        Measured::new(3.0e8, 12.5).unwrap(),
    )
    .unwrap();
    c.set("constants.planck_constant", Measured::exact(6.7e-34))
        .unwrap();
    c.set("constants.gravitational_constant_sd", Measured::exact(0.0))
        .unwrap();
    let text = c.yaml().to_string();
    assert!(text.contains("speed_of_light_sd: 12.5"));
    assert!(!text.contains("planck_constant_sd"));
    assert_eq!(Settings::from_yaml(&text).unwrap(), c);
    // The part of the constants (the other set fields follow it).
    assert!(
        text.lines()
            .skip(1)
            .take_while(|l| !l.starts_with("  size_factor:"))
            .all(|l| l.contains("# codata2022"))
    );
    assert!(text.contains("  size_factor:   # nasa_rp1123"));
}

#[test]
fn fingerprint_follows_the_values() {
    let d = Settings::DEFAULT;
    assert_eq!(d.fingerprint(), Settings::default().fingerprint());
    let mut c = d;
    c.set("constants.speed_of_light", Measured::exact(3.0e8))
        .unwrap();
    assert_ne!(c.fingerprint(), d.fingerprint());
    // FNV-1a 64 of the bytes of the written text, computed here by the definition.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in d.yaml().to_string().bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    assert_eq!(d.fingerprint(), h);
}
