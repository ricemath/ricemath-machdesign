# Exact numbers stay exact (Rust)

## New signatures
- `exact::fraction(num: i64, den: i64) -> Option<f64>` (public, `const`).
- `exact::ratio(num: i64, den: i64) -> f64` (crate-private, `const`; a refused fraction stops the build).
- `exact::parse_fraction(text) -> Option<Option<f64>>` (crate-private): the reader of `p/q` text.
- `Settings::set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError>`.
- `config::parse_number` is the one reader of number text for the `.yml` and the `.env` form.
- `yaml()` writes `p/q` for an exact value by section 4 rule 5 of `spec/exact.md`.

## Changed literals
None. The check `tools/check_exact_numbers.py` found no refused literal in `src/`: each decimal literal is exact in
binary or is a number of `spec/constants.tsv`. No result changed in any bit.

## Reference values
`tools/oracle/exact_numbers.py` writes `tests/fixtures/exact_numbers.tsv`. The value of `stefan_boltzmann_constant`
in `spec/constants.tsv` has the bits of the generator (`3e6e714da26d017a`); no line was left out.

## Left out
- `spec/settings.tsv` has no default that is a fraction, so it did not change.
- The case "`-1/5` written as `-0.2`" is not reachable through the settings: each present key is above 0. The
  test writes `0.2` as a decimal instead.
