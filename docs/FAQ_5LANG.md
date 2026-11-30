# NALA-CV-tUnEr (`v2.0.0-nala.6.6.6`) — 5-Language FAQ & In-App Help (DE / EN / FR / IT / RM)

## 🇩🇪 Deutsch — Häufige Fragen (FAQ)
- **Brauche ich Python, Node.js oder Docker?** Nein! `0,0 % Python`, `0 % Electron`, `0` externe Crates. Alles läuft in einer nativen Rust-Binary (`703 KB`) plus nativer OS-App.
- **Verlassen meine Lebensläufe oder Zeugnisse meinen Rechner?** Nein. Der Server bindet strikt an `127.0.0.1` (`CVE-2026-88061`-Schutz). Cloud-APIs sind standardmässig deaktiviert; lokale KI nutzt optional dein eigenes `Ollama` (`127.0.0.1:11434`) oder einen explizit gesetzten `NALA_LLM_ENDPOINT`.
- **Bewirbt sich die App automatisch?** Niemals! Der `GHSA-rm8h`-Schutz blockiert Enter/Space/Auto-Submit deterministisch. Du prüfst und sendest immer selbst.
- **Was ist der Verb-Drift- & Cliché-Blocker?** Verhindert, dass KI-Umschreibungen deine Verben aufblasen (z. B. *unterstützte* -> *leitete*) oder leere AI-Floskeln einbauen.
- **Wie verbinde ich Antigravity / Codex / ZCode / OpenCode?** Starte `nala-cv-tuner-rs mcp` — 14 JSON-RPC-2.0-Tools stehen sofort bereit.

## 🇬🇧 English — Frequently Asked Questions (FAQ)
- **Do I need Python, Node.js, or Docker?** No. `0.0% Python`, `0% Electron`, `0` external crates — one `703 KB` native Rust binary + native OS shell.
- **Does my CV or certificate data ever leave my machine?** Never. The API binds strictly to `127.0.0.1` with rotating CSRF tokens and Origin enforcement.
- **Will it auto-submit job applications?** Never (`GHSA-rm8h` hard guard blocks Enter/Space/auto-submit).
- **How do I integrate via MCP?** Configure `nala-cv-tuner-rs mcp` as a stdio MCP server (14 tools).

## 🇫🇷 Français — Foire aux Questions (FAQ)
- **Faut-il Python ou Node.js ?** Non (`0,0 % Python`, `0` crate externe, binaire Rust natif de `703 Ko`).
- **Mes données restent-elles locales ?** Oui, écoute stricte `127.0.0.1` avec jeton CSRF rotatif (`CVE-2026-88061`).
- **L'outil envoie-t-il des candidatures tout seul ?** Jamais (`GHSA-rm8h` actif).

## 🇮🇹 Italiano — Domande Frequenti (FAQ)
- **Serve Python o Node.js?** No (`0,0 % Python`, `0` crate esterni, binario Rust nativo da `703 KB`).
- **I miei dati restano sul mio computer?** Sì, solo `127.0.0.1` con token CSRF rotante (`CVE-2026-88061`).
- **Invia candidature in automatico?** Mai (`GHSA-rm8h` attivo).

## 🇨🇭 Rumantsch — Dumondas Frequentas (FAQ)
- **Duvra quai Python u Node.js?** Na (`0,0 % Python`, `0` crates externs, binari Rust da `703 KB`).
- **Restan mias datas sin mes computer?** Gea, sulettamain `127.0.0.1` cun token CSRF rotant (`CVE-2026-88061`).
- **Trametta il program candidaturas a moda automatica?** Mai (`GHSA-rm8h` activ).
