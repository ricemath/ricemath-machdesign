#!/usr/bin/env bash
# PHP package: generator check, build of the C library, syntax check, tests and the example of the page.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "command -v php >/dev/null 2>&1 || { echo "MISSING TOOL: php" >&2; exit 1; }"; exit 0; }
cd "$(dirname "$0")/.."
if ! php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);'; then
    echo "gate: PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2
    exit 1
fi
if ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
    echo "gate: the PHP extension ffi is not loaded" >&2
    exit 1
fi
echo "== PHP package: generator check"
python3 -I tools/gen_php.py --check
echo "== PHP package: build of the C library"
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-machdesign-capi
lib="$PWD/target/release/libricemath_machdesign_capi.so"
if [ ! -f "$lib" ]; then
    echo "gate: the C library was not built: $lib" >&2
    exit 1
fi
# The replay data is tests/data/*.tsv, read in place (the Java step uses the same files; no command writes them).
mkdir -p target/php
echo "== PHP package: syntax"
while IFS= read -r file; do
    php -l "$file" >/dev/null
done < <(find php -name '*.php' | sort)
echo "== PHP package: tests and the example of the page"
export RICEMATH_MACHDESIGN_LIB="$lib"
for test in coverage replay errors loader page; do
    php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done
echo "PHP package: ok ($(php -r 'echo PHP_VERSION;'))"
