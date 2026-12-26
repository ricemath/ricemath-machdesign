//! The config text forms of `spec/settings.md` sections 3 and 4: a small subset of YAML and the `.env` form.
//!
//! One parser serves both forms. It knows nothing about the fields: it looks each key up in the table of the
//! module `settings`. It does not allocate memory. The text is read in three passes, so that the order of the
//! lines does not matter: (0) check every line and select named sets, (1) set the values (their standard
//! deviation becomes 0), (2) set the standard deviations.

#![expect(
    clippy::indexing_slicing,
    reason = "array indices are checked or fixed by the formula"
)]
#![expect(
    clippy::module_name_repetitions,
    reason = "the form of the formula is kept"
)]
#![expect(clippy::too_many_lines, reason = "long table-like function")]

use crate::settings::{COEFS, SETS, Settings, find_coef, find_set};
use crate::uncertain::Measured;
use core::fmt;

/// The name of the section in a config file.
const SECTION: &str = "machdesign";
/// The start of the name of an environment variable.
const PREFIX: &str = "RICEMATH_MACHDESIGN_";

/// The kind of a config error.
///
/// ```
/// use ricemath_machdesign::{ConfigErrorKind, Settings};
/// let e = Settings::from_yaml("machdesign:\n  nope: 1\n").unwrap_err();
/// assert_eq!(e.kind, ConfigErrorKind::UnknownKey);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigErrorKind {
    /// A key of the section is not a setting.
    UnknownKey,
    /// A set name is not a named set of the field.
    UnknownSet,
    /// A value is not a finite number.
    BadNumber,
    /// A value is outside its range.
    OutOfRange,
    /// A standard deviation is negative.
    NegativeStdDev,
    /// The text is not in the accepted form.
    BadSyntax,
    /// A block is deeper than two levels below the section name.
    TooDeep,
    /// A key occurs two times.
    DuplicateKey,
    /// The section occurs two times.
    DuplicateSection,
    /// The text is correct YAML but outside the subset (a list, a flow mapping, an anchor).
    NotSupported,
}

impl ConfigErrorKind {
    fn text(self) -> &'static str {
        match self {
            Self::UnknownKey => "unknown key",
            Self::UnknownSet => "unknown set name",
            Self::BadNumber => "value is not a finite number",
            Self::OutOfRange => "value is outside its range",
            Self::NegativeStdDev => "standard deviation is negative",
            Self::BadSyntax => "text is not in the accepted form",
            Self::TooDeep => "block is deeper than two levels",
            Self::DuplicateKey => "key occurs two times",
            Self::DuplicateSection => "section occurs two times",
            Self::NotSupported => "YAML form is not supported",
        }
    }
}

/// An error of the config text, with the place of the fault.
///
/// ```
/// use ricemath_machdesign::Settings;
/// let e = Settings::from_yaml("machdesign:\n  nope: 1\n").unwrap_err();
/// assert_eq!((e.line, e.start, e.end), (2, 14, 18));
/// assert_eq!(e.to_string(), "line 2: unknown key");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigError {
    /// What is wrong.
    pub kind: ConfigErrorKind,
    /// The line (first line 1; 0 for a call of `set`).
    pub line: u32,
    /// First byte of the key or value that is wrong.
    pub start: u32,
    /// Byte after the last byte of the key or value that is wrong.
    pub end: u32,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind.text())
    }
}

#[cfg(feature = "std")]
impl core::error::Error for ConfigError {}

fn u(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A place in the text: `(line, start, end)`.
#[derive(Clone, Copy)]
struct Place {
    line: u32,
    start: u32,
    end: u32,
}

impl Place {
    fn err(self, kind: ConfigErrorKind) -> ConfigError {
        ConfigError {
            kind,
            line: self.line,
            start: self.start,
            end: self.end,
        }
    }
}

const MAX_ENTRIES: usize = 128;
const _: () = assert!(COEFS.len() <= MAX_ENTRIES && SETS.len() <= MAX_ENTRIES);

/// Which keys were seen (duplicate check of the `.yml` form).
struct Seen {
    value: [bool; MAX_ENTRIES],
    sd: [bool; MAX_ENTRIES],
    set: [bool; MAX_ENTRIES],
}

struct Ctx {
    phase: u8,
    check_dup: bool,
    ci: bool,
    seen: Seen,
}

impl Ctx {
    fn new(phase: u8, check_dup: bool, ci: bool) -> Self {
        Self {
            phase,
            check_dup,
            ci,
            seen: Seen {
                value: [false; MAX_ENTRIES],
                sd: [false; MAX_ENTRIES],
                set: [false; MAX_ENTRIES],
            },
        }
    }
}

/// One `key: value` of the text.
struct Leaf<'a> {
    field: &'a str,
    name: &'a str,
    raw: &'a str,
    key: Place,
    val: Place,
}

