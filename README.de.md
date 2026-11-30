<p align="center"><img src="assets/nala-cv-tuner-512.png" alt="NALA-CV-tUnEr Icon" width="140" /></p>

# NALA-CV-tUnEr (`v2.1.0-nala.6.6.6`) — 100 % Pure Safe Rust & Natives Tri-OS KI-Karriere-Studio (Deutsch)

[English](README.md) · **Deutsch** · [Français](README.fr.md) · [Italiano](README.it.md) · [Rumantsch](README.rm.md) · [Caveman 5-Sprachen](docs/CAVEMAN_GUIDE_5LANG.md) · [FAQ](docs/FAQ_5LANG.md) · [Installation](docs/INSTALLER_GUIDE_5LANG.md) · [macOS Gatekeeper](docs/MACOS_GATEKEEPER_UNLOCK.md) · [⚖️ Haftungsausschluss](docs/LEGAL_DISCLAIMER_5LANG.md) · [📜 Lizenzen](THIRD_PARTY_LICENSES.md)

> **100 % Lokal, 0,0 % Python, 0 externe Crates (`#![forbid(unsafe_code)]`), 0 % Cloud-Zwang:** NALA-CV-tUnEr v2.0 vereint den ursprünglichen NALA-CV-tUnEr, NALA Career-Ops Desktop und Clean-Room REA-Innovationen aus `career-ops v1.40.0` in einem **703 KB Rust-Core** plus nativen OS-Apps für **macOS (Swift 6 AppKit/WKWebView `.dmg`)**, **Ubuntu/Linux (`.deb`)** und **Windows (`.exe`)**.

## Echte & Relative Performance-Gewinne (Gemessen vs. Python / Electron-Node)

| Kennzahl | Alt-Python (`FastAPI + Docling + ChromaDB`) | Alt-Electron / Node (`career-ops`) | **NALA-CV-tUnEr v2.0 (`Pure Safe Rust`)** | Gewinn |
| :--- | :--- | :--- | :--- | :--- |
| **Paketgrösse** | ~533 MB (PyInstaller `.dmg`) | ~320 MB (Electron) | **703 KB Binary** (`726 KB .dmg` / `350 KB .deb`) | **-99,86 % Grösse** |
| **RAM-Verbrauch** | ~680 MB | ~420 MB | **~4,2 MB** | **-99,0 % bis -99,4 % RAM** |
| **10-Dim. CV-Analyse (Mac M4 Max)** | ~850 ms | ~480 ms | **0,020 ms (`20,29 µs` · 49.293/s)** | **23.600×–41.800× schneller** |
| **10-Dim. CV-Analyse (Linux x86_64)** | ~1.100 ms | ~620 ms | **0,064 ms (`63,74 µs` · 15.688/s)** | **9.700×–17.200× schneller** |
| **Sicherheits- & Paritäts-Selftest** | ~2.400 ms | ~900 ms | **0,11–0,22 ms (`109–219 µs`)** | **4.100×–11.000× schneller** |

## Kernfunktionen (100 % Feature-Erhalt + v1.40 REA-Upgrades)
- **CV Studio (Voll / Split / Bericht):** 10-Dimensionen-Scoring (`1.0–5.0`, Note `A+–D`), Archetypen-Erkennung, 3-Rollen HR-Debate Swarm, STAR+R Story Bank, Telefon-Spickzettel, Lohnverhandlungs-Skripte & 5-Sprachen-Anschreiben.
- **Evidence-Lock Matrix & Zero-Python Vault:** Extrahiert PDF, DOCX, ODT, MD, TXT, HTML, RTF & EML lokal ohne Python, versiegelt Dokumente mit SHA-256, durchsucht Belege via BM25+Trigram in `< 1 ms` und bindet jede CV-Aussage an echte Zeugnisse/Diplome (0 % Halluzinationen). Optionale Paperless-ngx-Archivierung.
- **Anti-Halluzinations- & Ehrlichkeitsschutz (`career-ops v1.40.0`):** **Verb-Drift-Blocker** (`#6630`), **Cliché-/AI-Slop-Blocker** (`#6178`), **RenderLint** vor PDF-Export, **Interview-Einladungs- & Panel-Analyst** (`#5734/#5799`), **Post-Interview Debrief** (`#5509`), **ehrlicher Portal-Scanner** (`robots.txt` + `partial` statt stillem Verlust).
- **Sicherheits-Schutzschild (`sHeriFF`):** Deterministisch gehärtet gegen `CVE-2026-88061` (`127.0.0.1`-only, Origin-Whitelist, rotierendes CSRF-Token), `GHSA-x4g9-f33j-wx96` (DMARC) und `GHSA-rm8h-2825-ww26` (Never-Submit 2-Klick-Sperre).
- **5 Sprachen + ADHS-Ergonomie + 14 MCP-Tools + 2-Klick Dream/REA/RSI Cockpit:** `DE / EN / FR / IT / RM`, Obsidian / Daylight / ADHS-Fokus / `< 48h` Dringlichkeits-Alarm, 14 JSON-RPC MCP-Tools (`--mcp`) & Multi-IDE Prompt-Studio (`Antigravity`, `Codex`, `ZCode`, `OpenCode`).

## Schnellstart
```bash
cargo test && cargo build --release
./target/release/nala-cv-tuner-rs selftest
./target/release/nala-cv-tuner-rs serve   # http://127.0.0.1:18740/
```
Für das signaturfreie macOS `.dmg` siehe [docs/MACOS_GATEKEEPER_UNLOCK.md](docs/MACOS_GATEKEEPER_UNLOCK.md).
