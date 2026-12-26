#!/bin/sh
# Compile the COBOL test programs with GnuCOBOL (-Wall, static calls) and run them from the repository root.
# Usage: sh cobol/build_and_test.sh <path of libricemath_machdesign_capi.a> [program names]
# A missing cobc or library is an error.
set -eu
lib="$1"
shift
if ! command -v cobc >/dev/null 2>&1; then
    echo "cobol: missing tool: cobc" >&2
    exit 1
fi
if [ ! -f "$lib" ]; then
    echo "cobol: missing library: $lib" >&2
    exit 1
fi
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
programs="${*:-cobol/generated/RMINVALID.cob cobol/tests/RMREF.cob cobol/tests/RMCONFIG.cob cobol/tests/RMSETTINGS.cob cobol/tests/RMUNCERT.cob cobol/tests/RMCOVER.cob cobol/example/README.cob}"
for src in $programs; do
    name=$(basename "$src" .cob)
    cobc -x -free -fstatic-call -Wall -I cobol/copy -I cobol/generated "$src" -o "$out/$name" "$lib" -lpthread -ldl -lm 2> "$out/$name.log" \
        || { cat "$out/$name.log"; exit 1; }
    # a warning of the compiler about the program is an error; the notes about the C flags of cobc are not
    if grep -v "_FORTIFY_SOURCE\|previous definition\|command-line" "$out/$name.log" | grep -q .; then
        grep -v "_FORTIFY_SOURCE\|previous definition\|command-line" "$out/$name.log"
        exit 1
    fi
    echo "== $name"
    if [ "$name" = "README" ]; then
        "$out/$name" | diff - cobol/example/README.expected
        # the page has the program in its first cobol block and the output in its first text block marked "Output"
        awk '/^```cobol$/ {f = 1; next} /^```$/ {f = 0} f' cobol/README.md | diff - cobol/example/README.cob
        awk '/^Output:$/ {o = 1} o && /^```text$/ {f = 1; next} /^```$/ {if (f) exit} f' cobol/README.md | diff - cobol/example/README.expected
    else
        "$out/$name"
    fi
done
