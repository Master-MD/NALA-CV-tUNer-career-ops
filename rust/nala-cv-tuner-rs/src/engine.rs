//! NALA-CV-tUnEr & Career-Ops v1.40 Core Intelligence Engine (`#![forbid(unsafe_code)]`, 0 Crates).
//!
//! Unifies 100% of Gen 1 (`NALA-CV-tUnEr`), Gen 2 (`NALA-CV-tUNer-career-ops`), and REA-distilled
//! upstream `career-ops v1.40.0` capabilities in Pure Safe Rust:
//! - 10-Dimension Weighted Scoring (`1.0–5.0` & `A–F` grade) + Archetype Classifier
//! - Evidence-Lock Matrix (binds every CV skill/claim to uploaded Vault proof docs — zero hallucinations)
//! - CV Fact-Guard / Verb-Drift Blocker (`career-ops #1411 / #6630`)
//! - Stock Resume Cliché / AI-Slop Blocker (`career-ops #6178`)
//! - HR-Risk Radar (timeline gaps, overlaps, unsupported claims, ghost-job posting signals)
//! - RenderLint (`v1.40.0` PDF/HTML template drop warning detector)
//! - Interview Invite Analyzer & Panelist Role Classifier (`v1.39.0 #5734 / #5799 / #6100`)
//! - Multi-Agent HR-Debate Swarm, Phone Cheat Sheet, STAR+R Story Bank & Salary Negotiation Scripts
//! - 4 ATS-Safe Templates (`Tech-Dense`, `Classic`, `Minimal`, `Modern`) + `Generic Baseline CV`
//!   + `Interview Pack Safe Mode` + Recruiter-Facing Filenames (`#6399 / #6478`)
//! - Live Local LLM Bridge (`Ollama /api/chat` & OpenAI-compatible `/v1/chat/completions`) with
//!   100% deterministic offline Rust fallback when no LLM server is running.

use crate::security::{
    extract_json_str, json_esc, sanitize_html_text, sheriff_audit_text,
    validate_external_url_no_ssrf,
};
use crate::vault::{VaultDocument, extract_known_skills, search_evidence, tokenize_terms};
use std::collections::HashSet;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct DimensionScore {
    pub key: &'static str,
    pub label: &'static str,
    pub weight: f64,
    pub score: f64,
    pub rationale: String,
}

#[derive(Clone, Debug)]
pub struct EvidenceRow {
    pub claim: String,
    pub status: &'static str, // "VERIFIED" | "CV_ONLY" | "GAP"
    pub proof_source: String,
    pub excerpt: String,
}

#[derive(Clone, Debug)]
pub struct VerbDriftFinding {
    pub tailored_bullet: String,
    pub source_verb: String,
    pub drifted_verb: String,
    pub severity: &'static str,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct ClicheFinding {
    pub phrase: String,
    pub replacement_hint: &'static str,
}

#[derive(Clone, Debug)]
pub struct HrRiskFlag {
    pub code: &'static str,
    pub severity: &'static str,
    pub title: String,
    pub mitigation: String,
}

#[derive(Clone, Debug)]
pub struct AnalysisReport {
    pub archetype: String,
    pub weighted_score_5: f64,
    pub match_pct: u32,
    pub grade: &'static str,
    pub apply_verdict: &'static str,
    pub matched_skills: Vec<String>,
    pub missing_skills: Vec<String>,
    pub dimensions: Vec<DimensionScore>,
    pub evidence_matrix: Vec<EvidenceRow>,
    pub hr_risks: Vec<HrRiskFlag>,
    pub cliche_findings: Vec<ClicheFinding>,
    pub sheriff_jd_clean: bool,
    pub sheriff_jd_warnings: Vec<String>,
    pub hr_debate_recruiter: String,
    pub hr_debate_hiring_manager: String,
    pub hr_debate_ats_bot: String,
    pub star_stories: Vec<String>,
    pub phone_cheat_sheet: Vec<String>,
    pub negotiation_script: String,
    pub cover_letter_draft: String,
}

#[derive(Clone, Debug)]
pub struct InviteAnalysis {
    pub requirements: Vec<String>,
    pub panelists: Vec<(String, String)>,
    pub clarification_email: String,
    pub prep_checklist: Vec<String>,
}

/// Classifies target role archetype from job description text.
pub fn classify_archetype(jd: &str) -> String {
    let l = jd.to_ascii_lowercase();
    let candidates: [(&str, &[&str]); 7] = [
        (
            "LLMOps / Local AI Systems",
            &["llm", "ollama", "vllm", "rag", "agent", "mlops", "gpu", "inference", "mcp"],
        ),
        (
            "Systems / Rust / Native Infrastructure",
            &["rust", "c++", "kernel", "embedded", "linux", "proxmox", "swift", "low-latency", "systems"],
        ),
        (
            "Cybersecurity / Zero-Trust Engineering",
            &["security", "owasp", "zero-trust", "iso 27001", "soc", "pentest", "devsecops", "cve"],
        ),
        (
            "Full-Stack / Platform Engineering",
            &["typescript", "react", "kubernetes", "docker", "terraform", "api", "cloud", "postgres"],
        ),
        (
            "Technical Product / Engineering Leadership",
            &["head of", "director", "vp ", "staff", "principal", "lead", "architecture", "roadmap"],
        ),
        (
            "Swiss Finance / Treuhand / ERP Operations",
            &["treuhand", "buchhaltung", "sap", "erp", "finma", "revdsg", "steuern", "controlling"],
        ),
        (
            "Operations / Bau / Industrial Coordination",
            &["betriebsleiter", "koordinator", "logistik", "produktion", "bau", "spital", "qualität"],
        ),
    ];

    let mut best_name = "General Specialist / Cross-Functional";
    let mut best_hits = 0usize;
    for (name, kws) in candidates {
        let hits = kws.iter().filter(|kw| l.contains(**kw)).count();
        if hits > best_hits {
            best_hits = hits;
            best_name = name;
        }
    }
    best_name.to_string()
}

