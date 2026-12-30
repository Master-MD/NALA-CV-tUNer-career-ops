<p align="center"><img src="assets/nala-cv-tuner-512.png" alt="NALA-CV-tUnEr Icon" width="140" /></p>

# NALA-CV-tUnEr (`v3.0.0-nala.6.6.6`) — Studio Carriera AI 100 % Pure Safe Rust & Nativo Tri-OS (Italiano)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · **Italiano** · [Rumantsch](README.rm.md) · [Guida Caveman 5 Lingue](docs/CAVEMAN_GUIDE_5LANG.md) · [FAQ](docs/FAQ_5LANG.md) · [Installazione](docs/INSTALLER_GUIDE_5LANG.md) · [⚖️ Esclusione Responsabilità](docs/LEGAL_DISCLAIMER_5LANG.md) · [📜 Licenze](THIRD_PARTY_LICENSES.md)

> **100 % Locale, 0,0 % Python, 0 crate esterni (`#![forbid(unsafe_code)]`), Gate-7 Zero-PII `CLEAN 0/0/0`:** Motore Pure Safe Rust allineato Clean-Room a **`career-ops v1.41.0` + `v2.0.0` + fix `2026-12-29`** e **Wave-2 Dreams (`CV-RSI-01 / 02 / 04`)**, con app native **macOS (Swift 6 `.dmg`)**, **Ubuntu/Linux (`.deb`)** e **Windows (`.exe`)**.

## Novità `v3.0.0-nala.6.6.6`
- **Audit Contratti & «Keep the Receipts» (`#7836 / #7845 / #8920`):** Archivia gli annunci (SHA-256), verifica il contratto secondo il CO svizzero (periodo di prova max 3 mesi, non concorrenza, straordinari, PI), confronta con l'annuncio originale e calcola il pacchetto CHF All-In.
- **Posting Integrity Guard (`#6146`) & Cantoni Svizzeri (`#10470`):** Rileva offerte scadute, duplicati e cantoni dopo nomi FR/IT (`Lugano TI`, `Bellinzona TI`, `Genève GE`, `Lausanne VD`).
- **Registro Aziende Offline, Data Doctor & Wave-2 Dreams (`CV-RSI-01/02/04`):** Decompressione PDF `FlateDecode` Pure Rust (`16 MiB` cap), Unix Socket `chmod 0600`, stima salari CHF svizzeri ed export CSV URC/RAV in 5 lingue.
- **18 strumenti MCP (`--mcp`), modalità Developer/Lab BETA disattivata di default (`403`), scudo `sHeriFF` (`CVE-2026-88061`, `GHSA-x4g9`, `GHSA-rm8h` + `#9956`).**

```bash
cargo test && cargo build --release
./target/release/nala-cv-tuner-rs selftest
./target/release/nala-cv-tuner-rs serve
```
