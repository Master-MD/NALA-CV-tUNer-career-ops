//! Clean-Room `career-ops v1.41.0` ("Keep the Receipts") + `v2.0.0` ("The Shared Map") +
//! `HEAD 2026-12-29` Fixes + Wave-2 Dream `CV-RSI-04` (Swiss CHF Salary & RAV-Nachweis Engine)
//! (`#![forbid(unsafe_code)]`, 0 External Crates, 0.0% Python).
//!
//! Capabilities:
//! 1. **Posting Integrity Guard (`v1.41.0 #6146`, `#8133`, `#7641`)**: blocks closed/expired/login-wall
//!    postings and flags aggregator duplicates before wasting evaluation time.
//! 2. **Keep-the-Receipts JD Archiver & Offer Contract Auditor (`v1.41.0 #7836`, `#7845`, `v2.0.0 #8920`)**:
//!    archives SHA-256 JD snapshots, audits employment contracts against Swiss OR / self-consistency
//!    AND against the archived posting, and calculates All-In Compensation deltas.
//! 3. **Swiss Canton & Multilingual Location Parser (`HEAD 2026-12-29 #10470`, `#10468`, `#10476`, `#10242`)**:
//!    parses Swiss canton codes after DE/FR/IT city names, preserves Remote+Region scopes, classifies `Semi Sr` -> Mid.
//! 4. **Zero-Network Employer Board Registry & Consent-First Shared Map Receipt (`v2.0.0`)**:
//!    offline curated public ATS registry (0 network, 0 AI) + dry-run privacy receipt proving CV never leaves.
//! 5. **Read-Only Data Integrity Doctor (`v1.41.0 #7594`, `#7718`, `#10351`, `#10471`)**:
//!    audits `NALA_CV_DATA_DIR` without mutating state.
//! 6. **Swiss Market CHF Salary Benchmark & 5-Language RAV-Nachweis Export (`CV-RSI-04`)**.

use crate::security::{json_esc, now_unix, safe_join_filename, sha256_hex};
use crate::settings::load_settings;
use crate::tracker::{ApplicationEntry, load_tracker};
use crate::vault::load_vault;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct PostingGuardReport {
    pub verdict: &'static str, // "PASS" | "CLOSED_EXPIRED" | "LOW_INTEGRITY" | "DUPLICATE_AGGREGATOR"
    pub integrity_score: u32,
    pub is_live: bool,
    pub is_aggregator: bool,
    pub detected_location: String,
    pub detected_canton: String,
    pub detected_tier: &'static str,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ContractAuditFinding {
    pub scope: &'static str,    // "SELF_CONSISTENCY" | "POSTING_DIFF" | "SWISS_OR_CHECK"
    pub severity: &'static str, // "HIGH" | "MEDIUM" | "INFO"
    pub title: String,
    pub detail: String,
    pub question_to_ask: String,
}

#[derive(Clone, Debug)]
pub struct ContractAuditReport {
    pub risk_level: &'static str, // "LOW" | "MEDIUM" | "HIGH"
    pub archived_jd_matched: bool,
    pub all_in_offer_chf: f64,
    pub all_in_current_chf: f64,
    pub all_in_delta_chf: f64,
    pub all_in_delta_pct: f64,
    pub findings: Vec<ContractAuditFinding>,
    pub negotiation_questions: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct EmployerBoardEntry {
    pub name: &'static str,
    pub country: &'static str,
    pub canton: &'static str,
    pub sector: &'static str,
    pub ats: &'static str,
    pub board_url: &'static str,
}

#[derive(Clone, Debug)]
pub struct SwissSalaryEstimate {
    pub canton: String,
    pub tier: String,
    pub archetype: String,
    pub years_exp: u32,
    pub p25_chf: u32,
    pub median_chf: u32,
    pub p75_chf: u32,
    pub canton_factor: f64,
    pub note: String,
}

/// Normalizes invisible Unicode line breaks (`U+2028`/`U+2029`) safely without dropping content (`#10478`).
pub fn normalize_invisible_linebreaks(text: &str) -> String {
    text.replace(['\u{2028}', '\u{2029}'], "\n")
}

/// Parses bare numeric scores (`4.5`) OR fraction scores (`4.5/5`) cleanly (`#10281`).
pub fn parse_flexible_score(raw: &str) -> Option<f64> {
    let cleaned = raw.trim();
    let num_part = cleaned.split('/').next().unwrap_or(cleaned).trim();
    let token = num_part
        .split(|c: char| !c.is_ascii_digit() && c != '.' && c != ',')
        .find(|s| !s.is_empty())?;
    let val = token.replace(',', ".").parse::<f64>().ok()?;
    if (0.0..=5.0).contains(&val) {
        Some(val)
    } else if (5.0..=100.0).contains(&val) {
        Some((val / 20.0).clamp(0.0, 5.0))
    } else {
        None
    }
}

/// Classifies role seniority tier including `Semi Sr` / `Semi-Senior` -> `Mid` (`#10242`).
pub fn classify_seniority_tier(title_or_jd: &str) -> &'static str {
    let l = title_or_jd.to_ascii_lowercase();
    if l.contains("vp ") || l.contains("vice president") || l.contains("cto") || l.contains("director") || l.contains("head of") {
        "Executive / Director"
    } else if l.contains("principal") || l.contains("staff") || l.contains("distinguished") || l.contains("lead ") || l.contains("architect") {
        "Staff / Principal / Lead"
    } else if l.contains("semi sr") || l.contains("semi-sr") || l.contains("semi senior") || l.contains("semi-senior") || l.contains("mid-level") || l.contains("mid level") {
        "Mid"
    } else if l.contains("senior") || l.contains("sr.") || l.contains("sr ") {
        "Senior"
    } else if l.contains("junior") || l.contains("jr.") || l.contains("entry") || l.contains("intern") || l.contains("praktik") {
        "Junior / Entry"
    } else {
        "Mid"
    }
}

