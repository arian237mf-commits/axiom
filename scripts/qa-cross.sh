#!/usr/bin/env bash
# Run after testing and building the UI. See README for GNU target prerequisites.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${LLVM_MINGW:?set LLVM_MINGW to the LLVM MinGW prefix}"
test -f dist/index.html
export CC_x86_64_pc_windows_gnu="$LLVM_MINGW/bin/x86_64-w64-mingw32-gcc"
export AR_x86_64_pc_windows_gnu="$LLVM_MINGW/bin/x86_64-w64-mingw32-ar"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$CC_x86_64_pc_windows_gnu
export PATH="$LLVM_MINGW/bin:$PATH"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1
cd src-tauri
touch src/main.rs
cargo build --locked --release --target x86_64-pc-windows-gnu --features custom-protocol --bin axiom
BINDIR=target/x86_64-pc-windows-gnu/release
file "$BINDIR"/axiom.exe
objdump -p "$BINDIR"/axiom.exe |grep 'DLL Name'
test -f "$BINDIR"/WebView2Loader.dll
