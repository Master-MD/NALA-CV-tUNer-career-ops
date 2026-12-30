# NALA-CV-tUnEr (`v3.0.0-nala.6.6.6`) — Tri-OS Installer & User Guide (DE / EN / FR / IT / RM)

## 1. Installation per Betriebssystem / Platform / Système / Sistema

### macOS (Apple Silicon `arm64` & Intel `x86_64`, macOS 13–26)
- **DE:** `.dmg` öffnen -> `NALA-CV-tUnEr.app` (inkl. offiziellem Retina-Icon) in `/Applications` ziehen -> einmalig `unlock-macos-app.command` ausführen (siehe `MACOS_GATEKEEPER_UNLOCK.md`).
- **EN:** Open `.dmg` -> drag `NALA-CV-tUnEr.app` (with official Retina icon) into `/Applications` -> run `unlock-macos-app.command` once.
- **FR:** Ouvrir le `.dmg` -> glisser `NALA-CV-tUnEr.app` dans `/Applications` -> exécuter `unlock-macos-app.command` une fois.
- **IT:** Apri il `.dmg` -> trascina `NALA-CV-tUnEr.app` in `/Applications` -> esegui `unlock-macos-app.command` una volta.
- **RM:** Avrir il `.dmg` -> trair `NALA-CV-tUnEr.app` en `/Applications` -> exequir ina giada `unlock-macos-app.command`.

### Ubuntu / Debian Linux (`x86_64` / `arm64`)
```bash
sudo dpkg -i nala-cv-tuner_3.0.0-nala.6.6.6_amd64.deb
nala-cv-tuner-launch
# Or CLI / Data Doctor / Unix Socket / 18-Tool MCP mode:
nala-cv-tuner-rs selftest
nala-cv-tuner-rs doctor --check-data
nala-cv-tuner-rs serve --host 127.0.0.1 --port 18740
# Zero-TCP Unix Domain Socket (chmod 0600):
nala-cv-tuner-rs serve --unix-socket ~/.nala_cv_tuner/cv.sock
```

### Windows 10 / 11 (`x86_64`)
- Entpacke `NALA-CV-tUnEr-v3.0.0-nala.6.6.6-windows-x86_64.zip` und starte `NALA-CV-tUnEr.exe` (oder baue lokal mit `.\native\windows\build-windows.ps1`).

## 2. Optional Local Integrations & ComfyUI Photo-tUnEr Setup (100 % Opt-In)
- `NALA_CV_DATA_DIR`: Custom directory for local Evidence Vault, Archived JD Postings, Settings & Tracker (default `~/.nala_cv_tuner`).
- `NALA_LLM_ENDPOINT`: Optional local OpenAI/Ollama endpoint (default `http://127.0.0.1:11434`).
- `NALA_CV_MODEL`: Model name for local HR-Coach (default `gemma4:12b`).
- `NALA_COMFYUI_URL`: Optional local ComfyUI endpoint for **Photo-tUnEr (`NALA-iMaGe`)** (auto-probes `http://127.0.0.1:8188` and `:7860`; if absent, an in-app Tri-OS Setup Wizard guides optional ComfyUI installation).
- `NALA_MCP_URL`: Optional `NALA Core` MCP bridge URL when running inside a local NALA-OS cluster.
- `PAPERLESS_URL` + `PAPERLESS_TOKEN`: Optional local Paperless-ngx document archiving.

## 3. Developer / Lab (BETA) Mode & Legal Compliance
- **Developer / Lab (BETA)** (`Dream / REA / RSI`) is strictly **`OFF` by default** on every fresh installation (`403` fail-closed). Enable only via **Settings -> Developer / Lab (BETA)** after confirming the risk notice.
- **Legal Disclaimer & Third-Party Licenses:** See [`docs/LEGAL_DISCLAIMER_5LANG.md`](LEGAL_DISCLAIMER_5LANG.md) and [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md).