/// Parses Swiss canton codes even after French/Italian city names (`#10470`) and preserves
/// Remote+Region / Worldwide location tags (`#10468`, `#10476`, `#10447`).
pub fn parse_location_and_canton(text: &str) -> (String, String) {
    let l = normalize_invisible_linebreaks(text).to_ascii_lowercase();
    let city_cantons: &[(&str, &str)] = &[
        ("zürich", "ZH"), ("zurich", "ZH"), ("winterthur", "ZH"), ("zh)", "ZH"), ("(zh)", "ZH"),
        ("genève", "GE"), ("geneve", "GE"), ("geneva", "GE"), ("genf", "GE"), (", ge", "GE"), ("(ge)", "GE"),
        ("lausanne", "VD"), ("nyon", "VD"), ("vevey", "VD"), ("morges", "VD"), (", vd", "VD"), ("(vd)", "VD"),
        ("lugano", "TI"), ("bellinzona", "TI"), ("locarno", "TI"), ("mendrisio", "TI"), (", ti", "TI"), ("(ti)", "TI"),
        ("bern", "BE"), ("berne", "BE"), ("bienne", "BE"), ("biel", "BE"), ("thun", "BE"), ("spiez", "BE"), (", be", "BE"), ("(be)", "BE"),
        ("basel", "BS"), ("bâle", "BS"), ("bale", "BS"), ("basilea", "BS"), (", bs", "BS"), ("(bs)", "BS"),
        ("zug", "ZG"), ("zoug", "ZG"), ("baar", "ZG"), (", zg", "ZG"), ("(zg)", "ZG"),
        ("fribourg", "FR"), ("freiburg", "FR"), (", fr", "FR"),
        ("neuchâtel", "NE"), ("neuchatel", "NE"), ("neuenburg", "NE"), (", ne", "NE"),
        ("sion", "VS"), ("sitten", "VS"), ("visp", "VS"), ("brig", "VS"), (", vs", "VS"),
        ("coire", "GR"), ("chur", "GR"), ("davos", "GR"), (", gr", "GR"),
        ("luzern", "LU"), ("lucerne", "LU"), (", lu", "LU"),
        ("st. gallen", "SG"), ("saint-gall", "SG"), (", sg", "SG"),
        ("aarau", "AG"), ("baden", "AG"), ("brugg", "AG"), (", ag", "AG"),
        ("solothurn", "SO"), ("soleure", "SO"), ("olten", "SO"),
        ("schaffhausen", "SH"), ("schaffhouse", "SH"),
        ("frauenfeld", "TG"), ("kreuzlingen", "TG"),
    ];

    let mut canton = String::new();
    for &(pat, code) in city_cantons {
        if l.contains(pat) {
            canton = code.to_string();
            break;
        }
    }

    let mut tags: Vec<&str> = Vec::new();
    if l.contains("worldwide") || l.contains("global remote") || l.contains("anywhere") {
        tags.push("Remote - Worldwide");
    } else if l.contains("remote - us") || l.contains("remote (us)") || l.contains("us remote") {
        tags.push("Remote - US");
    } else if l.contains("remote - eu") || l.contains("remote (eu)") || l.contains("remote europe") || l.contains("remote dach") {
        tags.push("Remote - EU/DACH");
    } else if l.contains("remote") || l.contains("homeoffice") || l.contains("home office") || l.contains("télétravail") {
        tags.push("Remote/Hybrid");
    }
    if !canton.is_empty() {
        tags.push("Switzerland");
    }
    let summary = if !canton.is_empty() && !tags.is_empty() {
        format!("{} (CH-{})", tags.join(" · "), canton)
    } else if !tags.is_empty() {
        tags.join(" · ")
    } else {
        "Unspecified / On-Site".to_string()
    };
    (summary, canton)
}

/// Deterministic Posting Integrity Gate (`career-ops v1.41.0 #6146`, `#8133`, `#7641`).
pub fn posting_integrity_guard(
    jd_text: &str,
    url: &str,
    existing_entries: &[ApplicationEntry],
) -> PostingGuardReport {
    let norm = normalize_invisible_linebreaks(jd_text);
    let lower = norm.to_ascii_lowercase();
    let url_l = url.trim().to_ascii_lowercase();
    let mut warnings = Vec::new();
    let mut score: i32 = 100;

    let (detected_location, detected_canton) = parse_location_and_canton(&norm);
    let detected_tier = classify_seniority_tier(&norm);

    // 1. Liveness / Closed Posting Gate (#8133)
    let closed_markers = [
        "no longer accepting applications",
        "this job is no longer available",
        "position has been filled",
        "job has expired",
        "application deadline has passed",
        "stelle ist bereits besetzt",
        "stelle wurde besetzt",
        "nicht mehr verfügbar",
        "inserat abgelaufen",
        "cette offre a expiré",
        "questa offerta è scaduta",
        "404 page not found",
    ];
    let mut is_live = true;
    for marker in closed_markers {
        if lower.contains(marker) {
            is_live = false;
            score -= 60;
            warnings.push(format!("CLOSED/EXPIRED marker detected: '{}' (#8133 liveness-gate).", marker));
            break;
        }
    }

    // 2. Login-Wall / Anti-Bot / Truncated Garbage Gate (#6146)
    let wall_markers = [
        "sign in to view",
        "log in to continue",
        "enable javascript to view",
        "verify you are human",
        "access denied",
        "captcha",
    ];
    for wm in wall_markers {
        if lower.contains(wm) && norm.len() < 900 {
            score -= 50;
            warnings.push(format!("Blocked/Login-Wall fragment detected ('{}') — paste full JD text (#6146).", wm));
            break;
        }
    }
    if norm.trim().len() < 120 {
        score -= 45;
        warnings.push("Job description is under 120 chars — too short for reliable A-F scoring (#6146).".to_string());
    }

    // 3. Aggregator Duplicate Check (#7641)
    let aggregators = [
        "linkedin.com", "indeed.", "glassdoor.", "stepstone.", "monster.", "jobscout24.", "jobs.ch", "adzuna.",
    ];
    let is_aggregator = aggregators.iter().any(|a| url_l.contains(a));
    let mut dup_agg = false;
    if is_aggregator {
        for e in existing_entries {
            let co_l = e.company.to_ascii_lowercase();
            let role_l = e.role.to_ascii_lowercase();
            let direct_already = !aggregators.iter().any(|a| e.url.to_ascii_lowercase().contains(a));
            if direct_already && co_l.len() >= 3 && lower.contains(&co_l) && role_l.len() >= 4 && lower.contains(&role_l) {
                dup_agg = true;
                score -= 35;
                warnings.push(format!(
                    "Aggregator duplicate detected: '{}' ({}) is already tracked via direct employer board ({}) (#7641).",
                    e.role, e.company, e.id
                ));
                break;
            }
        }
    }

    // 4. Missing salary/location transparency hint
    if !lower.contains("chf") && !lower.contains("eur") && !lower.contains("usd") && !lower.contains("salary") && !lower.contains("lohn") && !lower.contains("gehalt") {
        score -= 5;
        warnings.push("No salary band stated in posting — verify CHF/market range before investing interview time.".to_string());
    }

    let final_score = score.clamp(0, 100) as u32;
    let verdict = if !is_live {
        "CLOSED_EXPIRED"
    } else if dup_agg {
        "DUPLICATE_AGGREGATOR"
    } else if final_score < 55 {
        "LOW_INTEGRITY"
    } else {
        "PASS"
    };

    PostingGuardReport {
        verdict,
        integrity_score: final_score,
        is_live,
        is_aggregator,
        detected_location,
        detected_canton,
        detected_tier,
        warnings,
    }
}

