//! 18-Tool JSON-RPC 2.0 MCP Server (`--mcp` stdio & HTTP `/mcp`, `#![forbid(unsafe_code)]`, 0 Crates).
//!
//! Exposes every NALA-CV-tUnEr v3.0 capability natively to NALA, Antigravity, Codex, ZCode & OpenCode.

use crate::contract_swiss::{
    audit_offer_contract, contract_audit_to_json, doctor_check_data_json, estimate_swiss_salary,
    export_rav_nachweis_csv, load_archived_posting_for_app, posting_guard_to_json,
    posting_integrity_guard, swiss_salary_to_json,
};
use crate::engine::{
    analysis_to_json, analyze_interview_invite, build_generic_baseline_cv, check_verb_drift,
    detect_stock_cliches, evaluate_cv_against_jd, hr_coach_reply, recruiter_facing_filename,
    render_ats_cv_html, render_ats_cv_latex,
};
use crate::hal::{hal_report_to_json, scan_hal};
use crate::rsi_dream::{compile_multi_ide_prompt, dream_matrix_to_json};
use crate::security::{
    VERSION, allow_form_action, audit_directory_tree, extract_json_bool, extract_json_f64,
    extract_json_str, json_esc, sheriff_audit_text, validate_dmarc_headers,
    validate_loopback_bind,
};
use crate::tracker::{load_tracker, scan_public_ats_board, tracker_to_json};
use crate::vault::{default_data_dir, load_vault, search_evidence, vault_list_to_json};
use std::io::{BufRead, Write};
use std::path::Path;

pub const MCP_TOOL_NAMES: &[(&str, &str)] = &[
    ("cv_analyze", "Run 10-Dimension A-F Career-Ops evaluation, Evidence-Lock Matrix, HR-Risk Radar, HR-Debate & Cover Letter"),
    ("cv_evidence_search", "Search local Zero-Python Rust Evidence Vault (BM25 + char-trigram) for documentary CV proofs"),
    ("cv_verb_drift_check", "Detect verb-drift inflation between source CV and tailored CV bullets (career-ops #6630)"),
    ("cv_cliche_lint", "Detect stock AI/resume clichés and suggest concrete replacements (career-ops #6178)"),
    ("cv_render_export", "Render ATS-safe HTML/LaTeX CV with RenderLint, Interview Pack Safe Mode & recruiter filename"),
    ("cv_baseline_build", "Compile balanced Generic Baseline CV enriched with Vault proof links"),
    ("cv_invite_analyze", "Analyze interview invite for constraints (no AI, camera, ID, recording), classify panelists & draft email"),
    ("cv_hr_coach", "Consult NALA HR-Coach (live local Ollama/SwitchYard or deterministic offline Rust)"),
    ("cv_tracker_list", "List canonical application pipeline tracker with <48h ADHD urgency indicator"),
    ("cv_portal_scan", "Honest read-only public ATS board scanner (Greenhouse/Ashby/Lever) with robots.txt check"),
    ("cv_hal_scan", "Run NALA-HAL hardware & local 127.0.0.1 service scan with LLM-Fit recommendation"),
    ("cv_sheriff_audit", "Run sHeriFF CVE-2026-88061 / GHSA-x4g9 / GHSA-rm8h / Zero-PII / Prompt-Injection audit"),
    ("cv_dream_matrix", "Return Dream/REA/RSI Solution & Delta Matrix (CV-RSI-01..08)"),
    ("cv_prompt_compile", "Compile Multi-IDE Prompt (Codex/Antigravity/ZCode/OpenCode) with mandatory TheStandart footer"),
    ("cv_posting_guard", "Deterministic job posting integrity gate (closed/expired, login wall, aggregator dup, CH canton & Semi-Sr tier)"),
    ("cv_contract_audit", "Audit employment offer contract against Swiss OR, self-consistency, archived JD posting & all-in CHF compensation"),
    ("cv_doctor_check_data", "Read-only data integrity audit over local Vault, Tracker, archived JD postings & fail-closed do_not_apply list"),
    ("cv_swiss_salary_rav", "Offline Swiss CHF salary benchmark by canton/tier/archetype and 5-language RAV Nachweis CSV export"),
];

