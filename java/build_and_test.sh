#!/bin/sh
# Compile the Java package (javac -Werror), run javadoc with doclint, compile and run the test programs.
# Usage: java/build_and_test.sh <library file>. Run from the repository root.
set -eu
lib="$1"
for tool in javac java javadoc; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
out="${CARGO_TARGET_DIR:-target}/java"
rm -rf "$out"
mkdir -p "$out/classes" "$out/tests" "$out/doc"
javac --release 22 -Xlint:all -Werror -d "$out/classes" $(find java/src java/generated -name '*.java')
javadoc -quiet -Xdoclint:all -Werror -d "$out/doc" $(find java/src java/generated -name '*.java')
javac --release 22 -Xlint:all -Werror -cp "$out/classes" -d "$out/tests" java/test/*.java java/test/com/ricemath/machdesign/LoaderTest.java
for t in CoverageTest ErrorsTest ReplayTest SettingsTest ThreadsTest PageExampleTest com.ricemath.machdesign.LoaderTest; do
    java --enable-native-access=ALL-UNNAMED "-Dricemath.machdesign.library=$lib" -cp "$out/classes:$out/tests" "$t"
done