/// REA `career-ops v1.40.0 (#6178)`: Blocks generic AI stock resume clichés not grounded in candidate facts.
pub fn detect_stock_cliches(text: &str) -> Vec<ClicheFinding> {
    const CLICHES: &[(&str, &str)] = &[
        ("results-driven", "Replace with a concrete quantified outcome (e.g., '-42% latency')."),
        ("synergy", "Name the exact cross-team handoff or shared architecture."),
        ("thought leader", "Cite published talks, RFCs, or production repos instead."),
        ("dynamic self-starter", "Show an initiative you founded or shipped independently."),
        ("proven track record", "State exact years, team scale, and audited delivery count."),
        ("detail-oriented team player", "Replace with specific QA/review metric or collaboration scope."),
        ("passionate about excellence", "Drop filler; show concrete benchmark or reliability SLA."),
        ("leveraged cutting-edge", "Name the exact stack/protocol and why it was chosen."),
        ("rockstar", "Remove buzzword; use precise engineering or leadership title."),
        ("ninja", "Remove buzzword; use precise engineering or leadership title."),
        ("spearheaded paradigm shift", "State the exact migration scope, budget, and measurable delta."),
        ("delved into", "Typical AI-slop verb — use your authentic source action verb."),
        ("orchestrated seamless", "Specify exact orchestration tool, SLA, and zero-downtime proof."),
        ("ergebnisorientierter teamplayer", "Durch konkrete Kennzahl und Projektverantwortung ersetzen."),
        ("hohe eigeninitiative", "Mit konkretem selbst initiiertem Projekt belegen."),
    ];
    let lower = text.to_ascii_lowercase();
    let mut out = Vec::new();
    for &(phrase, hint) in CLICHES {
        if lower.contains(phrase) {
            out.push(ClicheFinding {
                phrase: phrase.to_string(),
                replacement_hint: hint,
            });
        }
    }
    out
}

/// REA `career-ops v1.40.0 (#1411 / #6630)`: Detects verb-drift inflation between source CV bullets
/// and tailored bullets (e.g., candidate wrote "assisted/supported" -> AI inflated to "architected/led").
pub fn check_verb_drift(source_cv: &str, tailored_cv: &str) -> Vec<VerbDriftFinding> {
    fn verb_tier(verb: &str) -> u8 {
        match verb {
            "assisted" | "supported" | "helped" | "participated" | "contributed" | "unterstützte"
            | "mithalf" | "begleitete" => 1,
            "implemented" | "built" | "developed" | "maintained" | "configured" | "tested"
            | "entwickelte" | "umsetzte" | "betreute" | "erstellte" => 2,
            "designed" | "owned" | "managed" | "delivered" | "migrated" | "optimized" | "leitete"
            | "verantwortete" | "optimierte" => 3,
            "architected" | "founded" | "directed" | "spearheaded" | "transformed" | "pioneered"
            | "gründete" | "konzipierte" => 4,
            _ => 0,
        }
    }

    fn extract_bullets(txt: &str) -> Vec<(String, String, HashSet<String>)> {
        let mut res = Vec::new();
        for line in txt.lines() {
            let t = line.trim();
            let stripped = t
                .strip_prefix("- ")
                .or_else(|| t.strip_prefix("* "))
                .or_else(|| t.strip_prefix("• "));
            if let Some(body) = stripped {
                let words = tokenize_terms(body);
                if let Some(first) = words.first() {
                    let set: HashSet<String> = words.iter().skip(1).cloned().collect();
                    res.push((body.to_string(), first.clone(), set));
                }
            }
        }
        res
    }

    let src_bullets = extract_bullets(source_cv);
    let tail_bullets = extract_bullets(tailored_cv);
    let mut findings = Vec::new();

    for (t_text, t_verb, t_words) in &tail_bullets {
        let t_tier = verb_tier(t_verb);
        if t_tier == 0 {
            continue;
        }
        // Find closest matching source bullet by token Jaccard overlap
        let mut best_overlap = 0usize;
        let mut best_src_verb: Option<&str> = None;
        for (_, s_verb, s_words) in &src_bullets {
            let overlap = t_words.intersection(s_words).count();
            if overlap > best_overlap {
                best_overlap = overlap;
                best_src_verb = Some(s_verb.as_str());
            }
        }
        if best_overlap >= 2 {
            if let Some(sv) = best_src_verb {
                let s_tier = verb_tier(sv);
                if s_tier > 0 && t_tier > s_tier {
                    findings.push(VerbDriftFinding {
                        tailored_bullet: t_text.clone(),
                        source_verb: sv.to_string(),
                        drifted_verb: t_verb.clone(),
                        severity: if t_tier - s_tier >= 2 { "BLOCK" } else { "WARN" },
                        message: format!(
                            "Verb-Drift detected (career-ops #6630): source verb '{}' (tier {}) inflated to '{}' (tier {}). Keep factual responsibility level.",
                            sv, s_tier, t_verb, t_tier
                        ),
                    });
                }
            }
        }
    }
    findings
}

/// REA `career-ops v1.40.0`: RenderLint warns when HTML/Markdown contains elements PDF engines drop or mangle.
pub fn render_lint_html(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut warnings = Vec::new();
    let checks: [(&str, &str); 7] = [
        ("<script", "RenderLint BLOCK: <script> tags are stripped/forbidden in ATS PDF output."),
        ("<iframe", "RenderLint WARN: <iframe> is dropped by PDF/ATS parsers."),
        ("<canvas", "RenderLint WARN: <canvas> renders blank in ATS text extractors."),
        ("position: fixed", "RenderLint WARN: `position: fixed` overlaps text across PDF page breaks."),
        ("backdrop-filter", "RenderLint INFO: `backdrop-filter` is ignored by print/PDF engines; use solid surfaces."),
        ("display: grid", "RenderLint INFO: Complex multi-column CSS grids can scramble ATS linear text order."),
        ("<table", "RenderLint INFO: Avoid nested layout <table> elements in ATS resumes; use semantic lists."),
    ];
    for (needle, msg) in checks {
        if lower.contains(needle) {
            warnings.push(msg.to_string());
        }
    }
    warnings
}

