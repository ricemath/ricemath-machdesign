# WebAssembly build

`wasm/` builds `ricemath_machdesign_wasm.wasm` for `wasm32-unknown-unknown` with named exports and no
wasm-bindgen. The file is not in git. Build it with `wasm/build.sh` (offline; a missing target is an error); the
last line it prints is the path of the file.

## Exports

Every call of `capi/` is an export with the same name and arguments (`rm_machdesign_<name>`): the plain calls,
the `_with` calls, the `_u` and `_propagate` calls, the batch calls and the settings calls. The list is
`capi/include/ricemath_machdesign.h`. The results have the same bits as the Rust functions. A pointer is an
offset in the exported `memory`; a text is a pointer and a byte length. The settings calls take config text
(`rm_machdesign_settings_apply_yaml`, `_apply_env_text`) and write text (`rm_machdesign_settings_yaml`, with the
needed length first). The module has no import.

## Memory of the caller

- `rm_wasm_alloc(len)` gives a block of `len` bytes, aligned to 16, or 0 when no memory is left.
- `rm_wasm_free(ptr, len)` takes it back. It returns 0, 1 (null pointer) or 4 (not a live block, or a length that
  is not the length of the block). A wrong length is an error and not a trap; the block stays valid.

Read `memory.buffer` again after each call: it can move when the memory grows.

## Tests

`cargo test -p ricemath-machdesign-wasm` runs the memory tests on the host. `tools/gate.sh` builds the file and runs
`node tools/wasm_replay.mjs`, which replays `spec/config_cases.tsv` and the von Mises rows of
`tests/data/stress.tsv`, and compares the bits with the Rust call (`wasm/examples/rust_bits.rs`).

## JavaScript package

`wasm/js/` wraps these exports as the package `@ricemath/machdesign` (see `wasm/js/README.md`).
Install it with `npm install @ricemath/machdesign`, then call `await load()` from the package to load
its included wasm file. `bash wasm/build.sh` prepares the package from a checkout.
`node --test wasm/tests/package.mjs` checks the packed archive and its offline installation.
`paris_cycles_with_geometry` (a function pointer argument) is the one call that the package does not export.

## Open

- `_budget` calls: the Rust crate has no such function yet, so `capi/` and `wasm/` export none.
- The Node replay covers the settings cases and one reference function; the other reference files are not replayed.

The raw exports `rm_machdesign_settings_apply_yaml`, `rm_machdesign_settings_info_count` and
`rm_machdesign_settings_info` are re-exported from the C library. The YAML call applies text to a settings
block. The metadata calls return the number of entries and one entry at a zero-based index;
text fields are pointer/byte-length pairs in linear memory, with the layout in the C header.
The JavaScript package provides YAML construction as `Settings.fromYaml(text)`.
