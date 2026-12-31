#!/bin/sh
# Build the WebAssembly file. The file is not in git. A missing target is an error.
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
echo "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/ricemath_machdesign_wasm.wasm"
