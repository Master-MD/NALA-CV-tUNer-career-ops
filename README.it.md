<p align="center"><img src="assets/nala-cv-tuner-512.png" alt="NALA-CV-tUnEr Icon" width="140" /></p>

# NALA-CV-tUnEr (`v2.1.0-nala.6.6.6`) — Studio Carriera AI 100 % Pure Safe Rust & Nativo Tri-OS (Italiano)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · **Italiano** · [Rumantsch](README.rm.md) · [Guida Caveman 5 Lingue](docs/CAVEMAN_GUIDE_5LANG.md) · [FAQ](docs/FAQ_5LANG.md) · [Installazione](docs/INSTALLER_GUIDE_5LANG.md) · [⚖️ Esclusione Responsabilità](docs/LEGAL_DISCLAIMER_5LANG.md) · [📜 Licenze](THIRD_PARTY_LICENSES.md)

> **100 % Locale, 0,0 % Python, 0 crate esterni (`#![forbid(unsafe_code)]`), 0 % Cloud obbligatorio:** Motore Rust da **703 KB** con app native per **macOS (Swift 6 `.dmg`)**, **Ubuntu/Linux (`.deb`)** e **Windows (`.exe`)**.

## Prestazioni Reali e Relative (Rust v2.0 vs Python / Electron-Node)

| Metrica | Vecchio Python (`FastAPI + Docling`) | Vecchio Electron / Node | **NALA-CV-tUnEr v2.0 (Pure Safe Rust)** | Vantaggio |
| :--- | :--- | :--- | :--- | :--- |
| **Dimensione pacchetto** | ~533 MB | ~320 MB | **703 KB binario** (`726 KB .dmg` / `350 KB .deb`) | **-99,86 %** |
| **Memoria RAM** | ~680 MB | ~420 MB | **~4,2 MB** | **-99,0 % – -99,4 %** |
| **Valutazione CV 10-Dim (ARM64)** | ~850 ms | ~480 ms | **0,020 ms (`20,29 µs` · 49.293/s)** | **23.600×–41.800× più veloce** |
| **Valutazione CV 10-Dim (Linux x64)** | ~1.100 ms | ~620 ms | **0,064 ms (`63,74 µs` · 15.688/s)** | **9.700×–17.200× più veloce** |

## Funzionalità Principali
- **Matrice Prove (Evidence-Lock) & Archivio Zero-Python:** Estrae PDF/DOCX/ODT/MD/TXT/HTML/RTF/EML in locale, collega ogni competenza ai certificati reali (zero allucinazioni) e supporta Paperless-ngx.
- **Innovazioni `career-ops v1.40.0`:** Blocco deriva verbi (`#6630`), filtro cliché AI (`#6178`), `RenderLint` PDF, analisi inviti colloquio & panel (`#5734/#5799`), debriefing (`#5509`) e scanner portali ATS con `robots.txt` e stato onesto `partial`.
- **Protezione `sHeriFF`:** Blindato contro `CVE-2026-88061` (`127.0.0.1`-only + Origin + CSRF rotante), `GHSA-x4g9-f33j-wx96` (DMARC) e `GHSA-rm8h-2825-ww26` (mai invio automatico — conferma umana in 2 clic).
- **5 Lingue (`DE/EN/FR/IT/RM`), Modalità Focus ADHD, Allerta `< 48h`, 14 strumenti MCP (`--mcp`) & Studio Dream/REA/RSI in 2 clic.**

```bash
cargo test && cargo build --release
./target/release/nala-cv-tuner-rs selftest
./target/release/nala-cv-tuner-rs serve
```
