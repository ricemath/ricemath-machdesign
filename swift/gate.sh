#!/usr/bin/env bash
# Gate of the Swift package: generator check, build with warnings as errors, tests, page example.
# Run from any folder. A missing swift is an error; each other fault is also an error.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "command -v swift >/dev/null 2>&1 || { echo "MISSING TOOL: swift" >&2; exit 1; }"; exit 0; }
here="${BASH_SOURCE[0]}"
case "$here" in
    */*) cd "${here%/*}/.." ;;
    *) cd .. ;;
esac

echo "== Swift package: generator, build (warnings are errors), tests, user page example"
python3 -I tools/gen_swift.py --check
nice -n 10 cargo build --release --offline --locked -p ricemath-machdesign-capi
lib_dir="$PWD/target/release"
if [ ! -f "$lib_dir/libricemath_machdesign_capi.so" ]; then
    echo "swift gate: the C library was not built" >&2
    exit 1
fi
# The replay data is in tests/data (committed). The test reads it in place, as the Java test does.
if ! ls tests/data/*.tsv >/dev/null 2>&1; then
    echo "swift gate: no replay data in tests/data" >&2
    exit 1
fi
scratch="$PWD/target/swift"
mkdir -p "$scratch"
flags=(-Xlinker -L -Xlinker "$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir" -Xswiftc -warnings-as-errors)
log="$scratch/test.log"
if ! swift test --package-path swift --scratch-path "$scratch" "${flags[@]}" >"$log" 2>&1; then
    cat "$log" >&2
    echo "swift gate: swift test failed" >&2
    exit 1
fi
cat "$log"
if grep -qiE "warning:|skipped" "$log"; then
    echo "swift gate: a warning or a skipped test is an error" >&2
    exit 1
fi
count=$(grep -E "^\s*Executed [0-9]+ tests?," "$log" | tail -n 1 | sed -E 's/^\s*Executed ([0-9]+) tests?,.*/\1/')
if [ -z "$count" ] || [ "$count" -lt 1 ]; then
    echo "swift gate: no test was executed" >&2
    exit 1
fi
echo "swift gate: $count tests executed"

swift build --package-path swift --scratch-path "$scratch" "${flags[@]}" --product RiceMathMachdesignExample
page=swift/README.md
page_code="$scratch/page-example.swift"
page_text="$scratch/page-example.txt"
awk '/^```swift$/ { if (!done) { on = 1; next } } /^```$/ { if (on) { on = 0; done = 1 } } on' "$page" >"$page_code"
awk '/^```text$/ { if (!done) { on = 1; next } } /^```$/ { if (on) { on = 0; done = 1 } } on' "$page" >"$page_text"
if [ ! -s "$page_code" ] || [ ! -s "$page_text" ]; then
    echo "swift gate: the page has no example or no output block" >&2
    exit 1
fi
if ! diff "$page_code" swift/Sources/RiceMathMachdesignExample/main.swift; then
    echo "swift gate: the example of the page differs from the example program" >&2
    exit 1
fi
"$scratch/debug/RiceMathMachdesignExample" >"$scratch/example-output.txt"
if ! diff "$page_text" "$scratch/example-output.txt"; then
    echo "swift gate: the output of the example differs from the page" >&2
    exit 1
fi
echo "swift gate: ok"
