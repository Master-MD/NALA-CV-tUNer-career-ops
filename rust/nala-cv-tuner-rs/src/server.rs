//! Hardened Loopback-Only HTTP/1.1 Server (`#![forbid(unsafe_code)]`, 0 Crates, 0% Python).
//!
//! Enforces ALL Triple-Council + sHeriFF invariants:
//! - `CVE-2026-88061`: Strict `127.0.0.1` / `::1` bind, loopback Origin whitelist, rotating TTL
//!   `CsrfTokenRing` (`X-NALA-CSRF` request header + `X-NALA-CSRF-Next` response rotation header),
//!   RAII `MAX_CONCURRENT_CONNECTIONS = 64` (`HTTP 503`), `5s` cumulative header deadline (`HTTP 408`),
//!   and `10 MiB` body ceiling (`HTTP 413`).
//! - `sHeriFF Round-6 Ratification`: Strict JSON nesting depth & balance validation (`validate_json_bounds`).
//! - `GHSA-rm8h-2825-ww26`: Never auto-submits applications; 2-click explicit approval gate on all
//!   apply/execute endpoints.

use crate::contract_swiss::{
    archive_jd_posting, audit_offer_contract, contract_audit_to_json, doctor_check_data_json,
    employer_registry_to_json, estimate_swiss_salary, export_rav_nachweis_csv,
    load_archived_posting_for_app, parse_flexible_score, posting_guard_to_json,
    posting_integrity_guard, search_employer_registry, shared_map_dry_run_receipt_json,
    swiss_salary_to_json,
};
use crate::engine::{
    analysis_to_json, analyze_interview_invite, build_generic_baseline_cv, check_verb_drift,
    detect_stock_cliches, evaluate_cv_against_jd, hr_coach_reply, recruiter_facing_filename,
    render_ats_cv_html, render_ats_cv_latex,
};
use crate::hal::{hal_report_to_json, scan_hal};
use crate::mcp::handle_mcp_jsonrpc;
use crate::rsi_dream::{
    PendingTwoClickArm, arm_two_click, compile_multi_ide_prompt, dream_matrix_to_json,
    verify_two_click,
};
use crate::security::{
    CsrfTokenRing, HEADER_TOTAL_DEADLINE_SECS, HTTP_SECURITY_HEADERS, MAX_CONCURRENT_CONNECTIONS,
    MAX_HTTP_BODY_BYTES, VERSION, allow_form_action, extract_json_bool, extract_json_f64,
    extract_json_str, json_esc, now_unix, validate_json_bounds, validate_loopback_bind,
    validate_loopback_origin,
};
use crate::settings::{
    build_photo_tuner_status_json, load_settings, save_settings, settings_to_json,
};
use crate::tracker::{
    ApplicationEntry, load_tracker, record_debrief, scan_public_ats_board, tracker_to_json,
    upsert_and_dedup,
};
use crate::ui_html::render_studio_html;
use crate::vault::{ingest_document, load_vault, search_evidence, vault_list_to_json};

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/nala-cv-tuner-128.png");
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct ServerState {
    pub data_dir: PathBuf,
    pub csrf: Mutex<CsrfTokenRing>,
    pub pending_arm: Mutex<Option<PendingTwoClickArm>>,
    pub total_requests: AtomicU64,
    pub blocked_security_events: AtomicU64,
    pub active_connections: AtomicUsize,
}

struct ConnPermit(Arc<ServerState>);
impl Drop for ConnPermit {
    fn drop(&mut self) {
        self.0.active_connections.fetch_sub(1, Ordering::AcqRel);
    }
}

