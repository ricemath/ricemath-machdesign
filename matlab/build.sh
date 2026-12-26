#!/bin/sh
# Build the MEX file with GNU Octave. Usage: matlab/build.sh <folder for the MEX file> [library folder]
# The library folder holds libricemath_machdesign_capi.a (default: target/debug, or $CARGO_TARGET_DIR/debug).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?"usage: build.sh <output folder> [library folder]"}
lib=${2:-"${CARGO_TARGET_DIR:-$here/../target}/debug"}
if ! command -v mkoctfile >/dev/null 2>&1; then
    echo "build.sh: missing tool: mkoctfile (GNU Octave)" >&2
    exit 1
fi
if [ ! -f "$lib/libricemath_machdesign_capi.a" ]; then
    echo "build.sh: missing library: $lib/libricemath_machdesign_capi.a (run: cargo build -p ricemath-machdesign-capi)" >&2
    exit 1
fi
mkdir -p "$out"
mkoctfile --mex -Wall -I"$here/../capi/include" -o "$out/ricemath_machdesign_mex.mex" \
    "$here/src/ricemath_mex.c" "$lib/libricemath_machdesign_capi.a" -lpthread -ldl -lm
