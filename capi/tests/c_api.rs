//! The C calls give the same results as the Rust calls: each line of `spec/config_cases.tsv`,
//! each null pointer, and the buffer and info calls.

use core::mem::MaybeUninit;

type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
use ricemath_machdesign::Settings;
use ricemath_machdesign_capi::*;
use std::fs;

#[repr(C, align(16))]
struct Block([u8; 512]);

fn block() -> Block {
    assert!(rm_machdesign_settings_size() <= 512);
    assert!(rm_machdesign_settings_align() <= 16);
    let mut b = Block([0; 512]);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st =
// SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
unsafe { rm_machdesign_settings_default(b.0.as_mut_ptr(), core::ptr::null_mut()) } ;
    assert_eq!(st, RM_MACHDESIGN_OK);
    b
}

fn rows(path: &str) -> TestResult<Vec<Vec<String>>> {
    let text = fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR")))?;
    Ok(text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

fn unescape(t: &str) -> String {
    t.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

fn kind_code(name: &str) -> TestResult<i32> {
    Ok(match name {
        "UnknownKey" => RM_MACHDESIGN_CONFIG_UNKNOWN_KEY,
        "UnknownSet" => RM_MACHDESIGN_CONFIG_UNKNOWN_SET,
        "BadNumber" => RM_MACHDESIGN_CONFIG_BAD_NUMBER,
        "OutOfRange" => RM_MACHDESIGN_CONFIG_OUT_OF_RANGE,
        "NegativeStdDev" => RM_MACHDESIGN_CONFIG_NEGATIVE_STD_DEV,
        "BadSyntax" => RM_MACHDESIGN_CONFIG_BAD_SYNTAX,
        "TooDeep" => RM_MACHDESIGN_CONFIG_TOO_DEEP,
        "DuplicateKey" => RM_MACHDESIGN_CONFIG_DUPLICATE_KEY,
        "DuplicateSection" => RM_MACHDESIGN_CONFIG_DUPLICATE_SECTION,
        "NotSupported" => RM_MACHDESIGN_CONFIG_NOT_SUPPORTED,
        other => return Err(format!("unknown error kind: {other}").into()),
    })
}

fn detail() -> rm_machdesign_detail {
    rm_machdesign_detail {
        kind: -1,
        argument: core::ptr::null(),
        argument_len: 0,
        reason: core::ptr::null(),
        reason_len: 0,
        line: 0,
        start: 0,
        end: 0,
    }
}

#[test]
fn config_cases_give_the_same_result_through_c() -> TestResult {
    let cases = rows("spec/config_cases.tsv")?;
    assert_eq!(cases.len(), 41);
    for c in cases {
        let (id, form, text, expect) = (&c[0], &c[1], unescape(&c[2]), &c[3]);
        let checks = c.get(4).map_or("", String::as_str);
        let mut b = block();
        let mut rust = Settings::DEFAULT;
        let rust_result = if form == "yaml" {
            rust.apply_yaml(&text)
        } else {
            rust.apply_env_text(&text)
        };
        let mut applied = 12345usize;
        let mut d = detail();
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        let st = if form == "yaml" {
            // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
            unsafe {
                rm_machdesign_settings_apply_yaml(
                    b.0.as_mut_ptr(),
                    text.as_ptr(),
                    text.len(),
                    &raw mut applied,
                    &raw mut d,
                )
            }
        } else {
            // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
            unsafe {
                rm_machdesign_settings_apply_env_text(
                    b.0.as_mut_ptr(),
                    text.as_ptr(),
                    text.len(),
                    &raw mut applied,
                    &raw mut d,
                )
            }
        };
        let words: Vec<&str> = expect.split(' ').collect();
        if words[0] == "ok" {
            assert_eq!(st, RM_MACHDESIGN_OK, "{id}");
            assert_eq!(applied, words[1].parse::<usize>().unwrap(), "{id}");
            assert_eq!(Ok(applied), rust_result.map_err(|_| ()), "{id}");
        } else {
            assert_eq!(st, kind_code(words[1])?, "{id}");
            assert_eq!(d.kind, st, "{id}");
            assert_eq!(d.line, words[2].parse::<u32>().unwrap(), "{id}");
            let e = rust_result.unwrap_err();
            assert_eq!((d.line, d.start, d.end), (e.line, e.start, e.end), "{id}");
            assert_eq!(applied, 12345, "{id}: output changed after error");
        }
        for check in checks.split(';').filter(|c| !c.is_empty()) {
            let (key, vals) = check.split_once('=').unwrap();
            let (v, sd) = vals.split_once(' ').unwrap();
            let mut m = rm_machdesign_measured {
                value: -1.0,
                std_dev: -1.0,
            };
            // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
            let st =

// SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
unsafe { rm_machdesign_settings_get(
                    b.0.as_ptr(),
                    key.as_ptr(),
                    key.len(),
                    &raw mut m,
                    core::ptr::null_mut(),
                ) }
            ;
            assert_eq!(st, RM_MACHDESIGN_OK, "{id}: {key}");
            assert_eq!(
                (m.value, m.std_dev),
                (v.parse().unwrap(), sd.parse().unwrap()),
                "{id}: {key}"
            );
        }
    }
    Ok(())
}

#[test]
fn each_null_pointer_gives_its_status() {
    let mut b = block();
    let p = b.0.as_mut_ptr();
    let null = core::ptr::null_mut::<u8>();
    let key = "constants.speed_of_light";
    let mut m = rm_machdesign_measured {
        value: 7.0,
        std_dev: 7.0,
    };
    let mut n = 9usize;
    let mut d = detail();
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.

    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_default(null, &raw mut d) },
        RM_MACHDESIGN_NULL_POINTER
    );
    assert_eq!(d.kind, RM_MACHDESIGN_NULL_POINTER);
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_get(null, key.as_ptr(), key.len(), &raw mut m, null.cast())
        },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_get(p, null, key.len(), &raw mut m, null.cast()) },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_get(
                p,
                key.as_ptr(),
                key.len(),
                core::ptr::null_mut(),
                null.cast(),
            )
        },
        1
    );
    assert_eq!((m.value, m.std_dev), (7.0, 7.0));
}

