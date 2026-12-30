//! Application Pipeline Tracker, Integrity Doctor & Honest Portal Scanner (`#![forbid(unsafe_code)]`).
//!
//! Replaces `merge-tracker.mjs`, `dedup-tracker.mjs`, `normalize-statuses.mjs`, `verify-pipeline.mjs`,
//! `followup-cadence.mjs`, `check-liveness.mjs`, and `scan.mjs` in 100% Pure Safe Rust (0 Crates, 0% Python):
//! - Canonical TSV + Markdown tracker (`applications.tsv` & `applications.md`)
//! - Atomic deduplication, status normalization, deadline `< 48h` urgency detection (for ADHD Red Alert!),
//!   follow-up cadence, and post-interview debrief updater (`career-ops #5509`)
//! - Honest public ATS portal scanner (Greenhouse / Ashby / Lever) with `robots.txt` pre-check and
//!   explicit `partial` vs `reachable` reporting (`career-ops v1.40.0` No Silent Drops!)

use crate::security::{json_esc, now_unix, validate_external_url_no_ssrf};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct ApplicationEntry {
    pub id: String,
    pub company: String,
    pub role: String,
    pub url: String,
    pub score: f64,
    pub grade: String,
    pub status: String, // Evaluating | Ready | Applied | Interview | Offer | Rejected | Archived
    pub deadline_hours: i64, // <= 48 triggers ADHD Urgency-Red theme!
    pub next_followup_days: i64,
    pub notes: String,
    pub updated_unix: u64,
    pub discard_reason: String, // career-ops #10241: "" | role | industry | product | compensation | location | culture | closed
}

#[derive(Clone, Debug)]
pub struct PortalScanItem {
    pub company: String,
    pub board_type: &'static str,
    pub status: &'static str, // "reachable" | "partial" | "blocked_robots" | "unreachable"
    pub jobs_found: usize,
    pub sample_title: String,
    pub detail: String,
}

pub fn normalize_status(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "evaluating" | "eval" | "new" | "inbox" => "Evaluating",
        "ready" | "tailored" | "draft" | "bereit" => "Ready",
        "applied" | "sent" | "beworben" | "submitted" => "Applied",
        "interview" | "screening" | "panel" | "gespräch" => "Interview",
        "offer" | "angebot" | "negotiation" => "Offer",
        "rejected" | "declined" | "absage" | "closed" => "Rejected",
        "archived" | "skip" | "withdrawn" => "Archived",
        _ => "Evaluating",
    }
}

pub fn load_tracker(data_dir: &Path) -> Vec<ApplicationEntry> {
    let path = data_dir.join("applications.tsv");
    let Ok(txt) = fs::read_to_string(&path) else {
        return seed_demo_entries();
    };
    let mut rows = Vec::new();
    for line in txt.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 11 {
            continue;
        }
        rows.push(ApplicationEntry {
            id: cols[0].to_string(),
            company: cols[1].to_string(),
            role: cols[2].to_string(),
            url: cols[3].to_string(),
            score: cols[4].parse::<f64>().unwrap_or(0.0),
            grade: cols[5].to_string(),
            status: normalize_status(cols[6]).to_string(),
            deadline_hours: cols[7].parse::<i64>().unwrap_or(168),
            next_followup_days: cols[8].parse::<i64>().unwrap_or(7),
            notes: cols[9].to_string(),
            updated_unix: cols[10].parse::<u64>().unwrap_or(0),
            discard_reason: cols.get(11).copied().unwrap_or("").to_string(),
        });
    }
    if rows.is_empty() {
        seed_demo_entries()
    } else {
        rows
    }
}

fn seed_demo_entries() -> Vec<ApplicationEntry> {
    let ts = now_unix();
    vec![
        ApplicationEntry {
            id: "APP-001".to_string(),
            company: "Helvetia Systems AG (Demo)".to_string(),
            role: "Senior Rust & Local-AI Systems Engineer".to_string(),
            url: "https://boards.greenhouse.io/example-demo/jobs/1001".to_string(),
            score: 4.65,
            grade: "A+".to_string(),
            status: "Ready".to_string(),
            deadline_hours: 72,
            next_followup_days: 5,
            notes: "Evidence-Lock 100% verified; awaiting human 2-click review before manual submit.".to_string(),
            updated_unix: ts,
            discard_reason: String::new(),
        },
        ApplicationEntry {
            id: "APP-002".to_string(),
            company: "Alpine Security Labs (Demo)".to_string(),
            role: "Zero-Trust Platform Architect".to_string(),
            url: "https://jobs.ashbyhq.com/example-demo/1002".to_string(),
            score: 4.30,
            grade: "A".to_string(),
            status: "Interview".to_string(),
            deadline_hours: 36,
            next_followup_days: 2,
            notes: "Panel interview in 36h (Urgency < 48h active). Safe Interview Pack ready.".to_string(),
            updated_unix: ts,
            discard_reason: String::new(),
        },
    ]
}

