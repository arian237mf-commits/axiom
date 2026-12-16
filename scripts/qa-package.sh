#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${WEBVIEW:?set WEBVIEW to the absolute path of the Microsoft offline installer}"
: "${OUTDIR:?set OUTDIR to an absolute artifact directory}"
BINDIR="$PWD/src-tauri/target/x86_64-pc-windows-gnu/release"
mkdir -p "$OUTDIR"
sha256sum "$WEBVIEW"
"${MAKENSIS:-makensis}" -V3 "-DBINDIR=$BINDIR" "-DWEBVIEW=$WEBVIEW" "-DOUTDIR=$OUTDIR" scripts/qa.nsi
installer="$OUTDIR/AXIOM_1.0.0_x64_QA-setup.exe"
file "$installer"
"${SEVENZIP:-7zz}" t "$installer"
check_payload() {
  local file="$1" source="$2"
  local digest
  digest=$("${SEVENZIP:-7zz}" x -so "$installer" "$file" |sha256sum |cut -d' ' -f1)
  echo "$digest  $source" |sha256sum -c -
}
check_payload 'axiom.exe' "$BINDIR/axiom.exe"
check_payload 'WebView2Loader.dll' "$BINDIR/WebView2Loader.dll"
check_payload '$PLUGINSDIR/WebView2.exe' "$WEBVIEW"
for f in docs/USER_GUIDE_FA.md docs/RELEASE_NOTES.md THIRD_PARTY_NOTICES.md LICENSES.txt; do
  check_payload "$(basename "$f")" "$f"
done
sha256sum "$installer"
