<p align="center"><img src="assets/nala-cv-tuner-512.png" alt="NALA-CV-tUnEr Icon" width="140" /></p>

# NALA-CV-tUnEr (`v3.0.0-nala.6.6.6`) — Studio Carrière IA 100 % Pure Safe Rust & Natif Tri-OS (Français)

[English](README.md) · [Deutsch](README.de.md) · **Français** · [Italiano](README.it.md) · [Rumantsch](README.rm.md) · [Guide Caveman 5 Langues](docs/CAVEMAN_GUIDE_5LANG.md) · [FAQ](docs/FAQ_5LANG.md) · [Installation](docs/INSTALLER_GUIDE_5LANG.md) · [⚖️ Clause de Non-Responsabilité](docs/LEGAL_DISCLAIMER_5LANG.md) · [📜 Licences](THIRD_PARTY_LICENSES.md)

> **100 % Local, 0,0 % Python, 0 crate externe (`#![forbid(unsafe_code)]`), Gate-7 Zéro-PII `CLEAN 0/0/0` :** Cœur Pure Safe Rust synchronisé Clean-Room avec **`career-ops v1.41.0` + `v2.0.0` + correctifs `2026-12-29`** et les **Wave-2 Dreams (`CV-RSI-01 / 02 / 04`)**, avec apps natives **macOS (Swift 6 `.dmg`)**, **Ubuntu/Linux (`.deb`)** et **Windows (`.exe`)**.

## Nouveautés `v3.0.0-nala.6.6.6`
- **Auditeur de Contrat & « Keep the Receipts » (`#7836 / #7845 / #8920`) :** Archive l'offre d'emploi (SHA-256), vérifie les clauses CO suisse (période d'essai max 3 mois, non-concurrence, heures supplémentaires, PI) + écarts avec l'annonce archivée + comparateur rémunération globale CHF.
- **Garde d'Intégrité des Offres (`#6146 / #8133 / #7641`) & Cantons Suisses (`#10470`) :** Bloque offres expirées et doublons d'agrégateurs ; reconnaît les cantons après les villes FR/IT (`Genève GE`, `Lausanne VD`, `Bienne BE`, `Lugano TI`).
- **Registre Employeurs Hors-Ligne & Shared Map sur Consentement (`v2.0.0`) :** Zéro réseau par défaut ; reçu dry-run prouvant que votre CV n'est jamais envoyé.
- **Data Doctor en Lecture Seule (`doctor --check-data`) & Wave-2 Dreams (`CV-RSI-01/02/04`) :** Décompression PDF `FlateDecode` Pure Rust (`16 Mio` max), socket Unix `chmod 0600` (`--unix-socket`), barèmes salariaux CHF suisses & export CSV ORP/RAV 5 langues.
- **18 outils MCP (`--mcp`), mode Developer/Lab BETA désactivé par défaut (`403`), sécurité `sHeriFF` (`CVE-2026-88061`, `GHSA-x4g9`, `GHSA-rm8h` + `#9956`).**

```bash
cargo test && cargo build --release
./target/release/nala-cv-tuner-rs selftest
./target/release/nala-cv-tuner-rs serve
```
