# Batch calls with scalar kernels (Rust)

Module `batch`. Each call gives for each element the bits of the plain function (`to_bits` tests in tests/batch.rs).
No allocation; chunks of at most 64 elements on the stack; `no_std` stays. `batch_kernel()` returns `"scalar"`.

Types: `BatchError::LengthMismatch { argument, expected, found }`; `Elements = Option<(usize, Error)>`, the first invalid index with the error of the plain function.

## Signatures

- `fn octahedral_shear_stress_batch(s1: &[f64], s2: &[f64], s3: &[f64], out: &mut [f64]) -> Result<Option<(usize, Error)>, BatchError>`
- `fn tresca_stress_batch(s1: &[f64], s2: &[f64], s3: &[f64], out: &mut [f64]) -> Result<Option<(usize, Error)>, BatchError>`
- `fn helical_spring_stress_batch(force: &[f64], d_mean: &[f64], d: &[f64], out: &mut [f64]) -> Result<Option<(usize, Error)>, BatchError>`
- `fn helical_spring_rate_batch(g: &[f64], d: &[f64], d_mean: &[f64], na: &[f64], out: &mut [f64]) -> Result<Option<(usize, Error)>, BatchError>`
- `fn bolt_torque_batch(k: &[f64], d: &[f64], force: &[f64], out: &mut [f64]) -> Result<Option<(usize, Error)>, BatchError>`
- `fn gear_tooth_bending_stress_batch(wt: &[f64], b: &[f64], m: &[f64], y: &[f64], k: &[f64], out: &mut [f64]) -> Result<Option<(usize, Error)>, BatchError>`
- `fn endurance_limit_estimate_batch(settings: &Settings, sut: &[f64], out: &mut [f64]) -> Result<Option<(usize, Error)>, BatchError>`
- `fn batch_kernel() -> &'static str`

## Measured accuracy

Zero difference: the results are equal bit for bit with the plain functions on the fixture rows and lengths 0, 1, 63, 64, 65 and 200.

## Left out

See docs/benchmarks.md for the functions that were not chosen and the reasons. No SIMD code and no `unsafe` line yet.
