//! Settings: cited constants and choices that the user can change.
//! The rules are in `spec/settings.md`. The data lines are in `spec/constants.tsv` and `spec/settings.tsv`.
//!
//! The parts of this file: the records (`Constants`, `Settings`), the table of keys (`COEFS` and `SETS`), and the
//! access by name. A task that adds a setting adds the field, one entry of the table and one line of
//! `spec/settings.tsv`; the parser of the module `config` does not change.

#![allow(clippy::module_name_repetitions, clippy::unreadable_literal)]

use crate::config::{ConfigError, ConfigErrorKind};
use crate::uncertain::Measured;

const CODATA_CITATION: &str = "CODATA 2022 (Mohr, Newell, Taylor, Tiesinga 2024), arXiv:2409.03787, Table XXXII; read: direct";

/// A set of physical constants in SI units. Each constant is finite and above 0.
///
/// ```
/// use ricemath_machdesign::Constants;
/// let c = Constants::CODATA2022;
/// assert_eq!(c.speed_of_light.value(), 299_792_458.0);
/// assert_eq!(Constants::by_key("codata2022"), Some(c));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constants {
    /// Newtonian constant of gravitation, m^3 kg^-1 s^-2.
    pub gravitational_constant: Measured<f64>,
    /// Speed of light in vacuum, m s^-1 (exact).
    pub speed_of_light: Measured<f64>,
    /// Planck constant, J s (exact).
    pub planck_constant: Measured<f64>,
    /// Boltzmann constant, J K^-1 (exact).
    pub boltzmann_constant: Measured<f64>,
    /// Elementary charge, C (exact); the same number is one electron volt in joules.
    pub elementary_charge: Measured<f64>,
    /// Stefan-Boltzmann constant, W m^-2 K^-4 (exact; computed from 2 pi^5 k^4 / (15 h^3 c^2)).
    pub stefan_boltzmann_constant: Measured<f64>,
    /// The key of the set.
    pub key: &'static str,
    /// The source of the set, with locator and read mark.
    pub citation: &'static str,
}

impl Constants {
    /// The keys of the named sets.
    pub const KEYS: &'static [&'static str] = &["codata2022"];

    /// The CODATA 2022 recommended values (Table XXXII of arXiv:2409.03787).
    ///
    /// ```
    /// use ricemath_machdesign::Constants;
    /// assert_eq!(Constants::CODATA2022.key, "codata2022");
    /// ```
    pub const CODATA2022: Constants = Constants {
        gravitational_constant: Measured::raw(6.67430e-11, 0.00015e-11),
        speed_of_light: Measured::exact(299_792_458.0),
        planck_constant: Measured::exact(6.62607015e-34),
        boltzmann_constant: Measured::exact(1.380649e-23),
        elementary_charge: Measured::exact(1.602176634e-19),
        stefan_boltzmann_constant: Measured::exact(5.6703744191844294e-08),
        key: "codata2022",
        citation: CODATA_CITATION,
    };

    /// Find a named set.
    ///
    /// ```
    /// use ricemath_machdesign::Constants;
    /// assert!(Constants::by_key("codata1900").is_none());
    /// ```
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        match key {
            "codata2022" => Some(Self::CODATA2022),
            _ => None,
        }
    }
}

/// All settings of the library. Every field is public.
///
/// ```
/// use ricemath_machdesign::Settings;
/// let s = Settings::DEFAULT;
/// assert_eq!(s, Settings::default());
/// assert_eq!(s.get("constants.speed_of_light").unwrap().value(), 299_792_458.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// The physical constants (a set field).
    pub constants: Constants,
}

impl Settings {
    /// The built-in defaults.
    pub const DEFAULT: Settings = Settings {
        constants: Constants::CODATA2022,
    };
}

impl Default for Settings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The description of one setting (one line of `spec/settings.tsv`).
///
/// ```
/// use ricemath_machdesign::Settings;
/// assert_eq!(Settings::info()[0].key, "constants");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingInfo {
    /// The key (the field name).
    pub key: &'static str,
    /// The unit, empty for a set field.
    pub unit: &'static str,
    /// The source of the default.
    pub citation: &'static str,
    /// The place in the source, empty when the citation of the set holds it.
    pub locator: &'static str,
    /// True when the default is exact.
    pub exact: bool,
    /// What the setting does.
    pub text: &'static str,
}

static INFO: [SettingInfo; 1] = [SettingInfo {
    key: "constants",
    unit: "",
    citation: "spec/constants.tsv",
    locator: "",
    exact: false,
    text: "The physical constants. Each constant is finite and above 0.",
}];

