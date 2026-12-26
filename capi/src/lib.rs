//! C interface of `ricemath-machdesign`: error codes and the settings record.
//!
//! Each export is `rm_machdesign_<name>` and returns an `i32` status (0 is success).
//! No export allocates memory, keeps state between calls, or lets a panic cross the boundary.
//! After an error the output arguments are unchanged. `unsafe` is only at the C boundary.
//! The header is `include/ricemath_machdesign.h`, written by `tools/gen_capi.py`.
//! Text arguments are a pointer and a byte length; no NUL byte is needed.

use core::mem::{align_of, size_of};
use core::panic::AssertUnwindSafe;
use ricemath_machdesign::{
    ConfigError, ConfigErrorKind, Error, Measured, Settings, UncertainError, Warning, WarningKind,
};
use std::panic::catch_unwind;

mod batch;
mod calls;
mod calls_more;
mod calls_u;
pub use batch::*;
pub use calls::*;
pub use calls_more::*;
pub use calls_u::*;

/// Success.
pub const RM_MACHDESIGN_OK: i32 = 0;
/// A required pointer is null.
pub const RM_MACHDESIGN_NULL_POINTER: i32 = 1;
/// An internal error (a panic was caught).
pub const RM_MACHDESIGN_INTERNAL: i32 = 2;
/// A text argument is not UTF-8.
pub const RM_MACHDESIGN_BAD_UTF8: i32 = 3;
/// An argument is not usable (misaligned pointer, index out of range).
pub const RM_MACHDESIGN_BAD_ARGUMENT: i32 = 4;
/// `Error::OutOfRange`.
pub const RM_MACHDESIGN_OUT_OF_RANGE: i32 = 10;
/// `Error::NotFinite`.
pub const RM_MACHDESIGN_NOT_FINITE: i32 = 11;
/// `Error::BadSetting`.
pub const RM_MACHDESIGN_BAD_SETTING: i32 = 12;
/// `UncertainError::BadStdDev`.
pub const RM_MACHDESIGN_BAD_STD_DEV: i32 = 20;
/// `UncertainError::BadCorrelation`.
pub const RM_MACHDESIGN_BAD_CORRELATION: i32 = 21;
/// `UncertainError::Unavailable`.
pub const RM_MACHDESIGN_UNAVAILABLE: i32 = 22;
/// `ConfigErrorKind::UnknownKey`. The next kinds follow in the order of the Rust enum.
pub const RM_MACHDESIGN_CONFIG_UNKNOWN_KEY: i32 = 30;
/// `ConfigErrorKind::UnknownSet`.
pub const RM_MACHDESIGN_CONFIG_UNKNOWN_SET: i32 = 31;
/// `ConfigErrorKind::BadNumber`.
pub const RM_MACHDESIGN_CONFIG_BAD_NUMBER: i32 = 32;
/// `ConfigErrorKind::OutOfRange`.
pub const RM_MACHDESIGN_CONFIG_OUT_OF_RANGE: i32 = 33;
/// `ConfigErrorKind::NegativeStdDev`.
pub const RM_MACHDESIGN_CONFIG_NEGATIVE_STD_DEV: i32 = 34;
/// `ConfigErrorKind::BadSyntax`.
pub const RM_MACHDESIGN_CONFIG_BAD_SYNTAX: i32 = 35;
/// `ConfigErrorKind::TooDeep`.
pub const RM_MACHDESIGN_CONFIG_TOO_DEEP: i32 = 36;
/// `ConfigErrorKind::DuplicateKey`.
pub const RM_MACHDESIGN_CONFIG_DUPLICATE_KEY: i32 = 37;
/// `ConfigErrorKind::DuplicateSection`.
pub const RM_MACHDESIGN_CONFIG_DUPLICATE_SECTION: i32 = 38;
/// `ConfigErrorKind::NotSupported`.
pub const RM_MACHDESIGN_CONFIG_NOT_SUPPORTED: i32 = 39;
/// An error kind of a newer Rust library that this C library does not know.
pub const RM_MACHDESIGN_UNKNOWN_ERROR: i32 = 99;