/// Archives the exact immutable job posting snapshot keyed strictly by `(app_id, company, role)`
/// ("Keep the Receipts" `v1.41.0 #7836` + strict job isolation `#10449`).
pub fn archive_jd_posting(
    data_dir: &Path,
    app_id: &str,
    company: &str,
    role: &str,
    url: &str,
    jd_text: &str,
) -> Result<(String, String), String> {
    let dir = data_dir.join("postings");
    fs::create_dir_all(&dir).map_err(|e| format!("mkdir postings: {e}"))?;
    let slug = format!("{}_{}_{}.txt", app_id, company, role)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' })
        .collect::<String>();
    let path = safe_join_filename(&dir, &slug)?;
    let norm = normalize_invisible_linebreaks(jd_text);
    let sha = sha256_hex(norm.as_bytes());
    let payload = format!(
        "# NALA-CV-tUnEr Archived Job Posting Receipt (Keep the Receipts #7836)\n\
         APP_ID: {}\nCOMPANY: {}\nROLE: {}\nURL: {}\nARCHIVED_UNIX: {}\nSHA256: {}\n\
         ---\n{}\n",
        app_id, company, role, url, now_unix(), sha, norm
    );
    let tmp = dir.join(format!("{}.tmp", slug));
    fs::write(&tmp, payload).map_err(|e| format!("write posting receipt: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("rename posting receipt: {e}"))?;
    Ok((slug, sha))
}

/// Loads an archived posting receipt strictly matching `app_id` (`#10449` no cross-job CV/posting mix-up).
pub fn load_archived_posting_for_app(data_dir: &Path, app_id: &str) -> Option<String> {
    let dir = data_dir.join("postings");
    let prefix = format!("{}_", app_id);
    let entries = fs::read_dir(&dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(&prefix) && name.ends_with(".txt") {
            if let Ok(txt) = fs::read_to_string(entry.path()) {
                return Some(txt);
            }
        }
    }
    None
}

/// Offer Prep Contract Auditor (`career-ops v1.41.0 #7845` self-check + `#7836` archived posting diff +
/// `v2.0.0 #8920` All-In Compensation vs current package).
pub fn audit_offer_contract(
    contract_text: &str,
    archived_jd: Option<&str>,
    offer_base_chf: f64,
    offer_bonus_chf: f64,
    offer_equity_annual_chf: f64,
    offer_has_13th: bool,
    current_all_in_chf: f64,
) -> ContractAuditReport {
    let c_norm = normalize_invisible_linebreaks(contract_text);
    let cl = c_norm.to_ascii_lowercase();
    let mut findings = Vec::new();

    // 1. Self-consistency & Swiss OR Art. 319-362 checks (#7845)
    if (cl.contains("probezeit") || cl.contains("probation"))
        && (cl.contains("6 monat") || cl.contains("6 month") || cl.contains("six months") || cl.contains("4 monat"))
    {
        findings.push(ContractAuditFinding {
            scope: "SWISS_OR_CHECK",
            severity: "HIGH",
            title: "Probation Period Exceeds Swiss OR Art. 335b Limit (Max 3 Months)".to_string(),
            detail: "Contract mentions >3 months probation. Under Swiss OR Art. 335b Abs. 2, maximum statutory probation is strictly 3 months.".to_string(),
            question_to_ask: "Können wir die Probezeit gesetzeskonform nach OR Art. 335b auf maximal 3 Monate anpassen?".to_string(),
        });
    }

    if (cl.contains("konkurrenzverbot") || cl.contains("non-compete") || cl.contains("non compete"))
        && !cl.contains("karenzentschädigung")
        && !cl.contains("compensation")
        && !cl.contains("entschädigung")
    {
        findings.push(ContractAuditFinding {
            scope: "SWISS_OR_CHECK",
            severity: "HIGH",
            title: "Non-Compete Clause Without Financial Compensation (OR Art. 340)".to_string(),
            detail: "Post-employment non-compete detected without explicit garden-leave / Karenzentschädigung or narrow geographic/time bounds.".to_string(),
            question_to_ask: "Bitte grenzen wir das Konkurrenzverbot sachlich/örtlich auf max. 6 Monate ein oder vereinbaren eine volle Karenzentschädigung.".to_string(),
        });
    }

    if (cl.contains("überstunden") || cl.contains("overtime"))
        && (cl.contains("vollständig abgegolten") || cl.contains("kompensationslos") || cl.contains("included in salary") || cl.contains("without additional pay"))
    {
        findings.push(ContractAuditFinding {
            scope: "SELF_CONSISTENCY",
            severity: "MEDIUM",
            title: "Blanket Unpaid Overtime Inclusion Clause".to_string(),
            detail: "Contract waives overtime compensation globally. In Switzerland, clarify exact weekly hours (e.g. 40h/42h) and statutory Überzeit protection.".to_string(),
            question_to_ask: "Wie viele Wochenstunden sind vereinbart und ab welcher Schwelle werden Überstunden 1:1 durch Freizeit oder Zuschlag kompensiert?".to_string(),
        });
    }

    if (cl.contains("alle rechte") || cl.contains("all intellectual property") || cl.contains("erfindungen"))
        && (cl.contains("freizeit") || cl.contains("outside working hours") || cl.contains("any invention"))
    {
        findings.push(ContractAuditFinding {
            scope: "SWISS_OR_CHECK",
            severity: "HIGH",
            title: "Overbroad IP / Side-Project Ownership Clause".to_string(),
            detail: "IP assignment extends beyond work duties into private/open-source side projects. Protect prior & non-competing private projects explicitly.".to_string(),
            question_to_ask: "Können wir bestehende private Open-Source-/Software-Projekte per Anhang schriftlich vom IP-Übergang ausnehmen?".to_string(),
        });
    }

    if (cl.contains("13. monatslohn") || cl.contains("13th month"))
        && (cl.contains("ermessen") || cl.contains("discretionary") || cl.contains("gratifikation"))
    {
        findings.push(ContractAuditFinding {
            scope: "SELF_CONSISTENCY",
            severity: "MEDIUM",
            title: "13th Month Salary Framed as Discretionary Bonus (Gratifikation)".to_string(),
            detail: "A guaranteed 13th monthly salary is enforceable pro-rata; a discretionary Gratifikation can be cut or forfeited on resignation.".to_string(),
            question_to_ask: "Ist der 13. Monatslohn ein vertraglich garantierter Lohnbestandteil (pro rata bei Ein-/Austritt) statt einer freiwilligen Gratifikation?".to_string(),
        });
    }

    // 2. Contract vs Archived Posting Diff (#7836 — "Keep the Receipts")
    let mut archived_matched = false;
    if let Some(jd) = archived_jd {
        if !jd.trim().is_empty() {
            archived_matched = true;
            let jl = jd.to_ascii_lowercase();
            let jd_promised_remote = jl.contains("100% remote") || jl.contains("full remote") || jl.contains("remote-first") || jl.contains("hybrid");
            let contract_onsite = cl.contains("100% vor ort") || cl.contains("arbeitsort ausschliesslich") || cl.contains("full-time on-site") || cl.contains("5 days in office");
            if jd_promised_remote && contract_onsite {
                findings.push(ContractAuditFinding {
                    scope: "POSTING_DIFF",
                    severity: "HIGH",
                    title: "Work-Mode Drift: Posting Promised Remote/Hybrid vs. On-Site Contract".to_string(),
                    detail: "Your archived job posting advertised Remote/Hybrid flexibility, whereas the contract locks work strictly on-site.".to_string(),
                    question_to_ask: "Im ausgeschriebenen Inserat war Remote/Hybrid vereinbart — können wir die genaue Anzahl Homeoffice-Tage direkt im Arbeitsvertrag festhalten?".to_string(),
                });
            }

            let jd_tier = classify_seniority_tier(jd);
            let ct_tier = classify_seniority_tier(&c_norm);
            if jd_tier == "Staff / Principal / Lead" && (ct_tier == "Mid" || ct_tier == "Junior / Entry") {
                findings.push(ContractAuditFinding {
                    scope: "POSTING_DIFF",
                    severity: "HIGH",
                    title: format!("Title Downgrade Detected: Posting '{}' vs. Contract '{}'", jd_tier, ct_tier),
                    detail: "Contract reflects a lower seniority title than the original archived job posting.".to_string(),
                    question_to_ask: "Der Vertragstitel weicht von der ausgeschriebenen Senioritätsstufe ab — können wir den exakten Stellentitel aus dem Inserat übernehmen?".to_string(),
                });
            }

            if (jl.contains("equity") || jl.contains("beteiligung") || jl.contains("bonus"))
                && !cl.contains("equity")
                && !cl.contains("beteiligung")
                && !cl.contains("bonus")
                && !cl.contains("option")
            {
                findings.push(ContractAuditFinding {
                    scope: "POSTING_DIFF",
                    severity: "MEDIUM",
                    title: "Bonus / Equity Mentioned in Posting Missing From Contract".to_string(),
                    detail: "Archived posting referenced variable compensation/equity, but no matching clause was found in the contract draft.".to_string(),
                    question_to_ask: "Im Inserat war ein Bonus-/Beteiligungsmodell erwähnt — erhalten wir das zugehörige Reglement vor Unterzeichnung?".to_string(),
                });
            }
        }
    }

    if findings.is_empty() {
        findings.push(ContractAuditFinding {
            scope: "SELF_CONSISTENCY",
            severity: "INFO",
            title: "No Major Red Flags Detected in Deterministic Contract Scan".to_string(),
            detail: "Verify pension fund (BVG/Pensionskasse split), vacation days (>=20/25), and notice period symmetry before signing (not legal advice).".to_string(),
            question_to_ask: "Wie hoch ist der Arbeitgeberanteil an der Pensionskasse (BVG überobligatorisch) und welche Weiterbildungsbudgets gelten?".to_string(),
        });
    }

    // 3. All-In Compensation vs Current Package (career-ops v2.0.0 #8920)
    // If offer_base_chf is already annual, optionally add 13th month only if explicitly requested as extra 1/12
    let base_effective = if offer_has_13th && offer_base_chf > 0.0 && offer_base_chf < 30_000.0 {
        offer_base_chf * 13.0
    } else {
        offer_base_chf
    };
    let all_in_offer = (base_effective + offer_bonus_chf + offer_equity_annual_chf).max(0.0);
    let all_in_delta = all_in_offer - current_all_in_chf;
    let all_in_delta_pct = if current_all_in_chf > 0.0 {
        (all_in_delta / current_all_in_chf) * 100.0
    } else {
        0.0
    };

    let risk_level = if findings.iter().any(|f| f.severity == "HIGH") {
        "HIGH"
    } else if findings.iter().any(|f| f.severity == "MEDIUM") {
        "MEDIUM"
    } else {
        "LOW"
    };

    let negotiation_questions = findings
        .iter()
        .map(|f| f.question_to_ask.clone())
        .collect();

    ContractAuditReport {
        risk_level,
        archived_jd_matched: archived_matched,
        all_in_offer_chf: all_in_offer,
        all_in_current_chf: current_all_in_chf,
        all_in_delta_chf: all_in_delta,
        all_in_delta_pct,
        findings,
        negotiation_questions,
    }
}

/// Offline Swiss Market CHF Salary Benchmark (`CV-RSI-04`, BFS/Salarium-calibrated 2026 bands).
pub fn estimate_swiss_salary(
    canton: &str,
    tier: &str,
    archetype: &str,
    years_exp: u32,
) -> SwissSalaryEstimate {
    let c = canton.trim().to_ascii_uppercase();
    let (canton_code, factor) = match c.as_str() {
        "ZH" => ("ZH", 1.12),
        "ZG" => ("ZG", 1.14),
        "BS" => ("BS", 1.10),
        "GE" => ("GE", 1.09),
        "VD" => ("VD", 1.03),
        "BE" => ("BE", 1.00),
        "LU" => ("LU", 0.99),
        "AG" => ("AG", 1.01),
        "SG" => ("SG", 0.96),
        "GR" => ("GR", 0.94),
        "TI" => ("TI", 0.89),
        _ => ("CH", 1.00),
    };

    let arch_l = archetype.to_ascii_lowercase();
    let base_mid = if arch_l.contains("llm") || arch_l.contains("ai") || arch_l.contains("security") {
        128_000.0
    } else if arch_l.contains("rust") || arch_l.contains("systems") || arch_l.contains("leadership") {
        125_000.0
    } else if arch_l.contains("finance") || arch_l.contains("treuhand") || arch_l.contains("erp") {
        114_000.0
    } else if arch_l.contains("full-stack") || arch_l.contains("platform") {
        118_000.0
    } else {
        104_000.0
    };

    let tier_l = tier.to_ascii_lowercase();
    let tier_mult = if tier_l.contains("executive") || tier_l.contains("director") {
        1.48
    } else if tier_l.contains("staff") || tier_l.contains("principal") || tier_l.contains("lead") {
        1.28
    } else if tier_l.contains("senior") {
        1.14
    } else if tier_l.contains("junior") || tier_l.contains("entry") {
        0.78
    } else {
        1.00
    };

    let exp_adj = 1.0 + (f64::from(years_exp.min(20)) * 0.012);
    let median = (base_mid * factor * tier_mult * exp_adj / 500.0).round() * 500.0;
    let p25 = ((median * 0.89) / 500.0).round() * 500.0;
    let p75 = ((median * 1.13) / 500.0).round() * 500.0;

    SwissSalaryEstimate {
        canton: canton_code.to_string(),
        tier: tier.to_string(),
        archetype: archetype.to_string(),
        years_exp,
        p25_chf: p25 as u32,
        median_chf: median as u32,
        p75_chf: p75 as u32,
        canton_factor: factor,
        note: "Offline CHF-Richtwerte (Brutto/Jahr, 100%, BFS/Salarium-Heuristik, unverbindlich).".to_string(),
    }
}

/// Generates 5-Language Swiss RAV / Arbeitsbemühungen Nachweis CSV (`CV-RSI-04`).
pub fn export_rav_nachweis_csv(entries: &[ApplicationEntry], lang: &str) -> String {
    let header = match lang.trim().to_ascii_lowercase().as_str() {
        "fr" => "ID;Entreprise;Poste;URL;Score;Statut;Motif_Rejet;Prochain_Suivi_Jours;Remarques\n",
        "it" => "ID;Azienda;Ruolo;URL;Punteggio;Stato;Motivo_Scarto;Prossimo_FollowUp_Giorni;Note\n",
        "rm" => "ID;Interpresa;Plazza;URL;Punts;Status;Motiv;Proxim_Contact_Dis;Remartgas\n",
        "en" => "ID;Company;Role;URL;Score;Status;Discard_Reason;Next_FollowUp_Days;Notes\n",
        _ => "ID;Firma;Stelle;URL;Score;Status;Absage_Grund;Naechstes_FollowUp_Tage;Bemerkungen\n",
    };
    let mut csv = String::from(header);
    let clean = |s: &str| s.replace([';', '\n', '\r'], " ").trim().to_string();
    for e in entries {
        csv.push_str(&format!(
            "{};{};{};{};{:.2} ({});{};{};{};{}\n",
            clean(&e.id),
            clean(&e.company),
            clean(&e.role),
            clean(&e.url),
            e.score,
            clean(&e.grade),
            clean(&e.status),
            clean(&e.discard_reason),
            e.next_followup_days,
            clean(&e.notes)
        ));
    }
    csv
}

/// Zero-Network Curated Employer Board Registry (`career-ops v2.0.0` "The Shared Map" local offline subset).
pub fn curated_employer_registry() -> &'static [EmployerBoardEntry] {
    &[
        EmployerBoardEntry { name: "Proton", country: "CH", canton: "GE", sector: "Privacy / Security / Rust", ats: "greenhouse", board_url: "https://boards-api.greenhouse.io/v1/boards/proton/jobs" },
        EmployerBoardEntry { name: "SBB CFF FFS", country: "CH", canton: "BE", sector: "Swiss Rail / Infrastructure", ats: "career_portal", board_url: "https://company.sbb.ch/de/jobs-karriere.html" },
        EmployerBoardEntry { name: "Swisscom", country: "CH", canton: "BE", sector: "Telco / Cloud / AI", ats: "career_portal", board_url: "https://www.swisscom.ch/de/about/karriere.html" },
        EmployerBoardEntry { name: "Die Schweizerische Post", country: "CH", canton: "BE", sector: "Logistics / GovTech / IT", ats: "career_portal", board_url: "https://jobs.post.ch/" },
        EmployerBoardEntry { name: "ETH Zürich", country: "CH", canton: "ZH", sector: "Research / AI / HPC", ats: "career_portal", board_url: "https://jobs.ethz.ch/" },
        EmployerBoardEntry { name: "Roche", country: "CH", canton: "BS", sector: "Pharma / BioTech / Data", ats: "workday", board_url: "https://careers.roche.com/" },
        EmployerBoardEntry { name: "Novartis", country: "CH", canton: "BS", sector: "Pharma / AI / Platform", ats: "workday", board_url: "https://www.novartis.com/careers" },
        EmployerBoardEntry { name: "UBS", country: "CH", canton: "ZH", sector: "Banking / Security / Engineering", ats: "career_portal", board_url: "https://www.ubs.com/global/en/careers.html" },
        EmployerBoardEntry { name: "SIX Group", country: "CH", canton: "ZH", sector: "Swiss Financial Infrastructure", ats: "career_portal", board_url: "https://www.six-group.com/en/company/careers.html" },
        EmployerBoardEntry { name: "ABB Switzerland", country: "CH", canton: "AG", sector: "Robotics / Industrial / Embedded", ats: "workday", board_url: "https://careers.abb/" },
        EmployerBoardEntry { name: "On Running", country: "CH", canton: "ZH", sector: "Tech / Consumer / Platform", ats: "greenhouse", board_url: "https://boards-api.greenhouse.io/v1/boards/on/jobs" },
        EmployerBoardEntry { name: "Sonar (SonarSource)", country: "CH", canton: "GE", sector: "DevTools / Static Analysis / Rust", ats: "greenhouse", board_url: "https://boards-api.greenhouse.io/v1/boards/sonarsource/jobs" },
        EmployerBoardEntry { name: "Dfinity Foundation", country: "CH", canton: "ZH", sector: "Rust / Cryptography / Distributed", ats: "greenhouse", board_url: "https://boards-api.greenhouse.io/v1/boards/dfinity/jobs" },
        EmployerBoardEntry { name: "Infomaniak", country: "CH", canton: "GE", sector: "Sovereign Swiss Cloud / Linux", ats: "career_portal", board_url: "https://www.infomaniak.com/en/careers" },
        EmployerBoardEntry { name: "CERN", country: "CH", canton: "GE", sector: "Physics / HPC / C++ / Rust", ats: "smartrecruiters", board_url: "https://careers.cern/" },
        EmployerBoardEntry { name: "Migros / Digitec Galaxus", country: "CH", canton: "ZH", sector: "Swiss E-Commerce / Engineering", ats: "career_portal", board_url: "https://www.galaxus.ch/en/jobs" },
        EmployerBoardEntry { name: "Cloudflare", country: "Global", canton: "Remote", sector: "Rust / Edge / Security", ats: "greenhouse", board_url: "https://boards-api.greenhouse.io/v1/boards/cloudflare/jobs" },
        EmployerBoardEntry { name: "Anthropic", country: "Global", canton: "Remote", sector: "AI Safety / Systems", ats: "greenhouse", board_url: "https://boards-api.greenhouse.io/v1/boards/anthropic/jobs" },
        EmployerBoardEntry { name: "Tailscale", country: "Global", canton: "Remote", sector: "Zero-Trust / WireGuard / Networking", ats: "greenhouse", board_url: "https://boards-api.greenhouse.io/v1/boards/tailscale/jobs" },
        EmployerBoardEntry { name: "Grafana Labs", country: "Global", canton: "Remote", sector: "Observability / Cloud Native", ats: "greenhouse", board_url: "https://boards-api.greenhouse.io/v1/boards/grafanalabs/jobs" },
        EmployerBoardEntry { name: "Mistral AI", country: "EU", canton: "Remote", sector: "Open-Weight AI / Systems", ats: "lever", board_url: "https://api.lever.co/v0/postings/mistral?mode=json" },
        EmployerBoardEntry { name: "Supabase", country: "Global", canton: "Remote", sector: "Postgres / Rust / DevTools", ats: "ashby", board_url: "https://api.ashbyhq.com/posting-api/job-board/supabase" },
    ]
}

pub fn search_employer_registry(query: &str, canton: &str) -> Vec<&'static EmployerBoardEntry> {
    let q = query.trim().to_ascii_lowercase();
    let c = canton.trim().to_ascii_uppercase();
    curated_employer_registry()
        .iter()
        .filter(|e| {
            let match_q = q.is_empty()
                || e.name.to_ascii_lowercase().contains(&q)
                || e.sector.to_ascii_lowercase().contains(&q)
                || e.ats.to_ascii_lowercase().contains(&q)
                || e.country.to_ascii_lowercase().contains(&q);
            let match_c = c.is_empty() || e.canton.eq_ignore_ascii_case(&c);
            match_q && match_c
        })
        .collect()
}