pub fn save_tracker(data_dir: &Path, entries: &[ApplicationEntry]) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|e| format!("mkdir tracker dir: {e}"))?;
    let clean_cell = |s: &str| s.replace(['\t', '\n', '\r'], " ").trim().to_string();

    // 1. Canonical TSV (atomic rename)
    let mut tsv = String::from(
        "id\tcompany\trole\turl\tscore\tgrade\tstatus\tdeadline_hours\tnext_followup_days\tnotes\tupdated_unix\tdiscard_reason\n",
    );
    // 2. Canonical Markdown table (career-ops compatible applications.md)
    let mut md = String::from(
        "# NALA-CV-tUnEr Canonical Application Tracker\n\n| ID | Company | Role | Score | Grade | Status | Discard | Deadline (h) | Follow-Up (d) | Notes |\n| :--- | :--- | :--- | ---: | :--- | :--- | :--- | ---: | ---: | :--- |\n",
    );
    for e in entries {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            clean_cell(&e.id),
            clean_cell(&e.company),
            clean_cell(&e.role),
            clean_cell(&e.url),
            e.score,
            clean_cell(&e.grade),
            normalize_status(&e.status),
            e.deadline_hours,
            e.next_followup_days,
            clean_cell(&e.notes),
            e.updated_unix,
            clean_cell(&e.discard_reason)
        ));
        md.push_str(&format!(
            "| {} | {} | {} | {:.2} | {} | {} | {} | {}h | {}d | {} |\n",
            clean_cell(&e.id),
            clean_cell(&e.company),
            clean_cell(&e.role),
            e.score,
            clean_cell(&e.grade),
            normalize_status(&e.status),
            clean_cell(&e.discard_reason),
            e.deadline_hours,
            e.next_followup_days,
            clean_cell(&e.notes).replace('|', "/")
        ));
    }

    let tsv_tmp = data_dir.join("applications.tsv.tmp");
    let tsv_dst = data_dir.join("applications.tsv");
    fs::write(&tsv_tmp, tsv).map_err(|e| format!("write tsv: {e}"))?;
    fs::rename(&tsv_tmp, &tsv_dst).map_err(|e| format!("rename tsv: {e}"))?;

    let md_tmp = data_dir.join("applications.md.tmp");
    let md_dst = data_dir.join("applications.md");
    fs::write(&md_tmp, md).map_err(|e| format!("write md: {e}"))?;
    fs::rename(&md_tmp, &md_dst).map_err(|e| format!("rename md: {e}"))?;
    Ok(())
}

/// Upserts an entry, enforces fail-closed `do_not_apply.txt` (#10471), deduplicates by
/// `(company.lower, role.lower)` or URL, and normalizes all statuses.
pub fn upsert_and_dedup(data_dir: &Path, entry: ApplicationEntry) -> Result<(Vec<ApplicationEntry>, usize), String> {
    if crate::contract_swiss::is_company_on_do_not_apply(data_dir, &entry.company)
        .map_err(|e| format!("Do-Not-Apply fail-closed (#10471): {e}"))?
    {
        return Err(format!(
            "Company '{}' is on your local do_not_apply.txt list (#10471 fail-closed).",
            entry.company
        ));
    }
    let mut list = load_tracker(data_dir);
    let mut updated = false;
    for existing in &mut list {
        if existing.id == entry.id
            || (!entry.url.is_empty() && existing.url == entry.url)
            || (existing.company.eq_ignore_ascii_case(&entry.company)
                && existing.role.eq_ignore_ascii_case(&entry.role))
        {
            *existing = entry.clone();
            updated = true;
            break;
        }
    }
    if !updated {
        list.push(entry);
    }
    let removed = dedup_and_normalize_in_place(&mut list);
    save_tracker(data_dir, &list)?;
    Ok((list, removed))
}