pub fn run_http_server(
    bind_host: &str,
    port: u16,
    data_dir: PathBuf,
    initial_csrf: Option<String>,
) -> Result<(), String> {
    validate_loopback_bind(bind_host).map_err(|e| format!("Security refusal: {e}"))?;
    let addr = format!("{}:{}", bind_host, port);
    let listener = TcpListener::bind(&addr).map_err(|e| format!("Failed to bind {addr}: {e}"))?;

    let ring = CsrfTokenRing::new(initial_csrf);
    let boot_token = ring.current_token.clone();

    let state = Arc::new(ServerState {
        data_dir,
        csrf: Mutex::new(ring),
        pending_arm: Mutex::new(None),
        total_requests: AtomicU64::new(0),
        blocked_security_events: AtomicU64::new(0),
        active_connections: AtomicUsize::new(0),
    });

    println!(
        "[NALA-CV-tUnEr-RS v{}] Listening on http://{} (127.0.0.1-ONLY | CVE-2026-88061 HARDENED | 0% Python | CSRF={:.12}...)",
        VERSION, addr, boot_token
    );

    for incoming in listener.incoming() {
        match incoming {
            Ok(mut stream) => {
                let cur = state.active_connections.fetch_add(1, Ordering::AcqRel);
                if cur >= MAX_CONCURRENT_CONNECTIONS {
                    state.active_connections.fetch_sub(1, Ordering::AcqRel);
                    state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                    let _ = write_json(
                        &mut stream,
                        "503 Service Unavailable",
                        "{\"ok\":false,\"error\":\"MAX_CONCURRENT_CONNECTIONS_EXCEEDED\"}",
                        None,
                    );
                    continue;
                }
                let st = Arc::clone(&state);
                std::thread::spawn(move || {
                    let _permit = ConnPermit(Arc::clone(&st));
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
                    let _ = handle_connection(stream, &st);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

/// Wave-2 Dream `CV-RSI-02`: Zero-TCP Unix Domain Socket IPC (`chmod 0600`) on macOS/Linux.
/// Cleanly `cfg`-gated so Windows targets compile with 0 errors and fall back to loopback IPC.
#[cfg(unix)]
pub fn run_unix_socket_server(
    socket_path: &str,
    data_dir: PathBuf,
    initial_csrf: Option<String>,
) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;

    let path = std::path::Path::new(socket_path);
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let listener = UnixListener::bind(path).map_err(|e| format!("Failed to bind unix socket {socket_path}: {e}"))?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .map_err(|e| format!("chmod 0600 unix socket failed: {e}"))?;

    let ring = CsrfTokenRing::new(initial_csrf);
    let boot_token = ring.current_token.clone();
    let state = Arc::new(ServerState {
        data_dir,
        csrf: Mutex::new(ring),
        pending_arm: Mutex::new(None),
        total_requests: AtomicU64::new(0),
        blocked_security_events: AtomicU64::new(0),
        active_connections: AtomicUsize::new(0),
    });

    println!(
        "[NALA-CV-tUnEr-RS v{}] Listening on unix://{} (chmod 0600 | ZERO-TCP IPC | 0% Python | CSRF={:.12}...)",
        VERSION, socket_path, boot_token
    );

    for incoming in listener.incoming() {
        match incoming {
            Ok(mut stream) => {
                let cur = state.active_connections.fetch_add(1, Ordering::AcqRel);
                if cur >= MAX_CONCURRENT_CONNECTIONS {
                    state.active_connections.fetch_sub(1, Ordering::AcqRel);
                    state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                    let _ = write_json(
                        &mut stream,
                        "503 Service Unavailable",
                        "{\"ok\":false,\"error\":\"MAX_CONCURRENT_CONNECTIONS_EXCEEDED\"}",
                        None,
                    );
                    continue;
                }
                let st = Arc::clone(&state);
                std::thread::spawn(move || {
                    let _permit = ConnPermit(Arc::clone(&st));
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
                    let _ = handle_connection(stream, &st);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

#[cfg(not(unix))]
pub fn run_unix_socket_server(
    _socket_path: &str,
    _data_dir: PathBuf,
    _initial_csrf: Option<String>,
) -> Result<(), String> {
    Err("Unix domain sockets are supported on macOS/Linux; use --host 127.0.0.1 loopback IPC on Windows.".to_string())
}

fn handle_connection<S: Read + Write>(mut stream: S, state: &ServerState) -> std::io::Result<()> {
    state.total_requests.fetch_add(1, Ordering::Relaxed);

    let deadline = Instant::now() + Duration::from_secs(HEADER_TOTAL_DEADLINE_SECS);
    let mut raw_buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 2048];
    let header_end: usize;

    loop {
        if Instant::now() > deadline {
            state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
            return write_json(
                &mut stream,
                "408 Request Timeout",
                "{\"ok\":false,\"error\":\"HEADER_DEADLINE_EXCEEDED\"}",
                None,
            );
        }
        match stream.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(n) => {
                raw_buf.extend_from_slice(&chunk[..n]);
                if let Some(pos) = find_double_crlf(&raw_buf) {
                    header_end = pos;
                    break;
                }
                if raw_buf.len() > 32_768 {
                    state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                    return write_json(
                        &mut stream,
                        "431 Request Header Fields Too Large",
                        "{\"ok\":false,\"error\":\"HEADER_LIMIT_EXCEEDED\"}",
                        None,
                    );
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                continue;
            }
            Err(_) => return Ok(()),
        }
    }

    let hdr_str = String::from_utf8_lossy(&raw_buf[..header_end]);
    let mut lines = hdr_str.lines();
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let full_path = parts.next().unwrap_or("/");
    let path = full_path.split('?').next().unwrap_or("/");

    let mut content_len = 0usize;
    let mut origin_hdr: Option<String> = None;
    let mut csrf_hdr: Option<String> = None;

    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let vt = v.trim();
            match kl.as_str() {
                "content-length" => {
                    content_len = match vt.parse::<usize>() {
                        Ok(l) => l,
                        Err(_) => {
                            return write_json(
                                &mut stream,
                                "400 Bad Request",
                                "{\"ok\":false,\"error\":\"INVALID_CONTENT_LENGTH\"}",
                                None,
                            );
                        }
                    };
                }
                "origin" => origin_hdr = Some(vt.to_string()),
                "x-nala-csrf" => csrf_hdr = Some(vt.to_string()),
                _ => {}
            }
        }
    }

    if content_len > MAX_HTTP_BODY_BYTES {
        state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
        return write_json(
            &mut stream,
            "413 Payload Too Large",
            "{\"ok\":false,\"error\":\"SEC_04_MAX_BODY_10MB_EXCEEDED\"}",
            None,
        );
    }

    // Read body remainder
    let body_start = header_end + 4;
    let mut body = Vec::with_capacity(content_len);
    if raw_buf.len() > body_start {
        body.extend_from_slice(&raw_buf[body_start..]);
    }
    while body.len() < content_len {
        let rem = content_len - body.len();
        let mut tmp = vec![0u8; rem.min(8192)];
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&tmp[..n]),
            Err(_) => break,
        }
    }
    body.truncate(content_len);
    let body_str = String::from_utf8_lossy(&body).to_string();

    // CVE-2026-88061 Origin Guard on ALL requests
    if let Err(code) = validate_loopback_origin(origin_hdr.as_deref()) {
        state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
        return write_json(
            &mut stream,
            "403 Forbidden",
            &format!("{{\"ok\":false,\"error\":\"{}\"}}", code),
            None,
        );
    }

    // Mutating / API POST requests require valid rotating CSRF token + JSON schema bounds check
    let mut next_csrf: Option<String> = None;
    if method == "POST" {
        let tok_res = state
            .csrf
            .lock()
            .map_err(|_| "CSRF_LOCK_POISONED")
            .and_then(|mut ring| ring.validate_and_maybe_rotate(csrf_hdr.as_deref(), false));
        match tok_res {
            Ok(rotated) => next_csrf = Some(rotated),
            Err(code) => {
                state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                return write_json(
                    &mut stream,
                    "401 Unauthorized",
                    &format!("{{\"ok\":false,\"error\":\"{}\"}}", code),
                    None,
                );
            }
        }
        if !body_str.trim().is_empty() && body_str.trim_start().starts_with('{') {
            if let Err(code) = validate_json_bounds(&body_str) {
                state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                return write_json(
                    &mut stream,
                    "400 Bad Request",
                    &format!("{{\"ok\":false,\"error\":\"{}\"}}", code),
                    next_csrf.as_deref(),
                );
            }
        }
    }

    match (method, path) {
        ("GET", "/") | ("GET", "/studio") => {
            let tok = state
                .csrf
                .lock()
                .map(|r| r.current_token.clone())
                .unwrap_or_default();
            let html = render_studio_html(&tok);
            write_html(&mut stream, &html)
        }
        ("GET", "/icon.png") | ("GET", "/favicon.ico") => {
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nCache-Control: public, max-age=86400\r\n{}Connection: close\r\n\r\n",
                APP_ICON_PNG.len(),
                HTTP_SECURITY_HEADERS
            );
            stream.write_all(hdr.as_bytes())?;
            stream.write_all(APP_ICON_PNG)
        }
        ("GET", "/api/settings") => {
            let cfg = load_settings(&state.data_dir);
            write_json(&mut stream, "200 OK", &settings_to_json(&cfg), None)
        }
        ("POST", "/api/settings") => {
            let mut cfg = load_settings(&state.data_dir);
            if let Some(d) = extract_json_bool(&body_str, "developer_mode") {
                cfg.developer_mode = d;
            }
            if let Some(l) = extract_json_bool(&body_str, "legal_accepted") {
                cfg.legal_accepted = l;
            }
            if let Some(sm) = extract_json_bool(&body_str, "shared_map_consent") {
                cfg.shared_map_consent = sm;
            }
            if body_str.contains("\"comfyui_endpoint\"") {
                cfg.comfyui_endpoint = extract_json_str(&body_str, "comfyui_endpoint");
            }
            if body_str.contains("\"nala_brain_mcp_url\"") {
                cfg.nala_brain_mcp_url = extract_json_str(&body_str, "nala_brain_mcp_url");
            }
            let om = extract_json_str(&body_str, "operating_mode");
            if !om.is_empty() {
                cfg.operating_mode = om;
            }
            match save_settings(&state.data_dir, &cfg) {
                Ok(()) => write_json(&mut stream, "200 OK", &settings_to_json(&cfg), next_csrf.as_deref()),
                Err(e) => write_json(
                    &mut stream,
                    "400 Bad Request",
                    &format!("{{\"ok\":false,\"error\":\"{}\"}}", json_esc(&e)),
                    next_csrf.as_deref(),
                ),
            }
        }
        ("GET", "/api/photo/status") => {
            let cfg = load_settings(&state.data_dir);
            write_json(&mut stream, "200 OK", &build_photo_tuner_status_json(&cfg), None)
        }
        ("GET", "/health") => {
            let js = format!(
                concat!(
                    "{{\"ok\":true,\"engine\":\"nala-cv-tuner-rs\",\"version\":\"{}\",",
                    "\"zero_python\":true,\"forbid_unsafe_code\":true,\"cve_2026_88061\":\"HARDENED\",",
                    "\"ghsa_x4g9\":\"HARDENED\",\"ghsa_rm8h\":\"HARDENED\",\"requests\":{},",
                    "\"blocked_security_events\":{},\"active_connections\":{}}}"
                ),
                VERSION,
                state.total_requests.load(Ordering::Relaxed),
                state.blocked_security_events.load(Ordering::Relaxed),
                state.active_connections.load(Ordering::Relaxed)
            );
            write_json(&mut stream, "200 OK", &js, None)
        }
        ("GET", "/api/hal/scan") => {
            let rep = scan_hal();
            write_json(&mut stream, "200 OK", &hal_report_to_json(&rep), None)
        }
        ("GET", "/api/documents/list") => {
            let docs = load_vault(&state.data_dir);
            write_json(&mut stream, "200 OK", &vault_list_to_json(&docs), None)
        }
        ("POST", "/api/documents/upload") => {
            let filename = extract_json_str(&body_str, "filename");
            let doc_type = {
                let t = extract_json_str(&body_str, "doc_type");
                if t.is_empty() { "cv".to_string() } else { t }
            };
            let content_b64 = extract_json_str(&body_str, "content_base64");
            let content_text = extract_json_str(&body_str, "content_text");
            let raw_bytes = if !content_b64.is_empty() {
                decode_base64(&content_b64)
            } else {
                content_text.into_bytes()
            };
            if filename.is_empty() || raw_bytes.is_empty() {
                return write_json(
                    &mut stream,
                    "400 Bad Request",
                    "{\"ok\":false,\"error\":\"filename and content required\"}",
                    next_csrf.as_deref(),
                );
            }
            match ingest_document(&state.data_dir, &filename, &doc_type, &raw_bytes) {
                Ok(doc) => {
                    let js = format!(
                        "{{\"ok\":true,\"id\":\"{}\",\"filename\":\"{}\",\"doc_type\":\"{}\",\"sha256\":\"{}\",\"paperless_status\":\"{}\",\"extracted_chars\":{},\"skills_count\":{}}}",
                        json_esc(&doc.id),
                        json_esc(&doc.filename),
                        json_esc(&doc.doc_type),
                        json_esc(&doc.sha256),
                        json_esc(&doc.paperless_status),
                        doc.text.len(),
                        doc.extracted_skills.len()
                    );
                    write_json(&mut stream, "200 OK", &js, next_csrf.as_deref())
                }
                Err(e) => write_json(
                    &mut stream,
                    "400 Bad Request",
                    &format!("{{\"ok\":false,\"error\":\"{}\"}}", json_esc(&e)),
                    next_csrf.as_deref(),
                ),
            }
        }
        ("POST", "/api/documents/search") => {
            let q = extract_json_str(&body_str, "query");
            let docs = load_vault(&state.data_dir);
            let hits = search_evidence(&docs, &q, 6);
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
            write_json(
                &mut stream,
                "200 OK",
                &format!("{{\"ok\":true,\"hits\":[{}]}}", arr.join(",")),
                next_csrf.as_deref(),
            )
        }
        ("POST", "/api/jobs/analyze") => {
            let cv = extract_json_str(&body_str, "cv");
            let jd = extract_json_str(&body_str, "job_description");
            let lang = {
                let l = extract_json_str(&body_str, "lang");
                if l.is_empty() { "de".to_string() } else { l }
            };
            let vault = load_vault(&state.data_dir);
            let rep = evaluate_cv_against_jd(&cv, &jd, &vault, &lang);
            write_json(&mut stream, "200 OK", &analysis_to_json(&rep), next_csrf.as_deref())
        }
        ("POST", "/api/cv/verb-drift") => {
            let src = extract_json_str(&body_str, "source_cv");
            let tail = extract_json_str(&body_str, "tailored_cv");
            let drifts = check_verb_drift(&src, &tail);
            let cliches = detect_stock_cliches(&tail);
            let dj: Vec<String> = drifts
                .iter()
                .map(|d| {
                    format!(
                        "{{\"severity\":\"{}\",\"source_verb\":\"{}\",\"drifted_verb\":\"{}\",\"bullet\":\"{}\",\"message\":\"{}\"}}",
                        json_esc(d.severity),
                        json_esc(&d.source_verb),
                        json_esc(&d.drifted_verb),
                        json_esc(&d.tailored_bullet),
                        json_esc(&d.message)
                    )
                })
                .collect();
            let cj: Vec<String> = cliches
                .iter()
                .map(|c| {
                    format!(
                        "{{\"phrase\":\"{}\",\"hint\":\"{}\"}}",
                        json_esc(&c.phrase),
                        json_esc(c.replacement_hint)
                    )
                })
                .collect();
            let js = format!(
                "{{\"ok\":true,\"drift_count\":{},\"cliche_count\":{},\"verb_drifts\":[{}],\"cliches\":[{}]}}",
                drifts.len(),
                cliches.len(),
                dj.join(","),
                cj.join(",")
            );
            write_json(&mut stream, "200 OK", &js, next_csrf.as_deref())
        }
        ("POST", "/api/cv/baseline") => {
            let cv = extract_json_str(&body_str, "cv");
            let vault = load_vault(&state.data_dir);
            let baseline = build_generic_baseline_cv(&cv, &vault);
            write_json(
                &mut stream,
                "200 OK",
                &format!("{{\"ok\":true,\"baseline_cv\":\"{}\"}}", json_esc(&baseline)),
                next_csrf.as_deref(),
            )
        }
        ("POST", "/api/export/cv") => {
            let cv = extract_json_str(&body_str, "cv");
            let tpl = {
                let t = extract_json_str(&body_str, "template");
                if t.is_empty() { "Tech-Dense".to_string() } else { t }
            };
            let safe_mode = extract_json_bool(&body_str, "safe_interview_mode").unwrap_or(false);
            let fmt = extract_json_str(&body_str, "format");
            let cand = extract_json_str(&body_str, "candidate");
            let role = extract_json_str(&body_str, "role");
            let comp = extract_json_str(&body_str, "company");
            let filename = recruiter_facing_filename(&cand, &role, &comp, if fmt == "latex" { "tex" } else { "html" });
            if fmt == "latex" {
                let tex = render_ats_cv_latex(&cv, safe_mode);
                write_json(
                    &mut stream,
                    "200 OK",
                    &format!(
                        "{{\"ok\":true,\"format\":\"latex\",\"filename\":\"{}\",\"content\":\"{}\",\"render_lint_warnings\":[]}}",
                        json_esc(&filename),
                        json_esc(&tex)
                    ),
                    next_csrf.as_deref(),
                )
            } else {
                let (html, warnings) = render_ats_cv_html(&cv, &tpl, safe_mode, &[]);
                let wj: Vec<String> = warnings.iter().map(|w| format!("\"{}\"", json_esc(w))).collect();
                write_json(
                    &mut stream,
                    "200 OK",
                    &format!(
                        "{{\"ok\":true,\"format\":\"html\",\"filename\":\"{}\",\"content\":\"{}\",\"render_lint_warnings\":[{}]}}",
                        json_esc(&filename),
                        json_esc(&html),
                        wj.join(",")
                    ),
                    next_csrf.as_deref(),
                )
            }
        }
        ("POST", "/api/invite/analyze") => {
            let inv = extract_json_str(&body_str, "invite_text");
            let res = analyze_interview_invite(&inv);
            let rj: Vec<String> = res.requirements.iter().map(|s| format!("\"{}\"", json_esc(s))).collect();
            let pj: Vec<String> = res
                .panelists
                .iter()
                .map(|(l, r)| format!("{{\"line\":\"{}\",\"role\":\"{}\"}}", json_esc(l), json_esc(r)))
                .collect();
            let cj: Vec<String> = res.prep_checklist.iter().map(|s| format!("\"{}\"", json_esc(s))).collect();
            let js = format!(
                "{{\"ok\":true,\"requirements\":[{}],\"panelists\":[{}],\"prep_checklist\":[{}],\"clarification_email\":\"{}\"}}",
                rj.join(","),
                pj.join(","),
                cj.join(","),
                json_esc(&res.clarification_email)
            );
            write_json(&mut stream, "200 OK", &js, next_csrf.as_deref())
        }
        ("POST", "/api/hr-coach/chat") | ("POST", "/api/nemoclaw/chat") => {
            let msg = extract_json_str(&body_str, "message");
            let cv = extract_json_str(&body_str, "cv");
            let jd = extract_json_str(&body_str, "jd");
            let lang = {
                let l = extract_json_str(&body_str, "lang");
                if l.is_empty() { "de".to_string() } else { l }
            };
            let (reply, backend) = hr_coach_reply(&msg, &cv, &jd, &lang);
            write_json(
                &mut stream,
                "200 OK",
                &format!(
                    "{{\"ok\":true,\"status\":\"success\",\"backend\":\"{}\",\"response\":\"{}\"}}",
                    json_esc(&backend),
                    json_esc(&reply)
                ),
                next_csrf.as_deref(),
            )
        }
        ("GET", "/api/tracker/list") => {
            let list = load_tracker(&state.data_dir);
            write_json(&mut stream, "200 OK", &tracker_to_json(&list), None)
        }
        ("POST", "/api/tracker/upsert") => {
            let id = {
                let s = extract_json_str(&body_str, "id");
                if s.is_empty() { format!("APP-{}", now_unix() % 100_000) } else { s }
            };
            let entry = ApplicationEntry {
                id,
                company: extract_json_str(&body_str, "company"),
                role: extract_json_str(&body_str, "role"),
                url: extract_json_str(&body_str, "url"),
                score: extract_json_f64(&body_str, "score")
                    .or_else(|| parse_flexible_score(&extract_json_str(&body_str, "score")))
                    .unwrap_or(4.0),
                grade: {
                    let g = extract_json_str(&body_str, "grade");
                    if g.is_empty() { "A".to_string() } else { g }
                },
                status: {
                    let st = extract_json_str(&body_str, "status");
                    if st.is_empty() { "Evaluating".to_string() } else { st }
                },
                deadline_hours: extract_json_f64(&body_str, "deadline_hours").unwrap_or(96.0) as i64,
                next_followup_days: extract_json_f64(&body_str, "next_followup_days").unwrap_or(5.0) as i64,
                notes: extract_json_str(&body_str, "notes"),
                updated_unix: now_unix(),
                discard_reason: extract_json_str(&body_str, "discard_reason"),
            };
            let jd_to_archive = extract_json_str(&body_str, "jd_text");
            if !jd_to_archive.trim().is_empty() {
                let _ = archive_jd_posting(
                    &state.data_dir,
                    &entry.id,
                    &entry.company,
                    &entry.role,
                    &entry.url,
                    &jd_to_archive,
                );
            }
            match upsert_and_dedup(&state.data_dir, entry) {
                Ok((list, _)) => write_json(&mut stream, "200 OK", &tracker_to_json(&list), next_csrf.as_deref()),
                Err(e) => write_json(&mut stream, "400 Bad Request", &format!("{{\"ok\":false,\"error\":\"{}\"}}", json_esc(&e)), next_csrf.as_deref()),
            }
        }
        ("POST", "/api/tracker/debrief") => {
            let id = extract_json_str(&body_str, "id");
            let score = extract_json_f64(&body_str, "score");
            let status = extract_json_str(&body_str, "status");
            let note = extract_json_str(&body_str, "note");
            let fu = extract_json_f64(&body_str, "followup_days").unwrap_or(4.0) as i64;
            match record_debrief(&state.data_dir, &id, score, &status, &note, fu) {
                Ok(list) => write_json(&mut stream, "200 OK", &tracker_to_json(&list), next_csrf.as_deref()),
                Err(e) => write_json(&mut stream, "400 Bad Request", &format!("{{\"ok\":false,\"error\":\"{}\"}}", json_esc(&e)), next_csrf.as_deref()),
            }
        }
        ("POST", "/api/portal/scan") => {
            let company = extract_json_str(&body_str, "company");
            let url = extract_json_str(&body_str, "url");
            let item = scan_public_ats_board(if company.is_empty() { "Target Board" } else { &company }, "public_ats", &url);
            let js = format!(
                "{{\"ok\":true,\"company\":\"{}\",\"board_type\":\"{}\",\"status\":\"{}\",\"jobs_found\":{},\"sample_title\":\"{}\",\"detail\":\"{}\"}}",
                json_esc(&item.company),
                json_esc(item.board_type),
                json_esc(item.status),
                item.jobs_found,
                json_esc(&item.sample_title),
                json_esc(&item.detail)
            );
            write_json(&mut stream, "200 OK", &js, next_csrf.as_deref())
        }
        ("POST", "/api/guard/submit-check") => {
            let key_ev = extract_json_str(&body_str, "key_event");
            let conf = extract_json_str(&body_str, "human_confirm");
            let conf_opt = if conf.is_empty() { None } else { Some(conf.as_str()) };
            match allow_form_action(&key_ev, conf_opt) {
                Ok(()) => write_json(&mut stream, "200 OK", "{\"ok\":true,\"allowed\":true,\"message\":\"Human 2-Click review confirmed — ready for manual submission.\"}", next_csrf.as_deref()),
                Err(code) => {
                    state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                    write_json(&mut stream, "403 Forbidden", &format!("{{\"ok\":false,\"allowed\":false,\"error\":\"{}\"}}", code), next_csrf.as_deref())
                }
            }
        }
        ("GET", "/api/dream/matrix") => {
            let cfg = load_settings(&state.data_dir);
            if !cfg.developer_mode {
                return write_json(
                    &mut stream,
                    "403 Forbidden",
                    "{\"ok\":false,\"error\":\"DEVELOPER_MODE_REQUIRED\",\"developer_mode\":false,\"message\":\"Dream / REA / RSI ist standardmaessig deaktiviert (Lab/Beta). Aktiviere 'Developer / Lab (BETA)' explizit in den Einstellungen auf eigene Verantwortung.\"}",
                    None,
                );
            }
            write_json(&mut stream, "200 OK", &dream_matrix_to_json(), None)
        }
        ("POST", "/api/dream/arm") => {
            let cfg = load_settings(&state.data_dir);
            if !cfg.developer_mode {
                state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                return write_json(
                    &mut stream,
                    "403 Forbidden",
                    "{\"ok\":false,\"error\":\"DEVELOPER_MODE_REQUIRED\"}",
                    next_csrf.as_deref(),
                );
            }
            let pid = extract_json_str(&body_str, "proposal_id");
            let ide = extract_json_str(&body_str, "ide");
            let armed = arm_two_click(if pid.is_empty() { "CV-RSI-01" } else { &pid }, if ide.is_empty() { "antigravity" } else { &ide });
            let tok = armed.arm_token.clone();
            if let Ok(mut g) = state.pending_arm.lock() {
                *g = Some(armed);
            }
            write_json(
                &mut stream,
                "200 OK",
                &format!(
                    "{{\"ok\":true,\"armed\":true,\"proposal_id\":\"{}\",\"arm_token\":\"{}\",\"prompt\":\"Wollen Sie wirklich? -> Abbrechen oder AUSFUEHREN\"}}",
                    json_esc(&pid),
                    json_esc(&tok)
                ),
                next_csrf.as_deref(),
            )
        }
        ("POST", "/api/dream/execute") => {
            let cfg = load_settings(&state.data_dir);
            if !cfg.developer_mode {
                state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                return write_json(
                    &mut stream,
                    "403 Forbidden",
                    "{\"ok\":false,\"error\":\"DEVELOPER_MODE_REQUIRED\"}",
                    next_csrf.as_deref(),
                );
            }
            let pid = extract_json_str(&body_str, "proposal_id");
            let arm_tok = extract_json_str(&body_str, "arm_token");
            let confirm = extract_json_str(&body_str, "confirm");
            let ide = {
                let s = extract_json_str(&body_str, "ide");
                if s.is_empty() { "antigravity".to_string() } else { s }
            };
            let check = state
                .pending_arm
                .lock()
                .ok()
                .map(|g| verify_two_click(g.as_ref(), &pid, &arm_tok, &confirm))
                .unwrap_or(Err("TWO_CLICK_LOCK_ERROR"));
            match check {
                Ok(()) => {
                    // Consume single-use arm token and queue execution receipt + compiled IDE prompt
                    if let Ok(mut g) = state.pending_arm.lock() {
                        *g = None;
                    }
                    let qpath = state.data_dir.join("dream_2click_queue.tsv");
                    let _ = std::fs::create_dir_all(&state.data_dir);
                    let mut cur = std::fs::read_to_string(&qpath).unwrap_or_default();
                    cur.push_str(&format!("{}\t{}\t{}\tEXECUTED_2CLICK_QUEUED\n", now_unix(), pid, ide));
                    let _ = std::fs::write(&qpath, cur);
                    let prompt = compile_multi_ide_prompt(&pid, &ide);
                    write_json(
                        &mut stream,
                        "200 OK",
                        &format!(
                            "{{\"ok\":true,\"executed\":true,\"proposal_id\":\"{}\",\"ide\":\"{}\",\"message\":\"2-Klick-Freigabe bestaetigt! Upgrade in NALA Dream/RSI Queue eingereiht & Multi-IDE Prompt generiert.\",\"compiled_prompt\":\"{}\"}}",
                            json_esc(&pid),
                            json_esc(&ide),
                            json_esc(&prompt)
                        ),
                        next_csrf.as_deref(),
                    )
                }
                Err(code) => {
                    state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                    write_json(
                        &mut stream,
                        "403 Forbidden",
                        &format!("{{\"ok\":false,\"executed\":false,\"error\":\"{}\"}}", code),
                        next_csrf.as_deref(),
                    )
                }
            }
        }
        ("POST", "/api/dream/prompt") => {
            let cfg = load_settings(&state.data_dir);
            if !cfg.developer_mode {
                state.blocked_security_events.fetch_add(1, Ordering::Relaxed);
                return write_json(
                    &mut stream,
                    "403 Forbidden",
                    "{\"ok\":false,\"error\":\"DEVELOPER_MODE_REQUIRED\"}",
                    next_csrf.as_deref(),
                );
            }
            let pid = extract_json_str(&body_str, "proposal_id");
            let ide = extract_json_str(&body_str, "ide");
            let prompt = compile_multi_ide_prompt(
                if pid.is_empty() { "CV-RSI-01" } else { &pid },
                if ide.is_empty() { "antigravity" } else { &ide },
            );
            write_json(
                &mut stream,
                "200 OK",
                &format!("{{\"ok\":true,\"prompt\":\"{}\"}}", json_esc(&prompt)),
                next_csrf.as_deref(),
            )
        }
        ("POST", "/api/posting/guard") => {
            let jd = extract_json_str(&body_str, "jd");
            let url = extract_json_str(&body_str, "url");
            let app_id = extract_json_str(&body_str, "app_id");
            let company = extract_json_str(&body_str, "company");
            let role = extract_json_str(&body_str, "role");
            let archive_now = extract_json_bool(&body_str, "archive").unwrap_or(false);
            let existing = load_tracker(&state.data_dir);
            let rep = posting_integrity_guard(&jd, &url, &existing);
            if archive_now && !app_id.trim().is_empty() && !jd.trim().is_empty() {
                let _ = archive_jd_posting(&state.data_dir, &app_id, &company, &role, &url, &jd);
            }
            write_json(&mut stream, "200 OK", &posting_guard_to_json(&rep), next_csrf.as_deref())
        }
        ("POST", "/api/contract/audit") => {
            let contract = extract_json_str(&body_str, "contract_text");
            let app_id = extract_json_str(&body_str, "app_id");
            let jd_inline = extract_json_str(&body_str, "archived_jd");
            let archived = if !jd_inline.trim().is_empty() {
                Some(jd_inline)
            } else if !app_id.trim().is_empty() {
                load_archived_posting_for_app(&state.data_dir, &app_id)
            } else {
                None
            };
            let base = extract_json_f64(&body_str, "offer_base_chf").unwrap_or(0.0);
            let bonus = extract_json_f64(&body_str, "offer_bonus_chf").unwrap_or(0.0);
            let equity = extract_json_f64(&body_str, "offer_equity_annual_chf").unwrap_or(0.0);
            let has_13th = extract_json_bool(&body_str, "offer_has_13th").unwrap_or(false);
            let cur = extract_json_f64(&body_str, "current_all_in_chf").unwrap_or(0.0);
            let rep = audit_offer_contract(&contract, archived.as_deref(), base, bonus, equity, has_13th, cur);
            write_json(&mut stream, "200 OK", &contract_audit_to_json(&rep), next_csrf.as_deref())
        }
        ("POST", "/api/swiss/salary") => {
            let canton = {
                let s = extract_json_str(&body_str, "canton");
                if s.is_empty() { "BE".to_string() } else { s }
            };
            let tier = {
                let s = extract_json_str(&body_str, "tier");
                if s.is_empty() { "Senior".to_string() } else { s }
            };
            let arch = {
                let s = extract_json_str(&body_str, "archetype");
                if s.is_empty() { "Systems / Rust".to_string() } else { s }
            };
            let yrs = extract_json_f64(&body_str, "years_exp").unwrap_or(7.0).clamp(0.0, 40.0) as u32;
            let est = estimate_swiss_salary(&canton, &tier, &arch, yrs);
            write_json(&mut stream, "200 OK", &swiss_salary_to_json(&est), next_csrf.as_deref())
        }
        ("GET", "/api/swiss/rav-csv") => {
            let lang = query_param(full_path, "lang").unwrap_or_else(|| "de".to_string());
            let entries = load_tracker(&state.data_dir);
            let csv = export_rav_nachweis_csv(&entries, &lang);
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/csv; charset=utf-8\r\nContent-Disposition: attachment; filename=\"NALA_RAV_Nachweis_{}.csv\"\r\nContent-Length: {}\r\nCache-Control: no-store\r\n{}Connection: close\r\n\r\n",
                lang,
                csv.len(),
                HTTP_SECURITY_HEADERS
            );
            stream.write_all(hdr.as_bytes())?;
            stream.write_all(csv.as_bytes())
        }
        ("GET", "/api/employers") => {
            let q = query_param(full_path, "q").unwrap_or_default();
            let c = query_param(full_path, "canton").unwrap_or_default();
            let hits = search_employer_registry(&q, &c);
            write_json(&mut stream, "200 OK", &employer_registry_to_json(&hits), None)
        }
        ("POST", "/api/map/receipt") => {
            let cfg = load_settings(&state.data_dir);
            let titles = extract_json_str(&body_str, "titles");
            let loc = extract_json_str(&body_str, "location");
            let js = shared_map_dry_run_receipt_json(&titles, &loc, cfg.shared_map_consent);
            write_json(&mut stream, "200 OK", &js, next_csrf.as_deref())
        }
        ("GET", "/api/doctor") => {
            let js = doctor_check_data_json(&state.data_dir);
            write_json(&mut stream, "200 OK", &js, None)
        }
        ("POST", "/mcp") => {
            let resp = handle_mcp_jsonrpc(&body_str);
            write_json(&mut stream, "200 OK", &resp, next_csrf.as_deref())
        }
        _ => write_json(
            &mut stream,
            "404 Not Found",
            "{\"ok\":false,\"error\":\"ROUTE_NOT_FOUND\"}",
            None,
        ),
    }
}

fn find_double_crlf(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn query_param(full_path: &str, key: &str) -> Option<String> {
    let qs = full_path.split_once('?')?.1;
    for pair in qs.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode_basic(v));
            }
        }
    }
    None
}

fn url_decode_basic(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(b) = u8::from_str_radix(hex_str, 16) {
                    out.push(b);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn write_json<W: Write>(
    stream: &mut W,
    status: &str,
    body: &str,
    next_csrf: Option<&str>,
) -> std::io::Result<()> {
    let csrf_hdr = next_csrf
        .map(|t| format!("X-NALA-CSRF-Next: {}\r\n", t))
        .unwrap_or_default();
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\n{}{}Connection: close\r\n\r\n{}",
        status,
        body.len(),
        HTTP_SECURITY_HEADERS,
        csrf_hdr,
        body
    );
    stream.write_all(resp.as_bytes())
}

fn write_html<W: Write>(stream: &mut W, html: &str) -> std::io::Result<()> {
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\n{}Connection: close\r\n\r\n{}",
        html.len(),
        HTTP_SECURITY_HEADERS,
        html
    );
    stream.write_all(resp.as_bytes())
}

/// Pure-Rust zero-crate Base64 decoder for browser file uploads.
fn decode_base64(input: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => continue,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_decode_zero_crates() {
        let decoded = decode_base64("TkFMQS1DVi10VW5Fcg==");
        assert_eq!(String::from_utf8(decoded).unwrap(), "NALA-CV-tUnEr");
    }
}
