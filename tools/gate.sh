#!/bin/sh
# All checks are offline. Run from any directory.
set -eu
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE sh -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
step() { printf '\n== %s\n' "$1"; }
export CARGO_NET_OFFLINE=true
export RUSTUP_AUTO_INSTALL=0
export PATH="$HOME/.cargo/bin:$PATH"
# Shared JS tool directory (eslint, tsc); same default as the sibling projects.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
step "Made files: no compiled file is tracked by git (the build makes them)"
tracked=$(git ls-files | grep -E '\.(so|dylib|dll|o|a|mex|mexa64|mexw64|pyd|ali)$|^ada/tests/bin/' || true)
if [ -n "$tracked" ]; then
    echo "gate: git tracks compiled files: $tracked" >&2
    exit 1
fi
python3 -I tools/check_spec_functions.py
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py
step "Notices: third-party licence texts are current; language copies equal the root file"
python3 -I tools/third_party_notices.py --check
cmp NOTICE go/NOTICE
step "User pages: mark, language line, footer, release notes"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "Made files: generator checks"
python3 -I tools/gen_capi_calls.py --check
python3 -I tools/gen_capi_uncertain.py --check
python3 -I tools/gen_capi_batch.py --check
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_js.py --check
python3 -I tools/gen_java.py --check
python3 -I tools/gen_python.py --check
python3 -I tools/gen_csharp.py --check
python3 -I tools/gen_excel.py --check
python3 -I tools/gen_matlab.py --check
python3 -I tools/gen_excel_xll.py --check
python3 -I tools/gen_r.py --check
step "crate package: file list and size"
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
step "crate package: unpack and test it as the user gets it (no python3, node or git)"
python3 -I - <<'EOF2'
"""Package test: cargo package, unpack in a new folder outside the repository, cargo test there."""
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = os.getcwd()
target = os.path.join(repo, "target", "package-test")
# A new unpack folder has a new CARGO_MANIFEST_DIR; old build files would keep the old one.
shutil.rmtree(target, ignore_errors=True)
for old in glob.glob(os.path.join(repo, "target", "package", "ricemath-machdesign-*.crate")):
    os.remove(old)
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
                     capture_output=True, text=True)
if run.returncode != 0:
    sys.exit("package test: cargo package failed:\n" + run.stderr)
crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-machdesign-*.crate"))
if len(crates) != 1:
    sys.exit("package test: expected exactly one .crate file, found " + str(len(crates)))
