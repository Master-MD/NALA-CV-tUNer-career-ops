#!/usr/bin/env bash
# Double-click helper for unsigned Open-Source macOS builds (macOS Gatekeeper Unlock)
set -euo pipefail
APP_PATH="/Applications/NALA-CV-tUnEr.app"
if [ ! -d "$APP_PATH" ] && [ -d "$HOME/Applications/NALA-CV-tUnEr.app" ]; then
  APP_PATH="$HOME/Applications/NALA-CV-tUnEr.app"
fi
if [ ! -d "$APP_PATH" ]; then
  echo "Bitte kopiere NALA-CV-tUnEr.app zuerst nach /Applications (Programme)."
  exit 1
fi
echo "Entferne macOS Quarantaene-Flag und signiere ad-hoc: $APP_PATH"
sudo xattr -rd com.apple.quarantine "$APP_PATH"
sudo codesign --force --deep --sign - "$APP_PATH"
echo "Fertig! Starte NALA-CV-tUnEr..."
open "$APP_PATH"