/// The range of a value.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Range {
    pub lo: f64,
    pub hi: f64,
    /// The lower limit itself is not allowed.
    pub lo_open: bool,
}

impl Range {
    pub(crate) fn contains(&self, v: f64) -> bool {
        v.is_finite()
            && v <= self.hi
            && if self.lo_open {
                v > self.lo
            } else {
                v >= self.lo
            }
    }
}

/// One entry of the table: a numeric field (`field` empty) or one coefficient of a set field.
pub(crate) struct Coef {
    pub field: &'static str,
    pub name: &'static str,
    pub cite: &'static str,
    pub get: fn(&Settings) -> Measured<f64>,
    pub set: fn(&mut Settings, Measured<f64>),
    pub range: Range,
}

/// One set field: its name, the key of the set that it holds, and the selection of a named set.
pub(crate) struct SetField {
    pub name: &'static str,
    pub key: fn(&Settings) -> &'static str,
    pub select: fn(&mut Settings, &str) -> bool,
}

const POSITIVE: Range = Range {
    lo: 0.0,
    hi: f64::INFINITY,
    lo_open: true,
};

macro_rules! constant {
    ($name:ident) => {
        Coef {
            field: "constants",
            name: stringify!($name),
            cite: "codata2022",
            get: |s| s.constants.$name,
            set: |s, v| s.constants.$name = v,
            range: POSITIVE,
        }
    };
}

/// The table of numeric keys, in the order of `spec/settings.tsv`.
pub(crate) static COEFS: [Coef; 6] = [
    constant!(gravitational_constant),
    constant!(speed_of_light),
    constant!(planck_constant),
    constant!(boltzmann_constant),
    constant!(elementary_charge),
    constant!(stefan_boltzmann_constant),
];

/// The table of set fields.
pub(crate) static SETS: [SetField; 1] = [SetField {
    name: "constants",
    key: |s| s.constants.key,
    select: |s, k| match Constants::by_key(k) {
        Some(c) => {
            s.constants = c;
            true
        }
        None => false,
    },
}];

/// Split `key` into the field part and the name part at the first dot.
fn split_key(key: &str) -> (&str, &str) {
    match key.split_once('.') {
        Some((f, n)) => (f, n),
        None => ("", key),
    }
}

/// Find an entry by field and name (name without `_sd`).
pub(crate) fn find_coef(field: &str, name: &str) -> Option<usize> {
    COEFS
        .iter()
        .position(|c| c.field == field && c.name == name)
}

/// Find a set field by name.
pub(crate) fn find_set(name: &str) -> Option<usize> {
    SETS.iter().position(|s| s.name == name)
}

/// Resolve a key to `(entry, is_sd)`.
fn resolve(key: &str) -> Option<(usize, bool)> {
    let (field, name) = split_key(key);
    if let Some(i) = find_coef(field, name) {
        return Some((i, false));
    }
    let base = name.strip_suffix("_sd")?;
    find_coef(field, base).map(|i| (i, true))
}

fn error_at_call(kind: ConfigErrorKind) -> ConfigError {
    ConfigError {
        kind,
        line: 0,
        start: 0,
        end: 0,
    }
}

