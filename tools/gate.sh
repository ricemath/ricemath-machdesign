#!/bin/sh
# All checks are offline. Run from any directory.
set -eu
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
export RUSTUP_AUTO_INSTALL=0
export PATH="$HOME/.cargo/bin:$PATH"
python3 -I tools/check_spec_functions.py
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py
python3 -I tools/gen_capi_calls.py --check
python3 -I tools/gen_capi_uncertain.py --check
python3 -I tools/gen_capi_batch.py --check
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_js.py --check
python3 -I tools/gen_python.py --check
python3 -I tools/gen_matlab.py --check
python3 -I tools/gen_excel_xll.py --check
python3 -I tools/gen_r.py --check
echo "== crates.io package: file list and size"
python3 -I - <<'EOF'
"""crates.io package: only the crate files, the required files, and a small archive."""
import os
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff"}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000
try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True)
except OSError as error:
    sys.exit(f"crates.io package: cargo package --list failed: {error}")
if run.returncode != 0:
    sys.exit("crates.io package: cargo package --list failed:\n" + run.stderr)
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
bad = [p for p in paths if p not in ALLOWED and not p.startswith(("src/", "tests/", "examples/"))]
if bad:
    sys.exit("crates.io package: path not allowed in the package: " + ", ".join(bad))
missing = [p for p in REQUIRED if p not in paths]
if missing:
    sys.exit("crates.io package: required file not in the package: " + ", ".join(missing))
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for p in paths:
            source = "Cargo.toml" if p == "Cargo.toml.orig" else p
            if os.path.isfile(source):
                tar.add(source, arcname=p)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, {size} bytes")
EOF
nice -n 10 cargo fmt --all --check
nice -n 10 cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings
nice -n 10 cargo test --offline --locked -j 2 --workspace
echo "== C smoke test"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-machdesign-capi
smoke_dir="${CARGO_TARGET_DIR:-target}"
cc -std=c99 -Wall -Wextra -Werror -Icapi/include capi/tests/smoke.c \
    "$smoke_dir/debug/libricemath_machdesign_capi.a" -lpthread -ldl -lm -o "$smoke_dir/capi_smoke"
echo "== Python package: settings tests (the package loads the library that was just built)"
CARGO_TARGET_DIR="$smoke_dir" python3 -I -m unittest discover -s python/tests
echo "== Python user page: text and examples (python/README.md)"
CARGO_TARGET_DIR="$smoke_dir" python3 -I tools/gen_python_readme.py --check
echo "== C example: output compared with capi/examples/batch.expected"
cc -std=c99 -Wall -Wextra -Werror -Icapi/include capi/examples/batch.c \
    "$smoke_dir/debug/libricemath_machdesign_capi.a" -lpthread -ldl -lm -o "$smoke_dir/capi_example"
"$smoke_dir/capi_example" | diff - capi/examples/batch.expected
"$smoke_dir/capi_smoke"
nice -n 10 cargo build --offline --locked -j 2 --no-default-features
echo "== microcontroller: the library builds without the standard library"
if ! rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
    echo "gate: missing Rust target: thumbv7em-none-eabihf" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-machdesign --no-default-features --target thumbv7em-none-eabihf
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-machdesign --no-default-features --features simd --target thumbv7em-none-eabihf
echo "== WebAssembly: build the file, replay config cases and reference rows with the bits of the Rust call"
wasm_file=$(sh wasm/build.sh | tail -n 1)
wasm_bits="${CARGO_TARGET_DIR:-target}/wasm_rust_bits.tsv"
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-machdesign-wasm --example rust_bits > "$wasm_bits"
node tools/wasm_replay.mjs "$wasm_file" "$wasm_bits"
echo "== R package: install into a temporary library, run testthat, run the examples of r/README.md"
if ! command -v Rscript >/dev/null 2>&1; then
    echo "gate: missing Rscript" >&2
    exit 1
fi
r_lib=$(mktemp -d)
RM_R_CAPI_LIB="$(cd "$smoke_dir/debug" && pwd)/libricemath_machdesign_capi.a" R CMD INSTALL --preclean --no-test-load --library="$r_lib" r > "$r_lib/install.log" 2>&1 \
    || { cat "$r_lib/install.log"; exit 1; }
RICEMATH_REPO_ROOT="$PWD" RICEMATH_RUST_BITS="$(cd "$(dirname "$wasm_bits")" && pwd)/$(basename "$wasm_bits")" R_LIBS="$r_lib" Rscript -e \
    'library(testthat); library(ricemathmachdesign); test_dir("r/tests/testthat", package = "ricemathmachdesign", load_package = "installed", reporter = "summary", stop_on_failure = TRUE)'
R_LIBS="$r_lib" Rscript -e 'l <- readLines("r/README.md"); i <- FALSE; code <- character(); for (x in l) { if (startsWith(x, "```")) { i <- startsWith(x, "```r"); next }; if (i) code <- c(code, x) }; eval(parse(text = code), globalenv())' > /dev/null
echo "== JavaScript package: types in strict mode, Node tests, user page example"
if ! command -v tsc >/dev/null 2>&1; then
    echo "gate: missing tool: tsc" >&2
    exit 1
fi
tsc -p wasm/js
node wasm/js/test/run.mjs "$wasm_file" "$wasm_bits"
echo "== Go library: gofmt, go vet, golangci-lint, go test -race, user page example"
echo "== MATLAB package: MEX build and Octave tests (replay, settings, coverage of the C header, user page)"
for tool in go gofmt golangci-lint octave-cli mkoctfile x86_64-w64-mingw32-gcc x86_64-w64-mingw32-objdump; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
(
    cd go
    unformatted=$(gofmt -l .)
    if [ -n "$unformatted" ]; then
        echo "gate: gofmt differs: $unformatted" >&2
        exit 1
    fi
    go vet ./...
    golangci-lint run -c .golangci.yml ./...
    go test -race ./...
    go run ./examples/spring > "${TMPDIR:-/tmp}/go_example.txt"
    python3 -I - "${TMPDIR:-/tmp}/go_example.txt" <<'PY'
import sys
page = open("README.md", encoding="utf-8").read()
if "<!-- user-page -->" not in page:
    sys.exit("go/README.md has no user-page mark")
out = open(sys.argv[1], encoding="utf-8").read().strip()
if out not in page:
    sys.exit("go/README.md does not show the output of the example")
PY
)
matlab_mex="$smoke_dir/matlab_mex"
sh matlab/build.sh "$matlab_mex" "$smoke_dir/debug"
RICEMATH_MEX_DIR="$matlab_mex" octave-cli --no-gui matlab/tests/run_tests.m
RICEMATH_MEX_DIR="$matlab_mex" octave-cli --no-gui matlab/tests/run_readme.m
echo "== Excel XLL add-in: host replay of the reference data, Windows build, exports and registration text"
xll_host="$smoke_dir/excel_xll_host"
cc -std=c11 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -Icapi/include excel-xll/test/host.c excel-xll/src/engine.c \
    excel-xll/generated/udf_glue.c "$smoke_dir/debug/libricemath_machdesign_capi.a" -lpthread -ldl -lm -o "$xll_host"
"$xll_host" "$smoke_dir"
xll_file=$(sh excel-xll/build.sh | tail -n 1)
python3 -I tools/check_excel_xll.py "$xll_file"
sh ada/gate.sh
RUSTDOCFLAGS="-D warnings" nice -n 10 cargo doc --offline --locked -j 2 --no-deps
printf '\nGATE GREEN\n'
