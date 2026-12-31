#!/bin/sh
# Given a built package, installing its archive outside the checkout needs no build step.
set -eu
bash wasm/build-npm.sh
npm_bits="${CARGO_TARGET_DIR:-target}/npm_rust_bits.tsv"
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-machdesign-wasm --example rust_bits > "$npm_bits"
RICEMATH_MACHDESIGN_RESULTS="$(cd "$(dirname "$npm_bits")" && pwd)/$(basename "$npm_bits")" node --test wasm/tests/package.mjs