work = tempfile.mkdtemp(prefix="pkgtest-")
try:
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bindir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bindir, tool)
        with open(path, "w") as handle:
            handle.write("#!/bin/sh\necho 'package test: " + tool + " is not available' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    unpack = os.path.join(work, "unpacked")
    os.mkdir(unpack)
    with tarfile.open(crates[0]) as tar:
        tar.extractall(unpack, filter="data")
    roots = glob.glob(os.path.join(unpack, "ricemath-machdesign-*"))
    if len(roots) != 1:
        sys.exit("package test: the .crate file has no single top folder")
    env = dict(os.environ)
    env["PATH"] = bindir
    env["CARGO_TARGET_DIR"] = target
    env["CARGO_HOME"] = os.environ.get("CARGO_HOME", os.path.join(os.path.expanduser("~"), ".cargo"))
    result = subprocess.run(["cargo", "test", "--offline"], cwd=roots[0], env=env,
                            capture_output=True, text=True)
    out = result.stdout + result.stderr
    if result.returncode != 0:
        print(out)
        sys.exit("package test: cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", out))
    print("package test: " + str(total) + " tests passed in the unpacked package")
    if total == 0:
        sys.exit("package test: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
EOF2
step "Lint: format"
nice -n 10 cargo fmt --all --check
step "Lint: standard v1 tables, exceptions and ruff"
python3 -I tools/lint/check_lints.py
if ! command -v ruff >/dev/null 2>&1; then
    echo "gate: missing tool: ruff" >&2
    exit 1
fi
ruff check --no-cache --config tools/lint/ruff-baseline.toml tools tests
step "cargo clippy"
nice -n 10 cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings
step "cargo test"
nice -n 10 cargo test --offline --locked -j 2 --workspace
step "C library: smoke test"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-machdesign-capi
smoke_dir="${CARGO_TARGET_DIR:-target}"
cc -std=c99 -Wall -Wextra -Werror -Icapi/include capi/tests/smoke.c \
    "$smoke_dir/debug/libricemath_machdesign_capi.a" -lpthread -ldl -lm -o "$smoke_dir/capi_smoke"
step "Python: wheel licence files equal the root files"
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
wheel_dir=$(mktemp -d)
python3 -I -m pip wheel --no-deps --no-build-isolation -q -w "$wheel_dir" ./python || { rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE; exit 1; }
rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
python3 -I - "$wheel_dir" <<'EOF'
"""Compare LICENSE-MIT, LICENSE-APACHE and NOTICE in the built wheel with the root files."""
import glob
import sys
import zipfile
from pathlib import Path

wheels = glob.glob(sys.argv[1] + "/*.whl")
if len(wheels) != 1:
    sys.exit(f"wheel: expected one wheel, found {len(wheels)}")
with zipfile.ZipFile(wheels[0]) as archive:
    names = archive.namelist()
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        inside = [n for n in names if n.endswith("/licenses/" + name) or n.endswith("/" + name)]
        if not inside:
            sys.exit(f"wheel: {name} is not in the wheel")
        if archive.read(inside[0]) != Path(name).read_bytes():
            sys.exit(f"wheel: {name} differs from the root file")
print("wheel: LICENSE-MIT, LICENSE-APACHE and NOTICE equal the root files")
EOF
rm -rf "$wheel_dir"
step "Python: public types, pyright --verifytypes reports 100 percent"
if ! command -v pyright >/dev/null 2>&1; then
    echo "gate: missing tool: pyright" >&2
    exit 1
fi
PYTHONPATH=python pyright --verifytypes pyrmathmachdesign --ignoreexternal
step "Python: settings tests (the package loads the library that was just built)"
CARGO_TARGET_DIR="$smoke_dir" python3 -I -m unittest discover -s python/tests
step "Python: user page text and examples (python/README.md)"
CARGO_TARGET_DIR="$smoke_dir" python3 -I tools/gen_python_readme.py --check
step "Java: javac -Werror, javadoc doclint, replay, coverage, errors, threads, user page example"
CARGO_TARGET_DIR="$smoke_dir" sh java/build_and_test.sh "$smoke_dir/debug/libricemath_machdesign_capi.so"
step "Perl: generator, perlcritic, perltidy, prove (replay, settings, errors, coverage, user page example)"
python3 -I tools/gen_perl.py --check
for tool in perl prove perlcritic perltidy; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
# Perl modules of a user without root rights are in the folder $HOME/perl5 (the layout of local::lib).
if [ -d "$HOME/perl5/lib/perl5" ]; then
    perl_arch=$(perl -MConfig -e 'print $Config{archname}')
    PERL5LIB="$HOME/perl5/lib/perl5:$HOME/perl5/lib/perl5/$perl_arch${PERL5LIB:+:$PERL5LIB}"
    export PERL5LIB
fi
for module in FFI::Platypus FFI::CheckLib; do
    if ! perl "-M$module" -e 1 >/dev/null 2>&1; then
        echo "gate: missing Perl module: $module" >&2
        exit 1
    fi
done
(cd perl && find . -type f | sed 's|^\./||' | LC_ALL=C sort | diff - MANIFEST)
perlcritic --profile perl/.perlcriticrc perl/lib perl/t/lib perl/Makefile.PL
perlcritic --profile perl/.perlcriticrc --exclude Modules:: perl/t/*.t
for file in perl/Makefile.PL perl/lib/Math/RiceMath/Machdesign.pm perl/lib/Math/RiceMath/Machdesign/Error.pm \
    perl/lib/Math/RiceMath/Machdesign/Native.pm perl/lib/Math/RiceMath/Machdesign/Settings.pm perl/t/*.t perl/t/lib/*.pm; do
    perltidy --profile=perl/.perltidyrc -st "$file" | diff - "$file"
done
PLRMATHMACHDESIGN_LIB="$smoke_dir/debug/libricemath_machdesign_capi.so" prove perl/t
step "C library: example output compared with capi/examples/batch.expected"
cc -std=c99 -Wall -Wextra -Werror -Icapi/include capi/examples/batch.c \
    "$smoke_dir/debug/libricemath_machdesign_capi.a" -lpthread -ldl -lm -o "$smoke_dir/capi_example"
"$smoke_dir/capi_example" | diff - capi/examples/batch.expected
"$smoke_dir/capi_smoke"
step "no_std: the library builds without the standard library"
nice -n 10 cargo build --offline --locked -j 2 --no-default-features
if ! rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
    echo "gate: missing Rust target: thumbv7em-none-eabihf" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-machdesign --no-default-features --target thumbv7em-none-eabihf
step "SIMD: build for the microcontroller"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-machdesign --no-default-features --features simd --target thumbv7em-none-eabihf
step "WebAssembly: build the file, replay config cases and reference rows with the bits of the Rust call"
wasm_file=$(sh wasm/build.sh | tail -n 1)
wasm_bits="${CARGO_TARGET_DIR:-target}/wasm_rust_bits.tsv"
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-machdesign-wasm --example rust_bits > "$wasm_bits"
node tools/wasm_replay.mjs "$wasm_file" "$wasm_bits"
step "R: install into a temporary library, run testthat, run the examples of r/README.md"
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
step "JavaScript package: types in strict mode, Node tests, user page example"
if ! command -v tsc >/dev/null 2>&1; then
    echo "gate: missing tool: tsc" >&2
    exit 1
fi
tsc -p wasm/js
node wasm/js/test/run.mjs "$wasm_file" "$wasm_bits"
step "C#: format, build (warnings are errors, no package source), tests, user page example"
if ! command -v dotnet >/dev/null 2>&1; then
    echo "gate: missing tool: dotnet" >&2
    exit 1
fi
export DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1
dotnet format csharp/Ricemath.Machdesign --verify-no-changes
dotnet format csharp/tests/Ricemath.Machdesign.Tests --verify-no-changes
CARGO_TARGET_DIR="$smoke_dir" dotnet run --project csharp/tests/Ricemath.Machdesign.Tests
step "Excel: strict types, eslint, Node tests, user page example"
if ! command -v eslint >/dev/null 2>&1; then
    echo "gate: missing tool: eslint" >&2
    exit 1
fi
tsc -p excel
eslint --config excel/eslint.config.mjs excel/dist
node excel/test/run.mjs "$wasm_file" "$wasm_bits"
step "Go: gofmt, go vet, golangci-lint, tests with the race detector, user page example"
for tool in go gofmt golangci-lint; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
python3 -I tools/gen_go_settings.py --check
python3 -I tools/gen_go_joint.py --check
(
    cd go
    unformatted=$(gofmt -l .)
    if [ -n "$unformatted" ]; then
        echo "gate: gofmt differs for: $unformatted" >&2
        exit 1
    fi
    go vet ./...
    golangci-lint run --config .golangci.yml ./...
    go test -race -count=1 ./...
)
step "Fortran: generator, build, tests (gfortran -std=f2018 -Wall -Wextra -Werror), user page example"
python3 -I tools/gen_fortran.py --check
for tool in gfortran fpm octave-cli mkoctfile x86_64-w64-mingw32-gcc x86_64-w64-mingw32-objdump; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
case "$smoke_dir" in
    /*) fortran_lib="$smoke_dir/debug" ;;
    *) fortran_lib="$(pwd)/$smoke_dir/debug" ;;
esac
fortran_flags="-std=f2018 -Wall -Wextra -Werror"
fortran_link="-L$fortran_lib -Wl,-rpath,$fortran_lib"
(
    cd fortran
    RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT=3e8 fpm test --compiler gfortran --flag "$fortran_flags" --link-flag "$fortran_link"
    fpm run --example readme --compiler gfortran --flag "$fortran_flags" --link-flag "$fortran_link" | diff - example/readme.expected
)
step "MATLAB: MEX build and Octave tests (replay, settings, coverage of the C header, user page)"
matlab_mex="$smoke_dir/matlab_mex"
sh matlab/build.sh "$matlab_mex" "$smoke_dir/debug"
RICEMATH_MEX_DIR="$matlab_mex" octave-cli --no-gui matlab/tests/run_tests.m
RICEMATH_MEX_DIR="$matlab_mex" octave-cli --no-gui matlab/tests/run_readme.m
step "XLL: host replay of the reference data, Windows build, exports and registration text"
xll_host="$smoke_dir/excel_xll_host"
cc -std=c11 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -Icapi/include excel-xll/test/host.c excel-xll/src/engine.c \
    excel-xll/generated/udf_glue.c "$smoke_dir/debug/libricemath_machdesign_capi.a" -lpthread -ldl -lm -o "$xll_host"
"$xll_host" "$smoke_dir"
xll_file=$(sh excel-xll/build.sh | tail -n 1)
python3 -I tools/check_excel_xll.py "$xll_file"
step "COBOL: generator, GnuCOBOL build with -Wall, replay, settings, invalid-call tests, user page example"
python3 -I tools/gen_cobol.py --check
if ! command -v cobc >/dev/null 2>&1; then
    echo "gate: missing tool: cobc" >&2
    exit 1
fi
cobol_out="$smoke_dir/cobol"
mkdir -p "$cobol_out"
cobol_lib="$smoke_dir/debug/libricemath_machdesign_capi.a"
for t in "test_invalid cobol/generated/test_invalid.cob cobol/src/rmsettings.cob" \
    "test_reference cobol/tests/test_reference.cob cobol/generated/rmreplay.cob cobol/src/rmtsv.cob" \
    "test_settings cobol/tests/test_settings.cob cobol/src/rmsettings.cob" \
    "readme cobol/example/readme.cob cobol/src/rmsettings.cob"; do
    # shellcheck disable=SC2086
    set -- $t
    name=$1
    shift
    cobc -x -free -fstatic-call -Wall -Wno-others -I cobol/copy -o "$cobol_out/$name" "$@" "$cobol_lib" -lpthread -ldl -lm
    if [ "$name" != readme ]; then
        "$cobol_out/$name"
    fi
done
"$cobol_out/readme" | diff - cobol/example/readme.expected
while IFS= read -r line; do
    grep -qF -- "$line" cobol/README.md || { echo "gate: COBOL user page lacks the example output: $line" >&2; exit 1; }
done < cobol/example/readme.expected
step "Ada: generators and gate"
python3 -I tools/gen_ada_defaults.py --check
python3 -I tools/gen_ada_settings.py --check
python3 -I tools/gen_ada_uncertain.py --check
sh ada/gate.sh
step "cargo doc"
RUSTDOCFLAGS="-D warnings" nice -n 10 cargo doc --offline --locked -j 2 --no-deps
step "Kotlin: package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP: package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift: package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic: package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
