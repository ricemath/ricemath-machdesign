//! Compares the data files of `spec/` with the code, and runs the config cases.
//! A test of the repository: it is not in the package.

use ricemath_machdesign::{ConfigErrorKind, Constants, Measured, Settings, named_set_value};
use std::fs;

fn rows(path: &str) -> Vec<Vec<String>> {
    let text = fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn num(text: &str) -> f64 {
    text.parse().unwrap()
}

#[test]
fn constants_equal_their_lines() {
    let data = rows("spec/constants.tsv");
    assert_eq!(data[0][..4], ["set", "field", "value", "sd"]);
    assert_eq!(data.len() - 1, 6);
    for r in &data[1..] {
        let m = named_set_value(&r[0], &r[1]).unwrap_or_else(|| panic!("no value for {}", r[1]));
        assert_eq!(m.value(), num(&r[2]), "value of {}", r[1]);
        assert_eq!(m.std_dev(), num(&r[3]), "sd of {}", r[1]);
        let via_settings = Settings::DEFAULT
            .get(&format!("constants.{}", r[1]))
            .unwrap();
        assert_eq!(via_settings, m);
        assert!(Constants::KEYS.contains(&r[0].as_str()));
    }
    assert_eq!(Constants::CODATA2022.key, "codata2022");
    assert!(Constants::CODATA2022.citation.contains("Table XXXII"));
    assert!(Constants::CODATA2022.citation.contains("read: direct"));
}

#[test]
fn settings_info_equals_settings_lines() {
    let data = rows("spec/settings.tsv");
    let info = Settings::info();
    assert_eq!(data.len() - 1, info.len());
    for (r, i) in data[1..].iter().zip(info) {
        assert_eq!(r[0], i.key);
        assert!(r[1] == "set" || r[1] == "numeric");
        let unit = if r[4] == "-" { "" } else { r[4].as_str() };
        assert_eq!(unit, i.unit);
        assert_eq!(r[7], i.citation);
        assert_eq!(r[9], i.text);
        if r[1] == "numeric" {
            let m = Settings::DEFAULT.get(&r[0]).unwrap();
            assert_eq!(m.value(), num(&r[2]));
            assert_eq!(m.std_dev(), num(&r[3]));
            let mut s = Settings::DEFAULT;
            assert!(s.set(&r[0], Measured::exact(num(&r[5]))).is_ok());
            assert!(s.set(&r[0], Measured::exact(num(&r[6]))).is_ok());
            assert!(s.set(&r[0], Measured::exact(num(&r[5]) * 0.99)).is_err());
            assert!(s.set(&r[0], Measured::exact(num(&r[6]) * 1.01)).is_err());
        }
        if r[1] == "set" {
            let text = Settings::DEFAULT.yaml().to_string();
            assert!(text.contains(&format!("set: {}", r[2])));
        }
    }
}

#[test]
fn shipped_sets_equal_their_lines() {
    let data = rows("spec/calibrations/shipped.tsv");
    assert_eq!(data[0][..3], ["key", "coefficient", "value"]);
    assert_eq!(data.len() - 1, 14);
    for r in &data[1..] {
        let m = named_set_value(&r[0], &r[1]).unwrap_or_else(|| panic!("no value for {}", r[1]));
        assert_eq!(m.value(), num(&r[2]), "value of {} {}", r[0], r[1]);
        assert_eq!(m.std_dev(), num(&r[3]), "sd of {} {}", r[0], r[1]);
    }
    assert!(Settings::DEFAULT.get("size_factor.exponent").is_some());
    assert!(Settings::DEFAULT.get("endurance_limit.cap").is_some());
}

fn unescape(t: &str) -> String {
    t.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

fn kind_of(name: &str) -> ConfigErrorKind {
    match name {
        "UnknownKey" => ConfigErrorKind::UnknownKey,
        "UnknownSet" => ConfigErrorKind::UnknownSet,
        "BadNumber" => ConfigErrorKind::BadNumber,
        "OutOfRange" => ConfigErrorKind::OutOfRange,
        "NegativeStdDev" => ConfigErrorKind::NegativeStdDev,
        "BadSyntax" => ConfigErrorKind::BadSyntax,
        "TooDeep" => ConfigErrorKind::TooDeep,
        "DuplicateKey" => ConfigErrorKind::DuplicateKey,
        "DuplicateSection" => ConfigErrorKind::DuplicateSection,
        "NotSupported" => ConfigErrorKind::NotSupported,
        other => panic!("unknown kind {other}"),
    }
}

#[test]
fn config_cases_give_the_stated_result() {
    let cases = rows("spec/config_cases.tsv");
    assert_eq!(cases.len(), 41);
    for c in cases {
        let (id, form, text, expect) = (&c[0], &c[1], unescape(&c[2]), &c[3]);
        let checks = c.get(4).map_or("", String::as_str);
        let mut s = Settings::DEFAULT;
        let result = match form.as_str() {
            "yaml" => s.apply_yaml(&text),
            "env" => s.apply_env_text(&text),
            other => panic!("form {other}"),
        };
        let words: Vec<&str> = expect.split(' ').collect();
        match words[0] {
            "ok" => assert_eq!(
                result.unwrap_or_else(|e| panic!("{id}: {e:?}")),
                words[1].parse::<usize>().unwrap(),
                "{id}"
            ),
            "error" => {
                let e = result.expect_err(id);
                assert_eq!(e.kind, kind_of(words[1]), "{id}");
                assert_eq!(e.line, words[2].parse::<u32>().unwrap(), "{id}");
                assert!(
                    e.start < e.end && (e.end as usize) <= text.len(),
                    "{id}: range {e:?}"
                );
            }
            other => panic!("{id}: expect {other}"),
        }
        for check in checks.split(';').filter(|c| !c.is_empty()) {
            let (key, vals) = check.split_once('=').unwrap();
            let (v, sd) = vals.split_once(' ').unwrap();
            let got = s.get(key).unwrap();
            assert_eq!(
                (got.value(), got.std_dev()),
                (num(v), num(sd)),
                "{id}: {key}"
            );
        }
    }
}

#[test]
fn measured_constant_is_not_exact() {
    let g = Settings::DEFAULT.constants.gravitational_constant;
    assert_eq!(g, Measured::new(6.6743e-11, 1.5e-15).unwrap());
}