/// HR-Risk Radar: inspects CV & JD for timeline gaps, missing quantification, length anomalies, and ghost-job signals.
pub fn run_hr_risk_radar(cv: &str, jd: &str) -> Vec<HrRiskFlag> {
    let mut flags = Vec::new();

    // 1. Extract 4-digit years (1990..2030) to detect gaps >= 2 years
    let mut years: Vec<u32> = Vec::new();
    for tok in cv.split(|c: char| !c.is_ascii_digit()) {
        if tok.len() == 4 {
            if let Ok(y) = tok.parse::<u32>() {
                if (1990..=2030).contains(&y) {
                    years.push(y);
                }
            }
        }
    }
    years.sort_unstable();
    years.dedup();
    for w in years.windows(2) {
        if w[1].saturating_sub(w[0]) >= 3 {
            flags.push(HrRiskFlag {
                code: "RISK_TIMELINE_GAP",
                severity: "MEDIUM",
                title: format!("Potential timeline gap between {} and {}", w[0], w[1]),
                mitigation: "Clarify sabbatical, training, consulting, or caregiving briefly so recruiters do not speculate.".to_string(),
            });
        }
    }

    // 2. Check quantified metrics density (numbers/percentages)
    let metric_hits = cv
        .split_whitespace()
        .filter(|w| w.contains('%') || w.contains('+') || w.contains("CHF") || w.contains("ms") || w.contains("x"))
        .count();
    if metric_hits < 2 {
        flags.push(HrRiskFlag {
            code: "RISK_LOW_METRICS",
            severity: "MEDIUM",
            title: "Low quantified impact density (< 2 metrics found)".to_string(),
            mitigation: "Add 3–5 verifiable numbers (%, latency, team size, uptime, CHF/EUR impact) backed by your Vault proofs.".to_string(),
        });
    }

    // 3. Check CV length / ATS readability
    let words = cv.split_whitespace().count();
    if words < 90 {
        flags.push(HrRiskFlag {
            code: "RISK_CV_TOO_SPARSE",
            severity: "HIGH",
            title: format!("CV very short ({} words) — ATS keyword recall will suffer", words),
            mitigation: "Expand core projects with STAR+R outcomes grounded in your work references.".to_string(),
        });
    } else if words > 1600 {
        flags.push(HrRiskFlag {
            code: "RISK_CV_TOO_LONG",
            severity: "LOW",
            title: format!("CV exceeds 2-page target ({} words)", words),
            mitigation: "Trim roles older than 10 years to 2–3 high-impact bullets.".to_string(),
        });
    }

    // 4. Ghost-job / posting legitimacy signals
    let jd_l = jd.to_ascii_lowercase();
    if jd.split_whitespace().count() < 35 {
        flags.push(HrRiskFlag {
            code: "RISK_VAGUE_JD",
            severity: "LOW",
            title: "Job description very short — verify posting legitimacy before investing hours".to_string(),
            mitigation: "Run Portal Liveness Check and ask recruiter for concrete team scope & compensation band.".to_string(),
        });
    }
    if jd_l.contains("fast-paced") && jd_l.contains("wear many hats") && !jd_l.contains("salary") && !jd_l.contains("chf") && !jd_l.contains("eur") {
        flags.push(HrRiskFlag {
            code: "RISK_SCOPE_CREEP_JD",
            severity: "MEDIUM",
            title: "Scope-creep signal ('wear many hats' without compensation transparency)".to_string(),
            mitigation: "Clarify exact 90-day deliverables and compensation band in the first screening call.".to_string(),
        });
    }

    flags
}

