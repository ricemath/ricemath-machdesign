#!/bin/sh
# Ada gate: build with all warnings as errors, run the AUnit tests. A missing tool is an error.
set -eu
cd "$(dirname "$0")"
for tool in gprbuild gnat; do
    command -v "$tool" >/dev/null 2>&1 || { echo "ada/gate.sh: required tool missing: $tool" >&2; exit 1; }
done
mkdir -p tests/bin
gprbuild -q -f -p -P ricemath_machdesign.gpr
gprbuild -q -f -p -P tests/ricemath_machdesign_tests.gpr
./tests/bin/test_runner | tee tests/bin/result.txt
grep -q "Failed Assertions: 0" tests/bin/result.txt && grep -q "Unexpected Errors: 0" tests/bin/result.txt || { echo "ada/gate.sh: tests failed" >&2; exit 1; }
./tests/bin/spring_example > tests/bin/example.txt
while IFS= read -r line; do
    grep -qF -- "$line" README.md || { echo "ada/gate.sh: README example output differs: $line" >&2; exit 1; }
done < tests/bin/example.txt
echo "ada gate ok"