enum Target {
    Select(usize),
    Value(usize),
    Sd(usize),
}

fn same(a: &str, b: &str, ci: bool) -> bool {
    if ci {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

fn strip_sd(name: &str, ci: bool) -> Option<&str> {
    let n = name.len();
    if n > 3 && same(&name[n - 3..], "_sd", ci) && name.is_char_boundary(n - 3) {
        Some(&name[..n - 3])
    } else {
        None
    }
}

fn find_coef_ci(field: &str, name: &str, ci: bool) -> Option<usize> {
    if ci {
        COEFS
            .iter()
            .position(|c| same(c.field, field, true) && same(c.name, name, true))
    } else {
        find_coef(field, name)
    }
}

fn find_set_ci(name: &str, ci: bool) -> Option<usize> {
    if ci {
        SETS.iter().position(|s| same(s.name, name, true))
    } else {
        find_set(name)
    }
}

fn target(field: &str, name: &str, ci: bool) -> Option<Target> {
    if field.is_empty() {
        if let Some(i) = find_set_ci(name, ci) {
            return Some(Target::Select(i));
        }
    } else if same(name, "set", ci) {
        if let Some(i) = find_set_ci(field, ci) {
            return Some(Target::Select(i));
        }
    }
    if let Some(i) = find_coef_ci(field, name, ci) {
        return Some(Target::Value(i));
    }
    let base = strip_sd(name, ci)?;
    find_coef_ci(field, base, ci).map(Target::Sd)
}

/// The text of a value: quotes removed. A form that is outside the subset gives `NotSupported`.
fn value_text(raw: &str) -> Result<&str, ConfigErrorKind> {
    let b = raw.as_bytes();
    match b.first() {
        None => Ok(raw),
        Some(&q) if q == b'"' || q == b'\'' => {
            if b.len() >= 2 && b[b.len() - 1] == q {
                Ok(&raw[1..raw.len() - 1])
            } else {
                Err(ConfigErrorKind::BadSyntax)
            }
        }
        Some(b'[' | b'{' | b'&' | b'*' | b'!' | b'|' | b'>' | b'?' | b'%' | b'@' | b'`') => {
            Err(ConfigErrorKind::NotSupported)
        }
        Some(b'-') if b.len() == 1 || b[1] == b' ' => Err(ConfigErrorKind::NotSupported),
        Some(_) => {
            if raw.contains(": ") {
                Err(ConfigErrorKind::BadSyntax)
            } else {
                Ok(raw)
            }
        }
    }
}

/// The one reader of number text for both forms: a fraction `p/q` (spec/exact.md section 4) or a decimal.
/// Each other text with a `/` is not a number.
pub(crate) fn parse_number(text: &str) -> Option<f64> {
    if text.contains('/') {
        return crate::exact::parse_fraction(text);
    }
    let v: f64 = text.parse().ok()?;
    v.is_finite().then_some(v)
}

fn is_word(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'+' | b'-'))
}

/// Check one leaf and, in the pass that owns the change, apply it.
fn apply_leaf(s: &mut Settings, ctx: &mut Ctx, leaf: &Leaf<'_>) -> Result<(), ConfigError> {
    let t = target(leaf.field, leaf.name, ctx.ci)
        .ok_or_else(|| leaf.key.err(ConfigErrorKind::UnknownKey))?;
    if ctx.check_dup && ctx.phase == 0 {
        let flag = match t {
            Target::Select(i) => &mut ctx.seen.set[i],
            Target::Value(i) => &mut ctx.seen.value[i],
            Target::Sd(i) => &mut ctx.seen.sd[i],
        };
        if *flag {
            return Err(leaf.key.err(ConfigErrorKind::DuplicateKey));
        }
        *flag = true;
    }
    let text = value_text(leaf.raw).map_err(|k| leaf.val.err(k))?;
    match t {
        Target::Select(i) => {
            if !is_word(text) {
                return Err(leaf.val.err(ConfigErrorKind::BadSyntax));
            }
            if ctx.phase == 0 && !(SETS[i].select)(s, text) {
                return Err(leaf.val.err(ConfigErrorKind::UnknownSet));
            }
        }
        Target::Value(i) => {
            let v = parse_number(text).ok_or_else(|| leaf.val.err(ConfigErrorKind::BadNumber))?;
            if !COEFS[i].range.contains(v) {
                return Err(leaf.val.err(ConfigErrorKind::OutOfRange));
            }
            if ctx.phase == 1 {
                (COEFS[i].set)(s, Measured::raw(v, 0.0));
            }
        }
        Target::Sd(i) => {
            let v = parse_number(text).ok_or_else(|| leaf.val.err(ConfigErrorKind::BadNumber))?;
            if v < 0.0 {
                return Err(leaf.val.err(ConfigErrorKind::NegativeStdDev));
            }
            if ctx.phase == 2 {
                let old = (COEFS[i].get)(s);
                (COEFS[i].set)(s, Measured::raw(old.value(), v));
            }
        }
    }
    Ok(())
}

