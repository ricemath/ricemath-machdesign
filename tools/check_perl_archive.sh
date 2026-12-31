#!/bin/sh
# Build and test a CPAN archive without leaving generated build files in perl/.
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
cd "$root"
python3 -I tools/parts.py --write
python3 -I tools/gen_perl.py
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    cmp "$name" "perl/$name"
done
archive_tmp=$(mktemp -d)
mkdir -p "$archive_tmp/build" "$archive_tmp/unpacked"
cp -R perl/. "$archive_tmp/build/"
library=${PLRMATHMACHDESIGN_LIB:-${CARGO_TARGET_DIR:-target}/debug/libricemath_machdesign_capi.so}
case "$library" in /*) ;; *) library="$root/$library" ;; esac
export PLRMATHMACHDESIGN_LIB="$library"
if [ ! -f "$library" ]; then
    echo "CPAN archive: build ricemath-machdesign-capi and set PLRMATHMACHDESIGN_LIB" >&2
    exit 1
fi
cd "$archive_tmp/build"
perl Makefile.PL
make distcheck
make dist
set -- Math-RiceMath-Machdesign-*.tar.gz
[ "$#" -eq 1 ] && [ -f "$1" ]
tar -xzf "$1" -C "$archive_tmp/unpacked"
cd "$archive_tmp/unpacked"/Math-RiceMath-Machdesign-*
perl -MCPAN::Meta -e 'CPAN::Meta->load_file("META.json")->validate or die "invalid CPAN metadata\n"'
perl Makefile.PL
make test
printf '%s\n' 'CPAN ARCHIVE GREEN'
