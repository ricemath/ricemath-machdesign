# Lint exceptions, second cleanup

Removed 64 of the base's 120 exceptions; 56 remain. No baseline count increased.
The complete C test files, six Rust reference suites and five examples now have no
lint exceptions. C call code is changed through its generator.

No public signature or mathematical formula changed. Floating-point comparisons of
unchanged sentinels use bits, and bounded integer conversions preserve their exact values.
The C replay tests retain bit comparisons with the Rust functions and reference data.

The only retained exceptions in the two generated files preserve the existing public
C parameter and type names. The remaining files below are outside this fixed cleanup batch.

No new mathematical signatures or accuracy claims are introduced. Existing fixture
tolerances are unchanged. The full gate is reserved for merge checks by the work packet.

Validation: 135 tests pass across the six C integration suites and six Rust reference
suites. All five edited examples run successfully. Formatting and workspace Clippy
with warnings denied pass for default and SIMD features. Both C generators and
the dependent JavaScript, Python, C#, Java, Excel, MATLAB, XLL and R generators
report current files. The C header is unchanged from the base.

The retained naming exceptions in edited generated files have explicit ABI
compatibility reasons. Reasons in the 53 exceptions outside this cleanup batch
were not revised; this batch does not claim to justify those existing suppressions.

Remaining baseline entries:

- `capi/src/batch.rs`: 3
- `capi/src/calls.rs`: 1
- `capi/src/calls_more.rs`: 2
- `capi/src/calls_u.rs`: 3
- `capi/src/lib.rs`: 2
- `src/batch/kernel.rs`: 1
- `src/bolt.rs`: 1
- `src/config.rs`: 6
- `src/contact.rs`: 2
- `src/drive.rs`: 2
- `src/dual.rs`: 2
- `src/exact.rs`: 2
- `src/fatigue.rs`: 4
- `src/fracture.rs`: 4
- `src/joint.rs`: 1
- `src/settings.rs`: 2
- `src/spring.rs`: 1
- `src/stress.rs`: 5
- `src/uncertain.rs`: 4
- `wasm/examples/rust_bits.rs`: 4
- `wasm/src/lib.rs`: 3
- `wasm/tests/memory.rs`: 1

Follow-up lint validation: corrected Python string delimiters in the two clamped-member
call expressions without changing their values; the C call generator and header checks
pass. Ruff over tools and tests, formatting, workspace Clippy with warnings denied,
and all 135 selected Rust/C integration tests pass. The test wrapper failed before
execution because it passed `--collect-only` to Cargo; focused Cargo commands passed.
