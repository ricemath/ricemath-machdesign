# Complete npm package

The package adds `load(source?: WasmSource): Promise<void>` and makes the source of
`init(source?: WasmSource): Promise<void>` optional. Both load the adjacent
`machdesign.wasm` when called without a source. Explicit bytes, compiled modules
and responses retain their existing behavior. The type declarations are generated.

`wasm/build-npm.sh` builds the wasm module and copies the licences into the package.
The archive test installs the tarball offline outside the checkout, checks every
archive member against the package allowlist, and compares a reference stress
result bit for bit with the generated Rust result. The existing wasm replay covers
41 configuration cases and three reference rows with zero failures.

The npm workflow validates the tag version, tests the complete archive, and grants
OIDC permission only to the publish job. Manual dispatch performs a dry run and
cannot enter the publish job, even when the selected ref is a tag. Actual npm
publishing requires the repository's npm environment and trusted publisher setup.
No publishing is performed by the local tests. Bundler configuration and the
existing function-pointer API remain outside this task.
