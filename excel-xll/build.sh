#!/bin/sh
# Builds ricemath_machdesign.xll (a Windows DLL for Excel) under the target folder and prints its path.
# Needs: the Rust target x86_64-pc-windows-gnu and the cross compiler x86_64-w64-mingw32-gcc.
# A missing tool is an error. Run from any directory.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
target="${CARGO_TARGET_DIR:-target}"
for tool in x86_64-w64-mingw32-gcc x86_64-w64-mingw32-objdump; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "excel-xll: missing tool: $tool" >&2
        exit 1
    fi
done
if ! rustup target list --installed | grep -qx x86_64-pc-windows-gnu; then
    echo "excel-xll: missing Rust target: x86_64-pc-windows-gnu" >&2
    exit 1
fi
nice -n 10 cargo build -q --offline --locked -j 2 --release -p ricemath-machdesign-capi --target x86_64-pc-windows-gnu >&2
out="$target/excel-xll"
mkdir -p "$out"
x86_64-w64-mingw32-gcc -std=c11 -O2 -Wall -Wextra -Werror -shared -Icapi/include \
    excel-xll/src/engine.c excel-xll/src/addin_win.c excel-xll/generated/udf_glue.c \
    "$target/x86_64-pc-windows-gnu/release/libricemath_machdesign_capi.a" \
    -static-libgcc -lsynchronization -lws2_32 -luserenv -lntdll -lbcrypt -ladvapi32 -lkernel32 \
    -o "$out/ricemath_machdesign.xll" >&2
echo "$out/ricemath_machdesign.xll"
