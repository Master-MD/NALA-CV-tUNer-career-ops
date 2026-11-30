<p align="center"><img src="assets/nala-cv-tuner-512.png" alt="NALA-CV-tUnEr Icon" width="140" /></p>

# NALA-CV-tUnEr (`v2.1.0-nala.6.6.6`) — Studio da Carriera AI 100 % Pure Safe Rust & Nativ Tri-OS (Rumantsch)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Rumantsch** · [Guida Caveman 5 Linguas](docs/CAVEMAN_GUIDE_5LANG.md) · [FAQ](docs/FAQ_5LANG.md) · [Installaziun](docs/INSTALLER_GUIDE_5LANG.md) · [⚖️ Exclusiun da Responsabladad](docs/LEGAL_DISCLAIMER_5LANG.md) · [📜 Licenzas](THIRD_PARTY_LICENSES.md)

> **100 % Local, 0,0 % Python, 0 crates externs (`#![forbid(unsafe_code)]`), 0 % Cloud obligatori:** In motor Rust da **703 KB** cun apps nativas per **macOS (Swift 6 `.dmg`)**, **Ubuntu/Linux (`.deb`)** e **Windows (`.exe`)**.

## Prestaziun Reala e Relativa (Rust v2.0 vs Python / Electron-Node)

| Mesira | Vegl Python (`FastAPI + Docling`) | Vegl Electron / Node | **NALA-CV-tUnEr v2.0 (Pure Safe Rust)** | Avantatg |
| :--- | :--- | :--- | :--- | :--- |
| **Grondezza dal pachet** | ~533 MB | ~320 MB | **703 KB binari** (`726 KB .dmg` / `350 KB .deb`) | **-99,86 %** |
| **Memoria RAM** | ~680 MB | ~420 MB | **~4,2 MB** | **-99,0 % – -99,4 %** |
| **Evaluaziun CV 10-Dim (ARM64)** | ~850 ms | ~480 ms | **0,020 ms (`20,29 µs` · 49'293/s)** | **23'600×–41'800× pli svelt** |
| **Evaluaziun CV 10-Dim (Linux x64)** | ~1'100 ms | ~620 ms | **0,064 ms (`63,74 µs` · 15'688/s)** | **9'700×–17'200× pli svelt** |

## Funcziuns Centralas
- **Matriza da Cumprovas (Evidence-Lock) & Archiv Zero-Python:** Extraha PDF/DOCX/ODT/MD/TXT/HTML/RTF/EML localmain, collia mintga qualificaziun cun attestats reals (0 % halluzinaziuns) e sustegna Paperless-ngx.
- **Protecziuns `career-ops v1.40.0`:** Blocada da deriva da verbs (`#6630`), filter da clichés AI (`#6178`), `RenderLint` PDF, analisa d'invits al discurs (`#5734/#5799`), debriefing (`#5509`) e scanner da portals onest (`robots.txt` + `partial`).
- **Segirezza `sHeriFF`:** Protegì cunter `CVE-2026-88061` (`127.0.0.1`-only + Origin + CSRF rotant), `GHSA-x4g9-f33j-wx96` (DMARC) e `GHSA-rm8h-2825-ww26` (nagina transmissiun automatica — conferma umana en 2 clics).
- **5 Linguas (`DE/EN/FR/IT/RM`), Modus Focus ADHS, Alarm `< 48h`, 14 utensils MCP (`--mcp`) & Studio Dream/REA/RSI en 2 clics.**

```bash
cargo test && cargo build --release
./target/release/nala-cv-tuner-rs selftest
./target/release/nala-cv-tuner-rs serve
```