#[test]
fn null_setter_pointers_give_their_status() {
    let mut b = block();
    let p = b.0.as_mut_ptr();
    let null = core::ptr::null_mut::<u8>();
    let key = "constants.speed_of_light";
    let mut n = 9usize;
    let mut d = detail();
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_set(null, key.as_ptr(), key.len(), 1.0, 0.0, null.cast()) },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_set(p, null, 3, 1.0, 0.0, null.cast()) },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_set_fraction(null, key.as_ptr(), key.len(), 1, 3, null.cast())
        },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_set_named(p, key.as_ptr(), key.len(), null, 3, null.cast())
        },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_apply_yaml(
                null,
                key.as_ptr(),
                key.len(),
                &raw mut n,
                null.cast(),
            )
        },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_apply_yaml(
                p,
                key.as_ptr(),
                key.len(),
                core::ptr::null_mut(),
                null.cast(),
            )
        },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_apply_env_text(
                null,
                key.as_ptr(),
                key.len(),
                &raw mut n,
                null.cast(),
            )
        },
        1
    );
}

#[test]
fn null_env_and_output_pointers_give_their_status() {
    let mut b = block();
    let p = b.0.as_mut_ptr();
    let null = core::ptr::null_mut::<u8>();
    let key = "constants.speed_of_light";
    let mut n = 9usize;
    let mut d = detail();
    let mut u = 5i32;
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_apply_env_var(
                null,
                key.as_ptr(),
                1,
                key.as_ptr(),
                1,
                &raw mut u,
                null.cast(),
            )
        },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_apply_env_var(
                p,
                key.as_ptr(),
                1,
                key.as_ptr(),
                1,
                core::ptr::null_mut(),
                null.cast(),
            )
        },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_yaml(null, null, 0, &raw mut n, null.cast()) },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_yaml(p, null, 0, core::ptr::null_mut(), null.cast()) },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_yaml(p, null, 5, &raw mut n, null.cast()) },
        1
    );
    let mut f = 3u64;
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_fingerprint(null, &raw mut f, null.cast()) },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_fingerprint(p, core::ptr::null_mut(), null.cast()) },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_validate(null, null.cast()) },
        1
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_info(0, core::ptr::null_mut(), null.cast()) },
        1
    );

    assert_eq!(n, 9);
}

#[test]
fn set_get_fraction_named_validate_and_errors() {
    let mut b = block();
    let p = b.0.as_mut_ptr();
    let key = "constants.gravitational_constant";
    let mut d = detail();
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.

    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_set(p, key.as_ptr(), key.len(), 6.7e-11, 1e-14, &raw mut d)
        },
        0
    );
    let mut m = MaybeUninit::<rm_machdesign_measured>::uninit();
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_get(p, key.as_ptr(), key.len(), m.as_mut_ptr(), &raw mut d)
        },
        0
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { m.assume_init() },
        rm_machdesign_measured {
            value: 6.7e-11,
            std_dev: 1e-14
        }
    );
}

