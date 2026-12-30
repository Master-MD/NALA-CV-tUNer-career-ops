#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
VERSION="$(cat "$ROOT/VERSION" | tr -d '[:space:]')"
ARCH="$(uname -m)"
DIST="$ROOT/dist"
APP="$DIST/NALA-CV-tUnEr.app"
DMG="$DIST/NALA-CV-tUnEr-v${VERSION}-macos-${ARCH}.dmg"

export PATH="$HOME/.cargo/bin:$PATH"
echo "=== [1/4] Building Pure Safe Rust Core (nala-cv-tuner-rs v${VERSION}) ==="
(cd "$ROOT" && RUSTFLAGS="--remap-path-prefix=${HOME}=/nala-build --remap-path-prefix=${ROOT}=/src -D warnings" cargo build --release)
"$ROOT/target/release/nala-cv-tuner-rs" selftest

echo "=== [2/4] Compiling Native Swift 6 AppKit + WKWebView Shell ==="
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$ROOT/native/macos/Info.plist" "$APP/Contents/Info.plist"
if [ -f "$ROOT/native/macos/AppIcon.icns" ]; then
  cp "$ROOT/native/macos/AppIcon.icns" "$APP/Contents/Resources/AppIcon.icns"
fi
cp "$ROOT/target/release/nala-cv-tuner-rs" "$APP/Contents/MacOS/nala-cv-tuner-rs"
chmod +x "$APP/Contents/MacOS/nala-cv-tuner-rs"

swiftc -O -parse-as-library \
  -framework AppKit -framework WebKit -framework Security \
  "$ROOT/native/macos/NalaCvTunerApp.swift" \
  -o "$APP/Contents/MacOS/NALA-CV-tUnEr"
chmod +x "$APP/Contents/MacOS/NALA-CV-tUnEr"
codesign --force --deep --sign - "$APP" 2>/dev/null || true

echo "=== [3/4] Packaging Mountable macOS .dmg (Zero-Empty-Image Gate) ==="
STAGE="$DIST/dmg_stage"
rm -rf "$STAGE" "$DMG"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
cp "$ROOT/native/macos/unlock-macos-app.command" "$STAGE/"
chmod +x "$STAGE/unlock-macos-app.command"
ln -s /Applications "$STAGE/Applications"
hdiutil create -volname "NALA-CV-tUnEr v${VERSION}" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
rm -rf "$STAGE"

echo "=== [4/4] Verifying Non-Empty Image & SHA-256 ==="
hdiutil verify "$DMG"
SZ=$(wc -c < "$DMG")
echo "Verified DMG: $DMG (${SZ} bytes)"
test "$SZ" -gt 200000
shasum -a 256 "$DMG" "$APP/Contents/MacOS/nala-cv-tuner-rs"