/// The lines of a text with their first byte: LF or CR LF ends a line.
struct Lines<'a> {
    text: &'a str,
    pos: usize,
    no: u32,
}

impl<'a> Iterator for Lines<'a> {
    type Item = (u32, usize, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.text.len() {
            return None;
        }
        let rest = &self.text[self.pos..];
        let (len, adv) = match rest.find('\n') {
            Some(i) => (i, i + 1),
            None => (rest.len(), rest.len()),
        };
        let mut line = &rest[..len];
        if let Some(l) = line.strip_suffix('\r') {
            line = l;
        }
        let start = self.pos;
        self.pos += adv;
        self.no += 1;
        Some((self.no, start, line))
    }
}

fn lines(text: &str) -> Lines<'_> {
    Lines {
        text,
        pos: 0,
        no: 0,
    }
}

/// The line without its comment and without trailing spaces.
fn strip_comment(line: &str) -> &str {
    let b = line.as_bytes();
    let mut quote = 0u8;
    for (i, &c) in b.iter().enumerate() {
        if quote != 0 {
            if c == quote {
                quote = 0;
            }
        } else if (c == b'"' || c == b'\'') && (i == 0 || b[i - 1] == b' ' || b[i - 1] == b':') {
            quote = c;
        } else if c == b'#' && (i == 0 || b[i - 1] == b' ') {
            return line[..i].trim_end_matches(' ');
        }
    }
    line.trim_end_matches(' ')
}

/// Split `key: rest` at the first colon that is followed by a space or the end.
fn split_pair(content: &str) -> Option<(&str, &str, usize)> {
    let b = content.as_bytes();
    for i in 0..b.len() {
        if b[i] == b':' && (i + 1 == b.len() || b[i + 1] == b' ') {
            let rest = &content[i + 1..];
            let lead = rest.len() - rest.trim_start_matches(' ').len();
            return Some((
                content[..i].trim_end_matches(' '),
                rest.trim_start_matches(' '),
                i + 1 + lead,
            ));
        }
    }
    None
}

fn split_dot(key: &str) -> (&str, &str) {
    key.split_once('.').unwrap_or(("", key))
}

fn is_item(content: &str) -> bool {
    content == "-" || content.starts_with("- ")
}

/// Make a leaf of the `.yml` form. `at` is the byte offset of `content` in the text.
fn yaml_leaf<'a>(
    field_of_block: &'a str,
    key: &'a str,
    rest: &'a str,
    rest_off: usize,
    line: u32,
    at: usize,
) -> Leaf<'a> {
    let (field, name) = if field_of_block.is_empty() {
        split_dot(key)
    } else {
        (field_of_block, key)
    };
    Leaf {
        field,
        name,
        raw: rest,
        key: Place {
            line,
            start: u32_of(at),
            end: u32_of(at + key.len()),
        },
        val: Place {
            line,
            start: u32_of(at + rest_off),
            end: u32_of(at + rest_off + rest.len()),
        },
    }
}

fn u32_of(n: usize) -> u32 {
    u(n)
}