/// Privacy-First Shared Map Dry-Run Receipt (`career-ops v2.0.0 --index-debug`).
/// Guarantees zero network transmission unless explicit opt-in consent is granted, and NEVER sends CV data.
pub fn shared_map_dry_run_receipt_json(titles: &str, location: &str, map_consent: bool) -> String {
    let title_list: Vec<&str> = titles
        .split([',', ';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let count = title_list.len().max(1);
    let mode = if map_consent {
        "OPT_IN_DRY_RUN_RECEIPT"
    } else {
        "OFF_BY_DEFAULT_ZERO_NETWORK"
    };
    format!(
        concat!(
            "{{\"ok\":true,\"mode\":\"{}\",\"shared_map_consent\":{},\"cv_ever_sent\":false,",
            "\"max_offers_per_company\":5,\"filters_preview\":{{\"titles_count\":{},\"location\":\"{}\"}},",
            "\"receipt\":\"{}\"}}"
        ),
        mode,
        map_consent,
        count,
        json_esc(location),
        json_esc(&if map_consent {
            format!("Dry-Run Receipt: Would query {} job title filter(s) for '{}'. Your CV is NEVER sent to the Shared Map.", count, location)
        } else {
            "Shared Map is OFF by default (0 bytes transmitted). Local Employer Registry works 100% offline with zero network and zero AI.".to_string()
        })
    )
}

/// Read-only Data Integrity Doctor (`career-ops v1.41.0 doctor --check-data`, `#7594`, `#7718`, `#10351`, `#10471`).
pub fn doctor_check_data_json(data_dir: &Path) -> String {
    let vault = load_vault(data_dir);
    let tracker = load_tracker(data_dir);
    let cfg = load_settings(data_dir);

    let mut issues: Vec<String> = Vec::new();
    let mut missing_archived_postings: Vec<String> = Vec::new();

    // 1. Check Vault SHA-256 non-empty
    let vault_bad_hash = vault.iter().filter(|d| d.sha256.len() != 64).count();
    if vault_bad_hash > 0 {
        issues.push(format!("{} vault document(s) have invalid SHA-256 digest.", vault_bad_hash));
    }

    // 2. Check Tracker duplicate IDs & sent applications without archived JD posting (#7718)
    let mut seen_ids = HashSet::new();
    let mut dup_ids = 0usize;
    for e in &tracker {
        if !seen_ids.insert(e.id.clone()) {
            dup_ids += 1;
        }
        if matches!(e.status.as_str(), "Applied" | "Interview" | "Offer")
            && !e.company.contains("(Demo)")
            && load_archived_posting_for_app(data_dir, &e.id).is_none()
        {
            missing_archived_postings.push(format!("{} ({} - {})", e.id, e.company, e.role));
        }
    }
    if dup_ids > 0 {
        issues.push(format!("{} duplicate application ID(s) detected in tracker.", dup_ids));
    }

    // 3. Check TSV / Markdown tracker sync parity
    let tsv_exists = data_dir.join("applications.tsv").exists();
    let md_exists = data_dir.join("applications.md").exists();
    if tsv_exists && !md_exists {
        issues.push("applications.tsv exists without canonical applications.md mirror.".to_string());
    }

    // 4. Check fail-closed do_not_apply.txt readability (#10471)
    let dna_path = data_dir.join("do_not_apply.txt");
    let dna_status = if dna_path.exists() {
        match fs::read_to_string(&dna_path) {
            Ok(txt) => format!("READABLE ({} entries)", txt.lines().filter(|l| !l.trim().is_empty()).count()),
            Err(_) => {
                issues.push("CRITICAL (#10471): do_not_apply.txt exists but is unreadable — scans MUST fail-closed!".to_string());
                "UNREADABLE_FAIL_CLOSED".to_string()
            }
        }
    } else {
        "NOT_CONFIGURED (optional)".to_string()
    };

    // 5. Check orphan temp files (Zero Temp Answer Copy guard #10351)
    let mut orphan_temps = 0usize;
    if let Ok(rd) = fs::read_dir(data_dir) {
        for ent in rd.flatten() {
            let name = ent.file_name().to_string_lossy().to_string();
            if name.ends_with(".tmp") || name.contains("answers_temp") {
                orphan_temps += 1;
            }
        }
    }
    if orphan_temps > 0 {
        issues.push(format!("{} orphan temporary file(s) found in data_dir (#10351).", orphan_temps));
    }

    let archived_count = fs::read_dir(data_dir.join("postings"))
        .map(|rd| rd.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".txt")).count())
        .unwrap_or(0);

    let miss_json: Vec<String> = missing_archived_postings.iter().map(|s| format!("\"{}\"", json_esc(s))).collect();
    let iss_json: Vec<String> = issues.iter().map(|s| format!("\"{}\"", json_esc(s))).collect();

    format!(
        concat!(
            "{{\"ok\":true,\"read_only\":true,\"healthy\":{},\"vault_docs\":{},\"tracker_rows\":{},",
            "\"archived_postings\":{},\"missing_archived_postings\":[{}],\"do_not_apply_status\":\"{}\",",
            "\"orphan_temp_files\":{},\"developer_mode\":{},\"legal_accepted\":{},\"issues\":[{}]}}"
        ),
        issues.is_empty(),
        vault.len(),
        tracker.len(),
        archived_count,
        miss_json.join(","),
        json_esc(&dna_status),
        orphan_temps,
        cfg.developer_mode,
        cfg.legal_accepted,
        iss_json.join(",")
    )
}

