#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v kotlinc >/dev/null 2>&1 || { echo "command -v kotlinc >/dev/null 2>&1 || { echo "MISSING TOOL: kotlinc" >&2; exit 1; }"; exit 0; }
for tool in javac java python3 cargo; do
    command -v "$tool" >/dev/null 2>&1 || { echo "gate: missing tool: $tool" >&2; exit 1; }
done
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "gate: kotlin-stdlib.jar is not in the lib folder beside kotlinc" >&2; exit 1; }

python3 -I tools/gen_kotlin.py --check
ruff_ok=1
command -v ruff >/dev/null 2>&1 && { ruff check --no-cache --config tools/lint/ruff.toml tools/gen_kotlin.py || ruff_ok=0; }
[ "$ruff_ok" = 1 ] || { echo "gate: ruff finding in tools/gen_kotlin.py" >&2; exit 1; }

nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-machdesign-capi
lib="$PWD/target/release/libricemath_machdesign_capi.so"
out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/example"
# The replay data is the set of files tests/data/*.tsv that the Java replay reads in place.

javac --release 22 -Xlint:all -Werror -d "$out/java" $(find java/src java/generated -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
    $(find kotlin/src/main kotlin/src/test -name '*.kt')
run() {
    java --enable-native-access=ALL-UNNAMED -Dricemath.machdesign.library="$lib" \
        -cp "$out/classes:$out/java:$stdlib" "$@"
}
for t in coverage replay errors page; do
    run TestMainKt "$t"
done

# The example of the page: the first kotlin block after "// example", and the first text block.
awk '/^```kotlin$/ {f=1; next} /^```$/ {f=0} f' kotlin/README.md > "$out/example/Example.kt"
awk '/^```text$/ {f=1; next} /^```$/ {if (f) exit} f' kotlin/README.md > "$out/example/expected.txt"
grep -q '^// example$' "$out/example/Example.kt"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" "$out/example/Example.kt"
run_example=$(java --enable-native-access=ALL-UNNAMED -Dricemath.machdesign.library="$lib" \
    -cp "$out/example/classes:$out/classes:$out/java:$stdlib" ExampleKt)
if [ "$run_example" != "$(cat "$out/example/expected.txt")" ]; then
    echo "gate: the output of the example differs from the page" >&2
    exit 1
fi
echo "Kotlin: example of the page: output matches"
echo "Kotlin gate: ok"