/// One pass over a `.yml` text. Returns the number of `key: value` lines.
fn yaml_pass(text: &str, s: &mut Settings, ctx: &mut Ctx) -> Result<usize, ConfigError> {
    let mut in_section = false;
    let mut section_seen = false;
    let mut doc_start = false;
    let mut content_seen = false;
    let mut i1: Option<usize> = None;
    let mut i2: Option<usize> = None;
    let mut parent: Option<usize> = None;
    let mut pending1: Option<Place> = None;
    let mut pending2: Option<Place> = None;
    let mut count = 0usize;
    for (no, start, raw_line) in lines(text) {
        if raw_line.trim().is_empty() {
            continue;
        }
        let ind = raw_line.len() - raw_line.trim_start_matches(' ').len();
        if raw_line.as_bytes().get(ind) == Some(&b'\t') {
            if in_section {
                return Err(Place {
                    line: no,
                    start: u(start + ind),
                    end: u(start + ind + 1),
                }
                .err(ConfigErrorKind::BadSyntax));
            }
            continue;
        }
        let content = strip_comment(&raw_line[ind..]);
        if content.is_empty() {
            continue;
        }
        let at = start + ind;
        let whole = Place {
            line: no,
            start: u(at),
            end: u(at + content.len()),
        };
        if ind == 0 {
            if content == "---" {
                if content_seen || doc_start {
                    return Err(whole.err(ConfigErrorKind::BadSyntax));
                }
                doc_start = true;
                continue;
            }
            content_seen = true;
            if let Some(p) = pending2.or(pending1) {
                return Err(p.err(ConfigErrorKind::BadSyntax));
            }
            (i1, i2, parent, pending1, pending2) = (None, None, None, None, None);
            if is_item(content) {
                if in_section {
                    return Err(whole.err(ConfigErrorKind::NotSupported));
                }
                continue;
            }
            let Some((key, rest, rest_off)) = split_pair(content) else {
                return Err(whole.err(ConfigErrorKind::BadSyntax));
            };
            in_section = false;
            if key == SECTION {
                if section_seen {
                    return Err(Place {
                        line: no,
                        start: u(at),
                        end: u(at + key.len()),
                    }
                    .err(ConfigErrorKind::DuplicateSection));
                }
                section_seen = true;
                in_section = true;
                if !rest.is_empty() {
                    let place = Place {
                        line: no,
                        start: u(at + rest_off),
                        end: u(at + rest_off + rest.len()),
                    };
                    let kind = if matches!(rest.as_bytes()[0], b'{' | b'[') {
                        ConfigErrorKind::NotSupported
                    } else {
                        ConfigErrorKind::BadSyntax
                    };
                    return Err(place.err(kind));
                }
            }
            continue;
        }
        content_seen = true;
        if !in_section {
            continue;
        }
        if is_item(content) {
            return Err(whole.err(ConfigErrorKind::NotSupported));
        }
        let level1 = *i1.get_or_insert(ind);
        if ind < level1 {
            return Err(whole.err(ConfigErrorKind::BadSyntax));
        }
        let Some((key, rest, rest_off)) = split_pair(content) else {
            return Err(whole.err(ConfigErrorKind::BadSyntax));
        };
        let key_place = Place {
            line: no,
            start: u(at),
            end: u(at + key.len()),
        };
        if ind == level1 {
            if let Some(p) = pending2.or(pending1) {
                return Err(p.err(ConfigErrorKind::BadSyntax));
            }
            (i2, parent, pending1, pending2) = (None, None, None, None);
            if rest.is_empty() {
                if let Some(idx) = find_set(key) {
                    parent = Some(idx);
                    pending1 = Some(key_place);
                    if ctx.phase == 0 {
                        let _ = idx;
                    }
                    continue;
                }
            }
            apply_leaf(s, ctx, &yaml_leaf("", key, rest, rest_off, no, at))?;
            count += 1;
            continue;
        }
        let Some(p) = parent else {
            return Err(whole.err(ConfigErrorKind::BadSyntax));
        };
        let level2 = *i2.get_or_insert(ind);
        if ind > level2 {
            return Err(whole.err(ConfigErrorKind::TooDeep));
        }
        if ind < level2 {
            return Err(whole.err(ConfigErrorKind::BadSyntax));
        }
        pending1 = None;
        if let Some(prev) = pending2.take() {
            return Err(prev.err(ConfigErrorKind::BadSyntax));
        }
        if rest.is_empty() {
            pending2 = Some(key_place);
            continue;
        }
        apply_leaf(
            s,
            ctx,
            &yaml_leaf(SETS[p].name, key, rest, rest_off, no, at),
        )?;
        count += 1;
    }
    if let Some(p) = pending2.or(pending1) {
        return Err(p.err(ConfigErrorKind::BadSyntax));
    }
    Ok(count)
}