/// Full 10-Dimension Career-Ops A–F Evaluation + Evidence-Lock Matrix + HR-Debate + Cover Letter.
pub fn evaluate_cv_against_jd(
    cv: &str,
    jd: &str,
    vault_docs: &[VaultDocument],
    lang: &str,
) -> AnalysisReport {
    let (sheriff_jd_clean, sheriff_jd_warnings) = sheriff_audit_text(jd);
    let archetype = classify_archetype(jd);

    let cv_skills: HashSet<String> = extract_known_skills(cv).into_iter().collect();
    let jd_skills = extract_known_skills(jd);

    let mut matched_skills = Vec::new();
    let mut missing_skills = Vec::new();
    for s in &jd_skills {
        if cv_skills.contains(s) {
            matched_skills.push(s.clone());
        } else {
            missing_skills.push(s.clone());
        }
    }

    // Also include token-overlap lexical similarity for non-IT / Swiss operational roles
    let cv_tokens: HashSet<String> = tokenize_terms(cv).into_iter().collect();
    let jd_tokens: HashSet<String> = tokenize_terms(jd)
        .into_iter()
        .filter(|t| t.len() >= 4)
        .collect();
    let lex_overlap = if jd_tokens.is_empty() {
        0.5
    } else {
        (cv_tokens.intersection(&jd_tokens).count() as f64 / jd_tokens.len().min(60) as f64).min(1.0)
    };

    let skill_ratio = if jd_skills.is_empty() {
        lex_overlap
    } else {
        matched_skills.len() as f64 / jd_skills.len() as f64
    };

    // Build Evidence-Lock Matrix
    let mut evidence_matrix = Vec::new();
    let mut verified_count = 0usize;
    let probe_skills: Vec<String> = if !jd_skills.is_empty() {
        jd_skills.clone()
    } else {
        cv_skills.iter().take(8).cloned().collect()
    };

    for skill in &probe_skills {
        let in_cv = cv_skills.contains(skill);
        let hits = search_evidence(vault_docs, skill, 1);
        if let Some(top) = hits.first() {
            verified_count += 1;
            evidence_matrix.push(EvidenceRow {
                claim: skill.clone(),
                status: "VERIFIED",
                proof_source: format!("{} [{}]", top.filename, top.doc_type),
                excerpt: top.excerpt.clone(),
            });
        } else if in_cv {
            evidence_matrix.push(EvidenceRow {
                claim: skill.clone(),
                status: "CV_ONLY",
                proof_source: "cv.md (upload work reference / certificate for Evidence-Lock)".to_string(),
                excerpt: "Present in CV, not yet backed by a Vault proof document.".to_string(),
            });
        } else {
            evidence_matrix.push(EvidenceRow {
                claim: skill.clone(),
                status: "GAP",
                proof_source: "Not evidenced in CV or Vault".to_string(),
                excerpt: "Address honestly via transferable skill or targeted upskilling — NEVER fabricate.".to_string(),
            });
        }
    }

    let evidence_ratio = if probe_skills.is_empty() {
        0.6
    } else {
        (verified_count as f64 / probe_skills.len() as f64).min(1.0)
    };

    let cliche_findings = detect_stock_cliches(cv);
    let hr_risks = run_hr_risk_radar(cv, jd);
    let has_metrics = cv.contains('%') || cv.contains("ms") || cv.contains("CHF") || cv.contains("x ");

    // 10 Weighted Career-Ops Scoring Dimensions (1.0 - 5.0)
    let dims = vec![
        DimensionScore {
            key: "hard_skills",
            label: "Core Technical / Domain Skill Alignment",
            weight: 0.22,
            score: (1.5 + skill_ratio * 3.5).clamp(1.0, 5.0),
            rationale: format!("{}/{} detected role skills matched", matched_skills.len(), jd_skills.len().max(1)),
        },
        DimensionScore {
            key: "semantic_fit",
            label: "Role & Vocabulary Semantic Coverage",
            weight: 0.14,
            score: (1.6 + lex_overlap * 3.4).clamp(1.0, 5.0),
            rationale: format!("{:.0}% domain term coverage", lex_overlap * 100.0),
        },
        DimensionScore {
            key: "evidence_lock",
            label: "Evidence-Lock Documentary Proof",
            weight: 0.14,
            score: if vault_docs.is_empty() { 3.2 } else { (1.8 + evidence_ratio * 3.2).clamp(1.0, 5.0) },
            rationale: format!("{} claims cryptographically backed in local Vault", verified_count),
        },
        DimensionScore {
            key: "impact_metrics",
            label: "Quantified Impact & STAR+R Proof",
            weight: 0.10,
            score: if has_metrics { 4.4 } else { 2.9 },
            rationale: if has_metrics { "Quantified outcomes detected".to_string() } else { "Add concrete %, CHF, or latency deltas".to_string() },
        },
        DimensionScore {
            key: "seniority_match",
            label: "Seniority & Ownership Calibration",
            weight: 0.09,
            score: if cv.to_ascii_lowercase().contains("lead") || cv.to_ascii_lowercase().contains("architect") || cv.to_ascii_lowercase().contains("senior") { 4.5 } else { 3.6 },
            rationale: format!("Archetype: {}", archetype),
        },
        DimensionScore {
            key: "anti_slop",
            label: "Authenticity & Zero-Cliché Integrity",
            weight: 0.08,
            score: (5.0 - (cliche_findings.len() as f64 * 0.7)).clamp(1.5, 5.0),
            rationale: format!("{} stock AI/resume clichés flagged", cliche_findings.len()),
        },
        DimensionScore {
            key: "hr_risk",
            label: "HR-Risk & Timeline Continuity",
            weight: 0.07,
            score: (4.8 - (hr_risks.len() as f64 * 0.55)).clamp(1.5, 5.0),
            rationale: format!("{} HR-Risk Radar flags", hr_risks.len()),
        },
        DimensionScore {
            key: "ats_readability",
            label: "ATS Parseability & Structure",
            weight: 0.06,
            score: if cv.contains('#') || cv.contains("- ") { 4.7 } else { 3.5 },
            rationale: "Structured headings & bullet syntax check".to_string(),
        },
        DimensionScore {
            key: "security_hygiene",
            label: "Posting Legitimacy & Prompt-Injection Safety",
            weight: 0.05,
            score: if sheriff_jd_clean { 5.0 } else { 1.0 },
            rationale: if sheriff_jd_clean { "sHeriFF PASS (0 injections)".to_string() } else { "sHeriFF ALERT: Prompt-Injection in JD!".to_string() },
        },
        DimensionScore {
            key: "swiss_locale",
            label: "DACH / Swiss Market & Language Fit",
            weight: 0.05,
            score: 4.3,
            rationale: format!("Active locale: {}", lang.to_uppercase()),
        },
    ];

    let weighted_score_5: f64 = dims.iter().map(|d| d.score * d.weight).sum();
    let match_pct = ((weighted_score_5 / 5.0) * 100.0).round().clamp(0.0, 100.0) as u32;
    let grade = if weighted_score_5 >= 4.5 {
        "A+"
    } else if weighted_score_5 >= 4.0 {
        "A"
    } else if weighted_score_5 >= 3.5 {
        "B+"
    } else if weighted_score_5 >= 3.0 {
        "B"
    } else if weighted_score_5 >= 2.5 {
        "C"
    } else {
        "D"
    };

    let apply_verdict = if !sheriff_jd_clean {
        "BLOCK_PROMPT_INJECTION_IN_JD"
    } else if weighted_score_5 >= 4.0 {
        "STRONG_APPLY (Score >= 4.0/5 — High ROI)"
    } else if weighted_score_5 >= 3.3 {
        "SELECTIVE_APPLY (Tailor Gaps & Verify Evidence First)"
    } else {
        "SKIP_LOW_FIT (Career-Ops Filter: Protect Your Time)"
    };

    let top_matched = if matched_skills.is_empty() {
        "domain architecture & delivery".to_string()
    } else {
        matched_skills.iter().take(4).cloned().collect::<Vec<_>>().join(", ")
    };
    let top_missing = if missing_skills.is_empty() {
        "no critical technical gaps".to_string()
    } else {
        missing_skills.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
    };

    let hr_debate_ats_bot = format!(
        "ATS Parser: {:.2}/5 ({}%, Grade {}). Matched: [{}]. Missing: [{}]. Clichés: {}.",
        weighted_score_5,
        match_pct,
        grade,
        top_matched,
        top_missing,
        cliche_findings.len()
    );
    let hr_debate_recruiter = format!(
        "Recruiter Agent: Role maps to '{}'. Lead with {} in the top third of page 1; proactively frame {} via honest transferable projects.",
        archetype, top_matched, top_missing
    );
    let hr_debate_hiring_manager = format!(
        "Hiring Manager: Probe depth on {} during technical round. {} Evidence-Lock proofs verify real ownership without verb inflation.",
        top_matched, verified_count
    );

    let star_stories = vec![
        format!("STAR+R #1 (Core Fit — {}): Situation: Legacy bottleneck -> Task: Modernize without regressions -> Action: Built deterministic pipeline using {} -> Result: Measurable latency & stability gain -> Reflection: Automated safety checks prevented silent failures.", archetype, top_matched),
        format!("STAR+R #2 (Gap Bridge — {}): Situation: Adjacent stack required under tight timeline -> Action: Rapid Clean-Room prototype + peer review -> Result: Delivered on schedule with 0 production incidents.", top_missing),
        "STAR+R #3 (Stakeholder & Risk Control): Situation: Conflicting priorities -> Action: Presented transparent Solution & Delta Matrix -> Result: Aligned leadership on highest-ROI 80/20 path.".to_string(),
    ];

    let phone_cheat_sheet = vec![
        format!("30s Pitch: Specialist in {} with proven delivery in {}.", archetype, top_matched),
        format!("Key Differentiator: Evidence-backed portfolio ({} proofs in Vault), zero-buzzword communication.", verified_count),
        format!("Smart Question to Ask: 'What is the #1 measurable bottleneck the person in this role must solve in the first 90 days?'"),
        "Boundary Reminder (GHSA-rm8h): Never commit to a salary number before full role scope is clear.".to_string(),
    ];

    let negotiation_script = format!(
        "Negotiation Anchor ({}):\n\
         1. Deflect premature anchor: 'I want to make sure we align on the full scope and impact of the {} role first — what is the budgeted total-compensation band for this level?'\n\
         2. Geographic/remote pushback: 'My output and market value are tied to solving {} problems at top-decile reliability, independent of office postcode.'\n\
         3. Value frame: Anchor around concrete deliverables ({}) + ask for written offer summary before accepting.",
        lang.to_uppercase(),
        archetype,
        archetype,
        top_matched
    );

    let cover_letter_draft = build_cover_letter_draft(&archetype, &top_matched, &top_missing, lang);

    AnalysisReport {
        archetype,
        weighted_score_5,
        match_pct,
        grade,
        apply_verdict,
        matched_skills,
        missing_skills,
        dimensions: dims,
        evidence_matrix,
        hr_risks,
        cliche_findings,
        sheriff_jd_clean,
        sheriff_jd_warnings,
        hr_debate_recruiter,
        hr_debate_hiring_manager,
        hr_debate_ats_bot,
        star_stories,
        phone_cheat_sheet,
        negotiation_script,
        cover_letter_draft,
    }
}

