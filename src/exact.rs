//! Exact numbers: a fraction of two integers is rounded to `f64` one time only.
//! The rules are in `spec/exact.md`.

/// The limit of the size of a numerator and of a denominator: 2^53.
const LIMIT: u64 = 1 << 53;

/// The `f64` nearest to `num/den`. `None` when `den` is below 1, or when `num` or `den` is above 2^53 in size.
///
/// ```
/// use ricemath_machdesign::exact::fraction;
/// assert_eq!(fraction(1, 4), Some(0.25));
/// assert_eq!(fraction(1, 0), None);
/// assert_eq!(fraction(i64::MIN, 1), None);
/// ```
#[must_use]
pub const fn fraction(num: i64, den: i64) -> Option<f64> {
    if den < 1 || num.unsigned_abs() > LIMIT || den.unsigned_abs() > LIMIT {
        return None;
    }
    // Both conversions are exact (at most 2^53) and the one division is correctly rounded.
    #[expect(
        clippy::cast_precision_loss,
        reason = "index to f64 conversion is exact for the sizes used"
    )]
    Some(num as f64 / den as f64)
}

/// The same value as [`fraction`], for a `const` item of the library. A refused fraction stops the build.
///
/// ```ignore
/// const FOUR_OVER_405: f64 = ratio(4, 405);
/// ```
#[expect(clippy::panic, reason = "a refused fraction stops the build")]
pub(crate) const fn ratio(num: i64, den: i64) -> f64 {
    match fraction(num, den) {
        Some(v) => v,
        None => panic!("exact::ratio: the fraction is refused"),
    }
}

/// The text `p/q` of a number of config text: an optional sign, digits, `/`, digits.
/// `None` when the text is not of this form or the fraction is refused.
pub(crate) fn parse_fraction(text: &str) -> Option<f64> {
    let (p, q) = text.split_once('/')?;
    let (neg, digits) = match p.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, p.strip_prefix('+').unwrap_or(p)),
    };
    let all = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    if !all(digits) || !all(q) {
        return None;
    }
    let (Ok(n), Ok(d)) = (digits.parse::<i64>(), q.parse::<i64>()) else {
        return None;
    };
    fraction(if neg { -n } else { n }, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/exact_numbers.tsv");

    #[test]
    fn ratio_in_a_const_has_the_bits_of_the_fixture() {
        const A: f64 = ratio(4, 405);
        const B: f64 = ratio(743, 336);
        const C: f64 = ratio(-1, 5);
        for (id, v) in [("4/405", A), ("743/336", B), ("-1/5", C)] {
            let line = FIXTURE.lines().find(|l| l.starts_with(id)).unwrap();
            let bits = u64::from_str_radix(line.rsplit('\t').next().unwrap(), 16).unwrap();
            assert_eq!(v.to_bits(), bits, "{id}");
        }
    }

    #[test]
    fn limits() {
        assert_eq!(fraction(1 << 53, 1), Some(9_007_199_254_740_992.0));
        assert_eq!(fraction((1 << 53) + 1, 1), None);
        assert_eq!(fraction(1, -1), None);
        assert_eq!(parse_fraction("1/0"), None);
        assert_eq!(parse_fraction("1.5/2"), None);
        assert_eq!(parse_fraction("99999999999999999999/1"), None);
    }
}
