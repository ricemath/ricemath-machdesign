#!/usr/bin/env bash
# Build the complete npm package without tracking compiled or copied files.
set -euo pipefail
cd "$(dirname "$0")/.."
wasm_file=$(sh wasm/build.sh "$@" | tail -n 1)
cp "$wasm_file" wasm/js/machdesign.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wrote wasm/js/machdesign.wasm and licence files"
