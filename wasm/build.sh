#!/bin/sh
# Build the WebAssembly module and complete npm package. Build output is not in git.
# Usage: wasm/build.sh   (prints the path of the file on the last line)
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
if ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
    echo "wasm/build.sh: missing Rust target: wasm32-unknown-unknown" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-machdesign-wasm \
    --target wasm32-unknown-unknown --release "$@"
wasm_file="${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/ricemath_machdesign_wasm.wasm"
cp "$wasm_file" wasm/js/machdesign.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "$wasm_file"
