# NALA-CV-tUnEr (`v2.1.0-nala.6.6.6`) — 5-Language FAQ & In-App Help (DE / EN / FR / IT / RM)

## 🇩🇪 Deutsch — Häufige Fragen (FAQ)
- **Brauche ich Python, Node.js oder Docker?** Nein! `0,0 % Python`, `0 % Electron`, `0` externe Crates. Alles läuft in einer nativen Rust-Binary plus nativer OS-App (mit offiziellem `NALA-CV-tUnEr`-Icon).
- **Verlassen meine Lebensläufe oder Zeugnisse meinen Rechner?** Nein. Der Server bindet strikt an `127.0.0.1` (`CVE-2026-88061`-Schutz). Cloud-APIs sind standardmässig deaktiviert; lokale KI nutzt optional dein eigenes `Ollama` (`127.0.0.1:11434`) oder einen explizit gesetzten `NALA_LLM_ENDPOINT`.
- **Bewirbt sich die App automatisch?** Niemals! Der `GHSA-rm8h`-Schutz blockiert Enter/Space/Auto-Submit deterministisch. Du prüfst und sendest immer selbst.
- **Warum sehe ich den Tab „Dream / REA / RSI“ nicht?** Weil experimentelle Lab/Beta-Funktionen standardmässig **AUS** (`developer_mode: false`, API `403`) sind. Du kannst sie unter **Einstellungen -> Developer / Lab (BETA)** nach Bestätigung des Beta-Risikohinweises bewusst aktivieren.
- **Braucht Photo-tUnEr (`NALA-iMaGe`) ein NALA-OS?** Nein! Bei Standalone-Installationen sucht die App zuerst lokal nach ComfyUI (`127.0.0.1:8188`) oder optional nach einem verbundenen `NALA-bRaiN MCP`. Ist keines vorhanden, bleibt Photo-tUnEr sauber pausiert und zeigt einen OS-spezifischen ComfyUI-Setup-Wizard (macOS / Linux / Windows). Das gesamte CV-Studio funktioniert zu 100 % ohne ComfyUI.
- **Gibt es eine Garantie auf ein Vorstellungsgespräch oder einen Job?** Nein. Siehe `docs/LEGAL_DISCLAIMER_5LANG.md` (MIT `"AS IS"`, vollständiger Haftungsausschluss, 100 % Eigenverantwortung) sowie `THIRD_PARTY_LICENSES.md` (saubere MIT-Lizenz- & Marken-Durchreichung zu `career-ops`).
- **Wie verbinde ich Antigravity / Codex / ZCode / OpenCode?** Starte `nala-cv-tuner-rs mcp` — 14 JSON-RPC-2.0-Tools stehen sofort bereit.

## 🇬🇧 English — Frequently Asked Questions (FAQ)
- **Do I need Python, Node.js, or Docker?** No. `0.0% Python`, `0% Electron`, `0` external crates — one native Rust binary + native OS shell with the official `NALA-CV-tUnEr` icon.
- **Does my CV or certificate data ever leave my machine?** Never. The API binds strictly to `127.0.0.1` with rotating CSRF tokens and Origin enforcement.
- **Why is the Dream / REA / RSI tab hidden by default?** Experimental Lab/Beta self-evolution features default to **OFF** (`developer_mode: false`, fail-closed `403`). Enable them consciously in **Settings -> Developer / Lab (BETA)** after accepting the risk warning.
- **Does Photo-tUnEr (`NALA-iMaGe`) require NALA-OS?** No. It auto-probes local ComfyUI (`127.0.0.1:8188`) or an optional `NALA-bRaiN MCP` bridge; otherwise it pauses cleanly and provides a Tri-OS ComfyUI Setup Wizard.
- **Is there any job-offer warranty or liability?** None — provided `"AS IS"` under MIT (`docs/LEGAL_DISCLAIMER_5LANG.md` & `THIRD_PARTY_LICENSES.md`).
- **Will it auto-submit job applications?** Never (`GHSA-rm8h` hard guard blocks Enter/Space/auto-submit).

## 🇫🇷 Français — Foire aux Questions (FAQ)
- **Faut-il Python ou Node.js ?** Non (`0,0 % Python`, `0` crate externe, binaire Rust natif).
- **Pourquoi Dream / REA / RSI est-il masqué ?** Mode **Developer / Lab (BETA)** désactivé par défaut (`OFF`, `403`). Activable dans Réglages sur confirmation.
- **Photo-tUnEr sans NALA-OS ?** Détecte ComfyUI local (`127.0.0.1:8188`) ou affiche l'assistant d'installation Tri-OS.
- **Clause de non-responsabilité ?** Licence MIT `"AS IS"`, aucune garantie d'embauche (`docs/LEGAL_DISCLAIMER_5LANG.md`, `THIRD_PARTY_LICENSES.md`).

## 🇮🇹 Italiano — Domande Frequenti (FAQ)
- **Serve Python o Node.js?** No (`0,0 % Python`, `0` crate esterni, binario Rust nativo).
- **Perché Dream / REA / RSI è nascosto?** Modalità **Developer / Lab (BETA)** disattivata di default (`OFF`, `403`).
- **Photo-tUnEr senza NALA-OS?** Cerca ComfyUI locale (`127.0.0.1:8188`) o mostra il wizard Tri-OS.
- **Esclusione di responsabilità?** Licenza MIT `"AS IS"`, nessuna garanzia di assunzione (`docs/LEGAL_DISCLAIMER_5LANG.md`, `THIRD_PARTY_LICENSES.md`).

## 🇨🇭 Rumantsch — Dumondas Frequentas (FAQ)
- **Duvra quai Python u Node.js?** Na (`0,0 % Python`, `0` crates externs, binari Rust nativ).
- **Pertge è Dream / REA / RSI zuppà?** Modus **Developer / Lab (BETA)** è deactivà da standard (`OFF`, `403`).
- **Photo-tUnEr senza NALA-OS?** Tschenta ComfyUI local (`127.0.0.1:8188`) u mussa l'assistent Tri-OS.
- **Exclusiun da responsabladad?** Licenza MIT `"AS IS"`, nagina garanzia da plazza (`docs/LEGAL_DISCLAIMER_5LANG.md`, `THIRD_PARTY_LICENSES.md`).