pub fn handle_mcp_jsonrpc(req_line: &str) -> String {
    let method = extract_json_str(req_line, "method");
    let id_str = extract_raw_id(req_line);

    match method.as_str() {
        "initialize" => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"nala-cv-tuner-rs\",\"version\":\"{}\"}}}}}}",
            id_str, VERSION
        ),
        "notifications/initialized" => String::new(),
        "tools/list" => {
            let tools: Vec<String> = MCP_TOOL_NAMES
                .iter()
                .map(|(n, d)| {
                    format!(
                        "{{\"name\":\"{}\",\"description\":\"{}\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{}}}}}}",
                        json_esc(n),
                        json_esc(d)
                    )
                })
                .collect();
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[{}]}}}}",
                id_str,
                tools.join(",")
            )
        }
        "tools/call" => {
            let tool_name = extract_json_str(req_line, "name");
            let data_dir = default_data_dir();
            let (is_err, payload) = dispatch_tool(&tool_name, req_line, &data_dir);
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"isError\":{},\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}]}}}}",
                id_str,
                is_err,
                json_esc(&payload)
            )
        }
        _ => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"Method not found: {}\"}}}}",
            id_str,
            json_esc(&method)
        ),
    }
}

fn dispatch_tool(name: &str, raw: &str, data_dir: &Path) -> (bool, String) {
    match name {
        "cv_analyze" => {
            let cv = extract_json_str(raw, "cv");
            let jd = extract_json_str(raw, "jd");
            let lang = {
                let l = extract_json_str(raw, "lang");
                if l.is_empty() { "de".to_string() } else { l }
            };
            let vault = load_vault(data_dir);
            let rep = evaluate_cv_against_jd(&cv, &jd, &vault, &lang);
            (false, analysis_to_json(&rep))
        }
        "cv_evidence_search" => {
            let query = extract_json_str(raw, "query");
            let vault = load_vault(data_dir);
            if query.is_empty() {
                (false, vault_list_to_json(&vault))
            } else {
                let hits = search_evidence(&vault, &query, 5);
                let arr: Vec<String> = hits
                    .iter()
                    .map(|h| {
                        format!(
                            "{{\"doc_id\":\"{}\",\"filename\":\"{}\",\"doc_type\":\"{}\",\"score\":{:.3},\"excerpt\":\"{}\"}}",
                            json_esc(&h.doc_id),
                            json_esc(&h.filename),
                            json_esc(&h.doc_type),
                            h.score,
                            json_esc(&h.excerpt)
                        )
                    })
                    .collect();
                (false, format!("{{\"ok\":true,\"hits\":[{}]}}", arr.join(",")))
            }
        }
        "cv_verb_drift_check" => {
            let src = extract_json_str(raw, "source_cv");
            let tail = extract_json_str(raw, "tailored_cv");
            let drifts = check_verb_drift(&src, &tail);
            let arr: Vec<String> = drifts
                .iter()
                .map(|d| {
                    format!(
                        "{{\"severity\":\"{}\",\"source_verb\":\"{}\",\"drifted_verb\":\"{}\",\"message\":\"{}\"}}",
                        json_esc(d.severity),
                        json_esc(&d.source_verb),
                        json_esc(&d.drifted_verb),
                        json_esc(&d.message)
                    )
                })
                .collect();
            (false, format!("{{\"ok\":true,\"drift_count\":{},\"findings\":[{}]}}", drifts.len(), arr.join(",")))
        }
        "cv_cliche_lint" => {
            let text = extract_json_str(raw, "text");
            let found = detect_stock_cliches(&text);
            let arr: Vec<String> = found
                .iter()
                .map(|c| format!("{{\"phrase\":\"{}\",\"hint\":\"{}\"}}", json_esc(&c.phrase), json_esc(c.replacement_hint)))
                .collect();
            (false, format!("{{\"ok\":true,\"cliche_count\":{},\"findings\":[{}]}}", found.len(), arr.join(",")))
        }
        "cv_render_export" => {
            let cv = extract_json_str(raw, "cv");
            let tpl = {
                let t = extract_json_str(raw, "template");
                if t.is_empty() { "Tech-Dense".to_string() } else { t }
            };
            let safe_mode = extract_json_bool(raw, "safe_interview_mode").unwrap_or(false);
            let fmt = extract_json_str(raw, "format");
            let fname = recruiter_facing_filename(
                &extract_json_str(raw, "candidate"),
                &extract_json_str(raw, "role"),
                &extract_json_str(raw, "company"),
                if fmt == "latex" { "tex" } else { "html" },
            );
            if fmt == "latex" {
                let tex = render_ats_cv_latex(&cv, safe_mode);
                (false, format!("{{\"ok\":true,\"filename\":\"{}\",\"latex\":\"{}\"}}", json_esc(&fname), json_esc(&tex)))
            } else {
                let (html, warnings) = render_ats_cv_html(&cv, &tpl, safe_mode, &[]);
                let wj: Vec<String> = warnings.iter().map(|w| format!("\"{}\"", json_esc(w))).collect();
                (false, format!("{{\"ok\":true,\"filename\":\"{}\",\"render_lint_warnings\":[{}],\"html_bytes\":{}}}", json_esc(&fname), wj.join(","), html.len()))
            }
        }
        "cv_baseline_build" => {
            let cv = extract_json_str(raw, "cv");
            let vault = load_vault(data_dir);
            let out = build_generic_baseline_cv(&cv, &vault);
            (false, format!("{{\"ok\":true,\"baseline_cv\":\"{}\"}}", json_esc(&out)))
        }
        "cv_invite_analyze" => {
            let inv = extract_json_str(raw, "invite_text");
            let res = analyze_interview_invite(&inv);
            let reqs: Vec<String> = res.requirements.iter().map(|s| format!("\"{}\"", json_esc(s))).collect();
            let pans: Vec<String> = res.panelists.iter().map(|(n, r)| format!("{{\"line\":\"{}\",\"role\":\"{}\"}}", json_esc(n), json_esc(r))).collect();
            (
                false,
                format!(
                    "{{\"ok\":true,\"requirements\":[{}],\"panelists\":[{}],\"clarification_email\":\"{}\"}}",
                    reqs.join(","),
                    pans.join(","),
                    json_esc(&res.clarification_email)
                ),
            )
        }
        "cv_hr_coach" => {
            let msg = extract_json_str(raw, "message");
            let cv = extract_json_str(raw, "cv");
            let jd = extract_json_str(raw, "jd");
            let lang = {
                let l = extract_json_str(raw, "lang");
                if l.is_empty() { "de".to_string() } else { l }
            };
            let (reply, backend) = hr_coach_reply(&msg, &cv, &jd, &lang);
            (false, format!("{{\"ok\":true,\"backend\":\"{}\",\"reply\":\"{}\"}}", json_esc(&backend), json_esc(&reply)))
        }
        "cv_tracker_list" => {
            let list = load_tracker(data_dir);
            (false, tracker_to_json(&list))
        }
        "cv_portal_scan" => {
            let company = extract_json_str(raw, "company");
            let url = extract_json_str(raw, "url");
            if url.is_empty() {
                (true, "{\"ok\":false,\"error\":\"Provide public ATS url (e.g. Greenhouse/Ashby/Lever JSON endpoint)\"}".to_string())
            } else {
                let item = scan_public_ats_board(if company.is_empty() { "Target" } else { &company }, "public_ats", &url);
                (
                    false,
                    format!(
                        "{{\"ok\":true,\"company\":\"{}\",\"status\":\"{}\",\"jobs_found\":{},\"sample_title\":\"{}\",\"detail\":\"{}\"}}",
                        json_esc(&item.company),
                        json_esc(item.status),
                        item.jobs_found,
                        json_esc(&item.sample_title),
                        json_esc(&item.detail)
                    ),
                )
            }
        }
        "cv_hal_scan" => (false, hal_report_to_json(&scan_hal())),
        "cv_sheriff_audit" => {
            let text = extract_json_str(raw, "text");
            let dir = extract_json_str(raw, "path");
            if !dir.is_empty() {
                let (files, py, issues) = audit_directory_tree(Path::new(&dir));
                let ij: Vec<String> = issues.iter().take(20).map(|s| format!("\"{}\"", json_esc(s))).collect();
                (false, format!("{{\"ok\":true,\"files_scanned\":{},\"python_files\":{},\"issue_count\":{},\"issues\":[{}]}}", files, py, issues.len(), ij.join(",")))
            } else {
                let (clean, findings) = sheriff_audit_text(&text);
                let fj: Vec<String> = findings.iter().map(|s| format!("\"{}\"", json_esc(s))).collect();
                let guards_ok = validate_loopback_bind("127.0.0.1").is_ok()
                    && validate_dmarc_headers(&[("Authentication-Results", "mx.example; dmarc=pass")], "mx.example").is_ok()
                    && allow_form_action("Enter", Some("HUMAN_2CLICK_SUBMIT_APPROVED")).is_err();
                (false, format!("{{\"ok\":true,\"sheriff_clean\":{},\"cve_guards_active\":{},\"findings\":[{}]}}", clean, guards_ok, fj.join(",")))
            }
        }
        "cv_dream_matrix" => (false, dream_matrix_to_json()),
        "cv_prompt_compile" => {
            let pid = {
                let s = extract_json_str(raw, "proposal_id");
                if s.is_empty() { "CV-RSI-01".to_string() } else { s }
            };
            let ide = {
                let s = extract_json_str(raw, "ide");
                if s.is_empty() { "antigravity".to_string() } else { s }
            };
            let prompt = compile_multi_ide_prompt(&pid, &ide);
            (false, format!("{{\"ok\":true,\"proposal_id\":\"{}\",\"ide\":\"{}\",\"prompt\":\"{}\"}}", json_esc(&pid), json_esc(&ide), json_esc(&prompt)))
        }
        "cv_posting_guard" => {
            let jd = extract_json_str(raw, "jd");
            let url = extract_json_str(raw, "url");
            let existing = load_tracker(data_dir);
            let rep = posting_integrity_guard(&jd, &url, &existing);
            (false, posting_guard_to_json(&rep))
        }
        "cv_contract_audit" => {
            let contract = extract_json_str(raw, "contract_text");
            let app_id = extract_json_str(raw, "app_id");
            let jd_inline = extract_json_str(raw, "archived_jd");
            let archived = if !jd_inline.trim().is_empty() {
                Some(jd_inline)
            } else if !app_id.trim().is_empty() {
                load_archived_posting_for_app(data_dir, &app_id)
            } else {
                None
            };
            let base = extract_json_f64(raw, "offer_base_chf").unwrap_or(0.0);
            let bonus = extract_json_f64(raw, "offer_bonus_chf").unwrap_or(0.0);
            let eq = extract_json_f64(raw, "offer_equity_annual_chf").unwrap_or(0.0);
            let has_13th = extract_json_bool(raw, "offer_has_13th").unwrap_or(false);
            let cur = extract_json_f64(raw, "current_all_in_chf").unwrap_or(0.0);
            let rep = audit_offer_contract(&contract, archived.as_deref(), base, bonus, eq, has_13th, cur);
            (false, contract_audit_to_json(&rep))
        }
        "cv_doctor_check_data" => (false, doctor_check_data_json(data_dir)),
        "cv_swiss_salary_rav" => {
            let mode = extract_json_str(raw, "mode");
            if mode.eq_ignore_ascii_case("rav_csv") {
                let lang = {
                    let l = extract_json_str(raw, "lang");
                    if l.is_empty() { "de".to_string() } else { l }
                };
                let csv = export_rav_nachweis_csv(&load_tracker(data_dir), &lang);
                (false, format!("{{\"ok\":true,\"lang\":\"{}\",\"rav_csv\":\"{}\"}}", json_esc(&lang), json_esc(&csv)))
            } else {
                let canton = {
                    let s = extract_json_str(raw, "canton");
                    if s.is_empty() { "BE".to_string() } else { s }
                };
                let tier = {
                    let s = extract_json_str(raw, "tier");
                    if s.is_empty() { "Senior".to_string() } else { s }
                };
                let arch = {
                    let s = extract_json_str(raw, "archetype");
                    if s.is_empty() { "Rust Systems".to_string() } else { s }
                };
                let yrs = extract_json_f64(raw, "years_exp").unwrap_or(7.0).clamp(0.0, 40.0) as u32;
                (false, swiss_salary_to_json(&estimate_swiss_salary(&canton, &tier, &arch, yrs)))
            }
        }
        _ => (true, format!("{{\"ok\":false,\"error\":\"Unknown MCP tool: {}\"}}", json_esc(name))),
    }
}

