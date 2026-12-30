# NALA-CV-tUnEr (`v3.0.0-nala.6.6.6`) — 5-Language FAQ & In-App Help (DE / EN / FR / IT / RM)

## 🇩🇪 Deutsch — Häufige Fragen (FAQ)
- **Brauche ich Python, Node.js oder Docker?** Nein! `0,0 % Python`, `0 % Electron`, `0` externe Crates — selbst komprimierte `FlateDecode`-PDFs werden nativ in Pure Safe Rust dekomprimiert (`16 MiB` Bomb-Schutz).
- **Verlassen meine Lebensläufe oder Zeugnisse meinen Rechner?** Nein. Der Server bindet strikt an `127.0.0.1` oder per Zero-TCP Unix Domain Socket (`--unix-socket`, `chmod 0600`). Auch die **Shared Map** ist standardmässig **AUS** (`0` Bytes übertragen); ein Dry-Run-Receipt beweist, dass dein CV niemals versendet wird.
- **Was ist neu im Offer Contract Auditor & Swiss CHF/RAV-Modul?** Inserate werden mit SHA-256 archiviert («Keep the Receipts»). Bei einer Jobofferte prüft die App den Vertrag nach Schweizer OR (Probezeit max. 3 Mt., Konkurrenzverbot, Überstunden, IP) und zeigt Abweichungen zum archivierten Inserat plus Offline-CHF-Lohnbänder & 5-Sprachen-RAV-Export.
- **Bewirbt sich die App automatisch?** Niemals! `GHSA-rm8h` + `#9956` blockieren Enter/Space/Auto-Submit deterministisch.
- **Warum sehe ich den Tab „Dream / REA / RSI“ nicht?** Weil experimentelle Lab/Beta-Funktionen standardmässig **AUS** (`developer_mode: false`, API `403`) sind. Aktivierung nur bewusst unter **Einstellungen -> Developer / Lab (BETA)**.
- **Braucht Photo-tUnEr (`NALA-iMaGe`) ein NALA-OS?** Nein! Sucht zuerst lokales ComfyUI (`127.0.0.1:8188`) oder optionales `NALA Core MCP`; sonst sauber pausiert mit Tri-OS ComfyUI Setup-Wizard.
- **Wie verbinde ich Antigravity / Codex / ZCode / OpenCode?** Starte `nala-cv-tuner-rs mcp` — **18 JSON-RPC-2.0-Tools** stehen sofort bereit.

## 🇬🇧 English — Frequently Asked Questions (FAQ)
- **Do I need Python, Node.js, or Docker?** No. `0.0% Python`, `0% Electron`, `0` external crates — including Pure-Rust `FlateDecode` PDF decompression.
- **Does my CV or certificate data ever leave my machine?** Never (`127.0.0.1` or `chmod 0600` Unix Socket; Shared Map is OFF by default with dry-run receipt).
- **What does the Offer Contract Auditor check?** Internal contradictions, Swiss OR rules, and differences against the SHA-256 archived job posting — plus All-In CHF comparison and 5-language RAV CSV export.
- **Why is Dream / REA / RSI hidden by default?** Experimental Lab/Beta features default to **OFF** (`403` fail-closed).
- **Does Photo-tUnEr require NALA-OS?** No — probes local ComfyUI (`127.0.0.1:8188`) or optional `NALA Core MCP`, otherwise shows a Tri-OS ComfyUI Setup Wizard.
- **Is there any job-offer or legal warranty?** None — MIT `"AS IS"` (`docs/LEGAL_DISCLAIMER_5LANG.md` & `THIRD_PARTY_LICENSES.md`).

## 🇫🇷 Français — Foire aux Questions (FAQ)
- **Faut-il Python ou Node.js ?** Non (`0,0 % Python`, `0` crate externe, décompression PDF `FlateDecode` en Rust pur).
- **Pourquoi Dream / REA / RSI est-il masqué ?** Mode **Developer / Lab (BETA)** désactivé par défaut (`OFF`, `403`).
- **Photo-tUnEr sans NALA-OS ?** Détecte ComfyUI local (`127.0.0.1:8188`) ou `NALA Core MCP`, sinon affiche l'assistant Tri-OS.
- **Clause de non-responsabilité ?** Licence MIT `"AS IS"` (`docs/LEGAL_DISCLAIMER_5LANG.md`, `THIRD_PARTY_LICENSES.md`).

## 🇮🇹 Italiano — Domande Frequenti (FAQ)
- **Serve Python o Node.js?** No (`0,0 % Python`, `0` crate esterni, decompressione PDF `FlateDecode` in Rust puro).
- **Perché Dream / REA / RSI è nascosto?** Modalità **Developer / Lab (BETA)** disattivata di default (`OFF`, `403`).
- **Photo-tUnEr senza NALA-OS?** Cerca ComfyUI locale (`127.0.0.1:8188`) o `NALA Core MCP`, altrimenti mostra il wizard Tri-OS.
- **Esclusione di responsabilità?** Licenza MIT `"AS IS"` (`docs/LEGAL_DISCLAIMER_5LANG.md`, `THIRD_PARTY_LICENSES.md`).

## 🇨🇭 Rumantsch — Dumondas Frequentas (FAQ)
- **Duvra quai Python u Node.js?** Na (`0,0 % Python`, `0` crates externs, decumpressiun PDF `FlateDecode` en Rust pur).
- **Pertge è Dream / REA / RSI zuppà?** Modus **Developer / Lab (BETA)** è deactivà da standard (`OFF`, `403`).
- **Photo-tUnEr senza NALA-OS?** Tschenta ComfyUI local (`127.0.0.1:8188`) u `NALA Core MCP`, autramain assistent Tri-OS.
- **Exclusiun da responsabladad?** Licenza MIT `"AS IS"` (`docs/LEGAL_DISCLAIMER_5LANG.md`, `THIRD_PARTY_LICENSES.md`).