#[test]
fn fraction_named_and_validation_errors() {
    let mut b = block();
    let p = b.0.as_mut_ptr();
    let key = "constants.gravitational_constant";
    let mut d = detail();
    // a negative standard deviation is an UncertainError
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_set(p, key.as_ptr(), key.len(), 6.7e-11, -1.0, &raw mut d)
        },
        RM_MACHDESIGN_BAD_STD_DEV
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_set_fraction(p, key.as_ptr(), key.len(), 1, 3, &raw mut d)
        },
        0
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_set_fraction(p, key.as_ptr(), key.len(), 1, 0, &raw mut d)
        },
        RM_MACHDESIGN_CONFIG_BAD_NUMBER
    );
    let (k, v) = ("constants", "codata2022");
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_set_named(
                p,
                k.as_ptr(),
                k.len(),
                v.as_ptr(),
                v.len(),
                &raw mut d,
            )
        },
        0
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_set_named(
                p,
                k.as_ptr(),
                k.len(),
                k.as_ptr(),
                k.len(),
                &raw mut d,
            )
        },
        RM_MACHDESIGN_CONFIG_UNKNOWN_SET
    );
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_validate(p, &raw mut d) },
        0
    );
    let bad = [0xffu8, 0xfe];
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_get(
                p,
                bad.as_ptr(),
                2,
                &mut rm_machdesign_measured {
                    value: 0.0,
                    std_dev: 0.0,
                },
                &raw mut d,
            )
        },
        RM_MACHDESIGN_BAD_UTF8
    );
    // misaligned block
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_validate(p.wrapping_add(1), &raw mut d) },
        RM_MACHDESIGN_BAD_ARGUMENT
    );

    assert_eq!(rm_machdesign_settings_size(), size_of::<Settings>());
}

#[test]
fn yaml_buffer_fingerprint_and_info_match_rust() {
    let b = block();
    let p = b.0.as_ptr();
    let want = Settings::DEFAULT.yaml().to_string();
    let mut needed = 0usize;
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.

    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_yaml(
                p,
                core::ptr::null_mut(),
                0,
                &raw mut needed,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(needed, want.len());
    let mut buf = vec![0u8; needed];
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_yaml(
                p,
                buf.as_mut_ptr(),
                needed,
                &raw mut needed,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(String::from_utf8(buf).unwrap(), want);
    let mut small = [0u8; 4];
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_yaml(
                p,
                small.as_mut_ptr(),
                4,
                &raw mut needed,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(needed, want.len());
    assert_eq!(&small, &want.as_bytes()[..4]);
    let mut f = 0u64;
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_fingerprint(p, &raw mut f, core::ptr::null_mut()) },
        0
    );
    assert_eq!(f, Settings::DEFAULT.fingerprint());
    assert_eq!(rm_machdesign_settings_info_count(), Settings::info().len());
    for (i, want) in Settings::info().iter().enumerate() {
        let mut o = MaybeUninit::<rm_machdesign_setting_info>::uninit();
        assert_eq!(
            // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
            unsafe { rm_machdesign_settings_info(i, o.as_mut_ptr(), core::ptr::null_mut()) },
            0
        );
        let o =
// SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
unsafe { o.assume_init() };
        let got = core::str::from_utf8(
            // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
            unsafe { core::slice::from_raw_parts(o.key, o.key_len) },
        )
        .unwrap();
        assert_eq!(got, want.key);
        assert_eq!(o.exact, i32::from(want.exact));
        assert_eq!(o.text_len, want.text.len());
    }
    let mut o = MaybeUninit::<rm_machdesign_setting_info>::uninit();
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe { rm_machdesign_settings_info(99, o.as_mut_ptr(), core::ptr::null_mut()) },
        RM_MACHDESIGN_BAD_ARGUMENT
    );
}

#[test]
fn env_var_and_uncertain_structs() {
    let mut b = block();
    let p = b.0.as_mut_ptr();
    let (n, v) = ("RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT", "3e8");
    let mut used = -1i32;
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.

    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_apply_env_var(
                p,
                n.as_ptr(),
                n.len(),
                v.as_ptr(),
                v.len(),
                &raw mut used,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(used, 1);
    assert_eq!(
        // SAFETY: local buffers are valid for the supplied lengths; null and misaligned inputs test checked rejection.
        unsafe {
            rm_machdesign_settings_apply_env_var(
                p,
                b"HOME".as_ptr(),
                4,
                v.as_ptr(),
                v.len(),
                &raw mut used,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(used, 0);

    let u = rm_machdesign_uncertain::from(ricemath_machdesign::Uncertain {
        value: 1.0,
        std_dev: 0.5,
        warning: Some(ricemath_machdesign::Warning {
            kind: ricemath_machdesign::WarningKind::NearLimit,
            input: "load",
        }),
    });
    assert_eq!(
        (u.warning_kind, u.warning_input_len),
        (RM_MACHDESIGN_WARNING_NEAR_LIMIT, 4)
    );
}
