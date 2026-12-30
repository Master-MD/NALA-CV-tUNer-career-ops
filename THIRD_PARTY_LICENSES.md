# Third-Party Licenses, Attribution & Trademark Notice (`NALA-CV-tUnEr v3.0.0-nala.6.6.6`)

## 1. Software Identity & License
- **Product:** `NALA-CV-tUnEr` (Pure Safe Rust Core + Native Tri-OS Shells for macOS, Linux, and Windows)
- **Author / Maintainer:** Master-MD / NoFoCuS Digital Works
- **License:** [MIT License](LICENSE) — provided **"AS IS"**, without warranty of any kind.

## 2. Clean-Room Upstream Attribution & Trademark Compliance (`career-ops`)
`NALA-CV-tUnEr` is an **independent, 100% Pure Safe Rust & Native OS implementation** (`0` Python, `0` Node/Electron runtime required, `0` external Rust crates).

Selected career-workflow concepts (such as structured A–F scoring dimensions, verb-drift checks, stock cliché filtering, render linting, honest partial ATS board scanning, interview invite analysis, posting integrity checks, contract-vs-posting audits, offline employer registry concepts, and human-in-the-loop never-submit principles up through `career-ops v2.0.0`) were studied in Clean-Room REA and/or adapted alongside our public fork `Master-MD/NALA-CV-tUNer-career-ops` from:

- **Project:** `career-ops` (`https://github.com/career-ops-hq/career-ops`, originally `santifer/career-ops`)
- **Copyright:** Copyright (c) Santiago Fernández de Valderrama / `career-ops-hq` contributors
- **License:** MIT License (carried forward cleanly in full below and in `LICENSE`)
- **Trademark & Non-Endorsement Notice:**
  - `NALA-CV-tUnEr` is an independent project by Master-MD / NoFoCuS Digital Works.
  - The `"career-ops"` name and trademark belong to their respective owners and are governed by the upstream `TRADEMARK.md` policy.
  - `NALA-CV-tUnEr` is **not** officially affiliated with, sponsored by, or endorsed by `career-ops-hq` or Santiago Fernández de Valderrama.

### Upstream MIT License Text (Carried Forward Cleanly)
> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## 3. External Dependencies
- **Rust Core (`Cargo.toml`):** **`0` external crates** (100% Rust Standard Library — zero transitive third-party Rust licenses).
- **Optional Local Integrations (User-Installed, Not Bundled):**
  - **Ollama** (MIT), **ComfyUI** (GPL-3.0, called strictly over optional local HTTP API boundary, never linked or bundled), **Paperless-ngx** (GPL-3.0, optional HTTP REST API boundary, never linked or bundled).