/// Post-interview debrief update (`career-ops #5509`): updates score, status, notes, and follow-up cadence.
pub fn record_debrief(
    data_dir: &Path,
    id: &str,
    new_score: Option<f64>,
    new_status: &str,
    debrief_note: &str,
    followup_days: i64,
) -> Result<Vec<ApplicationEntry>, String> {
    let mut list = load_tracker(data_dir);
    let mut found = false;
    for e in &mut list {
        if e.id == id {
            if let Some(sc) = new_score {
                e.score = sc.clamp(1.0, 5.0);
                e.grade = if e.score >= 4.5 {
                    "A+".to_string()
                } else if e.score >= 4.0 {
                    "A".to_string()
                } else if e.score >= 3.5 {
                    "B+".to_string()
                } else {
                    "B".to_string()
                };
            }
            e.status = normalize_status(new_status).to_string();
            e.next_followup_days = followup_days.max(1);
            if !debrief_note.trim().is_empty() {
                e.notes = format!("{} | Debrief: {}", e.notes, debrief_note.trim());
            }
            e.updated_unix = now_unix();
            found = true;
            break;
        }
    }
    if !found {
        return Err(format!("Application ID '{}' not found", id));
    }
    save_tracker(data_dir, &list)?;
    Ok(list)
}

pub fn dedup_and_normalize_in_place(entries: &mut Vec<ApplicationEntry>) -> usize {
    let before = entries.len();
    let mut seen: HashSet<String> = HashSet::new();
    entries.retain_mut(|e| {
        e.status = normalize_status(&e.status).to_string();
        let key = format!(
            "{}::{}",
            e.company.trim().to_ascii_lowercase(),
            e.role.trim().to_ascii_lowercase()
        );
        seen.insert(key)
    });
    before.saturating_sub(entries.len())
}

pub fn has_urgent_deadline(entries: &[ApplicationEntry]) -> bool {
    entries.iter().any(|e| {
        e.deadline_hours > 0
            && e.deadline_hours <= 48
            && !matches!(e.status.as_str(), "Rejected" | "Archived")
    })
}

/// Checks `robots.txt` before probing a public ATS board (`career-ops v1.40.0 #6551`) and honestly
/// reports `reachable`, `partial`, `blocked_robots`, or `unreachable` (`#6636` No Silent Drops).
pub fn scan_public_ats_board(company: &str, board_type: &'static str, api_url: &str) -> PortalScanItem {
    if validate_external_url_no_ssrf(api_url, false).is_err() {
        return PortalScanItem {
            company: company.to_string(),
            board_type,
            status: "unreachable",
            jobs_found: 0,
            sample_title: String::new(),
            detail: "Blocked by sHeriFF SSRF Guard".to_string(),
        };
    }

    // 1. Lightweight robots.txt check on target origin
    if let Some(scheme_end) = api_url.find("://") {
        let rest = &api_url[scheme_end + 3..];
        if let Some(slash) = rest.find('/') {
            let robots_url = format!("{}/robots.txt", &api_url[..scheme_end + 3 + slash]);
            if let Ok(ro) = Command::new("curl")
                .args(["-sS", "--max-time", "3", &robots_url])
                .output()
            {
                let rtxt = String::from_utf8_lossy(&ro.stdout).to_ascii_lowercase();
                if rtxt.contains("user-agent: *") && rtxt.contains("disallow: /") && !rtxt.contains("allow:") {
                    return PortalScanItem {
                        company: company.to_string(),
                        board_type,
                        status: "blocked_robots",
                        jobs_found: 0,
                        sample_title: String::new(),
                        detail: "Respected robots.txt Disallow: / (career-ops #6551)".to_string(),
                    };
                }
            }
        }
    }

    // 2. Fetch public read-only JSON feed (Workday 25s timeout #10461 + no-ALPN #7843 + 1 retry #6675)
    let is_workday = api_url.to_ascii_lowercase().contains("workday");
    let timeout_arg = if is_workday { "25" } else { "8" };
    let mut body = String::new();
    let mut ok = false;
    for _attempt in 0..2 {
        let mut cmd = Command::new("curl");
        cmd.args([
            "-sS",
            "--max-time",
            timeout_arg,
            "-H",
            "User-Agent: NALA-CV-tUnEr-RS/3.0 (Read-Only ATS Checker)",
        ]);
        if is_workday {
            cmd.arg("--no-alpn");
        }
        cmd.arg(api_url);
        if let Ok(out) = cmd.output() {
            if out.status.success() && !out.stdout.is_empty() {
                body = String::from_utf8_lossy(&out.stdout).to_string();
                ok = true;
                break;
            }
        }
    }

    if !ok {
        return PortalScanItem {
            company: company.to_string(),
            board_type,
            status: "unreachable",
            jobs_found: 0,
            sample_title: String::new(),
            detail: "Transient/network error after 2 attempts (zero silent drop)".to_string(),
        };
    }

    let jobs_found = body.matches("\"title\"").count();
    let sample_title = crate::security::extract_json_str(&body, "title");
    let truncated_or_paginated = body.contains("\"next\"") || body.contains("\"hasMore\":true");
    let status = if jobs_found == 0 {
        "partial"
    } else if truncated_or_paginated {
        "partial"
    } else {
        "reachable"
    };

    PortalScanItem {
        company: company.to_string(),
        board_type,
        status,
        jobs_found,
        sample_title,
        detail: if status == "partial" {
            "Board returned paginated or incomplete payload — logged honestly as 'partial' (#6636)".to_string()
        } else {
            "Public read-only ATS feed parsed cleanly".to_string()
        },
    }
}