/// One pass over a `.env` text.
fn env_pass(text: &str, s: &mut Settings, ctx: &mut Ctx) -> Result<usize, ConfigError> {
    let mut count = 0usize;
    for (no, start, raw_line) in lines(text) {
        let lead = raw_line.len() - raw_line.trim_start().len();
        let mut body = raw_line.trim();
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        let mut off = start + lead;
        if let Some(r) = body.strip_prefix("export ") {
            let r2 = r.trim_start();
            off += body.len() - r2.len();
            body = r2;
        }
        if !body.starts_with(PREFIX) {
            continue;
        }
        let whole = Place {
            line: no,
            start: u(off),
            end: u(off + body.len()),
        };
        let Some((name, value)) = body.split_once('=') else {
            return Err(whole.err(ConfigErrorKind::BadSyntax));
        };
        let name_t = name.trim_end();
        let vlead = value.len() - value.trim_start().len();
        let vtext = value.trim();
        let voff = off + name.len() + 1 + vlead;
        let key = Place {
            line: no,
            start: u(off),
            end: u(off + name_t.len()),
        };
        let val = Place {
            line: no,
            start: u(voff),
            end: u(voff + vtext.len()),
        };
        env_leaf(s, ctx, &name_t[PREFIX.len()..], vtext, key, val)?;
        count += 1;
    }
    Ok(count)
}

fn env_leaf(
    s: &mut Settings,
    ctx: &mut Ctx,
    key: &str,
    value: &str,
    kp: Place,
    vp: Place,
) -> Result<(), ConfigError> {
    let (field, name) = key.split_once("__").unwrap_or(("", key));
    apply_leaf(
        s,
        ctx,
        &Leaf {
            field,
            name,
            raw: value,
            key: kp,
            val: vp,
        },
    )
}

impl Settings {
    /// Apply the section `machdesign` of a `.yml` text. Returns the number of `key: value` lines applied.
    /// The settings do not change when it returns an error.
    ///
    /// # Errors
    /// A `ConfigError` with the line and the byte range of the fault.
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// let mut s = Settings::DEFAULT;
    /// let n = s.apply_yaml("machdesign:\n  constants.speed_of_light: 3e8\n").unwrap();
    /// assert_eq!(n, 1);
    /// assert_eq!(s.constants.speed_of_light.value(), 3e8);
    /// ```
    pub fn apply_yaml(&mut self, text: &str) -> Result<usize, ConfigError> {
        let mut work = *self;
        let mut count = 0;
        for phase in 0..3 {
            let mut ctx = Ctx::new(phase, true, false);
            let n = yaml_pass(text, &mut work, &mut ctx)?;
            if phase == 0 {
                count = n;
            }
        }
        *self = work;
        Ok(count)
    }

    /// Apply the text of a `.env` file. Returns the number of lines applied.
    /// The settings do not change when it returns an error.
    ///
    /// # Errors
    /// A `ConfigError` with the line and the byte range of the fault.
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// let mut s = Settings::DEFAULT;
    /// let n = s.apply_env_text("RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT=3e8\n").unwrap();
    /// assert_eq!(n, 1);
    /// ```
    pub fn apply_env_text(&mut self, text: &str) -> Result<usize, ConfigError> {
        let mut work = *self;
        let mut count = 0;
        for phase in 0..3 {
            let mut ctx = Ctx::new(phase, false, true);
            let n = env_pass(text, &mut work, &mut ctx)?;
            if phase == 0 {
                count = n;
            }
        }
        *self = work;
        Ok(count)
    }

    /// Apply one environment variable. Returns `false` when the name is not for this library.
    ///
    /// # Errors
    /// A `ConfigError` (line 0; the ranges are in `name` for the key and in `value` for the value).
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert!(s.apply_env_var("RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT", "3e8").unwrap());
    /// assert!(!s.apply_env_var("HOME", "/root").unwrap());
    /// ```
    pub fn apply_env_var(&mut self, name: &str, value: &str) -> Result<bool, ConfigError> {
        if !name.starts_with(PREFIX) {
            return Ok(false);
        }
        let mut work = *self;
        let kp = Place {
            line: 0,
            start: u(PREFIX.len()),
            end: u(name.len()),
        };
        let vtext = value.trim();
        let vp = Place {
            line: 0,
            start: u(value.len() - value.trim_start().len()),
            end: u(value.trim_end().len()),
        };
        for phase in 0..3 {
            let mut ctx = Ctx::new(phase, false, true);
            env_leaf(&mut work, &mut ctx, &name[PREFIX.len()..], vtext, kp, vp)?;
        }
        *self = work;
        Ok(true)
    }

