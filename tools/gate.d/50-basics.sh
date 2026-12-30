step "Basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "Parts list and pkg-config file of the C library"
basics_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-machdesign-capi "$basics_dir/capi.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"], d' "$basics_dir/capi.cdx.json"
basics_target="${CARGO_TARGET_DIR:-target}"
mkdir -p "$basics_dir/pkg/include" "$basics_dir/pkg/lib"
cp capi/include/ricemath_machdesign.h "$basics_dir/pkg/include/"
cp "$basics_target/debug/libricemath_machdesign_capi.so" "$basics_dir/pkg/lib/" 2>/dev/null || cp "$basics_target/debug/libricemath_machdesign_capi.dylib" "$basics_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_dir/pkg" ricemath_machdesign_capi
export PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig"
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror $(pkg-config --cflags ricemath_machdesign_capi) capi/examples/batch.c \
    $(pkg-config --libs ricemath_machdesign_capi) -Wl,-rpath,"$basics_dir/pkg/lib" -o "$basics_dir/batch"
"$basics_dir/batch" | diff - capi/examples/batch.expected
