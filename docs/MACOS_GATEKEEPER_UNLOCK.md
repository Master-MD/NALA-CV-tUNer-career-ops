# macOS Gatekeeper Unlock Guide (`NALA-CV-tUnEr.app`) — DE / EN / FR / IT / RM

Because `NALA-CV-tUnEr` is 100% open-source and ad-hoc signed (no paid Apple Developer notarization certificate), macOS displays a Gatekeeper warning on first launch after downloading from GitHub.

## Option A — 1-Click Helper (`unlock-macos-app.command`)
1. Copy `NALA-CV-tUnEr.app` to `/Applications`.
2. Right-click `unlock-macos-app.command` inside the `.dmg` -> **Open**.

## Option B — Terminal One-Liner (DE / EN / FR / IT / RM)
```bash
sudo xattr -rd com.apple.quarantine /Applications/NALA-CV-tUnEr.app && \
sudo codesign --force --deep --sign - /Applications/NALA-CV-tUnEr.app && \
open /Applications/NALA-CV-tUnEr.app
```
- **DE:** Entfernt das Download-Quarantäne-Flag und signiert die lokale App sauber ad-hoc.
- **EN:** Clears the browser download quarantine attribute and applies a clean local ad-hoc signature.
- **FR:** Supprime l'attribut de quarantaine macOS et applique une signature ad-hoc locale.
- **IT:** Rimuove il flag di quarantena macOS e applica una firma ad-hoc locale.
- **RM:** Allontanescha il flag da quarantena da macOS e suttascriva l'app localmain.