/// Warning kind: no warning.
pub const RM_MACHDESIGN_WARNING_NONE: i32 = 0;
/// Warning kind: `WarningKind::NearLimit`.
pub const RM_MACHDESIGN_WARNING_NEAR_LIMIT: i32 = 1;
/// Warning kind: `WarningKind::OutsideCalibration`.
pub const RM_MACHDESIGN_WARNING_OUTSIDE_CALIBRATION: i32 = 2;

/// Detail of an error. Text fields point to static text (not NUL-terminated).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[expect(non_camel_case_types, reason = "C names of the C interface")]
pub struct rm_machdesign_detail {
    /// The status code of the error.
    pub kind: i32,
    /// Name of the argument (static text), or null.
    pub argument: *const u8,
    /// Byte length of `argument`.
    pub argument_len: usize,
    /// Reason (static text), or null.
    pub reason: *const u8,
    /// Byte length of `reason`.
    pub reason_len: usize,
    /// Line of a config error (0 when none).
    pub line: u32,
    /// First byte of the fault.
    pub start: u32,
    /// Byte after the fault.
    pub end: u32,
}

/// A measured number.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[expect(non_camel_case_types, reason = "C names of the C interface")]
pub struct rm_machdesign_measured {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
}

/// An uncertain result.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[expect(non_camel_case_types, reason = "C names of the C interface")]
pub struct rm_machdesign_uncertain {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
    /// Warning kind (`RM_MACHDESIGN_WARNING_*`).
    pub warning_kind: i32,
    /// Name of the input of the warning (static text), or null.
    pub warning_input: *const u8,
    /// Byte length of `warning_input`.
    pub warning_input_len: usize,
}

/// An uncertainty budget.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[expect(non_camel_case_types, reason = "C names of the C interface")]
pub struct rm_machdesign_budget {
    /// The nominal value.
    pub value: f64,
    /// Standard deviation from the inputs.
    pub from_inputs: f64,
    /// Standard deviation from the settings.
    pub from_settings: f64,
    /// Intrinsic scatter.
    pub scatter: f64,
    /// Square root of the sum of the squares.
    pub total: f64,
    /// Warning kind (`RM_MACHDESIGN_WARNING_*`).
    pub warning_kind: i32,
    /// Name of the input of the warning (static text), or null.
    pub warning_input: *const u8,
    /// Byte length of `warning_input`.
    pub warning_input_len: usize,
}

/// The description of one setting. Text fields point to static text (not NUL-terminated).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[expect(non_camel_case_types, reason = "C names of the C interface")]
pub struct rm_machdesign_setting_info {
    /// The key.
    pub key: *const u8,
    /// Byte length of `key`.
    pub key_len: usize,
    /// The unit.
    pub unit: *const u8,
    /// Byte length of `unit`.
    pub unit_len: usize,
    /// The citation.
    pub citation: *const u8,
    /// Byte length of `citation`.
    pub citation_len: usize,
    /// The locator.
    pub locator: *const u8,
    /// Byte length of `locator`.
    pub locator_len: usize,
    /// The text.
    pub text: *const u8,
    /// Byte length of `text`.
    pub text_len: usize,
    /// 1 when the default is exact, else 0.
    pub exact: i32,
}

fn warning_parts(w: Option<Warning>) -> (i32, *const u8, usize) {
    match w {
        None => (RM_MACHDESIGN_WARNING_NONE, core::ptr::null(), 0),
        Some(w) => {
            let kind = match w.kind {
                WarningKind::NearLimit => RM_MACHDESIGN_WARNING_NEAR_LIMIT,
                _ => RM_MACHDESIGN_WARNING_OUTSIDE_CALIBRATION,
            };
            (kind, w.input.as_ptr(), w.input.len())
        }
    }
}

