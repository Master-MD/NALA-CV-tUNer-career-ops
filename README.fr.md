<p align="center"><img src="assets/nala-cv-tuner-512.png" alt="NALA-CV-tUnEr Icon" width="140" /></p>

# NALA-CV-tUnEr (`v2.1.0-nala.6.6.6`) — Studio Carrière IA 100 % Pure Safe Rust & Natif Tri-OS (Français)

[English](README.md) · [Deutsch](README.de.md) · **Français** · [Italiano](README.it.md) · [Rumantsch](README.rm.md) · [Guide Caveman 5 Langues](docs/CAVEMAN_GUIDE_5LANG.md) · [FAQ](docs/FAQ_5LANG.md) · [Installation](docs/INSTALLER_GUIDE_5LANG.md) · [⚖️ Clause de Non-Responsabilité](docs/LEGAL_DISCLAIMER_5LANG.md) · [📜 Licences](THIRD_PARTY_LICENSES.md)

> **100 % Local, 0,0 % Python, 0 crate externe (`#![forbid(unsafe_code)]`), 0 % Cloud obligatoire :** Un cœur Rust ultra-rapide de **703 Ko** couplé à des applications natives **macOS (Swift 6 `.dmg`)**, **Ubuntu/Linux (`.deb`)** et **Windows (`.exe`)**.

## Gains de Performance Réels & Relatifs (Rust v2.0 vs Python / Electron-Node)

| Indicateur | Ancien Python (`FastAPI + Docling`) | Ancien Electron / Node | **NALA-CV-tUnEr v2.0 (Pure Safe Rust)** | Gain |
| :--- | :--- | :--- | :--- | :--- |
| **Taille du paquet** | ~533 Mo | ~320 Mo | **703 Ko binaire** (`726 Ko .dmg` / `350 Ko .deb`) | **-99,86 %** |
| **Mémoire RAM** | ~680 Mo | ~420 Mo | **~4,2 Mo** | **-99,0 % à -99,4 %** |
| **Évaluation CV/Offre 10-Dim (ARM64)** | ~850 ms | ~480 ms | **0,020 ms (`20,29 µs` · 49 293/s)** | **23 600×–41 800× plus rapide** |
| **Évaluation CV/Offre 10-Dim (Linux x64)** | ~1 100 ms | ~620 ms | **0,064 ms (`63,74 µs` · 15 688/s)** | **9 700×–17 200× plus rapide** |

## Points Clés
- **Matrice de Preuves (Evidence-Lock) & Coffre Zéro-Python :** Analyse PDF/DOCX/ODT/MD/TXT/HTML/RTF/EML localement, relie chaque compétence à un certificat réel (zéro hallucination) et archive vers Paperless-ngx en option.
- **Protections `career-ops v1.40.0` :** Bloqueur de dérive verbale (`#6630`), détecteur de clichés IA (`#6178`), `RenderLint` PDF, analyseur d'invitation d'entretien & panel (`#5734/#5799`), boucle de débriefing (`#5509`) et scanner ATS honnête (`robots.txt` + statut `partial`).
- **Sécurité `sHeriFF` :** Durci contre `CVE-2026-88061` (`127.0.0.1` strict + Origin + CSRF rotatif), `GHSA-x4g9-f33j-wx96` (DMARC) et `GHSA-rm8h-2825-ww26` (aucun envoi automatique — validation humaine en 2 clics).
- **5 Langues (`DE/EN/FR/IT/RM`), Mode Focus TDAH, Alerte `< 48h`, 14 outils MCP (`--mcp`) & Studio Dream/REA/RSI en 2 clics.**

```bash
cargo test && cargo build --release
./target/release/nala-cv-tuner-rs selftest
./target/release/nala-cv-tuner-rs serve
```