impl Settings {
    /// The description of each numeric field and each set field, in the order of `spec/settings.tsv`.
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// assert_eq!(Settings::info().len(), 1);
    /// ```
    #[must_use]
    pub fn info() -> &'static [SettingInfo] {
        &INFO
    }

    /// Read a setting by key: `name`, `field.coefficient`, or the same with `_sd`
    /// (the returned value is then the standard deviation).
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// let s = Settings::DEFAULT;
    /// assert_eq!(s.get("constants.gravitational_constant_sd").unwrap().value(), 0.00015e-11);
    /// assert!(s.get("constants.nope").is_none());
    /// ```
    #[must_use]
    pub fn get(&self, key: &str) -> Option<Measured<f64>> {
        let (i, sd) = resolve(key)?;
        let m = (COEFS[i].get)(self);
        Some(if sd { Measured::exact(m.std_dev()) } else { m })
    }

    /// Set a setting by key. With a key that ends in `_sd`, only the standard deviation changes
    /// (the `value` of the argument is the new standard deviation). The key of the set does not change.
    ///
    /// # Errors
    /// `UnknownKey`, `OutOfRange` or `NegativeStdDev`, with line 0. The settings stay as they were.
    ///
    /// ```
    /// use ricemath_machdesign::{Measured, Settings};
    /// let mut s = Settings::DEFAULT;
    /// s.set("constants.speed_of_light", Measured::exact(3.0e8)).unwrap();
    /// assert_eq!(s.constants.speed_of_light.value(), 3.0e8);
    /// assert!(s.set("constants.speed_of_light", Measured::exact(-1.0)).is_err());
    /// ```
    pub fn set(&mut self, key: &str, value: Measured<f64>) -> Result<(), ConfigError> {
        let (i, sd) = resolve(key).ok_or_else(|| error_at_call(ConfigErrorKind::UnknownKey))?;
        let entry = &COEFS[i];
        let old = (entry.get)(self);
        let new = if sd {
            let v = value.value();
            if !v.is_finite() || v < 0.0 {
                return Err(error_at_call(ConfigErrorKind::NegativeStdDev));
            }
            Measured::raw(old.value(), v)
        } else {
            if !entry.range.contains(value.value()) {
                return Err(error_at_call(ConfigErrorKind::OutOfRange));
            }
            value
        };
        (entry.set)(self, new);
        Ok(())
    }

    /// Set a setting to the fraction `num/den` (an exact value, standard deviation 0).
    ///
    /// # Errors
    /// `UnknownKey`, `BadNumber` (a fraction that `exact::fraction` refuses) or `OutOfRange`, with line 0.
    /// The settings stay as they were.
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_fraction("constants.gravitational_constant", 1, 3).unwrap();
    /// assert_eq!(s.constants.gravitational_constant.value(), 1.0 / 3.0);
    /// assert!(s.set_fraction("constants.gravitational_constant", 1, 0).is_err());
    /// ```
    pub fn set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError> {
        let (i, sd) = resolve(key).ok_or_else(|| error_at_call(ConfigErrorKind::UnknownKey))?;
        let v = crate::exact::fraction(num, den)
            .ok_or_else(|| error_at_call(ConfigErrorKind::BadNumber))?;
        if sd {
            return self.set(key, Measured::exact(v));
        }
        let entry = &COEFS[i];
        if !entry.range.contains(v) {
            return Err(error_at_call(ConfigErrorKind::OutOfRange));
        }
        (entry.set)(self, Measured::exact(v));
        Ok(())
    }

    /// Select a named set for a set field.
    ///
    /// # Errors
    /// `UnknownKey` when `key` is not a set field, `UnknownSet` when `set_key` is not a named set of that field.
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_named("constants", "codata2022").unwrap();
    /// assert!(s.set_named("constants", "other").is_err());
    /// ```
    pub fn set_named(&mut self, key: &str, set_key: &str) -> Result<(), ConfigError> {
        let i = find_set(key).ok_or_else(|| error_at_call(ConfigErrorKind::UnknownKey))?;
        if (SETS[i].select)(self, set_key) {
            Ok(())
        } else {
            Err(error_at_call(ConfigErrorKind::UnknownSet))
        }
    }

    /// Check that each value is finite and in its range.
    ///
    /// # Errors
    /// `OutOfRange` or `NegativeStdDev`, with line 0.
    ///
    /// ```
    /// use ricemath_machdesign::Settings;
    /// assert!(Settings::DEFAULT.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<(), ConfigError> {
        for entry in &COEFS {
            let m = (entry.get)(self);
            if !entry.range.contains(m.value()) {
                return Err(error_at_call(ConfigErrorKind::OutOfRange));
            }
            if !m.std_dev().is_finite() || m.std_dev() < 0.0 {
                return Err(error_at_call(ConfigErrorKind::NegativeStdDev));
            }
        }
        Ok(())
    }

    /// The key of the set that a set field holds now.
    pub(crate) fn set_key_of(&self, set_index: usize) -> &'static str {
        (SETS[set_index].key)(self)
    }
}

/// One coefficient of a named set of any kind.
///
/// ```
/// use ricemath_machdesign::named_set_value;
/// assert_eq!(named_set_value("codata2022", "speed_of_light").unwrap().value(), 299_792_458.0);
/// assert!(named_set_value("codata2022", "nope").is_none());
/// ```
#[must_use]
pub fn named_set_value(set_key: &str, coefficient: &str) -> Option<Measured<f64>> {
    for set in &SETS {
        let mut s = Settings::DEFAULT;
        if (set.select)(&mut s, set_key) {
            let i = find_coef(set.name, coefficient)?;
            return Some((COEFS[i].get)(&s));
        }
    }
    None
}