impl From<ricemath_machdesign::Uncertain<f64>> for rm_machdesign_uncertain {
    fn from(u: ricemath_machdesign::Uncertain<f64>) -> Self {
        let (warning_kind, warning_input, warning_input_len) = warning_parts(u.warning);
        Self {
            value: u.value,
            std_dev: u.std_dev,
            warning_kind,
            warning_input,
            warning_input_len,
        }
    }
}

impl From<ricemath_machdesign::Budget<f64>> for rm_machdesign_budget {
    fn from(b: ricemath_machdesign::Budget<f64>) -> Self {
        let (warning_kind, warning_input, warning_input_len) = warning_parts(b.warning);
        Self {
            value: b.value,
            from_inputs: b.from_inputs,
            from_settings: b.from_settings,
            scatter: b.scatter,
            total: b.total,
            warning_kind,
            warning_input,
            warning_input_len,
        }
    }
}

const NO_DETAIL: rm_machdesign_detail = rm_machdesign_detail {
    kind: 0,
    argument: core::ptr::null(),
    argument_len: 0,
    reason: core::ptr::null(),
    reason_len: 0,
    line: 0,
    start: 0,
    end: 0,
};

fn text_parts(t: &'static str) -> (*const u8, usize) {
    if t.is_empty() {
        (core::ptr::null(), 0)
    } else {
        (t.as_ptr(), t.len())
    }
}

/// The status of a plain error, with its detail.
fn plain_status(e: Error) -> rm_machdesign_detail {
    let (kind, name) = match e {
        Error::OutOfRange { argument } => (RM_MACHDESIGN_OUT_OF_RANGE, argument),
        Error::NotFinite { argument } => (RM_MACHDESIGN_NOT_FINITE, argument),
        Error::BadSetting { key } => (RM_MACHDESIGN_BAD_SETTING, key),
        _ => (RM_MACHDESIGN_UNKNOWN_ERROR, ""),
    };
    let (argument, argument_len) = text_parts(name);
    rm_machdesign_detail {
        kind,
        argument,
        argument_len,
        ..NO_DETAIL
    }
}

fn uncertain_status(e: UncertainError) -> rm_machdesign_detail {
    match e {
        UncertainError::BadStdDev { input } => {
            let (argument, argument_len) = text_parts(input);
            rm_machdesign_detail {
                kind: RM_MACHDESIGN_BAD_STD_DEV,
                argument,
                argument_len,
                ..NO_DETAIL
            }
        }
        UncertainError::BadCorrelation { reason } => {
            let (reason, reason_len) = text_parts(reason);
            rm_machdesign_detail {
                kind: RM_MACHDESIGN_BAD_CORRELATION,
                reason,
                reason_len,
                ..NO_DETAIL
            }
        }
        UncertainError::Unavailable(u) => {
            let (reason, reason_len) = text_parts(u.reason);
            rm_machdesign_detail {
                kind: RM_MACHDESIGN_UNAVAILABLE,
                reason,
                reason_len,
                ..NO_DETAIL
            }
        }
        UncertainError::Plain(p) => plain_status(p),
        _ => rm_machdesign_detail {
            kind: RM_MACHDESIGN_UNKNOWN_ERROR,
            ..NO_DETAIL
        },
    }
}

fn config_status(e: ConfigError) -> rm_machdesign_detail {
    let kind = match e.kind {
        ConfigErrorKind::UnknownKey => RM_MACHDESIGN_CONFIG_UNKNOWN_KEY,
        ConfigErrorKind::UnknownSet => RM_MACHDESIGN_CONFIG_UNKNOWN_SET,
        ConfigErrorKind::BadNumber => RM_MACHDESIGN_CONFIG_BAD_NUMBER,
        ConfigErrorKind::OutOfRange => RM_MACHDESIGN_CONFIG_OUT_OF_RANGE,
        ConfigErrorKind::NegativeStdDev => RM_MACHDESIGN_CONFIG_NEGATIVE_STD_DEV,
        ConfigErrorKind::BadSyntax => RM_MACHDESIGN_CONFIG_BAD_SYNTAX,
        ConfigErrorKind::TooDeep => RM_MACHDESIGN_CONFIG_TOO_DEEP,
        ConfigErrorKind::DuplicateKey => RM_MACHDESIGN_CONFIG_DUPLICATE_KEY,
        ConfigErrorKind::DuplicateSection => RM_MACHDESIGN_CONFIG_DUPLICATE_SECTION,
        ConfigErrorKind::NotSupported => RM_MACHDESIGN_CONFIG_NOT_SUPPORTED,
        _ => RM_MACHDESIGN_UNKNOWN_ERROR,
    };
    rm_machdesign_detail {
        kind,
        line: e.line,
        start: e.start,
        end: e.end,
        ..NO_DETAIL
    }
}

