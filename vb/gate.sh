#!/usr/bin/env bash
# Gate of the Visual Basic package: build (warnings are errors, no package source), tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v dotnet >/dev/null 2>&1 || { echo "command -v dotnet >/dev/null 2>&1 || { echo "MISSING TOOL: dotnet" >&2; exit 1; }"; exit 0; }
export DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1

nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-machdesign-capi
lib="$PWD/target/release/libricemath_machdesign_capi.so"
[ -f "$lib" ] || { echo "gate: $lib was not built" >&2; exit 1; }

# The replay data is the set of files tests/data/*.tsv: the C# tests read them in place and no command writes them.
rm -rf target/vb
mkdir -p target/vb/nosrc
src="$PWD/target/vb/nosrc"
for project in vb/example/Example.vbproj vb/tests/Ricemath.Machdesign.Vb.Tests.vbproj; do
    dotnet restore "$project" "-p:RestoreSources=$src"
    dotnet build "$project" -c Release -warnaserror --no-restore
done

export RICEMATH_MACHDESIGN_LIB="$lib"
dotnet run --project vb/tests/Ricemath.Machdesign.Vb.Tests.vbproj -c Release --no-build
echo "Visual Basic: tests and the example of the page ran"
echo "Visual Basic gate: ok"