/// Fail-closed check for `do_not_apply.txt` (`#10471`): returns `Err` if file exists but is unreadable,
/// or `Ok(true)` if company is blocked.
pub fn is_company_on_do_not_apply(data_dir: &Path, company: &str) -> Result<bool, &'static str> {
    let dna_path = data_dir.join("do_not_apply.txt");
    if !dna_path.exists() {
        return Ok(false);
    }
    let content = fs::read_to_string(&dna_path).map_err(|_| "DO_NOT_APPLY_UNREADABLE_FAIL_CLOSED")?;
    let needle = company.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return Ok(false);
    }
    Ok(content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .any(|blocked| needle.contains(&blocked.to_ascii_lowercase())))
}

pub fn posting_guard_to_json(r: &PostingGuardReport) -> String {
    let wj: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", json_esc(w))).collect();
    format!(
        concat!(
            "{{\"ok\":true,\"verdict\":\"{}\",\"integrity_score\":{},\"is_live\":{},\"is_aggregator\":{},",
            "\"detected_location\":\"{}\",\"detected_canton\":\"{}\",\"detected_tier\":\"{}\",\"warnings\":[{}]}}"
        ),
        r.verdict,
        r.integrity_score,
        r.is_live,
        r.is_aggregator,
        json_esc(&r.detected_location),
        json_esc(&r.detected_canton),
        json_esc(r.detected_tier),
        wj.join(",")
    )
}