/// Give the status of a detail, and store the detail when the caller gave a pointer.
fn fail(d: rm_machdesign_detail, detail: *mut rm_machdesign_detail) -> i32 {
    if !detail.is_null() {
        // SAFETY: the caller promises that a non-null `detail` points to a writable struct.
        unsafe { detail.write(d) };
    }
    d.kind
}

fn simple(kind: i32, detail: *mut rm_machdesign_detail) -> i32 {
    fail(rm_machdesign_detail { kind, ..NO_DETAIL }, detail)
}

/// Run `f` so that a panic gives `RM_MACHDESIGN_INTERNAL`.
fn guard(
    detail: *mut rm_machdesign_detail,
    f: impl FnOnce() -> Result<(), rm_machdesign_detail>,
) -> i32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => RM_MACHDESIGN_OK,
        Ok(Err(d)) => fail(d, detail),
        Err(_) => simple(RM_MACHDESIGN_INTERNAL, detail),
    }
}

fn err(kind: i32) -> rm_machdesign_detail {
    rm_machdesign_detail { kind, ..NO_DETAIL }
}

/// A settings block from a pointer (null and misalignment are refused).
unsafe fn settings_ref<'a>(p: *const u8) -> Result<&'a Settings, rm_machdesign_detail> {
    if p.is_null() {
        return Err(err(RM_MACHDESIGN_NULL_POINTER));
    }
    if (p as usize) % align_of::<Settings>() != 0 {
        return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
    }
    // SAFETY: not null and aligned; the caller promises the block holds a settings record
    // written by `rm_machdesign_settings_default` and not used by another thread.
    Ok(unsafe { &*p.cast::<Settings>() })
}

unsafe fn settings_mut<'a>(p: *mut u8) -> Result<&'a mut Settings, rm_machdesign_detail> {
    if p.is_null() {
        return Err(err(RM_MACHDESIGN_NULL_POINTER));
    }
    if (p as usize) % align_of::<Settings>() != 0 {
        return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
    }
    // SAFETY: as `settings_ref`, and the caller has the only access during the call.
    Ok(unsafe { &mut *p.cast::<Settings>() })
}

unsafe fn text<'a>(p: *const u8, len: usize) -> Result<&'a str, rm_machdesign_detail> {
    if p.is_null() {
        if len == 0 {
            return Ok("");
        }
        return Err(err(RM_MACHDESIGN_NULL_POINTER));
    }
    // SAFETY: the caller promises `p` points to `len` readable bytes.
    let bytes = unsafe { core::slice::from_raw_parts(p, len) };
    core::str::from_utf8(bytes).map_err(|_| err(RM_MACHDESIGN_BAD_UTF8))
}

unsafe fn out_ref<'a, T>(p: *mut T) -> Result<&'a mut T, rm_machdesign_detail> {
    if p.is_null() {
        return Err(err(RM_MACHDESIGN_NULL_POINTER));
    }
    if (p as usize) % align_of::<T>() != 0 {
        return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
    }
    // SAFETY: not null, aligned; the caller promises it is writable.
    Ok(unsafe { &mut *p })
}

/// Size in bytes of the settings block that the caller gives.
#[unsafe(no_mangle)]
pub extern "C" fn rm_machdesign_settings_size() -> usize {
    size_of::<Settings>()
}