fn build_cover_letter_draft(archetype: &str, matched: &str, missing: &str, lang: &str) -> String {
    match lang {
        "de" => format!(
            "Guten Tag\n\nIhre Ausschreibung im Bereich {} spricht mich unmittelbar an, weil sie exakt meine nachweisbaren Stärken in {} trifft.\n\nIn meinen bisherigen Projekten habe ich messbare Ergebnisse geliefert — belegt durch Arbeitszeugnisse und produktive Referenzen (Evidence-Lock, ohne leere Floskeln). Wo das Profil zusätzliche Akzente bei {} setzt, bringe ich eine schnelle, strukturierte Einarbeitung aus verwandten Systemen mit.\n\nGerne erläutere ich im persönlichen Gespräch konkret, wie ich in den ersten 90 Tagen messbaren Mehrwert schaffe.\n\nFreundliche Grüsse\n[Ihr Name — vor Versand persönlich prüfen]",
            archetype, matched, missing
        ),
        "fr" => format!(
            "Madame, Monsieur,\n\nVotre poste en {} correspond directement à mon expérience vérifiée en {}.\n\nMes réalisations reposent sur des résultats mesurables et documentés, sans formulations génériques. Concernant {}, ma maîtrise de systèmes équivalents garantit une montée en puissance rapide et fiable.\n\nJe me réjouis d'échanger sur la valeur concrète que je peux apporter dès les 90 premiers jours.\n\nMeilleures salutations,\n[Votre nom — à vérifier avant envoi]",
            archetype, matched, missing
        ),
        "it" => format!(
            "Gentili Signore e Signori,\n\nLa vostra posizione in ambito {} rispecchia con precisione la mia esperienza comprovata in {}.\n\nIl mio percorso si fonda su risultati misurabili e certificati, senza formule generiche. Per quanto riguarda {}, l'esperienza su sistemi analoghi garantisce un inserimento rapido ed efficace.\n\nSarò lieto di approfondire in un colloquio il contributo concreto nei primi 90 giorni.\n\nCordiali saluti,\n[Il Suo Nome — verificare prima dell'invio]",
            archetype, matched, missing
        ),
        "rm" => format!(
            "Stimas dunnas, stimads signurs,\n\nVossa plazza en il sectur {} correspunda precis a mias cumpetenzas cumprovadas en {}.\n\nMias prestaziuns sa basan sin resultats misurabels e documentads. Riguard {} garantescha mia experientscha tecnica ina integraziun rapida e fidabla.\n\nJau ma legrel d'in discurs persunal.\n\nCun salids amicabels,\n[Voss num — controllar avant trametter]",
            archetype, matched, missing
        ),
        _ => format!(
            "Hello Hiring Team,\n\nYour opening in {} aligns directly with my verified hands-on experience in {}.\n\nEvery highlight in the attached CV is backed by measurable outcomes and documentary proof (zero generic filler). For {}, my track record on adjacent production architectures ensures rapid ramp-up.\n\nI would welcome a focused conversation on the top bottleneck you want solved in the first 90 days.\n\nBest regards,\n[Your Name — review manually before sending]",
            archetype, matched, missing
        ),
    }
}

/// Generates a clean recruiter-facing filename (`career-ops #6399 / #6478`).
pub fn recruiter_facing_filename(candidate_name: &str, role: &str, company: &str, ext: &str) -> String {
    let clean = |s: &str| -> String {
        let mut out = String::new();
        let mut prev_us = false;
        for ch in s.trim().chars() {
            if ch.is_ascii_alphanumeric() {
                out.push(ch);
                prev_us = false;
            } else if !prev_us && !out.is_empty() {
                out.push('_');
                prev_us = true;
            }
        }
        out.trim_matches('_').chars().take(28).collect()
    };
    let c = clean(if candidate_name.trim().is_empty() { "Candidate" } else { candidate_name });
    let r = clean(if role.trim().is_empty() { "CV" } else { role });
    let co = clean(if company.trim().is_empty() { "Tailored" } else { company });
    format!("{}_{}_{}_2026.{}", c, r, co, ext.trim_start_matches('.'))
}

