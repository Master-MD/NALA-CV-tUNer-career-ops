#!/usr/bin/env bash
# Native Linux Launcher for NALA-CV-tUnEr (0% Python, 0% Electron)
set -euo pipefail
PORT="${NALA_CV_PORT:-18740}"
BIN="${NALA_CV_BIN:-/usr/bin/nala-cv-tuner-rs}"
[ -x "$BIN" ] || BIN="$(cd "$(dirname "$0")" && pwd)/nala-cv-tuner-rs"

if ! curl -sS --max-time 1 "http://127.0.0.1:${PORT}/health" >/dev/null 2>&1; then
  "$BIN" serve --host 127.0.0.1 --port "$PORT" >/tmp/nala-cv-tuner.log 2>&1 &
  for _ in $(seq 1 30); do
    curl -sS --max-time 1 "http://127.0.0.1:${PORT}/health" >/dev/null 2>&1 && break
    sleep 0.1
  done
fi

URL="http://127.0.0.1:${PORT}/"
if command -v chromium >/dev/null 2>&1; then
  exec chromium --app="$URL"
elif command -v google-chrome >/dev/null 2>&1; then
  exec google-chrome --app="$URL"
else
  exec xdg-open "$URL"
fi