fn extract_raw_id(req: &str) -> String {
    let Some(pos) = req.find("\"id\"") else {
        return "null".to_string();
    };
    let rest = req[pos + 4..].trim_start();
    let Some(rest) = rest.strip_prefix(':') else {
        return "null".to_string();
    };
    let rest = rest.trim_start();
    if let Some(after_q) = rest.strip_prefix('"') {
        if let Some(end) = after_q.find('"') {
            return format!("\"{}\"", &after_q[..end]);
        }
    }
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(rest.len());
    if end == 0 {
        "null".to_string()
    } else {
        rest[..end].to_string()
    }
}

/// Runs the MCP JSON-RPC 2.0 server over `stdin`/`stdout` (1 JSON object per line).
pub fn run_mcp_stdio() -> Result<(), String> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(l) = line else {
            break;
        };
        let trimmed = l.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = handle_mcp_jsonrpc(trimmed);
        if !resp.is_empty() {
            writeln!(stdout, "{}", resp).map_err(|e| format!("stdout write: {e}"))?;
            let _ = stdout.flush();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_18_tools_initialize_list_and_call() {
        let init = handle_mcp_jsonrpc("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}");
        assert!(init.contains("\"nala-cv-tuner-rs\""));

        let list = handle_mcp_jsonrpc("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}");
        assert_eq!(MCP_TOOL_NAMES.len(), 18);
        assert!(list.contains("cv_verb_drift_check"));
        assert!(list.contains("cv_contract_audit"));
        assert!(list.contains("cv_doctor_check_data"));
        assert!(list.contains("cv_swiss_salary_rav"));
        assert!(list.contains("cv_prompt_compile"));

        let call = handle_mcp_jsonrpc("{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"cv_prompt_compile\",\"arguments\":{\"proposal_id\":\"CV-RSI-01\",\"ide\":\"zcode\"}}}");
        assert!(call.contains("\"isError\":false"));
        assert!(call.contains("TheStandart"));
    }
}