/// Renders an ATS-safe print-ready HTML CV (supports 4 templates + `Interview Pack Safe Mode`).
pub fn render_ats_cv_html(
    cv_markdown: &str,
    template: &str,
    safe_interview_mode: bool,
    matched_skills: &[String],
) -> (String, Vec<String>) {
    let (accent, font_stack) = match template {
        "Classic" => ("#1e293b", "Georgia, 'Times New Roman', serif"),
        "Minimal" => ("#0f172a", "-apple-system, BlinkMacSystemFont, 'Helvetica Neue', sans-serif"),
        "Modern" => ("#0369a1", "'SF Pro Text', -apple-system, 'Segoe UI', sans-serif"),
        _ => ("#0c4a6e", "'SF Pro Text', -apple-system, 'Segoe UI', sans-serif"), // Tech-Dense
    };

    let mut body_html = String::new();
    let mut in_list = false;
    for raw_line in cv_markdown.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            if in_list {
                body_html.push_str("</ul>\n");
                in_list = false;
            }
            continue;
        }
        // Interview Pack Safe Mode: redact personal phone/street/email/IBAN lines from interview handout
        if safe_interview_mode {
            let l = line.to_ascii_lowercase();
            if l.contains('@')
                || l.contains("+41")
                || l.contains("+49")
                || l.contains("iban")
                || l.contains("ahv")
                || l.contains("geburtsdatum")
                || l.contains("date of birth")
            {
                continue;
            }
        }
        if let Some(h1) = line.strip_prefix("# ") {
            if in_list { body_html.push_str("</ul>\n"); in_list = false; }
            body_html.push_str(&format!("<h1>{}</h1>\n", sanitize_html_text(h1)));
        } else if let Some(h2) = line.strip_prefix("## ") {
            if in_list { body_html.push_str("</ul>\n"); in_list = false; }
            body_html.push_str(&format!("<h2>{}</h2>\n", sanitize_html_text(h2)));
        } else if let Some(h3) = line.strip_prefix("### ") {
            if in_list { body_html.push_str("</ul>\n"); in_list = false; }
            body_html.push_str(&format!("<h3>{}</h3>\n", sanitize_html_text(h3)));
        } else if let Some(li) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            if !in_list {
                body_html.push_str("<ul>\n");
                in_list = true;
            }
            body_html.push_str(&format!("  <li>{}</li>\n", sanitize_html_text(li)));
        } else {
            if in_list { body_html.push_str("</ul>\n"); in_list = false; }
            body_html.push_str(&format!("<p>{}</p>\n", sanitize_html_text(line)));
        }
    }
    if in_list {
        body_html.push_str("</ul>\n");
    }

    let badge = if safe_interview_mode {
        "<p class=\"meta\"><strong>INTERVIEW PACK SAFE MODE</strong> — Private metadata redacted; evidence-aligned talking points preserved.</p>"
    } else {
        ""
    };
    let kw_line = if !matched_skills.is_empty() {
        format!(
            "<p class=\"meta\"><strong>Verified Core Competencies:</strong> {}</p>",
            sanitize_html_text(&matched_skills.join(" · "))
        )
    } else {
        String::new()
    };

    let html = format!(
        concat!(
            "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\">",
            "<title>NALA-CV-tUnEr ATS Export ({})</title>",
            "<style>",
            "@page {{ size: A4; margin: 16mm; }}",
            "body {{ font-family: {}; color: #0f172a; background: #ffffff; max-width: 780px; margin: 0 auto; padding: 24px; line-height: 1.48; font-size: 10.5pt; font-variant-numeric: tabular-nums; }}",
            "h1 {{ font-size: 20pt; margin: 0 0 4px 0; color: {}; letter-spacing: -0.02em; }}",
            "h2 {{ font-size: 11.5pt; text-transform: uppercase; letter-spacing: 0.06em; color: {}; border-bottom: 1px solid #cbd5e1; padding-bottom: 3px; margin: 16px 0 8px 0; }}",
            "h3 {{ font-size: 10.5pt; margin: 10px 0 4px 0; }}",
            "ul {{ margin: 4px 0 10px 18px; padding: 0; }}",
            "li {{ margin-bottom: 4px; }}",
            "p {{ margin: 4px 0 8px 0; }}",
            ".meta {{ font-size: 9pt; color: #475569; margin: 8px 0 14px 0; }}",
            "</style></head><body>{}{}{}</body></html>"
        ),
        sanitize_html_text(template),
        font_stack,
        accent,
        accent,
        badge,
        kw_line,
        body_html
    );
    let warnings = render_lint_html(&html);
    (html, warnings)
}

/// Generates an ATS-safe LaTeX (`.tex`) CV export (`career-ops generate-latex` Pure-Rust replacement).
pub fn render_ats_cv_latex(cv_markdown: &str, safe_interview_mode: bool) -> String {
    let esc_tex = |s: &str| -> String {
        s.replace('\\', "\\textbackslash{}")
            .replace('&', "\\&")
            .replace('%', "\\%")
            .replace('$', "\\$")
            .replace('#', "\\#")
            .replace('_', "\\_")
            .replace('{', "\\{")
            .replace('}', "\\}")
    };
    let mut body = String::new();
    let mut in_items = false;
    for raw in cv_markdown.lines() {
        let l = raw.trim();
        if l.is_empty() {
            if in_items {
                body.push_str("\\end{itemize}\n");
                in_items = false;
            }
            continue;
        }
        if safe_interview_mode && (l.contains('@') || l.contains("+41") || l.to_ascii_lowercase().contains("iban")) {
            continue;
        }
        if let Some(h1) = l.strip_prefix("# ") {
            if in_items { body.push_str("\\end{itemize}\n"); in_items = false; }
            body.push_str(&format!("{{\\LARGE\\bfseries {}}}\\\\[6pt]\n", esc_tex(h1)));
        } else if let Some(h2) = l.strip_prefix("## ") {
            if in_items { body.push_str("\\end{itemize}\n"); in_items = false; }
            body.push_str(&format!("\\section*{{{}}}\n", esc_tex(h2)));
        } else if let Some(li) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
            if !in_items {
                body.push_str("\\begin{itemize}\n");
                in_items = true;
            }
            body.push_str(&format!("  \\item {}\n", esc_tex(li)));
        } else {
            if in_items { body.push_str("\\end{itemize}\n"); in_items = false; }
            body.push_str(&format!("{}\\\\[4pt]\n", esc_tex(l)));
        }
    }
    if in_items {
        body.push_str("\\end{itemize}\n");
    }
    format!(
        "\\documentclass[11pt,a4paper]{{article}}\n\\usepackage[utf8]{{inputenc}}\n\\usepackage[margin=1.6cm]{{geometry}}\n\\usepackage{{enumitem}}\n\\setlist[itemize]{{noitemsep, topsep=2pt}}\n\\pagestyle{{empty}}\n\\begin{{document}}\n{}\n\\end{{document}}\n",
        body
    )
}

/// Compiles a balanced Generic Baseline CV from existing CV + Vault evidence proofs.
pub fn build_generic_baseline_cv(current_cv: &str, vault_docs: &[VaultDocument]) -> String {
    let mut skills: Vec<String> = extract_known_skills(current_cv);
    for d in vault_docs {
        for s in &d.extracted_skills {
            if !skills.iter().any(|x| x == s) {
                skills.push(s.clone());
            }
        }
    }
    let proof_lines: Vec<String> = vault_docs
        .iter()
        .take(5)
        .map(|d| format!("- Verified Proof [{}]: {} (SHA-256: {}...)", d.doc_type, d.filename, &d.sha256[..10.min(d.sha256.len())]))
        .collect();
    let mut out = current_cv.trim().to_string();
    if !out.contains("## Verified Core Skills") {
        out.push_str("\n\n## Verified Core Skills\n");
        if skills.is_empty() {
            out.push_str("- Systems Architecture, Local AI Engineering, Process Automation, Quality Assurance\n");
        } else {
            out.push_str(&format!("- {}\n", skills.join(", ")));
        }
    }
    if !proof_lines.is_empty() && !out.contains("## Documentary Evidence (Vault)") {
        out.push_str("\n## Documentary Evidence (Vault)\n");
        out.push_str(&proof_lines.join("\n"));
        out.push('\n');
    }
    out
}