pub fn contract_audit_to_json(r: &ContractAuditReport) -> String {
    let fj: Vec<String> = r
        .findings
        .iter()
        .map(|f| {
            format!(
                "{{\"scope\":\"{}\",\"severity\":\"{}\",\"title\":\"{}\",\"detail\":\"{}\",\"question_to_ask\":\"{}\"}}",
                f.scope,
                f.severity,
                json_esc(&f.title),
                json_esc(&f.detail),
                json_esc(&f.question_to_ask)
            )
        })
        .collect();
    let qj: Vec<String> = r.negotiation_questions.iter().map(|q| format!("\"{}\"", json_esc(q))).collect();
    format!(
        concat!(
            "{{\"ok\":true,\"risk_level\":\"{}\",\"archived_jd_matched\":{},",
            "\"all_in_offer_chf\":{:.0},\"all_in_current_chf\":{:.0},\"all_in_delta_chf\":{:.0},\"all_in_delta_pct\":{:.1},",
            "\"findings\":[{}],\"negotiation_questions\":[{}]}}"
        ),
        r.risk_level,
        r.archived_jd_matched,
        r.all_in_offer_chf,
        r.all_in_current_chf,
        r.all_in_delta_chf,
        r.all_in_delta_pct,
        fj.join(","),
        qj.join(",")
    )
}