/// Reply-to-Application Matcher (`career-ops #10452`): requires company match OR >= 2 distinct
/// meaningful title tokens so one stray word never links the wrong application!
pub fn match_reply_to_application<'a>(
    entries: &'a [ApplicationEntry],
    reply_subject_and_body: &str,
) -> Option<&'a ApplicationEntry> {
    let reply_l = reply_subject_and_body.to_ascii_lowercase();
    let stop: HashSet<&str> = ["the", "and", "for", "with", "senior", "engineer", "manager", "role", "job", "team", "your", "application", "bewerbung", "stelle"].into_iter().collect();
    let mut best: Option<(&ApplicationEntry, usize)> = None;
    for e in entries {
        let co_base = e.company.split('(').next().unwrap_or(&e.company).trim().to_ascii_lowercase();
        let co_hit = co_base.len() >= 3 && reply_l.contains(&co_base);
        let role_hits = e
            .role
            .to_ascii_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() >= 3 && !stop.contains(*w) && reply_l.contains(*w))
            .collect::<HashSet<_>>()
            .len();
        let score = if co_hit { 3 + role_hits } else { role_hits };
        if (co_hit || role_hits >= 2) && score > best.map(|b| b.1).unwrap_or(0) {
            best = Some((e, score));
        }
    }
    best.map(|b| b.0)
}

pub fn tracker_to_json(entries: &[ApplicationEntry]) -> String {
    let items: Vec<String> = entries
        .iter()
        .map(|e| {
            format!(
                "{{\"id\":\"{}\",\"company\":\"{}\",\"role\":\"{}\",\"url\":\"{}\",\"score\":{:.2},\"grade\":\"{}\",\"status\":\"{}\",\"discard_reason\":\"{}\",\"deadline_hours\":{},\"next_followup_days\":{},\"notes\":\"{}\",\"updated_unix\":{}}}",
                json_esc(&e.id),
                json_esc(&e.company),
                json_esc(&e.role),
                json_esc(&e.url),
                e.score,
                json_esc(&e.grade),
                json_esc(&e.status),
                json_esc(&e.discard_reason),
                e.deadline_hours,
                e.next_followup_days,
                json_esc(&e.notes),
                e.updated_unix
            )
        })
        .collect();
    format!(
        "{{\"ok\":true,\"count\":{},\"urgent_under_48h\":{},\"applications\":[{}]}}",
        entries.len(),
        has_urgent_deadline(entries),
        items.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::now_nanos;

    #[test]
    fn test_tracker_upsert_dedup_debrief_and_urgency() {
        let dir = std::env::temp_dir().join(format!("nala_cv_trk_{}", now_nanos()));
        let e1 = ApplicationEntry {
            id: "APP-100".to_string(),
            company: "Swiss Rust AG".to_string(),
            role: "Staff Rust Engineer".to_string(),
            url: "https://example.org/jobs/1".to_string(),
            score: 4.5,
            grade: "A+".to_string(),
            status: "beworben".to_string(),
            deadline_hours: 24,
            next_followup_days: 5,
            notes: "Initial".to_string(),
            updated_unix: now_unix(),
            discard_reason: String::new(),
        };
        let (list, _) = upsert_and_dedup(&dir, e1).expect("upsert ok");
        assert!(has_urgent_deadline(&list));
        assert!(list.iter().any(|x| x.id == "APP-100" && x.status == "Applied"));
        // #10452: one stray word "Engineer" must NOT match; company + role matches cleanly
        assert!(match_reply_to_application(&list, "Thanks for applying as Engineer").is_none());
        assert!(match_reply_to_application(&list, "Interview update from Swiss Rust AG for Staff Rust").is_some());

        let after = record_debrief(&dir, "APP-100", Some(4.8), "Interview", "Great technical round", 3)
            .expect("debrief ok");
        let row = after.iter().find(|x| x.id == "APP-100").unwrap();
        assert_eq!(row.status, "Interview");
        assert!(row.notes.contains("Great technical round"));
        let _ = fs::remove_dir_all(&dir);
    }
}