    /// The defaults, then `apply_yaml`.
    ///
    /// # Errors
    /// As `apply_yaml`.
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// let s = Settings::from_yaml("machdesign:\n  constants: codata2022\n").unwrap();
    /// assert_eq!(s, Settings::DEFAULT);
    /// ```
    pub fn from_yaml(text: &str) -> Result<Self, ConfigError> {
        let mut s = Self::DEFAULT;
        s.apply_yaml(text)?;
        Ok(s)
    }

    /// The full settings as config text. `from_yaml` of this text gives equal settings
    /// (for a set that has a named key).
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// let text = Settings::DEFAULT.yaml().to_string();
    /// assert!(text.starts_with("machdesign:\n"));
    /// assert_eq!(Settings::from_yaml(&text).unwrap(), Settings::DEFAULT);
    /// ```
    #[must_use]
    pub fn yaml(&self) -> impl fmt::Display {
        YamlText(*self)
    }

    /// FNV-1a (64 bit) of the bytes of the text of `yaml()`. It is not a security hash.
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// assert_eq!(Settings::DEFAULT.fingerprint(), Settings::DEFAULT.fingerprint());
    /// ```
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        use fmt::Write;
        struct Fnv(u64);
        impl Write for Fnv {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                for &b in s.as_bytes() {
                    self.0 ^= u64::from(b);
                    self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
                }
                Ok(())
            }
        }
        let mut h = Fnv(0xcbf2_9ce4_8422_2325);
        let _ = write!(h, "{}", self.yaml());
        h.0
    }
}

struct YamlText(Settings);

/// The number of digits in the shortest scientific text of `v` (no memory is allocated).
fn significant_digits(v: f64) -> usize {
    struct Count(usize, bool);
    impl fmt::Write for Count {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            for b in s.bytes() {
                if b == b'e' {
                    self.1 = true;
                }
                if b.is_ascii_digit() && !self.1 {
                    self.0 += 1;
                }
            }
            Ok(())
        }
    }
    let mut c = Count(0, false);
    let _ = fmt::Write::write_fmt(&mut c, format_args!("{:e}", v.abs()));
    c.0
}

/// An exact value is written as `p/q` when its decimal text is long and a short fraction gives the same bits
/// (spec/exact.md section 4 rule 5). Each other value is written as a decimal.
#[expect(
    clippy::cast_precision_loss,
    reason = "index to f64 conversion is exact for the sizes used"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "checked value fits the target type"
)]
#[expect(clippy::float_cmp, reason = "exact comparison is the intended test")]
fn write_value(f: &mut fmt::Formatter<'_>, v: f64, sd: f64) -> fmt::Result {
    if sd == 0.0 && v.is_finite() && v != libm::trunc(v) {
        let significant = significant_digits(v);
        if significant > 15 {
            for q in 1..=100_000_i64 {
                // The nearest numerator for this denominator; the check below decides.
                let p = libm::round(v * q as f64);
                if p.abs() > 9.0e15 {
                    break;
                }
                let p = p as i64;
                if p != 0 && crate::exact::fraction(p, q) == Some(v) {
                    return write!(f, "{p}/{q}");
                }
            }
        }
    }
    write!(f, "{v}")
}

fn write_coef(f: &mut fmt::Formatter<'_>, s: &Settings, i: usize, indent: &str) -> fmt::Result {
    let c = &COEFS[i];
    let m = (c.get)(s);
    write!(f, "{indent}{}: ", c.name)?;
    write_value(f, m.value(), m.std_dev())?;
    writeln!(f, "   # {}", c.cite)?;
    if m.std_dev() != 0.0 {
        writeln!(f, "{indent}{}_sd: {}   # {}", c.name, m.std_dev(), c.cite)?;
    }
    Ok(())
}

impl fmt::Display for YamlText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = &self.0;
        writeln!(f, "{SECTION}:")?;
        for info in Settings::info() {
            if let Some(si) = find_set(info.key) {
                let key = s.set_key_of(si);
                writeln!(f, "  {}:   # {key}", info.key)?;
                writeln!(f, "    set: {key}   # {key}")?;
                for (i, c) in COEFS.iter().enumerate() {
                    if c.field == info.key {
                        write_coef(f, s, i, "    ")?;
                    }
                }
            } else if let Some(i) = find_coef("", info.key) {
                write_coef(f, s, i, "  ")?;
            }
        }
        Ok(())
    }
}
