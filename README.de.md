<p align="center"><img src="assets/nala-cv-tuner-512.png" alt="NALA-CV-tUnEr Icon" width="140" /></p>

# NALA-CV-tUnEr (`v3.0.0-nala.6.6.6`) — 100 % Pure Safe Rust & Natives Tri-OS KI-Karriere-Studio (Deutsch)

[English](README.md) · **Deutsch** · [Français](README.fr.md) · [Italiano](README.it.md) · [Rumantsch](README.rm.md) · [Caveman 5-Sprachen](docs/CAVEMAN_GUIDE_5LANG.md) · [FAQ](docs/FAQ_5LANG.md) · [Installation](docs/INSTALLER_GUIDE_5LANG.md) · [macOS Gatekeeper](docs/MACOS_GATEKEEPER_UNLOCK.md) · [⚖️ Haftungsausschluss](docs/LEGAL_DISCLAIMER_5LANG.md) · [📜 Lizenzen](THIRD_PARTY_LICENSES.md)

> **100 % Lokal, 0,0 % Python, 0 externe Crates (`#![forbid(unsafe_code)]`), Gate-7 Zero-PII `CLEAN 0/0/0`:** NALA-CV-tUnEr v3.0 vereint **Clean-Room-Parität zu `career-ops v1.41.0` („Keep the Receipts“) & `v2.0.0` („The Shared Map“) + Bug-/Security-Fixes bis `2026-12-29`** mit den **Wave-2 Dreams (`CV-RSI-01` Pure-Rust PDF `FlateDecode`, `CV-RSI-02` `chmod 0600` Unix-Socket IPC, `CV-RSI-04` Swiss CHF Lohnband & 5-Sprachen RAV-Nachweis)** plus nativen Tri-OS-Apps für **macOS (Swift 6 `.dmg`)**, **Ubuntu/Linux (`.deb`)** und **Windows (`.exe`)**.

## Neu in `v3.0.0-nala.6.6.6`
- **Offer Prep Contract Auditor & „Keep the Receipts“ (`#7836 / #7845 / #8920`):** Archiviert Inserate manipulationssicher (SHA-256), prüft Arbeitsverträge nach Schweizer OR (Probezeit max. 3 Mt. OR Art. 335b, Konkurrenzverbot OR Art. 340, Überstunden, IP) sowie Abweichungen zum archivierten Inserat (Remote vs. Vor-Ort, Titel-Downgrade, fehlender Bonus) inkl. All-In-CHF-Vergleich.
- **Posting Integrity Guard (`#6146 / #8133 / #7641`) & CH-Kantons-Parser (`#10470`):** Erkennt geschlossene Inserate, Login-Walls, Aggregator-Duplikate, Schweizer Kantone nach DE/FR/IT-Städtenamen (`Genève GE`, `Lausanne VD`, `Lugano TI`, `Bienne BE`), `Remote`-Regionen (`#10468/#10476`) und `Semi Sr` -> Mid (`#10242`).
- **Offline Employer Board Registry & Privacy-First Shared Map Receipt (`v2.0.0`):** Zero-Network-Filter über kuratierte CH/Global-ATS-Boards; Shared Map ist standardmässig **AUS** (`0` Bytes übertragen, CV wird nie versendet).
- **Read-Only Data Doctor (`doctor --check-data`, `#7594 / #7718 / #10351 / #10471`):** Prüft Vault-SHA-256, Tracker-Parität, fehlende Inserate-Archive, verwaiste Temp-Dateien & fail-closed `do_not_apply.txt`.
- **Wave-2 Dreams LIVE (`CV-RSI-01 / 02 / 04`):** Pure-Rust RFC-1951 `FlateDecode` PDF-Dekompression (`16 MiB` Bomb-Limit), `chmod 0600` Unix Domain Socket (`--unix-socket`), Offline-CHF-Lohnbänder (`ZH/ZG/BS/GE/VD/BE/LU/SG/GR/TI`) & 5-Sprachen RAV-Nachweis CSV.
- **Sicherheit & Compliance:** **18 MCP-Tools**, Developer/Lab BETA standardmässig **AUS** (`403` fail-closed), `CVE-2026-88061`, `GHSA-x4g9`, `GHSA-rm8h` + `#9956`, `--remap-path-prefix` Reproducible Builds, First-Run MIT `"AS IS"` Haftungsausschluss & `THIRD_PARTY_LICENSES.md`.

```bash
cargo test && cargo build --release
./target/release/nala-cv-tuner-rs selftest
./target/release/nala-cv-tuner-rs doctor --check-data
./target/release/nala-cv-tuner-rs serve   # http://127.0.0.1:18740/
```
Für das signaturfreie macOS `.dmg` siehe [docs/MACOS_GATEKEEPER_UNLOCK.md](docs/MACOS_GATEKEEPER_UNLOCK.md).
