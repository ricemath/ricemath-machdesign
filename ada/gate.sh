#!/bin/sh
# Ada gate: build with all warnings as errors, run the AUnit tests. A missing tool is an error.
set -eu
cd "$(dirname "$0")"
for tool in gprbuild gnat; do
    command -v "$tool" >/dev/null 2>&1 || { echo "ada/gate.sh: required tool missing: $tool" >&2; exit 1; }
done
gprbuild -q -f -p -P ricemath_machdesign.gpr
gprbuild -q -f -p -P tests/ricemath_machdesign_tests.gpr
./tests/bin/test_runner | tee tests/bin/result.txt
grep -q "Failed Assertions: 0" tests/bin/result.txt && grep -q "Unexpected Errors: 0" tests/bin/result.txt || { echo "ada/gate.sh: tests failed" >&2; exit 1; }
echo "ada gate ok"