/// Alignment in bytes of the settings block.
#[unsafe(no_mangle)]
pub extern "C" fn rm_machdesign_settings_align() -> usize {
    align_of::<Settings>()
}

/// Write the default settings into the caller block.
///
/// # Safety
/// `out` is null or points to `rm_machdesign_settings_size()` writable bytes; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_default(
    out: *mut u8,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        if out.is_null() {
            return Err(err(RM_MACHDESIGN_NULL_POINTER));
        }
        if (out as usize) % align_of::<Settings>() != 0 {
            return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
        }
        // SAFETY: not null and aligned; the caller promises the block has the size of a settings record.
        unsafe { out.cast::<Settings>().write(Settings::DEFAULT) };
        Ok(())
    })
}

/// Read a setting by key (`name`, `field.coefficient`, or the same with `_sd`).
///
/// # Safety
/// Pointers are null or valid for their use; `key` has `key_len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_get(
    settings: *const u8,
    key: *const u8,
    key_len: usize,
    out: *mut rm_machdesign_measured,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, k, o) = unsafe { (settings_ref(settings)?, text(key, key_len)?, out_ref(out)?) };
        let m = s.get(k).ok_or(config_status(ConfigError {
            kind: ConfigErrorKind::UnknownKey,
            line: 0,
            start: 0,
            end: u32::try_from(key_len).unwrap_or(u32::MAX),
        }))?;
        *o = rm_machdesign_measured {
            value: m.value(),
            std_dev: m.std_dev(),
        };
        Ok(())
    })
}

/// Set a setting by key, with a value and a standard deviation. For a key that ends in `_sd`,
/// only `value` is used and it is the new standard deviation.
///
/// # Safety
/// Pointers are null or valid for their use; `key` has `key_len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_set(
    settings: *mut u8,
    key: *const u8,
    key_len: usize,
    value: f64,
    std_dev: f64,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, k) = unsafe { (settings_mut(settings)?, text(key, key_len)?) };
        let m = if k.ends_with("_sd") {
            Measured::exact(value)
        } else {
            Measured::new(value, std_dev).map_err(uncertain_status)?
        };
        s.set(k, m).map_err(config_status)
    })
}

/// Set a setting to the exact fraction `num / den`.
///
/// # Safety
/// Pointers are null or valid for their use; `key` has `key_len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_set_fraction(
    settings: *mut u8,
    key: *const u8,
    key_len: usize,
    num: i64,
    den: i64,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, k) = unsafe { (settings_mut(settings)?, text(key, key_len)?) };
        s.set_fraction(k, num, den).map_err(config_status)
    })
}

/// Select a named set (`set_key`) for a set field (`key`).
///
/// # Safety
/// Pointers are null or valid for their use; each text has its given length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_set_named(
    settings: *mut u8,
    key: *const u8,
    key_len: usize,
    set_key: *const u8,
    set_key_len: usize,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, k, n) = unsafe {
            (
                settings_mut(settings)?,
                text(key, key_len)?,
                text(set_key, set_key_len)?,
            )
        };
        s.set_named(k, n).map_err(config_status)
    })
}

/// Apply the section `machdesign` of a `.yml` text. `applied` receives the number of lines applied.
///
/// # Safety
/// Pointers are null or valid for their use; `text` has `text_len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_apply_yaml(
    settings: *mut u8,
    text_ptr: *const u8,
    text_len: usize,
    applied: *mut usize,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, t, a) = unsafe {
            (
                settings_mut(settings)?,
                text(text_ptr, text_len)?,
                out_ref(applied)?,
            )
        };
        *a = s.apply_yaml(t).map_err(config_status)?;
        Ok(())
    })
}

/// Apply the text of a `.env` file. `applied` receives the number of lines applied.
///
/// # Safety
/// Pointers are null or valid for their use; `text` has `text_len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_apply_env_text(
    settings: *mut u8,
    text_ptr: *const u8,
    text_len: usize,
    applied: *mut usize,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, t, a) = unsafe {
            (
                settings_mut(settings)?,
                text(text_ptr, text_len)?,
                out_ref(applied)?,
            )
        };
        *a = s.apply_env_text(t).map_err(config_status)?;
        Ok(())
    })
}

