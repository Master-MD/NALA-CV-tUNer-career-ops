//! Embedded 100% Offline-First AAA Anti-AI-Slop Studio UI (`DE / EN / FR / IT / RM`).
//!
//! Crafted under `nala-ultimate-designer` + `interface-deslop-craft` + `apple-design-emil`:
//! - ZERO external CDNs (0 Tailwind CDN, 0 FontAwesome CDN, 0 Google Fonts network calls!)
//! - Swiss Editorial Precision Workstation layout (distinct focal workbench, NOT a generic SaaS card grid)
//! - 4 purposeful visual modes: Guardian Obsidian, Precision Daylight, ADHD Focus (low distraction),
//!   and automatic Urgency-Red `< 48h` Deadline Alert
//! - `font-variant-numeric: tabular-nums`, native `<dialog>` 2-Click Approval Modal, rotating CSRF token sync.

use crate::security::{VERSION, json_esc};

pub fn render_studio_html(csrf_token: &str) -> String {
    STUDIO_TEMPLATE
        .replace("__NALA_VERSION__", VERSION)
        .replace("__NALA_CSRF_TOKEN__", &json_esc(csrf_token))
}

const STUDIO_TEMPLATE: &str = r##"<!DOCTYPE html>
<html lang="de" data-theme="obsidian">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<link rel="icon" type="image/png" href="/icon.png">
<title>NALA-CV-tUnEr v__NALA_VERSION__ · Swiss Precision Career Studio</title>
<style>
  :root {
    --bg-canvas: #0b0e12;
    --bg-rail: #0e1217;
    --bg-surface: #131820;
    --bg-elevated: #1a212c;
    --bg-input: #0d1117;
    --border-subtle: rgba(255, 255, 255, 0.08);
    --border-strong: rgba(255, 255, 255, 0.16);
    --ink-primary: #f1f5f9;
    --ink-secondary: #94a3b8;
    --ink-muted: #64748b;
    --accent: #0ea5e9;
    --accent-soft: rgba(14, 165, 233, 0.14);
    --accent-ink: #38bdf8;
    --amber: #f59e0b;
    --amber-soft: rgba(245, 158, 11, 0.14);
    --emerald: #10b981;
    --emerald-soft: rgba(16, 185, 129, 0.14);
    --crimson: #ef4444;
    --crimson-soft: rgba(239, 68, 68, 0.16);
    --font-sans: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", system-ui, sans-serif;
    --font-mono: ui-monospace, "SF Mono", Menlo, Consolas, monospace;
    --radius-sm: 6px;
    --radius-md: 10px;
    --radius-lg: 14px;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
  }

  html[data-theme="daylight"] {
    --bg-canvas: #f4f6f9;
    --bg-rail: #ffffff;
    --bg-surface: #ffffff;
    --bg-elevated: #f8fafc;
    --bg-input: #f8fafc;
    --border-subtle: rgba(15, 23, 42, 0.09);
    --border-strong: rgba(15, 23, 42, 0.18);
    --ink-primary: #0f172a;
    --ink-secondary: #475569;
    --ink-muted: #64748b;
    --accent: #0284c7;
    --accent-soft: rgba(2, 132, 199, 0.10);
    --accent-ink: #0369a1;
  }

  html[data-theme="urgency"] {
    --accent: #ef4444;
    --accent-soft: rgba(239, 68, 68, 0.16);
    --accent-ink: #fca5a5;
    --border-subtle: rgba(239, 68, 68, 0.28);
  }

  * { box-sizing: border-box; }
  html, body {
    margin: 0; padding: 0; height: 100dvh; overflow: hidden;
    background: var(--bg-canvas); color: var(--ink-primary);
    font-family: var(--font-sans); font-size: 14px; line-height: 1.5;
    font-variant-numeric: tabular-nums;
    -webkit-font-smoothing: antialiased;
  }
  ::selection { background: var(--accent-soft); color: var(--ink-primary); }

  .shell {
    display: grid;
    grid-template-columns: 244px minmax(0, 1fr);
    height: 100dvh;
  }

  /* Left Navigation Rail */
  .rail {
    background: var(--bg-rail);
    border-right: 1px solid var(--border-subtle);
    display: flex; flex-direction: column; justify-content: space-between;
    padding: 18px 14px; overflow-y: auto;
  }
  .brand {
    display: flex; align-items: center; gap: 11px;
    padding: 4px 6px 16px 6px;
    border-bottom: 1px solid var(--border-subtle);
  }
  .brand-mark {
    width: 34px; height: 34px; border-radius: 9px;
    background: var(--bg-elevated); border: 1px solid var(--border-strong);
    display: grid; place-items: center; flex-shrink: 0;
  }
  .brand-title { font-weight: 700; font-size: 15px; letter-spacing: -0.02em; }
  .brand-sub { font-size: 11px; color: var(--ink-muted); }

  .nav-list { display: flex; flex-direction: column; gap: 3px; margin-top: 14px; }
  .nav-btn {
    appearance: none; border: 1px solid transparent; background: transparent;
    color: var(--ink-secondary); text-align: left; cursor: pointer;
    padding: 9px 11px; border-radius: var(--radius-sm);
    font: inherit; font-weight: 500; font-size: 13px;
    display: flex; align-items: center; justify-content: space-between;
    transition: background 140ms var(--ease), color 140ms var(--ease), border-color 140ms var(--ease);
  }
  .nav-btn:hover { background: var(--bg-elevated); color: var(--ink-primary); }
  .nav-btn[aria-current="page"] {
    background: var(--accent-soft); color: var(--accent-ink);
    border-color: rgba(14, 165, 233, 0.28); font-weight: 600;
  }
  .nav-btn:active { transform: scale(0.985); }
  .nav-badge {
    font-size: 11px; padding: 1px 6px; border-radius: 999px;
    background: var(--bg-elevated); color: var(--ink-secondary);
  }
  .nav-badge.urgent { background: var(--crimson-soft); color: #fca5a5; }

  .rail-footer {
    border-top: 1px solid var(--border-subtle);
    padding-top: 12px; display: flex; flex-direction: column; gap: 10px;
  }
  .seg-row { display: flex; gap: 4px; }
  .seg-btn {
    flex: 1; appearance: none; cursor: pointer;
    border: 1px solid var(--border-subtle); background: var(--bg-surface);
    color: var(--ink-secondary); border-radius: 6px; padding: 5px 4px;
    font: inherit; font-size: 11px; font-weight: 600;
    transition: background 120ms var(--ease), color 120ms var(--ease);
  }
  .seg-btn.active { background: var(--accent); color: #ffffff; border-color: var(--accent); }
  .seg-btn:active { transform: scale(0.97); }

  .toggle-row {
    display: flex; align-items: center; justify-content: space-between;
    font-size: 12px; color: var(--ink-secondary); padding: 2px 2px;
  }

  /* Main Stage */
  .stage {
    display: flex; flex-direction: column; min-width: 0; height: 100dvh;
    overflow: hidden;
  }
  .topbar {
    height: 54px; flex-shrink: 0;
    display: flex; align-items: center; justify-content: space-between;
    padding: 0 24px;
    border-bottom: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
  }
  .top-title { font-size: 16px; font-weight: 650; letter-spacing: -0.02em; margin: 0; }
  .top-meta { display: flex; align-items: center; gap: 10px; }
  .pill {
    display: inline-flex; align-items: center; gap: 6px;
    font-size: 12px; font-weight: 500; padding: 4px 10px;
    border-radius: 999px; border: 1px solid var(--border-subtle);
    background: var(--bg-surface); color: var(--ink-secondary);
  }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--emerald); }
  .dot.warn { background: var(--amber); }
  .dot.alert { background: var(--crimson); }

  .urgency-banner {
    display: none; align-items: center; justify-content: space-between;
    padding: 8px 24px; background: var(--crimson-soft);
    border-bottom: 1px solid rgba(239, 68, 68, 0.4);
    color: #fecaca; font-size: 12.5px; font-weight: 600;
  }
  .urgency-banner.visible { display: flex; }

  .content {
    flex: 1; overflow-y: auto; padding: 22px 24px 36px 24px;
  }
  .view { display: none; }
  .view.active { display: block; }

  /* ADHD Low-Distraction Focus Mode */
  body.adhd-focus .secondary-meta { display: none !important; }
  body.adhd-focus .content { max-width: 1120px; margin: 0 auto; width: 100%; }

  /* Controls & Buttons */
  .toolbar {
    display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between;
    gap: 10px; margin-bottom: 16px;
  }
  .btn-group { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .btn {
    appearance: none; cursor: pointer;
    border: 1px solid var(--border-strong); background: var(--bg-elevated);
    color: var(--ink-primary); border-radius: var(--radius-sm);
    padding: 8px 14px; font: inherit; font-size: 13px; font-weight: 600;
    transition: transform 110ms var(--ease), background 140ms var(--ease), border-color 140ms var(--ease);
  }
  .btn:hover { border-color: var(--accent); }
  .btn:active { transform: scale(0.97); }
  .btn-primary { background: var(--accent); border-color: var(--accent); color: #ffffff; }
  .btn-primary:hover { filter: brightness(1.08); }
  .btn-danger { background: var(--crimson-soft); border-color: rgba(239,68,68,0.45); color: #fecaca; }
  .btn-emerald { background: var(--emerald-soft); border-color: rgba(16,185,129,0.45); color: #6ee7b7; }
  html[data-theme="daylight"] .btn-emerald { color: #047857; }
  html[data-theme="daylight"] .btn-danger { color: #b91c1c; }

  select, input[type="text"], input[type="url"], input[type="number"], textarea {
    background: var(--bg-input); color: var(--ink-primary);
    border: 1px solid var(--border-strong); border-radius: var(--radius-sm);
    padding: 8px 10px; font: inherit; font-size: 13px;
  }
  textarea {
    width: 100%; resize: vertical; line-height: 1.55; font-family: var(--font-mono); font-size: 12.5px;
  }
  select:focus, input:focus, textarea:focus, button:focus-visible {
    outline: 2px solid var(--accent); outline-offset: 1px;
  }

  /* Studio Panes (Purposeful Asymmetric Layout, NOT identical SaaS boxes) */
  .studio-grid {
    display: grid; gap: 16px;
    grid-template-columns: minmax(0, 1.15fr) minmax(0, 0.85fr);
  }
  .studio-grid.mode-full { grid-template-columns: 1fr; }
  .studio-grid.mode-report { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1fr); }

  .pane {
    background: var(--bg-surface); border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md); padding: 16px;
    display: flex; flex-direction: column; gap: 10px;
  }
  .pane-head {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
  }
  .pane-title { font-size: 13.5px; font-weight: 650; margin: 0; color: var(--ink-primary); }

  /* Score Focal Strip */
  .score-strip {
    display: grid; grid-template-columns: 190px minmax(0, 1fr);
    gap: 18px; align-items: center;
    background: var(--bg-surface); border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md); padding: 16px 20px; margin-bottom: 16px;
  }
  .score-focal { display: flex; align-items: baseline; gap: 10px; }
  .score-big { font-size: 38px; font-weight: 750; letter-spacing: -0.04em; line-height: 1; }
  .score-grade {
    font-size: 18px; font-weight: 700; padding: 3px 10px; border-radius: var(--radius-sm);
    background: var(--accent-soft); color: var(--accent-ink);
  }
  .dim-bars {
    display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: 8px 16px;
  }
  .dim-item { font-size: 12px; }
  .dim-head { display: flex; justify-content: space-between; color: var(--ink-secondary); margin-bottom: 3px; }
  .bar-track { height: 5px; border-radius: 3px; background: var(--bg-elevated); overflow: hidden; }
  .bar-fill { height: 100%; background: var(--accent); border-radius: 3px; transition: width 220ms var(--ease); }

  /* Tables (Editorial Precision) */
  table { width: 100%; border-collapse: collapse; font-size: 12.5px; }
  th {
    text-align: left; font-weight: 600; color: var(--ink-muted);
    padding: 8px 10px; border-bottom: 1px solid var(--border-strong);
  }
  td {
    padding: 9px 10px; border-bottom: 1px solid var(--border-subtle); vertical-align: top;
  }
  .tag {
    display: inline-block; font-size: 11px; font-weight: 650;
    padding: 2px 7px; border-radius: 4px;
  }
  .tag-ok { background: var(--emerald-soft); color: #34d399; }
  .tag-warn { background: var(--amber-soft); color: #fbbf24; }
  .tag-bad { background: var(--crimson-soft); color: #f87171; }
  html[data-theme="daylight"] .tag-ok { color: #047857; }
  html[data-theme="daylight"] .tag-warn { color: #b45309; }
  html[data-theme="daylight"] .tag-bad { color: #b91c1c; }

  .dropzone {
    border: 1.5px dashed var(--border-strong); border-radius: var(--radius-md);
    padding: 28px; text-align: center; cursor: pointer;
    background: var(--bg-elevated);
    transition: border-color 150ms var(--ease), background 150ms var(--ease);
  }
  .dropzone:hover, .dropzone.over { border-color: var(--accent); background: var(--accent-soft); }

  .output-pre {
    background: var(--bg-input); border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm); padding: 12px;
    font-family: var(--font-mono); font-size: 12px; white-space: pre-wrap;
    max-height: 300px; overflow-y: auto; margin: 0;
  }

  /* Native Accessible 2-Click Modal */
  dialog {
    background: var(--bg-surface); color: var(--ink-primary);
    border: 1px solid var(--border-strong); border-radius: var(--radius-lg);
    padding: 22px; max-width: 520px; width: 92vw;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.55);
  }
  dialog::backdrop { background: rgba(5, 8, 12, 0.72); }

  @media (max-width: 960px) {
    .shell { grid-template-columns: 1fr; }
    .rail { display: none; }
    .studio-grid, .studio-grid.mode-report, .score-strip { grid-template-columns: 1fr; }
  }
  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after { transition: none !important; animation: none !important; }
  }
</style>
</head>
<body>
<div class="shell">
  <!-- Navigation Rail -->
  <aside class="rail">
    <div>
      <div class="brand">
        <div class="brand-mark" style="padding:0; overflow:hidden;">
          <img src="/icon.png" alt="NALA-CV-tUnEr Icon" style="width:36px; height:36px; object-fit:cover; display:block;">
        </div>
        <div>
          <div class="brand-title">NALA-CV-tUnEr</div>
          <div class="brand-sub">v__NALA_VERSION__ · 0% Python</div>
        </div>
      </div>

      <nav class="nav-list" aria-label="Workspaces">
        <button class="nav-btn" data-view="studio" aria-current="page"><span data-i18n="nav_studio">CV Studio</span><span class="nav-badge" id="badgeGrade">—</span></button>
        <button class="nav-btn" data-view="evidence"><span data-i18n="nav_evidence">Evidence &amp; Risk</span><span class="nav-badge" id="badgeRisks">0</span></button>
        <button class="nav-btn" data-view="pipeline"><span data-i18n="nav_pipeline">Pipeline &amp; Portals</span><span class="nav-badge" id="badgeApps">0</span></button>
        <button class="nav-btn" data-view="vault"><span data-i18n="nav_vault">Paperless Vault</span><span class="nav-badge" id="badgeDocs">0</span></button>
        <button class="nav-btn" data-view="interview"><span data-i18n="nav_interview">Interview &amp; Coach</span></button>
        <button class="nav-btn" data-view="offer"><span data-i18n="nav_offer">Offer, Contract &amp; CHF</span><span class="nav-badge">CH</span></button>
        <button class="nav-btn" data-view="registry"><span data-i18n="nav_registry">Registry &amp; Doctor</span></button>
        <button class="nav-btn" data-view="photo"><span data-i18n="nav_photo">Photo-tUnEr (NALA-iMaGe)</span></button>
        <button class="nav-btn" data-view="hal"><span data-i18n="nav_hal">Settings &amp; HAL</span></button>
        <button class="nav-btn" id="navDreamBtn" data-view="dream" style="display:none;"><span data-i18n="nav_dream">Dream / REA / RSI</span><span class="nav-badge urgent">LAB BETA</span></button>
      </nav>
    </div>

    <div class="rail-footer">
      <div>
        <div class="toggle-row"><span data-i18n="lbl_lang">Sprache (5 CH/EN)</span></div>
        <div class="seg-row" id="langBar">
          <button class="seg-btn active" data-lang="de">DE</button>
          <button class="seg-btn" data-lang="en">EN</button>
          <button class="seg-btn" data-lang="fr">FR</button>
          <button class="seg-btn" data-lang="it">IT</button>
          <button class="seg-btn" data-lang="rm">RM</button>
        </div>
      </div>

      <div>
        <div class="seg-row" id="themeBar">
          <button class="seg-btn active" data-set-theme="obsidian">Obsidian</button>
          <button class="seg-btn" data-set-theme="daylight">Light</button>
          <button class="seg-btn" data-set-theme="urgency">&lt;48h</button>
        </div>
      </div>

      <label class="toggle-row" style="cursor:pointer;">
        <span data-i18n="lbl_adhd">ADHS Fokus-Modus</span>
        <input type="checkbox" id="chkAdhd">
      </label>

      <button class="btn" style="padding:6px 8px; font-size:11.5px; text-align:left;" onclick="openLegalModal()">⚖️ Haftungsausschluss &amp; Lizenzen</button>
      <div style="font-size:11px; color:var(--ink-muted); line-height:1.35;">
        Rust Safe Core · 127.0.0.1-Only<br>MIT "AS IS" · Dev/Lab: <span id="lblDevFooter">OFF</span>
      </div>
    </div>
  </aside>

  <!-- Main Stage -->
  <div class="stage">
    <header class="topbar">
      <h1 class="top-title" id="topHeading">CV Studio — Evidence-Lock &amp; ATS Engine</h1>
      <div class="top-meta">
        <span class="pill"><span class="dot" id="halDot"></span><span id="halSummary">HAL Scanning…</span></span>
        <span class="pill secondary-meta" id="modePill">Mode: Easy (Rust Sandbox)</span>
      </div>
    </header>

    <div class="urgency-banner" id="urgencyBanner">
      <span id="urgencyText">Frist unter 48 Stunden erkannt — Priorität im Pipeline-Tracker prüfen.</span>
      <button class="btn btn-danger" style="padding:4px 10px; font-size:12px;" onclick="switchView('pipeline')">Pipeline öffnen</button>
    </div>

    <main class="content">
      <!-- 1. CV STUDIO -->
      <section class="view active" id="view-studio">
        <div class="score-strip">
          <div>
            <div class="score-focal">
              <span class="score-big" id="scoreNum">—</span>
              <span class="score-grade" id="scoreGrade">—</span>
            </div>
            <div style="font-size:12px; color:var(--ink-secondary); margin-top:6px;" id="scoreVerdict">Paste CV &amp; JD to run 10-Dimension evaluation</div>
            <div style="font-size:11.5px; color:var(--ink-muted); margin-top:2px;" id="scoreArchetype">Archetype: —</div>
          </div>
          <div class="dim-bars" id="dimBars"></div>
        </div>

        <div class="toolbar">
          <div class="btn-group">
            <select id="selTemplate" aria-label="ATS Template">
              <option value="Tech-Dense">Tech-Dense ATS</option>
              <option value="Classic">Classic Editorial</option>
              <option value="Minimal">Minimal Swiss</option>
              <option value="Modern">Modern Accent</option>
            </select>
            <button class="btn" onclick="setStudioMode('full')" data-i18n="btn_full">Full</button>
            <button class="btn" onclick="setStudioMode('split')" data-i18n="btn_split">Split</button>
            <button class="btn" onclick="setStudioMode('report')" data-i18n="btn_report">Report</button>
            <label style="display:inline-flex; align-items:center; gap:6px; font-size:12.5px; color:var(--ink-secondary); margin-left:4px;">
              <input type="checkbox" id="chkSafePack"> <span data-i18n="lbl_safe">Interview Pack Safe Mode</span>
            </label>
          </div>
          <div class="btn-group">
            <button class="btn" onclick="runBaselineCv()" data-i18n="btn_baseline">Baseline CV</button>
            <button class="btn" onclick="runVerbDriftCheck()" data-i18n="btn_drift">Verb-Drift &amp; Cliché Lint</button>
            <button class="btn btn-emerald" onclick="exportAtsCv('html')">Export ATS HTML/PDF</button>
            <button class="btn" onclick="exportAtsCv('latex')">Export LaTeX (.tex)</button>
            <button class="btn btn-primary" onclick="runFullAnalysis()" data-i18n="btn_analyze">Analysieren &amp; Optimieren</button>
          </div>
        </div>

        <div class="studio-grid" id="studioGrid">
          <div class="pane">
            <div class="pane-head">
              <h2 class="pane-title" data-i18n="pane_cv">Lebenslauf (Markdown Source-of-Truth)</h2>
              <span style="font-size:11.5px; color:var(--ink-muted);" id="cvWordCount">0 words</span>
            </div>
            <textarea id="txtCv" rows="16"># Jane Doe
Senior Rust & Local-AI Systems Engineer · Zurich, Switzerland

## Experience
- Built Pure Safe Rust MCP gateway serving 64 concurrent slots with < 2 ms p95 latency (2024 - 2026)
- Implemented Kubernetes, Proxmox, Linux & Zero-Trust TLS infrastructure with 99.95% uptime (2021 - 2024)
- Assisted with ISO 27001 security reviews and automated CI/CD release verification (2019 - 2021)

## Skills
Rust, Swift, Linux, Kubernetes, Docker, Ollama, LLM, RAG, MCP, Zero-Trust, SQLite, Deutsch, English</textarea>
          </div>

          <div class="pane">
            <div class="pane-head">
              <h2 class="pane-title" data-i18n="pane_jd">Stellenausschreibung (JD / Anforderungen)</h2>
              <span style="font-size:11.5px; color:var(--ink-muted);" id="jdSheriffBadge">sHeriFF Ready</span>
            </div>
            <textarea id="txtJd" rows="16">Role: Principal Local-AI & Rust Infrastructure Engineer
Company: Helvetia Systems AG (Zurich / Hybrid)

Requirements:
- Proven production experience in Rust, Linux, Kubernetes and Zero-Trust Security
- Deep experience running local LLM inference (Ollama, llama.cpp, vLLM, RAG, MCP)
- Strong CI/CD automation, ISO 27001 / revDSG privacy discipline
- Fluent in Deutsch and English (Français a plus)</textarea>
          </div>

          <div class="pane" id="reportPane" style="grid-column: span 2;">
            <div class="pane-head">
              <h2 class="pane-title" data-i18n="pane_report">HR-Debate Swarm, Anschreiben &amp; Verb-Drift Audit</h2>
              <span style="font-size:11.5px; color:var(--ink-muted);">Zero-Hallucination · Evidence-Lock</span>
            </div>
            <pre class="output-pre" id="outStudioReport">Klicke auf "Analysieren & Optimieren", um die 10-Dimensionen-Auswertung, das 3-Rollen HR-Debate-Komitee (ATS-Bot, Recruiter, Hiring Manager), das Anschreiben und den Verb-Drift/Cliché-Check auszuführen.</pre>
          </div>
        </div>
      </section>

      <!-- 2. EVIDENCE & RISK RADAR -->
      <section class="view" id="view-evidence">
        <div class="pane" style="margin-bottom:16px;">
          <div class="pane-head">
            <h2 class="pane-title">Evidence-Lock Matrix (Beleg-Zuordnung ohne Halluzinationen)</h2>
            <button class="btn" onclick="runFullAnalysis()">Aktualisieren</button>
          </div>
          <table>
            <thead><tr><th>Skill / Claim</th><th>Status</th><th>Proof Source</th><th>Excerpt</th></tr></thead>
            <tbody id="tblEvidence"><tr><td colspan="4" style="color:var(--ink-muted);">Analyse im CV Studio starten, um die Evidence-Lock Matrix zu berechnen.</td></tr></tbody>
          </table>
        </div>
        <div class="pane">
          <div class="pane-head"><h2 class="pane-title">HR-Risk Radar &amp; Anti-Slop Cliché Blocker</h2></div>
          <pre class="output-pre" id="outRisks">Noch keine Risiken berechnet.</pre>
        </div>
      </section>

      <!-- 3. PIPELINE & PORTALS -->
      <section class="view" id="view-pipeline">
        <div class="pane" style="margin-bottom:16px;">
          <div class="pane-head">
            <h2 class="pane-title">Canonical Application Pipeline (Never-Submit Guard GHSA-rm8h aktiv)</h2>
            <div class="btn-group">
              <input type="text" id="inCompany" placeholder="Firma">
              <input type="text" id="inRole" placeholder="Rolle">
              <input type="number" id="inDeadline" value="72" style="width:82px;" title="Frist (Stunden)">
              <button class="btn btn-primary" onclick="addTrackerRow()">+ Eintrag</button>
            </div>
          </div>
          <table>
            <thead><tr><th>ID</th><th>Company</th><th>Role</th><th>Score</th><th>Status</th><th>Frist</th><th>Notes</th><th>Debrief</th></tr></thead>
            <tbody id="tblTracker"></tbody>
          </table>
        </div>
        <div class="pane">
          <div class="pane-head"><h2 class="pane-title">Honest Public ATS Portal Scanner (robots.txt + No Silent Drops)</h2></div>
          <div class="btn-group">
            <input type="text" id="inPortalCo" placeholder="Unternehmen" value="Anthropic">
            <input type="url" id="inPortalUrl" style="flex:1; min-width:260px;" value="https://boards-api.greenhouse.io/v1/boards/anthropic/jobs">
            <button class="btn btn-primary" onclick="runPortalScan()">Read-Only Scan</button>
          </div>
          <pre class="output-pre" id="outPortal">Öffentliche ATS-JSON-Feeds (Greenhouse, Ashby, Lever) werden mit robots.txt-Vorprüfung und ehrlicher partial/reachable-Klassifizierung geprüft.</pre>
        </div>
      </section>

      <!-- 4. PAPERLESS VAULT -->
      <section class="view" id="view-vault">
        <div class="pane" style="margin-bottom:16px;">
          <div class="pane-head">
            <h2 class="pane-title">Zero-Python Evidence Vault &amp; Paperless-ngx Archive</h2>
            <select id="selDocType">
              <option value="cv">#cv (Base CV)</option>
              <option value="reference">#reference (Arbeitszeugnis)</option>
              <option value="diploma">#diploma (Diplom / Zertifikat)</option>
              <option value="cover_letter">#cover_letter (Stilmuster)</option>
            </select>
          </div>
          <div class="dropzone" id="dropzone" onclick="document.getElementById('fileInput').click()">
            <input type="file" id="fileInput" hidden accept=".pdf,.docx,.odt,.md,.txt,.html,.rtf,.eml">
            <strong>Dokument hier ablegen oder klicken</strong><br>
            <span style="font-size:12px; color:var(--ink-secondary);">PDF, DOCX, ODT, MD, TXT, HTML, RTF, EML — 100 % Pure Rust Parser (0 % Python, 0 % Cloud) + optionales Paperless-ngx</span>
          </div>
          <div class="btn-group">
            <input type="text" id="inVaultQuery" style="flex:1;" placeholder="BM25 + Trigram Suche im Evidence Vault (z.B. Rust Kubernetes ISO 27001)…">
            <button class="btn" onclick="searchVault()">Suchen</button>
          </div>
          <pre class="output-pre" id="outVaultSearch" style="display:none;"></pre>
          <table>
            <thead><tr><th>Datei</th><th>Typ</th><th>SHA-256</th><th>Zeichen</th><th>Erkannte Skills</th><th>Paperless</th></tr></thead>
            <tbody id="tblVault"></tbody>
          </table>
        </div>
      </section>

      <!-- 5. INTERVIEW & HR COACH -->
      <section class="view" id="view-interview">
        <div class="studio-grid">
          <div class="pane">
            <div class="pane-head"><h2 class="pane-title">Interview Invite Analyzer &amp; Panelist Classifier</h2></div>
            <textarea id="txtInvite" rows="8" placeholder="Interview-Einladung hier einfügen (z.B. Panel mit CTO & Staff Engineer, No AI allowed, Camera on, 45 min)…">Invitation: Technical Panel Interview (45 min)
Attendees: Dr. M. Keller (CTO), L. Weber (Staff Systems Engineer), S. Rossi (Talent Partner)
Notes: Please keep camera on. No AI tools during the live architecture exercise.</textarea>
            <button class="btn btn-primary" onclick="runInviteAnalyze()">Einladung &amp; Panel analysieren</button>
            <pre class="output-pre" id="outInvite">—</pre>
          </div>
          <div class="pane">
            <div class="pane-head"><h2 class="pane-title">NALA HR-Coach &amp; Verhandlungs-Sparring</h2></div>
            <pre class="output-pre" id="outCoach" style="min-height:190px;">Bereit für Mock-Interviews, Lohnverhandlungs-Rollenspiele oder kritische CV-Fragen (nutzt lokales Ollama/SwitchYard oder den deterministischen Offline-Rust-Coach).</pre>
            <div class="btn-group">
              <input type="text" id="inCoach" style="flex:1;" placeholder="z.B. Simuliere ein kritisches Lohnverhandlungs-Gespräch…">
              <button class="btn btn-primary" onclick="sendCoach()">Senden</button>
            </div>
          </div>
        </div>
      </section>

      <!-- 5B. OFFER CONTRACT AUDITOR, ALL-IN COMP & SWISS CHF / RAV (v3.0.0) -->
      <section class="view" id="view-offer">
        <div class="studio-grid" style="margin-bottom:16px;">
          <div class="pane">
            <div class="pane-head">
              <h2 class="pane-title">⚖️ Offer Prep Contract Auditor (Keep the Receipts · OR Check)</h2>
              <span class="tag tag-ok" id="contractRiskTag">Bereit</span>
            </div>
            <div style="display:grid; grid-template-columns:1fr 1fr; gap:8px;">
              <input type="text" id="inContractAppId" placeholder="App-ID für Archiv-Diff (z.B. APP-001)">
              <input type="number" id="inCurrentComp" placeholder="Aktuelles All-In CHF (z.B. 135000)">
              <input type="number" id="inOfferBase" placeholder="Offerte Basis CHF (z.B. 148000)">
              <input type="number" id="inOfferBonus" placeholder="Bonus + Equity/J CHF (z.B. 12000)">
            </div>
            <textarea id="inContractText" rows="7" placeholder="Arbeitsvertrag / Offertentext hier einfügen (prüft OR Art. 335b Probezeit, Konkurrenzverbot, Überstunden, IP & Abweichungen zum archivierten Inserat)…"></textarea>
            <div class="btn-group">
              <button class="btn btn-primary" onclick="runContractAudit()">Vertrag &amp; All-In prüfen</button>
            </div>
            <pre class="output-pre" id="outContract">Füge einen Vertragstext ein — 100 % lokal, keine Rechtsberatung (MIT AS IS).</pre>
          </div>

          <div class="pane">
            <div class="pane-head">
              <h2 class="pane-title">🇨🇭 Swiss Market CHF Salary &amp; RAV-Nachweis (CV-RSI-04)</h2>
              <span class="tag tag-ok">Offline BFS</span>
            </div>
            <div style="display:grid; grid-template-columns:1fr 1fr; gap:8px;">
              <select id="selChCanton">
                <option value="BE">BE — Bern</option>
                <option value="ZH">ZH — Zürich</option>
                <option value="ZG">ZG — Zug</option>
                <option value="BS">BS — Basel</option>
                <option value="GE">GE — Genève</option>
                <option value="VD">VD — Vaud / Lausanne</option>
                <option value="LU">LU — Luzern</option>
                <option value="SG">SG — St. Gallen</option>
                <option value="GR">GR — Graubünden</option>
                <option value="TI">TI — Ticino / Lugano</option>
              </select>
              <select id="selChTier">
                <option value="Senior">Senior</option>
                <option value="Staff / Principal / Lead">Staff / Principal / Lead</option>
                <option value="Mid">Mid / Semi-Senior</option>
                <option value="Executive / Director">Executive / Director</option>
                <option value="Junior / Entry">Junior / Entry</option>
              </select>
              <input type="text" id="inChArch" value="Systems / Rust / AI" placeholder="Branche / Archetyp">
              <input type="number" id="inChYears" value="8" min="0" max="40" placeholder="Jahre Erfahrung">
            </div>
            <div class="btn-group">
              <button class="btn btn-primary" onclick="runSwissSalary()">CHF Lohnband berechnen</button>
              <button class="btn btn-emerald" onclick="downloadRavCsv()">RAV-Nachweis CSV (5 Spr.)</button>
            </div>
            <pre class="output-pre" id="outSwissSalary">Klicke auf «CHF Lohnband berechnen» für sofortige Offline-Richtwerte (p25 / Median / p75).</pre>
          </div>
        </div>
      </section>

      <!-- 5C. ZERO-NETWORK EMPLOYER REGISTRY, POSTING GUARD & DATA DOCTOR (v3.0.0) -->
      <section class="view" id="view-registry">
        <div class="studio-grid" style="margin-bottom:16px;">
          <div class="pane">
            <div class="pane-head">
              <h2 class="pane-title">🗺️ Employer Board Registry (0 % Network · Shared Map Receipt)</h2>
              <span class="tag tag-ok">Offline CH / Global</span>
            </div>
            <div class="btn-group">
              <input type="text" id="inEmpQuery" placeholder="Firma, Sektor oder ATS (z.B. Rust, Proton, Zurich…)" style="flex:1;">
              <input type="text" id="inEmpCanton" placeholder="Kanton (BE/ZH/GE)" style="width:120px;">
              <button class="btn btn-primary" onclick="loadEmployers()">Filtern</button>
              <button class="btn" onclick="previewMapReceipt()">Shared Map Receipt (Dry-Run)</button>
            </div>
            <div style="max-height:240px; overflow-y:auto;">
              <table>
                <thead><tr><th>Arbeitgeber</th><th>Kanton</th><th>Sektor</th><th>ATS</th></tr></thead>
                <tbody id="tblEmployers"></tbody>
              </table>
            </div>
            <pre class="output-pre" id="outMapReceipt">Shared Map ist standardmässig AUS (0 Bytes gesendet · CV verlässt nie dein Gerät).</pre>
          </div>

          <div class="pane">
            <div class="pane-head">
              <h2 class="pane-title">🩺 Posting Integrity Guard &amp; Data Doctor (--check-data)</h2>
              <button class="btn btn-primary" onclick="runDataDoctor()">Data Doctor prüfen</button>
            </div>
            <div class="btn-group">
              <input type="url" id="inGuardUrl" placeholder="Inserat-URL (prüft Aggregator-Duplikat & Liveness)" style="flex:1;">
              <button class="btn btn-emerald" onclick="runPostingGuard()">Aktuelles JD prüfen</button>
            </div>
            <pre class="output-pre" id="outDoctor">Klicke auf «Data Doctor prüfen» (100 % Read-Only Audit über Vault, Tracker, archivierte Inserate & do_not_apply.txt).</pre>
          </div>
        </div>
      </section>

      <!-- 6. PHOTO-TUNER (NALA-iMaGe / ComfyUI Local-First + Tri-OS Wizard) -->
      <section class="view" id="view-photo">
        <div class="pane" style="margin-bottom:16px;">
          <div class="pane-head">
            <h2 class="pane-title">NALA-iMaGe / Photo-tUnEr (ComfyUI Local-First · 0 % Cloud)</h2>
            <span class="tag tag-warn" id="photoStatusTag">Scanning…</span>
          </div>
          <p id="photoSummary" style="margin:0; color:var(--ink-secondary);">Prüfe zuerst lokales ComfyUI (127.0.0.1:8188 / :7860) oder verbundene NALA-OS / NALA Core MCP-Brücke…</p>
          <div class="btn-group">
            <select id="selPhotoPreset">
              <option value="Tech Founder">Tech Founder (Soft Rim Light, Slate Backdrop)</option>
              <option value="Corporate Navy">Corporate Navy (Swiss Banking / Executive)</option>
              <option value="Studio Gray">Studio Gray (Neutral Editorial Portrait)</option>
            </select>
            <button class="btn btn-primary" onclick="checkComfyPhoto()">Verbindung &amp; Workflow prüfen</button>
          </div>
          <div style="display:grid; grid-template-columns:1fr 1fr; gap:10px; margin-top:6px;">
            <div>
              <label style="display:block; font-size:11.5px; color:var(--ink-muted); margin-bottom:4px;">Opt-In ComfyUI Endpoint (z.B. http://127.0.0.1:8188 oder NALA-OS)</label>
              <input type="url" id="inComfyUrl" style="width:100%;" placeholder="Leer = Auto-Scan 127.0.0.1:8188 / :7860">
            </div>
            <div>
              <label style="display:block; font-size:11.5px; color:var(--ink-muted); margin-bottom:4px;">Opt-In NALA Core MCP Bridge URL</label>
              <input type="url" id="inBrainMcpUrl" style="width:100%;" placeholder="Leer = Standalone (kein NALA-OS erforderlich)">
            </div>
          </div>
          <div class="btn-group">
            <button class="btn btn-emerald" onclick="saveBridgeEndpoints()">Verbindung speichern</button>
          </div>
          <pre class="output-pre" id="outPhoto">Lade Photo-tUnEr / ComfyUI Status…</pre>
        </div>

        <div class="pane" id="photoWizardPane">
          <div class="pane-head">
            <h2 class="pane-title" id="photoWizardTitle">Tri-OS ComfyUI Setup-Wizard (Optional für lokale Standalone-Installation)</h2>
            <span class="tag tag-ok" id="photoWizardOs">Auto-OS</span>
          </div>
          <p id="photoHwAdvice" style="margin:0; font-size:12.5px; color:var(--ink-secondary);"></p>
          <pre class="output-pre" id="photoWizardSteps"></pre>
        </div>
      </section>

      <!-- 7. SETTINGS, DEVELOPER/LAB BETA GATE & HAL -->
      <section class="view" id="view-hal">
        <div class="pane" style="margin-bottom:16px; border-color: rgba(245, 158, 11, 0.35);">
          <div class="pane-head">
            <h2 class="pane-title">🧪 Developer / Lab (BETA) Modus — Dreams &amp; RSI Steuerung</h2>
            <span class="tag tag-warn" id="devStatusBadge">STANDARD: OFF</span>
          </div>
          <p style="margin:0; font-size:12.5px; color:var(--ink-secondary);">
            <strong>Wichtig (Lab / Beta):</strong> Die experimentellen <code>Dream / REA / RSI</code> Funktionen und Multi-IDE-Prompts sind bei der Standardinstallation bewusst <strong>deaktiviert (OFF)</strong>. Aktiviere diesen Modus nur als Entwickler/Power-User — experimentelle Labor-Funktionen erfolgen strikt <strong>auf eigene Verantwortung ohne Gewährleistung</strong>.
          </p>
          <label style="display:flex; align-items:center; gap:10px; cursor:pointer; font-size:13px; font-weight:600;">
            <input type="checkbox" id="chkDevMode">
            <span>Developer / Lab (BETA) aktivieren — Ich verstehe, dass Dreams experimentell sind (Nutzung auf eigenes Risiko)</span>
          </label>
        </div>

        <div class="pane">
          <div class="pane-head">
            <h2 class="pane-title">NALA-HAL Hardware, LLM-Fit &amp; Betriebsmodus</h2>
            <button class="btn btn-primary" onclick="loadHal()">Neu scannen</button>
          </div>
          <div class="btn-group">
            <button class="btn" onclick="setOpMode('Easy (Zero-Dep Rust Sandbox)')">Easy (Sandbox)</button>
            <button class="btn" onclick="setOpMode('Pro (Shared Local Ollama)')">Pro (Shared)</button>
            <button class="btn" onclick="setOpMode('Ultra (Opt-In NALA Cluster)')">Ultra (Network)</button>
          </div>
          <pre class="output-pre" id="outHal">Lade Hardware-Telemetrie…</pre>
        </div>
      </section>

      <!-- 8. DREAM / REA / RSI 2-CLICK & MULTI-IDE PROMPT STUDIO -->
      <section class="view" id="view-dream">
        <div class="pane" style="margin-bottom:16px;">
          <div class="pane-head">
            <h2 class="pane-title">NALA Dream / REA / RSI — Lösungs- &amp; Delta-Übersichts-Matrix</h2>
            <div class="btn-group">
              <label style="font-size:12px; color:var(--ink-secondary);">Ziel-IDE:</label>
              <select id="selIde">
                <option value="antigravity">Antigravity</option>
                <option value="codex">Codex</option>
                <option value="zcode">ZCode</option>
                <option value="opencode">OpenCode</option>
              </select>
            </div>
          </div>
          <table>
            <thead>
              <tr>
                <th>ID</th>
                <th>Konzept / Software-Perle</th>
                <th>Δ Performance</th>
                <th>Δ Features</th>
                <th>Δ Sicherheit</th>
                <th>Aktion (2-Klick-Gate)</th>
              </tr>
            </thead>
            <tbody id="tblDream"></tbody>
          </table>
        </div>

        <div class="pane">
          <div class="pane-head">
            <h2 class="pane-title">Multi-IDE Prompt Compiler (inkl. verbindlichem TheStandart-Schlusssatz)</h2>
            <button class="btn btn-emerald" onclick="copyCompiledPrompt()">Prompt kopieren</button>
          </div>
          <pre class="output-pre" id="outPrompt">Wähle oben ein Upgrade aus und klicke auf "Prompt generieren" oder durchlaufe das 2-Klick-Gate.</pre>
        </div>
      </section>
    </main>
  </div>
</div>

<!-- Accessible Native Legal Disclaimer & MIT/Trademark Notice Dialog -->
<dialog id="legalDialog" style="max-width:640px;">
  <div style="display:flex; align-items:center; gap:12px; margin-bottom:12px;">
    <img src="/icon.png" alt="NALA-CV-tUnEr" style="width:42px; height:42px; border-radius:9px;">
    <div>
      <h3 style="margin:0; font-size:16px;">⚖️ Haftungsausschluss, Lab/Beta-Hinweis &amp; Lizenzen</h3>
      <div style="font-size:12px; color:var(--ink-muted);">NALA-CV-tUnEr v__NALA_VERSION__ · MIT License ("AS IS")</div>
    </div>
  </div>
  <div style="font-size:12.5px; color:var(--ink-secondary); line-height:1.55; max-height:52vh; overflow-y:auto; padding-right:6px;">
    <p><strong>1. Haftungsausschluss &amp; keine Erfolgsgarantie (DE / EN / FR / IT / RM):</strong> Diese lokale Software ist ein Assistenz-Tool unter der <strong>MIT-Lizenz („AS IS“ — ohne jegliche Gewährleistung)</strong>. Es gibt <strong>keinerlei Garantie</strong> auf Vorstellungsgespräche, Jobangebote, ATS-Ergebnisse oder Lohnverhandlungen. Die Autoren haften nicht für direkte oder indirekte Schäden, abgelehnte Bewerbungen, Datenverlust oder Plattform-Sperrungen. <strong>Die Nutzung erfolgt vollständig auf eigene Verantwortung und Gefahr.</strong></p>
    <p><strong>2. Prüfpflicht (Human-in-the-Loop):</strong> KI-Modelle und Heuristiken können Fehler machen. Du bist zu 100 % selbst verantwortlich, jeden Lebenslauf und jedes Anschreiben vor dem manuellen Versand zu prüfen.</p>
    <p><strong>3. Lab / Beta &amp; Developer-Modus:</strong> Experimentelle Funktionen wie <code>Dream / REA / RSI</code> sind standardmässig <strong>deaktiviert (Developer = OFF)</strong> und werden nur bei expliziter Aktivierung als Beta/Lab-Feature auf eigenes Risiko freigeschaltet.</p>
    <p><strong>4. Lizenzen &amp; Markenabgrenzung (<code>THIRD_PARTY_LICENSES.md</code>):</strong> <code>NALA-CV-tUnEr</code> ist eine eigenständige Pure-Safe-Rust- &amp; Native-OS-Applikation (0 externe Rust-Crates, 0 % Python) von Master-MD / NoFoCuS Digital Works (MIT). Clean-Room-Konzeptinspirationen aus <code>career-ops</code> (Copyright Santiago Fernández de Valderrama / <code>career-ops-hq</code>, MIT-Lizenz) werden sauber gemäss MIT-Lizenz &amp; Upstream-<code>TRADEMARK.md</code> attribuiert; es besteht keine offizielle Partnerschaft oder Marken-Empfehlung durch <code>career-ops-hq</code>.</p>
  </div>
  <div style="display:flex; justify-content:flex-end; gap:10px; margin-top:16px;">
    <button class="btn btn-primary" onclick="acceptLegalDisclaimer()">Verstanden &amp; Akzeptieren (Auf eigene Verantwortung nutzen)</button>
  </div>
</dialog>

<!-- Accessible Native 2-Click Confirmation Dialog -->
<dialog id="twoClickDialog">
  <h3 style="margin:0 0 8px 0; font-size:16px;">Wollen Sie wirklich ausführen?</h3>
  <p id="dialogBody" style="margin:0 0 18px 0; color:var(--ink-secondary); font-size:13px;"></p>
  <div style="display:flex; justify-content:flex-end; gap:10px;">
    <button class="btn" onclick="cancelTwoClick()">Abbrechen</button>
    <button class="btn btn-danger" onclick="confirmTwoClickExecute()">AUSFÜHREN</button>
  </div>
</dialog>

<script>
let CSRF_TOKEN = "__NALA_CSRF_TOKEN__";
let CURRENT_LANG = "de";
let ARMED_STATE = null;
let LAST_ANALYSIS = null;

const I18N = {
  de: {
    nav_studio:"CV Studio", nav_evidence:"Evidence & Risk", nav_pipeline:"Pipeline & Portale",
    nav_vault:"Paperless Vault", nav_interview:"Interview & Coach", nav_offer:"Offerte, Vertrag & CHF",
    nav_registry:"Registry & Doctor", nav_photo:"Photo Tuner",
    nav_hal:"Settings & HAL", nav_dream:"Dream / REA / RSI", lbl_lang:"Sprache (5 CH/EN)",
    lbl_adhd:"ADHS Fokus-Modus", btn_full:"Voll", btn_split:"Split", btn_report:"Bericht",
    lbl_safe:"Interview Pack Safe Mode", btn_baseline:"Baseline CV", btn_drift:"Verb-Drift & Cliché",
    btn_analyze:"Analysieren & Optimieren", pane_cv:"Lebenslauf (Markdown Source-of-Truth)",
    pane_jd:"Stellenausschreibung (JD / Anforderungen)", pane_report:"HR-Debate Swarm, Anschreiben & Verb-Drift Audit"
  },
  en: {
    nav_studio:"CV Studio", nav_evidence:"Evidence & Risk", nav_pipeline:"Pipeline & Portals",
    nav_vault:"Paperless Vault", nav_interview:"Interview & Coach", nav_offer:"Offer, Contract & CHF",
    nav_registry:"Registry & Doctor", nav_photo:"Photo Tuner",
    nav_hal:"Settings & HAL", nav_dream:"Dream / REA / RSI", lbl_lang:"Language (5 CH/EN)",
    lbl_adhd:"ADHD Focus Mode", btn_full:"Full", btn_split:"Split", btn_report:"Report",
    lbl_safe:"Interview Pack Safe Mode", btn_baseline:"Baseline CV", btn_drift:"Verb-Drift & Cliché",
    btn_analyze:"Analyze & Optimize", pane_cv:"Curriculum Vitae (Markdown Source-of-Truth)",
    pane_jd:"Target Job Description (JD)", pane_report:"HR-Debate Swarm, Cover Letter & Verb-Drift Audit"
  },
  fr: {
    nav_studio:"Studio CV", nav_evidence:"Preuves & Risques", nav_pipeline:"Pipeline & Portails",
    nav_vault:"Coffre Paperless", nav_interview:"Entretien & Coach", nav_offer:"Offre, Contrat & CHF",
    nav_registry:"Registre & Doctor", nav_photo:"Studio Photo",
    nav_hal:"Réglages & HAL", nav_dream:"Dream / REA / RSI", lbl_lang:"Langue (5 CH/EN)",
    lbl_adhd:"Mode Focus TDAH", btn_full:"Plein", btn_split:"Divisé", btn_report:"Rapport",
    lbl_safe:"Pack Entretien Sécurisé", btn_baseline:"CV de Base", btn_drift:"Anti-Dérive & Clichés",
    btn_analyze:"Analyser & Optimiser", pane_cv:"Curriculum Vitae (Markdown)",
    pane_jd:"Offre d'emploi cible", pane_report:"Débat RH, Lettre & Audit Anti-Dérive"
  },
  it: {
    nav_studio:"Studio CV", nav_evidence:"Prove & Rischi", nav_pipeline:"Pipeline & Portali",
    nav_vault:"Archivio Paperless", nav_interview:"Colloquio & Coach", nav_offer:"Offerta, Contratto & CHF",
    nav_registry:"Registro & Doctor", nav_photo:"Studio Foto",
    nav_hal:"Impostazioni & HAL", nav_dream:"Dream / REA / RSI", lbl_lang:"Lingua (5 CH/EN)",
    lbl_adhd:"Modalità Focus ADHD", btn_full:"Intero", btn_split:"Diviso", btn_report:"Rapporto",
    lbl_safe:"Pack Colloquio Sicuro", btn_baseline:"CV Base", btn_drift:"Deriva Verbi & Cliché",
    btn_analyze:"Analizza & Ottimizza", pane_cv:"Curriculum Vitae (Markdown)",
    pane_jd:"Annuncio di lavoro", pane_report:"Comitato HR, Lettera & Audit"
  },
  rm: {
    nav_studio:"Studio CV", nav_evidence:"Cumprovas & Ristgs", nav_pipeline:"Pipeline & Portals",
    nav_vault:"Archiv Paperless", nav_interview:"Discurs & Coach", nav_offer:"Offerta, Contract & CHF",
    nav_registry:"Register & Doctor", nav_photo:"Studio Foto",
    nav_hal:"Configuraziun & HAL", nav_dream:"Dream / REA / RSI", lbl_lang:"Lingua (5 CH/EN)",
    lbl_adhd:"Modus Focus ADHS", btn_full:"Cumplet", btn_split:"Spartì", btn_report:"Rapport",
    lbl_safe:"Pachet Discurs Segir", btn_baseline:"CV da Basa", btn_drift:"Verbs & Cliché",
    btn_analyze:"Analisar & Optimar", pane_cv:"Curriculum Vitae (Markdown)",
    pane_jd:"Plazza libra (JD)", pane_report:"Debatta HR, Brev & Audit"
  }
};

async function apiFetch(url, opts = {}) {
  const headers = Object.assign({ "Content-Type": "application/json", "X-NALA-CSRF": CSRF_TOKEN }, opts.headers || {});
  const res = await fetch(url, Object.assign({}, opts, { headers }));
  const nextTok = res.headers.get("X-NALA-CSRF-Next");
  if (nextTok) CSRF_TOKEN = nextTok;
  return res.json();
}

function switchView(name) {
  document.querySelectorAll(".view").forEach(v => v.classList.toggle("active", v.id === "view-" + name));
  document.querySelectorAll(".nav-btn").forEach(b => b.setAttribute("aria-current", b.dataset.view === name ? "page" : "false"));
}
document.querySelectorAll(".nav-btn").forEach(b => b.addEventListener("click", () => switchView(b.dataset.view)));

function applyLang(lang) {
  CURRENT_LANG = lang;
  document.documentElement.lang = lang;
  const dict = I18N[lang] || I18N.de;
  document.querySelectorAll("[data-i18n]").forEach(el => {
    const k = el.dataset.i18n;
    if (dict[k]) el.textContent = dict[k];
  });
  document.querySelectorAll("#langBar .seg-btn").forEach(b => b.classList.toggle("active", b.dataset.lang === lang));
}
document.querySelectorAll("#langBar .seg-btn").forEach(b => b.addEventListener("click", () => applyLang(b.dataset.lang)));

function applyTheme(t) {
  document.documentElement.setAttribute("data-theme", t);
  document.querySelectorAll("#themeBar .seg-btn").forEach(b => b.classList.toggle("active", b.dataset.setTheme === t));
}
document.querySelectorAll("#themeBar .seg-btn").forEach(b => b.addEventListener("click", () => applyTheme(b.dataset.setTheme)));

document.getElementById("chkAdhd").addEventListener("change", e => {
  document.body.classList.toggle("adhd-focus", e.target.checked);
});

function setStudioMode(mode) {
  const g = document.getElementById("studioGrid");
  g.classList.remove("mode-full", "mode-report");
  const rp = document.getElementById("reportPane");
  if (mode === "full") { g.classList.add("mode-full"); rp.style.gridColumn = "span 1"; }
  else if (mode === "report") { g.classList.add("mode-report"); rp.style.gridColumn = "span 1"; }
  else { rp.style.gridColumn = "span 2"; }
}

function setOpMode(label) {
  document.getElementById("modePill").textContent = "Mode: " + label;
}

function updateWordCount() {
  const w = document.getElementById("txtCv").value.trim().split(/\s+/).filter(Boolean).length;
  document.getElementById("cvWordCount").textContent = w + " words";
}
document.getElementById("txtCv").addEventListener("input", updateWordCount);

async function runFullAnalysis() {
  const cv = document.getElementById("txtCv").value;
  const jd = document.getElementById("txtJd").value;
  const data = await apiFetch("/api/jobs/analyze", {
    method: "POST",
    body: JSON.stringify({ cv, job_description: jd, lang: CURRENT_LANG })
  });
  LAST_ANALYSIS = data;
  document.getElementById("scoreNum").textContent = data.weighted_score_5.toFixed(2) + "/5";
  document.getElementById("scoreGrade").textContent = data.grade + " (" + data.match_pct + "%)";
  document.getElementById("badgeGrade").textContent = data.grade;
  document.getElementById("scoreVerdict").textContent = data.apply_verdict;
  document.getElementById("scoreArchetype").textContent = "Archetype: " + data.archetype;
  document.getElementById("jdSheriffBadge").textContent = data.sheriff_jd_clean ? "sHeriFF PASS" : "sHeriFF ALERT!";
  document.getElementById("badgeRisks").textContent = String((data.hr_risks || []).length);

  document.getElementById("dimBars").innerHTML = (data.dimensions || []).map(d =>
    `<div class="dim-item"><div class="dim-head"><span>${esc(d.label)}</span><strong>${d.score.toFixed(1)}</strong></div><div class="bar-track"><div class="bar-fill" style="width:${Math.round(d.score*20)}%"></div></div></div>`
  ).join("");

  document.getElementById("tblEvidence").innerHTML = (data.evidence_matrix || []).map(r => {
    const cls = r.status === "VERIFIED" ? "tag-ok" : r.status === "CV_ONLY" ? "tag-warn" : "tag-bad";
    return `<tr><td><strong>${esc(r.claim)}</strong></td><td><span class="tag ${cls}">${esc(r.status)}</span></td><td>${esc(r.proof_source)}</td><td>${esc(r.excerpt)}</td></tr>`;
  }).join("") || '<tr><td colspan="4">Keine Claims erkannt.</td></tr>';

  const riskLines = (data.hr_risks || []).map(f => `[${f.severity}] ${f.title}\n  -> ${f.mitigation}`).join("\n\n") || "0 HR-Risiken erkannt.";
  const clicheLines = (data.cliche_findings || []).map(c => `[CLICHÉ] "${c.phrase}" -> ${c.hint}`).join("\n") || "0 Stock-Clichés erkannt (Anti-AI-Slop PASS).";
  document.getElementById("outRisks").textContent = riskLines + "\n\n=== Stock Resume Cliché Blocker (#6178) ===\n" + clicheLines;

  document.getElementById("outStudioReport").textContent =
    "=== 3-ROLLEN HR-DEBATE SWARM ===\n" +
    "• " + data.hr_debate.ats_bot + "\n" +
    "• " + data.hr_debate.recruiter + "\n" +
    "• " + data.hr_debate.hiring_manager + "\n\n" +
    "=== STAR+R STORY BANK ===\n" + (data.star_stories || []).join("\n") + "\n\n" +
    "=== PHONE CHEAT SHEET ===\n" + (data.phone_cheat_sheet || []).join("\n") + "\n\n" +
    "=== SALARY NEGOTIATION ===\n" + data.negotiation_script + "\n\n" +
    "=== COVER LETTER DRAFT (" + CURRENT_LANG.toUpperCase() + ") ===\n" + data.cover_letter_draft;
}

async function runBaselineCv() {
  const cv = document.getElementById("txtCv").value;
  const data = await apiFetch("/api/cv/baseline", { method: "POST", body: JSON.stringify({ cv }) });
  if (data.baseline_cv) { document.getElementById("txtCv").value = data.baseline_cv; updateWordCount(); }
}

async function runVerbDriftCheck() {
  const cv = document.getElementById("txtCv").value;
  const data = await apiFetch("/api/cv/verb-drift", {
    method: "POST",
    body: JSON.stringify({ source_cv: cv, tailored_cv: cv })
  });
  document.getElementById("outStudioReport").textContent =
    `Verb-Drift Audit (#6630): ${data.drift_count} findings | Stock Clichés (#6178): ${data.cliche_count} findings\n` +
    JSON.stringify(data, null, 2);
}

async function exportAtsCv(fmt) {
  const cv = document.getElementById("txtCv").value;
  const template = document.getElementById("selTemplate").value;
  const safe_interview_mode = document.getElementById("chkSafePack").checked;
  const data = await apiFetch("/api/export/cv", {
    method: "POST",
    body: JSON.stringify({ cv, template, safe_interview_mode, format: fmt, candidate: "Candidate", role: "TargetRole", company: "Company" })
  });
  if (!data.ok) return;
  const mime = fmt === "latex" ? "application/x-tex" : "text/html";
  const blob = new Blob([data.content], { type: mime + ";charset=utf-8" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = data.filename;
  a.click();
  document.getElementById("outStudioReport").textContent =
    `Exported ${data.filename} (${fmt.toUpperCase()}) | RenderLint warnings: ${(data.render_lint_warnings || []).length}`;
}

async function loadTracker() {
  const data = await apiFetch("/api/tracker/list");
  document.getElementById("badgeApps").textContent = String(data.count || 0);
  const urg = Boolean(data.urgent_under_48h);
  document.getElementById("urgencyBanner").classList.toggle("visible", urg);
  document.getElementById("badgeApps").classList.toggle("urgent", urg);
  document.getElementById("tblTracker").innerHTML = (data.applications || []).map(a => {
    const urgCls = a.deadline_hours <= 48 ? "tag-bad" : "tag-ok";
    return `<tr>
      <td><code>${esc(a.id)}</code></td><td><strong>${esc(a.company)}</strong></td><td>${esc(a.role)}</td>
      <td>${a.score.toFixed(2)} (${esc(a.grade)})</td><td><span class="tag tag-warn">${esc(a.status)}</span></td>
      <td><span class="tag ${urgCls}">${a.deadline_hours}h</span></td><td>${esc(a.notes)}</td>
      <td><button class="btn" style="padding:4px 8px; font-size:11px;" onclick="quickDebrief('${esc(a.id)}')">Debrief</button></td>
    </tr>`;
  }).join("");
}

async function addTrackerRow() {
  const company = document.getElementById("inCompany").value.trim() || "Neue Firma AG";
  const role = document.getElementById("inRole").value.trim() || "Target Position";
  const deadline_hours = Number(document.getElementById("inDeadline").value || 72);
  await apiFetch("/api/tracker/upsert", {
    method: "POST",
    body: JSON.stringify({ company, role, deadline_hours, score: LAST_ANALYSIS ? LAST_ANALYSIS.weighted_score_5 : 4.1, grade: LAST_ANALYSIS ? LAST_ANALYSIS.grade : "A", status: "Evaluating", notes: "Added via Rust Studio" })
  });
  document.getElementById("inCompany").value = "";
  document.getElementById("inRole").value = "";
  loadTracker();
}

async function quickDebrief(id) {
  const note = prompt("Debrief-Notiz nach Interview für " + id + ":");
  if (note === null) return;
  await apiFetch("/api/tracker/debrief", {
    method: "POST",
    body: JSON.stringify({ id, status: "Interview", note, followup_days: 3 })
  });
  loadTracker();
}

async function runPortalScan() {
  const company = document.getElementById("inPortalCo").value;
  const url = document.getElementById("inPortalUrl").value;
  document.getElementById("outPortal").textContent = "Scanning " + url + " (robots.txt + read-only ATS)…";
  const data = await apiFetch("/api/portal/scan", { method: "POST", body: JSON.stringify({ company, url }) });
  document.getElementById("outPortal").textContent = JSON.stringify(data, null, 2);
}

async function loadVault() {
  const data = await apiFetch("/api/documents/list");
  document.getElementById("badgeDocs").textContent = String(data.count || 0);
  document.getElementById("tblVault").innerHTML = (data.documents || []).map(d =>
    `<tr><td><strong>${esc(d.filename)}</strong></td><td><code>${esc(d.doc_type)}</code></td><td><code>${esc((d.sha256||"").slice(0,12))}</code></td><td>${d.chars}</td><td>${esc((d.skills||[]).join(", "))}</td><td>${esc(d.paperless_status)}</td></tr>`
  ).join("") || '<tr><td colspan="6" style="color:var(--ink-muted);">Noch keine Dokumente im lokalen Rust Evidence Vault.</td></tr>';
}

async function uploadSelectedFile(file) {
  const buf = await file.arrayBuffer();
  const bytes = new Uint8Array(buf);
  let bin = "";
  for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
  const content_base64 = btoa(bin);
  const doc_type = document.getElementById("selDocType").value;
  await apiFetch("/api/documents/upload", {
    method: "POST",
    body: JSON.stringify({ filename: file.name, doc_type, content_base64 })
  });
  loadVault();
}
document.getElementById("fileInput").addEventListener("change", e => {
  if (e.target.files && e.target.files[0]) uploadSelectedFile(e.target.files[0]);
});
const dz = document.getElementById("dropzone");
dz.addEventListener("dragover", e => { e.preventDefault(); dz.classList.add("over"); });
dz.addEventListener("dragleave", () => dz.classList.remove("over"));
dz.addEventListener("drop", e => {
  e.preventDefault(); dz.classList.remove("over");
  if (e.dataTransfer.files && e.dataTransfer.files[0]) uploadSelectedFile(e.dataTransfer.files[0]);
});

async function searchVault() {
  const query = document.getElementById("inVaultQuery").value;
  const data = await apiFetch("/api/documents/search", { method: "POST", body: JSON.stringify({ query }) });
  const pre = document.getElementById("outVaultSearch");
  pre.style.display = "block";
  pre.textContent = JSON.stringify(data, null, 2);
}

async function runInviteAnalyze() {
  const invite_text = document.getElementById("txtInvite").value;
  const data = await apiFetch("/api/invite/analyze", { method: "POST", body: JSON.stringify({ invite_text }) });
  document.getElementById("outInvite").textContent =
    "=== REQUIREMENTS ===\n• " + (data.requirements || []).join("\n• ") +
    "\n\n=== PANELISTS ===\n" + (data.panelists || []).map(p => "• " + p.line + " -> " + p.role).join("\n") +
    "\n\n=== DRAFT CLARIFICATION EMAIL ===\n" + data.clarification_email;
}

async function sendCoach() {
  const message = document.getElementById("inCoach").value.trim();
  if (!message) return;
  document.getElementById("outCoach").textContent = "Analysiere mit lokalem HR-Coach…";
  const data = await apiFetch("/api/hr-coach/chat", {
    method: "POST",
    body: JSON.stringify({ message, cv: document.getElementById("txtCv").value, jd: document.getElementById("txtJd").value, lang: CURRENT_LANG })
  });
  document.getElementById("outCoach").textContent = `[${data.backend}]\n\n${data.response}`;
  document.getElementById("inCoach").value = "";
}

async function loadHal() {
  const data = await apiFetch("/api/hal/scan");
  const hw = data.hardware;
  document.getElementById("halSummary").textContent = `${hw.os}/${hw.arch} · ${hw.total_ram_gb} GB · LLM-Fit: ${hw.recommended_model}`;
  document.getElementById("modePill").textContent = "Mode: " + hw.operating_mode_default;
  document.getElementById("outHal").textContent = JSON.stringify(data, null, 2);
}

async function checkComfyPhoto() {
  const data = await apiFetch("/api/photo/status");
  const tag = document.getElementById("photoStatusTag");
  tag.textContent = data.connected ? "CONNECTED (" + data.mode + ")" : "STANDALONE (OPTIONAL)";
  tag.className = "tag " + (data.connected ? "tag-ok" : "tag-warn");
  document.getElementById("photoSummary").textContent = data.summary || "";
  document.getElementById("photoHwAdvice").textContent = data.hardware_advice || "";
  if (data.wizard) {
    document.getElementById("photoWizardOs").textContent = data.wizard.os || "";
    document.getElementById("photoWizardTitle").textContent = data.wizard.title || "";
    document.getElementById("photoWizardSteps").textContent = data.wizard.steps || "";
  }
  const preset = document.getElementById("selPhotoPreset").value;
  document.getElementById("outPhoto").textContent =
    `Preset: ${preset}\nActive Endpoint: ${data.active_endpoint || "(none — standalone)"}\n` +
    JSON.stringify(data, null, 2);
}

async function saveBridgeEndpoints() {
  const comfyui_endpoint = document.getElementById("inComfyUrl").value.trim();
  const nala_brain_mcp_url = document.getElementById("inBrainMcpUrl").value.trim();
  const res = await apiFetch("/api/settings", {
    method: "POST",
    body: JSON.stringify({ comfyui_endpoint, nala_brain_mcp_url })
  });
  if (!res.ok) {
    document.getElementById("outPhoto").textContent = "Fehler (sHeriFF Guard): " + (res.error || "invalid URL");
    return;
  }
  checkComfyPhoto();
}

let SETTINGS_STATE = { developer_mode: false, legal_accepted: false };

function applySettingsUi(cfg) {
  SETTINGS_STATE = cfg;
  const devOn = Boolean(cfg.developer_mode);
  document.getElementById("chkDevMode").checked = devOn;
  document.getElementById("navDreamBtn").style.display = devOn ? "flex" : "none";
  document.getElementById("devStatusBadge").textContent = devOn ? "LAB / BETA: ON" : "STANDARD: OFF";
  document.getElementById("devStatusBadge").className = "tag " + (devOn ? "tag-bad" : "tag-ok");
  document.getElementById("lblDevFooter").textContent = devOn ? "BETA ON" : "OFF";
  if (cfg.comfyui_endpoint) document.getElementById("inComfyUrl").value = cfg.comfyui_endpoint;
  if (cfg.nala_brain_mcp_url) document.getElementById("inBrainMcpUrl").value = cfg.nala_brain_mcp_url;
  if (devOn) {
    loadDreamMatrix();
  } else {
    const activeView = document.querySelector(".view.active");
    if (activeView && activeView.id === "view-dream") switchView("studio");
  }
  if (!cfg.legal_accepted) openLegalModal();
}

async function loadSettings() {
  const cfg = await apiFetch("/api/settings");
  applySettingsUi(cfg);
}

document.getElementById("chkDevMode").addEventListener("change", async e => {
  const want = e.target.checked;
  if (want) {
    const ok = confirm("LAB / BETA WARNUNG:\nDream / REA / RSI ist ein experimenteller Entwickler-Modus. Nutzung erfolgt strikt auf eigene Verantwortung ohne Haftung.\n\nDeveloper-Modus jetzt aktivieren?");
    if (!ok) { e.target.checked = false; return; }
  }
  const cfg = await apiFetch("/api/settings", {
    method: "POST",
    body: JSON.stringify({ developer_mode: want })
  });
  applySettingsUi(cfg);
});

function openLegalModal() {
  const dlg = document.getElementById("legalDialog");
  if (!dlg.open) dlg.showModal();
}

async function acceptLegalDisclaimer() {
  const cfg = await apiFetch("/api/settings", {
    method: "POST",
    body: JSON.stringify({ legal_accepted: true })
  });
  SETTINGS_STATE = cfg;
  document.getElementById("legalDialog").close();
}

async function loadDreamMatrix() {
  if (!SETTINGS_STATE.developer_mode) return;
  const data = await apiFetch("/api/dream/matrix");
  if (!data.ok) return;
  document.getElementById("tblDream").innerHTML = (data.proposals || []).map(p => `
    <tr>
      <td><code>${esc(p.id)}</code><br><span style="font-size:11px;color:var(--ink-muted);">${esc(p.wave)}</span></td>
      <td><strong>${esc(p.title)}</strong><br><span style="font-size:11.5px;color:var(--ink-secondary);">${esc(p.source_pearl)} · ${esc(p.council_score)}</span></td>
      <td>${esc(p.delta_perf)}</td>
      <td>${esc(p.delta_feat)}</td>
      <td>${esc(p.delta_sec)}</td>
      <td>
        <div class="btn-group">
          <button class="btn btn-primary" style="padding:5px 9px; font-size:11.5px;" onclick="click1Arm('${esc(p.id)}','${esc(p.title)}')">1. Klick: Installieren/Umsetzen</button>
          <button class="btn" style="padding:5px 9px; font-size:11.5px;" onclick="compileOnlyPrompt('${esc(p.id)}')">Prompt</button>
        </div>
      </td>
    </tr>`).join("");
}

async function click1Arm(proposal_id, title) {
  const ide = document.getElementById("selIde").value;
  const data = await apiFetch("/api/dream/arm", { method: "POST", body: JSON.stringify({ proposal_id, ide }) });
  if (!data.armed) return;
  ARMED_STATE = { proposal_id, arm_token: data.arm_token, ide };
  document.getElementById("dialogBody").textContent =
    `Upgrade ${proposal_id} (${title}) für Ziel-IDE "${ide.toUpperCase()}" jetzt mit NCSP v2.5 Snapshot einreihen und Multi-IDE-Umsetzungsprompt erzeugen?`;
  document.getElementById("twoClickDialog").showModal();
}

function cancelTwoClick() {
  ARMED_STATE = null;
  document.getElementById("twoClickDialog").close();
}

async function confirmTwoClickExecute() {
  if (!ARMED_STATE) return;
  const res = await apiFetch("/api/dream/execute", {
    method: "POST",
    body: JSON.stringify({
      proposal_id: ARMED_STATE.proposal_id,
      arm_token: ARMED_STATE.arm_token,
      ide: ARMED_STATE.ide,
      confirm: "AUSFUEHREN"
    })
  });
  document.getElementById("twoClickDialog").close();
  ARMED_STATE = null;
  document.getElementById("outPrompt").textContent = (res.message || "") + "\n\n" + (res.compiled_prompt || "");
}

async function compileOnlyPrompt(proposal_id) {
  const ide = document.getElementById("selIde").value;
  const res = await apiFetch("/api/dream/prompt", { method: "POST", body: JSON.stringify({ proposal_id, ide }) });
  document.getElementById("outPrompt").textContent = res.prompt || "";
}

function copyCompiledPrompt() {
  navigator.clipboard.writeText(document.getElementById("outPrompt").textContent || "");
}

async function runContractAudit() {
  const payload = {
    contract_text: document.getElementById("inContractText").value,
    app_id: document.getElementById("inContractAppId").value.trim(),
    offer_base_chf: Number(document.getElementById("inOfferBase").value || 0),
    offer_bonus_chf: Number(document.getElementById("inOfferBonus").value || 0),
    current_all_in_chf: Number(document.getElementById("inCurrentComp").value || 0)
  };
  const d = await apiFetch("/api/contract/audit", { method: "POST", body: JSON.stringify(payload) });
  const tag = document.getElementById("contractRiskTag");
  tag.textContent = "RISK: " + (d.risk_level || "LOW");
  tag.className = "tag " + (d.risk_level === "HIGH" ? "tag-bad" : d.risk_level === "MEDIUM" ? "tag-warn" : "tag-ok");
  const lines = [
    `All-In Offer: CHF ${d.all_in_offer_chf || 0} vs Current CHF ${d.all_in_current_chf || 0} (Delta: ${d.all_in_delta_chf >= 0 ? "+" : ""}${d.all_in_delta_chf || 0} CHF / ${(d.all_in_delta_pct || 0).toFixed(1)}%)`,
    `Archived JD Matched: ${d.archived_jd_matched ? "YES (#7836)" : "NO (paste/archive JD first)"}`,
    "--- Findings ---",
    ...(d.findings || []).map(f => `[${f.severity} | ${f.scope}] ${f.title}\n  ${f.detail}\n  -> Frage: ${f.question_to_ask}`)
  ];
  document.getElementById("outContract").textContent = lines.join("\n\n");
}

async function runSwissSalary() {
  const payload = {
    canton: document.getElementById("selChCanton").value,
    tier: document.getElementById("selChTier").value,
    archetype: document.getElementById("inChArch").value,
    years_exp: Number(document.getElementById("inChYears").value || 8)
  };
  const s = await apiFetch("/api/swiss/salary", { method: "POST", body: JSON.stringify(payload) });
  document.getElementById("outSwissSalary").textContent =
    `Kanton ${s.canton} (Faktor ${s.canton_factor}) · ${s.tier} · ${s.years_exp} J.\n` +
    `p25:    CHF ${Number(s.p25_chf).toLocaleString("de-CH")}\n` +
    `Median: CHF ${Number(s.median_chf).toLocaleString("de-CH")}\n` +
    `p75:    CHF ${Number(s.p75_chf).toLocaleString("de-CH")}\n\n` + (s.note || "");
}

function downloadRavCsv() {
  window.open("/api/swiss/rav-csv?lang=" + encodeURIComponent(CURRENT_LANG), "_blank");
}

async function loadEmployers() {
  const q = encodeURIComponent(document.getElementById("inEmpQuery").value || "");
  const c = encodeURIComponent(document.getElementById("inEmpCanton").value || "");
  const d = await apiFetch(`/api/employers?q=${q}&canton=${c}`);
  document.getElementById("tblEmployers").innerHTML = (d.employers || []).map(e => `
    <tr>
      <td><strong>${esc(e.name)}</strong><br><a href="${esc(e.board_url)}" target="_blank" rel="noopener" style="font-size:11px;color:var(--accent);">${esc(e.board_url)}</a></td>
      <td><code>${esc(e.canton)}</code></td>
      <td>${esc(e.sector)}</td>
      <td><span class="tag tag-ok">${esc(e.ats)}</span></td>
    </tr>`).join("");
}

async function previewMapReceipt() {
  const d = await apiFetch("/api/map/receipt", {
    method: "POST",
    body: JSON.stringify({ titles: document.getElementById("inEmpQuery").value || "Rust Engineer, AI Architect", location: document.getElementById("inEmpCanton").value || "CH-BE / Remote" })
  });
  document.getElementById("outMapReceipt").textContent = JSON.stringify(d, null, 2);
}

async function runPostingGuard() {
  const d = await apiFetch("/api/posting/guard", {
    method: "POST",
    body: JSON.stringify({ jd: document.getElementById("inJd").value, url: document.getElementById("inGuardUrl").value })
  });
  document.getElementById("outDoctor").textContent = JSON.stringify(d, null, 2);
}

async function runDataDoctor() {
  const d = await apiFetch("/api/doctor");
  document.getElementById("outDoctor").textContent = JSON.stringify(d, null, 2);
}

function esc(s) {
  return String(s || "").replace(/[&<>"']/g, m => ({ "&":"&amp;", "<":"&lt;", ">":"&gt;", '"':"&quot;", "'":"&#39;" }[m]));
}

updateWordCount();
loadSettings();
loadHal();
loadVault();
loadTracker();
loadEmployers();
checkComfyPhoto();
</script>
</body>
</html>
"##;