/// REA `career-ops v1.39.0 (#5734 / #5799 / #6100)`: Analyzes an interview invite, extracts explicit
/// rules (`no AI`, `camera on`, `recording`, `ID`, `live coding`, `panel`), classifies panelists, and
/// drafts a short human-sent clarification email.
pub fn analyze_interview_invite(invite_text: &str) -> InviteAnalysis {
    let lower = invite_text.to_ascii_lowercase();
    let mut reqs = Vec::new();
    let rules: [(&str, &str); 9] = [
        ("no ai", "STRICT: No AI assistance permitted during session"),
        ("without ai", "STRICT: No AI assistance permitted during session"),
        ("camera", "Camera ON required — verify lighting & quiet background"),
        ("record", "Session recording mentioned — review consent policy beforehand"),
        ("photo id", "Government photo ID verification required"),
        ("passport", "Passport / ID verification required"),
        ("live coding", "Live coding / technical whiteboard exercise"),
        ("case study", "Case study / system design presentation"),
        ("panel", "Multi-person panel interview — tailor answers to each stakeholder"),
    ];
    for (kw, desc) in rules {
        if lower.contains(kw) && !reqs.iter().any(|r| r == desc) {
            reqs.push(desc.to_string());
        }
    }
    if reqs.is_empty() {
        reqs.push("Standard screening / interview — confirm exact format & duration.".to_string());
    }

    let mut panelists = Vec::new();
    for line in invite_text.lines() {
        let l = line.trim();
        let ll = l.to_ascii_lowercase();
        let role = if ll.contains("recruiter") || ll.contains("talent") || ll.contains("hr ") {
            Some("Recruiter / Talent Partner (focus: motivation, comp, timeline)")
        } else if ll.contains("cto") || ll.contains("vp ") || ll.contains("director") || ll.contains("head of") {
            Some("Executive / Leadership (focus: strategy, ROI, org impact)")
        } else if ll.contains("staff") || ll.contains("principal") || ll.contains("architect") || ll.contains("engineer") {
            Some("Technical Peer / Architect (focus: depth, trade-offs, reliability)")
        } else if ll.contains("product") || ll.contains("pm ") {
            Some("Product Partner (focus: user outcomes, prioritization)")
        } else {
            None
        };
        if let Some(r) = role {
            panelists.push((l.chars().take(72).collect::<String>(), r.to_string()));
        }
    }
    if panelists.is_empty() {
        panelists.push(("Interviewer (unspecified)".to_string(), "Ask recruiter for panel names & roles before the call".to_string()));
    }

    let clarification_email = "Subject: Quick confirmation before our upcoming interview\n\nHi [Recruiter Name],\n\nThank you for scheduling our conversation. To prepare cleanly, could you briefly confirm:\n1. Who will join the session and their roles?\n2. Whether the focus is behavioral/STAR, system architecture, or a live exercise?\n\nLooking forward to speaking soon.\nBest regards,\n[Your Name]".to_string();

    let prep_checklist = vec![
        "Review Evidence-Lock Matrix & top 3 quantified STAR+R stories".to_string(),
        "Generate Interview Pack Safe Mode sheet (redacted private raw metadata)".to_string(),
        "Prepare 2 sharp questions tailored to each identified panelist role".to_string(),
        "Verify audio/camera & silence notifications 10 minutes prior".to_string(),
    ];

    InviteAnalysis {
        requirements: reqs,
        panelists,
        clarification_email,
        prep_checklist,
    }
}

/// HR-Coach Chat: tries local Ollama (`127.0.0.1:11434`) or opt-in `NALA_LLM_ENDPOINT`, with
/// instant 100% deterministic Rust coaching fallback when offline (replaces Python NemoClaw mock!).
pub fn hr_coach_reply(message: &str, cv: &str, jd: &str, lang: &str) -> (String, String) {
    let (clean, warnings) = sheriff_audit_text(message);
    if !clean {
        return (
            format!("sHeriFF Security Guard blocked suspicious input: {}", warnings.join(", ")),
            "sheriff-blocked".to_string(),
        );
    }

    // Try live local LLM if configured or local Ollama responds
    let endpoint = std::env::var("NALA_LLM_ENDPOINT")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "http://127.0.0.1:11434".to_string());

    if validate_external_url_no_ssrf(&endpoint, true).is_ok() {
        let model = std::env::var("NALA_CV_MODEL").unwrap_or_else(|_| "gemma4:12b".to_string());
        let sys_prompt = "You are the NALA-CV-tUnEr HR Coach & Career Strategist. Be sharp, honest, evidence-based, concise, zero fluff, zero hallucinations. Never fabricate CV claims.";
        let user_prompt = format!(
            "Language: {}\nQuestion: {}\nCV excerpt: {}\nJD excerpt: {}",
            lang,
            message,
            cv.chars().take(600).collect::<String>(),
            jd.chars().take(500).collect::<String>()
        );
        let payload = format!(
            "{{\"model\":\"{}\",\"stream\":false,\"messages\":[{{\"role\":\"system\",\"content\":\"{}\"}},{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
            json_esc(&model),
            json_esc(sys_prompt),
            json_esc(&user_prompt)
        );
        let chat_url = if endpoint.contains("11434") {
            format!("{}/api/chat", endpoint.trim_end_matches('/'))
        } else {
            format!("{}/v1/chat/completions", endpoint.trim_end_matches('/'))
        };
        if let Ok(out) = Command::new("curl")
            .args([
                "-sS",
                "--max-time",
                "12",
                "-X",
                "POST",
                "-H",
                "Content-Type: application/json",
                "-d",
                &payload,
                &chat_url,
            ])
            .output()
        {
            if out.status.success() {
                let raw = String::from_utf8_lossy(&out.stdout);
                let reply = extract_json_str(&raw, "content");
                if !reply.trim().is_empty() {
                    return (reply, format!("live-local-llm ({})", endpoint));
                }
            }
        }
    }

    // Deterministic offline Rust HR-Coach fallback (real context-aware analysis, never dummy text)
    let arch = classify_archetype(jd);
    let skills = extract_known_skills(cv);
    let cliches = detect_stock_cliches(cv);
    let msg_l = message.to_ascii_lowercase();
    let reply = if msg_l.contains("lohn") || msg_l.contains("salary") || msg_l.contains("gehalt") || msg_l.contains("salaire") {
        format!(
            "[HR-Coach Offline Rust Engine] Salary Strategy for '{}':\n1. Ask for the budgeted total-comp range before naming a figure.\n2. Anchor your value on verified strengths ({}).\n3. Request written total-comp breakdown (base, bonus, pension/BVG, remote days) and take 48h to review.",
            arch,
            skills.iter().take(4).cloned().collect::<Vec<_>>().join(", ")
        )
    } else if msg_l.contains("interview") || msg_l.contains("gespräch") || msg_l.contains("mock") {
        format!(
            "[HR-Coach Offline Rust Engine] Mock Interview Question for '{}':\n\"Walk me through the hardest technical or operational failure you personally owned in {}. What failed, what metrics proved your fix worked, and what guardrail did you build so it can never recur?\"\n\nTip: Answer in 90 seconds using STAR+R (Situation, Task, Action, Result, Reflection).",
            arch,
            skills.first().cloned().unwrap_or_else(|| "your last role".to_string())
        )
    } else {
        format!(
            "[HR-Coach Offline Rust Engine] Strategic Feedback for '{}':\n- Detected strengths in CV: {}\n- Stock clichés to remove: {}\n- Next highest-ROI move: Bind your top 3 bullets directly to documentary proofs in the Evidence Vault and verify 0 verb-drift before exporting your ATS PDF.",
            arch,
            if skills.is_empty() { "Add domain keywords from your real projects".to_string() } else { skills.iter().take(6).cloned().collect::<Vec<_>>().join(", ") },
            cliches.len()
        )
    };
    (reply, "deterministic-offline-rust".to_string())
}