/// Apply one environment variable. `used` receives 1 when the name is for this library, else 0.
///
/// # Safety
/// Pointers are null or valid for their use; each text has its given length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_apply_env_var(
    settings: *mut u8,
    name: *const u8,
    name_len: usize,
    value: *const u8,
    value_len: usize,
    used: *mut i32,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, n, v, u) = unsafe {
            (
                settings_mut(settings)?,
                text(name, name_len)?,
                text(value, value_len)?,
                out_ref(used)?,
            )
        };
        *u = i32::from(s.apply_env_var(n, v).map_err(config_status)?);
        Ok(())
    })
}

/// Writer into a caller buffer that counts all bytes.
struct Sink {
    buf: *mut u8,
    cap: usize,
    needed: usize,
}

impl core::fmt::Write for Sink {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let room = self.cap.saturating_sub(self.needed).min(s.len());
        if room > 0 {
            // SAFETY: `buf` has `cap` writable bytes and `needed + room <= cap`.
            unsafe { core::ptr::copy_nonoverlapping(s.as_ptr(), self.buf.add(self.needed), room) };
        }
        self.needed += s.len();
        Ok(())
    }
}

/// Write the settings as config text into `buffer` (`capacity` bytes, no NUL byte added).
/// `needed` receives the size of the whole text; the text is complete when `needed <= capacity`.
/// With a null `buffer` and `capacity` 0, only `needed` is set.
///
/// # Safety
/// Pointers are null or valid for their use; `buffer` has `capacity` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_yaml(
    settings: *const u8,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, n) = unsafe { (settings_ref(settings)?, out_ref(needed)?) };
        if buffer.is_null() && capacity != 0 {
            return Err(err(RM_MACHDESIGN_NULL_POINTER));
        }
        let mut sink = Sink {
            buf: buffer,
            cap: capacity,
            needed: 0,
        };
        let _ = core::fmt::write(&mut sink, format_args!("{}", s.yaml()));
        *n = sink.needed;
        Ok(())
    })
}

/// The fingerprint (FNV-1a, 64 bit) of the settings text.
///
/// # Safety
/// Pointers are null or valid for their use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_fingerprint(
    settings: *const u8,
    out: *mut u64,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let (s, o) = unsafe { (settings_ref(settings)?, out_ref(out)?) };
        *o = s.fingerprint();
        Ok(())
    })
}

/// Check that all settings are finite and in range.
///
/// # Safety
/// Pointers are null or valid for their use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_validate(
    settings: *const u8,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let s = unsafe { settings_ref(settings)? };
        s.validate().map_err(config_status)
    })
}

/// Number of settings that `rm_machdesign_settings_info` describes.
#[unsafe(no_mangle)]
pub extern "C" fn rm_machdesign_settings_info_count() -> usize {
    Settings::info().len()
}

/// Describe the setting at `index` (key, unit, citation, locator and text).
///
/// # Safety
/// Pointers are null or valid for their use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_settings_info(
    index: usize,
    out: *mut rm_machdesign_setting_info,
    detail: *mut rm_machdesign_detail,
) -> i32 {
    guard(detail, || {
        // SAFETY: the caller keeps the promises of the function contract.
        let o = unsafe { out_ref(out)? };
        let i = Settings::info()
            .get(index)
            .ok_or(err(RM_MACHDESIGN_BAD_ARGUMENT))?;
        *o = rm_machdesign_setting_info {
            key: i.key.as_ptr(),
            key_len: i.key.len(),
            unit: i.unit.as_ptr(),
            unit_len: i.unit.len(),
            citation: i.citation.as_ptr(),
            citation_len: i.citation.len(),
            locator: i.locator.as_ptr(),
            locator_len: i.locator.len(),
            text: i.text.as_ptr(),
            text_len: i.text.len(),
            exact: i32::from(i.exact),
        };
        Ok(())
    })
}
