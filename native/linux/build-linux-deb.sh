#!/usr/bin/env bash
# Builds a clean 0%-Python Ubuntu/Debian .deb + .tar.gz package for NALA-CV-tUnEr
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
VERSION="$(cat "$ROOT/VERSION" | tr -d '[:space:]')"
ARCH="$(dpkg --print-architecture 2>/dev/null || uname -m)"
DIST="$ROOT/dist"
PKG="nala-cv-tuner_${VERSION}_${ARCH}"
STAGE="$DIST/$PKG"

export PATH="$HOME/.cargo/bin:$PATH"
(cd "$ROOT" && RUSTFLAGS="--remap-path-prefix=${HOME}=/nala-build --remap-path-prefix=${ROOT}=/src -D warnings" cargo build --release)
BIN="$ROOT/target/release/nala-cv-tuner-rs"
"$BIN" selftest

rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/share/applications" "$STAGE/usr/share/icons/hicolor/256x256/apps" "$STAGE/usr/share/doc/nala-cv-tuner"

cp "$BIN" "$STAGE/usr/bin/nala-cv-tuner-rs"
cp "$ROOT/native/linux/nala-cv-tuner-launch.sh" "$STAGE/usr/bin/nala-cv-tuner-launch"
chmod 0755 "$STAGE/usr/bin/nala-cv-tuner-rs" "$STAGE/usr/bin/nala-cv-tuner-launch"
cp "$ROOT/native/linux/nala-cv-tuner.desktop" "$STAGE/usr/share/applications/nala-cv-tuner.desktop"
if [ -f "$ROOT/native/linux/nala-cv-tuner-256.png" ]; then
  cp "$ROOT/native/linux/nala-cv-tuner-256.png" "$STAGE/usr/share/icons/hicolor/256x256/apps/nala-cv-tuner.png"
fi
cp "$ROOT/LICENSE" "$ROOT/THIRD_PARTY_LICENSES.md" "$STAGE/usr/share/doc/nala-cv-tuner/"

cat > "$STAGE/DEBIAN/control" <<EOF
Package: nala-cv-tuner
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Maintainer: Master-MD <Master-MD@users.noreply.github.com>
Description: NALA-CV-tUnEr v${VERSION} — 100% Pure Safe Rust (0% Python) Local-First AI Career Studio
 Zero-Python Rust Core (#![forbid(unsafe_code)], 0 crates) with Pure-Rust FlateDecode Vault,
 10-Dimension A-F Scoring, Offer Contract Auditor, Swiss CHF/RAV Engine, 18 MCP Tools,
 Unix Socket IPC, CVE-2026-88061 Hardening, and 5-Language (DE/EN/FR/IT/RM) Offline AAA Studio UI.
EOF

if command -v dpkg-deb >/dev/null 2>&1; then
  dpkg-deb --build "$STAGE" "$DIST/${PKG}.deb"
  echo "Built DEB: $DIST/${PKG}.deb"
fi

tar -C "$STAGE/usr/bin" -czf "$DIST/nala-cv-tuner-rs-v${VERSION}-linux-${ARCH}.tar.gz" nala-cv-tuner-rs nala-cv-tuner-launch
rm -rf "$STAGE"
ls -lh "$DIST"/
