#!/bin/sh
# Usage: cobol_build.sh <lib.a> <out dir> <source.cob>...
# Build each COBOL program with GnuCOBOL (static calls, -Wall). A missing cobc is an error.
set -eu
cd "$(dirname "$0")/.."
lib=$1
out=$2
shift 2
if ! command -v cobc >/dev/null 2>&1; then
    echo "gate: missing tool: cobc" >&2
    exit 1
fi
mkdir -p "$out"
for src in "$@"; do
    prog=$(basename "$src" .cob)
    cobc -x -free -fstatic-call -Wall -I cobol/copy -I cobol/generated "$src" "$lib" \
        -lpthread -ldl -lm -o "$out/$prog"
done
