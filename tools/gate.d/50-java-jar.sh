step "Java: jar of this platform, replay from the jar with no library setting, pom version"
python3 -I tools/check_pom_version.py java/pom.xml Cargo.toml
for tool in jar javac java; do
    command -v "$tool" >/dev/null 2>&1 || { echo "gate: missing tool: $tool" >&2; exit 1; }
done
jar_out="${CARGO_TARGET_DIR:-target}/java-jar"
rm -rf "$jar_out"
mkdir -p "$jar_out/classes" "$jar_out/replay"
case "$(uname -s)" in
    Linux) jar_os=linux ;;
    Darwin) jar_os=macos ;;
    *) echo "gate: no jar test for this system" >&2; exit 1 ;;
esac
case "$(uname -m)" in
    x86_64 | amd64) jar_arch=x86_64 ;;
    aarch64 | arm64) jar_arch=aarch64 ;;
    *) echo "gate: no jar test for this machine type" >&2; exit 1 ;;
esac
jar_lib=$(basename "$(ls "$smoke_dir"/debug/libricemath_machdesign_capi.* | grep -E '\.(so|dylib)$' | head -n 1)")
mkdir -p "$jar_out/classes/native/$jar_os-$jar_arch" "$jar_out/classes/META-INF"
cp "$smoke_dir/debug/$jar_lib" "$jar_out/classes/native/$jar_os-$jar_arch/$jar_lib"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$jar_out/classes/META-INF/"
javac --release 22 -Xlint:all -Werror -d "$jar_out/classes" $(find java/src java/generated -name '*.java')
jar --create --file "$jar_out/machdesign.jar" -C "$jar_out/classes" .
javac --release 22 -Xlint:all -Werror -cp "$jar_out/machdesign.jar" -d "$jar_out/replay" java/test/Check.java java/test/ReplayTest.java
env -u RICEMATH_MACHDESIGN_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    java --enable-native-access=ALL-UNNAMED -cp "$jar_out/machdesign.jar:$jar_out/replay" ReplayTest