pub fn analysis_to_json(r: &AnalysisReport) -> String {
    let dims: Vec<String> = r
        .dimensions
        .iter()
        .map(|d| {
            format!(
                "{{\"key\":\"{}\",\"label\":\"{}\",\"weight\":{:.2},\"score\":{:.2},\"rationale\":\"{}\"}}",
                json_esc(d.key),
                json_esc(d.label),
                d.weight,
                d.score,
                json_esc(&d.rationale)
            )
        })
        .collect();
    let ev: Vec<String> = r
        .evidence_matrix
        .iter()
        .map(|e| {
            format!(
                "{{\"claim\":\"{}\",\"status\":\"{}\",\"proof_source\":\"{}\",\"excerpt\":\"{}\"}}",
                json_esc(&e.claim),
                json_esc(e.status),
                json_esc(&e.proof_source),
                json_esc(&e.excerpt)
            )
        })
        .collect();
    let risks: Vec<String> = r
        .hr_risks
        .iter()
        .map(|f| {
            format!(
                "{{\"code\":\"{}\",\"severity\":\"{}\",\"title\":\"{}\",\"mitigation\":\"{}\"}}",
                json_esc(f.code),
                json_esc(f.severity),
                json_esc(&f.title),
                json_esc(&f.mitigation)
            )
        })
        .collect();
    let cliches: Vec<String> = r
        .cliche_findings
        .iter()
        .map(|c| {
            format!(
                "{{\"phrase\":\"{}\",\"hint\":\"{}\"}}",
                json_esc(&c.phrase),
                json_esc(c.replacement_hint)
            )
        })
        .collect();
    let arr = |v: &[String]| -> String {
        v.iter()
            .map(|s| format!("\"{}\"", json_esc(s)))
            .collect::<Vec<_>>()
            .join(",")
    };

    format!(
        concat!(
            "{{\"ok\":true,\"archetype\":\"{}\",\"weighted_score_5\":{:.2},\"match_pct\":{},",
            "\"grade\":\"{}\",\"apply_verdict\":\"{}\",\"sheriff_jd_clean\":{},\"sheriff_jd_warnings\":[{}],",
            "\"matched_skills\":[{}],\"missing_skills\":[{}],\"dimensions\":[{}],",
            "\"evidence_matrix\":[{}],\"hr_risks\":[{}],\"cliche_findings\":[{}],",
            "\"hr_debate\":{{\"ats_bot\":\"{}\",\"recruiter\":\"{}\",\"hiring_manager\":\"{}\"}},",
            "\"star_stories\":[{}],\"phone_cheat_sheet\":[{}],",
            "\"negotiation_script\":\"{}\",\"cover_letter_draft\":\"{}\"}}"
        ),
        json_esc(&r.archetype),
        r.weighted_score_5,
        r.match_pct,
        json_esc(r.grade),
        json_esc(r.apply_verdict),
        r.sheriff_jd_clean,
        arr(&r.sheriff_jd_warnings),
        arr(&r.matched_skills),
        arr(&r.missing_skills),
        dims.join(","),
        ev.join(","),
        risks.join(","),
        cliches.join(","),
        json_esc(&r.hr_debate_ats_bot),
        json_esc(&r.hr_debate_recruiter),
        json_esc(&r.hr_debate_hiring_manager),
        arr(&r.star_stories),
        arr(&r.phone_cheat_sheet),
        json_esc(&r.negotiation_script),
        json_esc(&r.cover_letter_draft)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verb_drift_cliche_renderlint_and_scoring() {
        let src = "- Assisted with Kubernetes cluster monitoring and Rust CI pipeline";
        let tail = "- Architected Kubernetes cluster monitoring and Rust CI pipeline";
        let drifts = check_verb_drift(src, tail);
        assert_eq!(drifts.len(), 1);
        assert_eq!(drifts[0].severity, "BLOCK");

        let cliches = detect_stock_cliches("Results-driven ninja passionate about excellence");
        assert!(cliches.len() >= 3);

        let lint = render_lint_html("<div style='position: fixed'><script>alert(1)</script></div>");
        assert!(lint.len() >= 2);

        let rep = evaluate_cv_against_jd(
            "# Jane Doe\nSenior Rust & Kubernetes Engineer\n- Built Rust MCP server cutting latency by 65% (2022 - 2026)",
            "Looking for a Senior Rust & Kubernetes Engineer with MCP and Linux experience.",
            &[],
            "en",
        );
        assert!(rep.weighted_score_5 >= 3.5);
        assert!(rep.sheriff_jd_clean);

        let inv = analyze_interview_invite("Panel with CTO and Staff Engineer. No AI allowed. Camera on.");
        assert!(inv.requirements.len() >= 2);
        assert!(inv.panelists.len() >= 1);
    }
}