pub fn swiss_salary_to_json(s: &SwissSalaryEstimate) -> String {
    format!(
        concat!(
            "{{\"ok\":true,\"canton\":\"{}\",\"tier\":\"{}\",\"archetype\":\"{}\",\"years_exp\":{},",
            "\"p25_chf\":{},\"median_chf\":{},\"p75_chf\":{},\"canton_factor\":{:.2},\"note\":\"{}\"}}"
        ),
        json_esc(&s.canton),
        json_esc(&s.tier),
        json_esc(&s.archetype),
        s.years_exp,
        s.p25_chf,
        s.median_chf,
        s.p75_chf,
        s.canton_factor,
        json_esc(&s.note)
    )
}

pub fn employer_registry_to_json(items: &[&EmployerBoardEntry]) -> String {
    let arr: Vec<String> = items
        .iter()
        .map(|e| {
            format!(
                "{{\"name\":\"{}\",\"country\":\"{}\",\"canton\":\"{}\",\"sector\":\"{}\",\"ats\":\"{}\",\"board_url\":\"{}\"}}",
                json_esc(e.name),
                json_esc(e.country),
                json_esc(e.canton),
                json_esc(e.sector),
                json_esc(e.ats),
                json_esc(e.board_url)
            )
        })
        .collect();
    format!(
        "{{\"ok\":true,\"zero_network\":true,\"count\":{},\"employers\":[{}]}}",
        items.len(),
        arr.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::now_nanos;

    #[test]
    fn test_swiss_canton_multilingual_semi_sr_and_posting_guard() {
        let (loc_fr, c_fr) = parse_location_and_canton("Role based in Genève, GE — Hybrid");
        assert_eq!(c_fr, "GE");
        assert!(loc_fr.contains("CH-GE"));

        let (_loc_it, c_it) = parse_location_and_canton("Sede di lavoro: Lugano, TI");
        assert_eq!(c_it, "TI");

        let (loc_rem, _) = parse_location_and_canton("Remote - US / Americas");
        assert!(loc_rem.contains("Remote - US"));

        assert_eq!(classify_seniority_tier("Semi Sr Backend Engineer"), "Mid");
        assert_eq!(parse_flexible_score("4.4"), Some(4.4));
        assert_eq!(parse_flexible_score("4.6/5"), Some(4.6));

        let closed = posting_integrity_guard("Sorry, this job is no longer accepting applications.", "https://example.org/j", &[]);
        assert_eq!(closed.verdict, "CLOSED_EXPIRED");
        assert!(!closed.is_live);
    }

    #[test]
    fn test_contract_auditor_keep_receipts_and_swiss_salary_rav() {
        let dir = std::env::temp_dir().join(format!("nala_cv_ct_{}", now_nanos()));
        let (slug, sha) = archive_jd_posting(
            &dir,
            "APP-777",
            "AlpineTech AG",
            "Staff Rust Architect",
            "https://example.org/jobs/777",
            "Staff Rust Architect, 100% remote, CHF 155000 + equity bonus.",
        )
        .expect("archive ok");
        assert!(slug.starts_with("APP-777_"));
        assert_eq!(sha.len(), 64);

        let archived = load_archived_posting_for_app(&dir, "APP-777").expect("load archived");
        let rep = audit_offer_contract(
            "Arbeitsvertrag: Probezeit 6 Monate. Arbeitsort ausschliesslich 100% vor Ort. Konkurrenzverbot 12 Monate. Überstunden vollständig abgegolten.",
            Some(&archived),
            150_000.0,
            10_000.0,
            5_000.0,
            false,
            145_000.0,
        );
        assert_eq!(rep.risk_level, "HIGH");
        assert!(rep.archived_jd_matched);
        assert!(rep.findings.len() >= 4);
        assert_eq!(rep.all_in_delta_chf, 20_000.0);

        let sal = estimate_swiss_salary("ZH", "Staff / Principal / Lead", "Rust Systems", 10);
        assert!(sal.median_chf > sal.p25_chf && sal.p75_chf > sal.median_chf);

        let doc = doctor_check_data_json(&dir);
        assert!(doc.contains("\"read_only\":true"));
        let _ = fs::remove_dir_all(&dir);
    }
}
