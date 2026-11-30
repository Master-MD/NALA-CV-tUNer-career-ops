# NALA-CV-tUnEr (`v2.0.0-nala.6.6.6`) — Tri-OS Installer & User Guide (DE / EN / FR / IT / RM)

## 1. Installation per Betriebssystem / Platform / Système / Sistema

### macOS (Apple Silicon `arm64` & Intel `x86_64`, macOS 13–26)
- **DE:** `.dmg` öffnen -> `NALA-CV-tUnEr.app` in `/Applications` ziehen -> einmalig `unlock-macos-app.command` ausführen (siehe `MACOS_GATEKEEPER_UNLOCK.md`).
- **EN:** Open `.dmg` -> drag `NALA-CV-tUnEr.app` into `/Applications` -> run `unlock-macos-app.command` once.
- **FR:** Ouvrir le `.dmg` -> glisser `NALA-CV-tUnEr.app` dans `/Applications` -> exécuter `unlock-macos-app.command` une fois.
- **IT:** Apri il `.dmg` -> trascina `NALA-CV-tUnEr.app` in `/Applications` -> esegui `unlock-macos-app.command` una volta.
- **RM:** Avrir il `.dmg` -> trair `NALA-CV-tUnEr.app` en `/Applications` -> exequir ina giada `unlock-macos-app.command`.

### Ubuntu / Debian Linux (`x86_64` / `arm64`)
```bash
sudo dpkg -i nala-cv-tuner_2.0.0-nala.6.6.6_amd64.deb
nala-cv-tuner-launch
# Or CLI / MCP mode:
nala-cv-tuner-rs selftest
nala-cv-tuner-rs serve --host 127.0.0.1 --port 18740
```

### Windows 10 / 11 (`x86_64`)
- Entpacke `NALA-CV-tUnEr-v2.0.0-nala.6.6.6-windows-x86_64.zip` und starte `NALA-CV-tUnEr.exe` (oder baue lokal mit `.\native\windows\build-windows.ps1`).

## 2. Optional Local Integrations (100 % Opt-In via Environment Variables)
- `NALA_CV_DATA_DIR`: Custom directory for local Evidence Vault & Tracker (default `~/.nala_cv_tuner`).
- `NALA_LLM_ENDPOINT`: Optional local OpenAI/Ollama endpoint (default `http://127.0.0.1:11434`).
- `NALA_CV_MODEL`: Model name for local HR-Coach (default `gemma4:12b`).
- `PAPERLESS_URL` + `PAPERLESS_TOKEN`: Optional local Paperless-ngx document archiving.
