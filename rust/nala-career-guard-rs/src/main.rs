#![forbid(unsafe_code)]
//! NALA-Career-Guard-RS v1.8.2 — 100% Pure Safe Rust (0 Crates, 0% Python)
//! Defensive Security Guard for Master-MD/NALA-CV-tUNer-career-ops:
//! - CVE-2026-88061 (HIGH): Blocks non-loopback bind, Cross-Origin requests, and unauthenticated API calls.
//! - GHSA-x4g9-f33j-wx96 (MEDIUM): Rejects sender-supplied/forged Authentication-Results DMARC headers.
//! - GHSA-rm8h-2825-ww26 (MEDIUM): Hard never-submit guard blocking Enter/Space accidental form submission.

use std::net::IpAddr;

pub const VERSION: &str = "1.8.2";

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// CVE-2026-88061: Strict loopback-only bind validator (blocks 0.0.0.0, ::, LAN/WAN interfaces).
pub fn validate_loopback_bind(host: &str) -> Result<(), &'static str> {
    if host == "localhost" {
        return Ok(());
    }
    let ip: IpAddr = host.parse().map_err(|_| "CVE_2026_88061_INVALID_BIND_HOST")?;
    if !ip.is_loopback() {
        return Err("CVE_2026_88061_NON_LOOPBACK_BIND_BLOCKED");
    }
    Ok(())
}

/// CVE-2026-88061: Strict Origin + CSRF token validator blocking cross-origin RCE/CSRF.
pub fn validate_api_request(
    origin: Option<&str>,
    csrf_token: Option<&str>,
    expected_token: &str,
) -> Result<(), &'static str> {
    if let Some(orig) = origin {
        let lower = orig.trim().to_ascii_lowercase();
        let allowed = lower == "http://127.0.0.1"
            || lower.starts_with("http://127.0.0.1:")
            || lower == "http://localhost"
            || lower.starts_with("http://localhost:")
            || lower == "http://[::1]"
            || lower.starts_with("http://[::1]:");
        if !allowed {
            return Err("CVE_2026_88061_CROSS_ORIGIN_BLOCKED");
        }
    }
    let tok = csrf_token.ok_or("CVE_2026_88061_MISSING_AUTH_TOKEN")?;
    if !ct_eq(tok.trim().as_bytes(), expected_token.as_bytes()) {
        return Err("CVE_2026_88061_INVALID_AUTH_TOKEN");
    }
    Ok(())
}

/// GHSA-x4g9-f33j-wx96: Validates DMARC Authentication-Results strictly from the top-most trusted
/// local receiving MTA header (rejects duplicate/sender-injected Authentication-Results headers).
pub fn validate_dmarc_headers(headers: &[(&str, &str)], trusted_mta_authserv_id: &str) -> Result<(), &'static str> {
    let mut auth_headers: Vec<&str> = Vec::new();
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("authentication-results") {
            auth_headers.push(v.trim());
        }
    }
    if auth_headers.is_empty() {
        return Err("GHSA_X4G9_MISSING_AUTH_RESULTS");
    }
    // Sender-injected header spoofing often leaves multiple Authentication-Results headers
    if auth_headers.len() > 1 {
        return Err("GHSA_X4G9_MULTIPLE_AUTH_RESULTS_SPOOF_RISK");
    }
    let top = auth_headers[0];
    let prefix = format!("{};", trusted_mta_authserv_id);
    if !top.starts_with(&prefix) {
        return Err("GHSA_X4G9_UNTRUSTED_AUTHSERV_ID");
    }
    if !top.to_ascii_lowercase().contains("dmarc=pass") {
        return Err("GHSA_X4G9_DMARC_NOT_PASS");
    }
    Ok(())
}

/// GHSA-rm8h-2825-ww26: Hard never-submit guard — blocks accidental Enter/Space keypresses and
/// requires explicit human 2-click approval before any job application submission.
pub fn allow_form_action(key_event: &str, human_confirm: Option<&str>) -> Result<(), &'static str> {
    let k = key_event.trim().to_ascii_lowercase();
    if k.is_empty() || k == "enter" || k == "space" || k == "return" || k == "submit_auto" {
        return Err("GHSA_RM8H_AUTO_SUBMIT_KEY_BLOCKED");
    }
    match human_confirm {
        Some("HUMAN_2CLICK_SUBMIT_APPROVED") => Ok(()),
        _ => Err("GHSA_RM8H_EXPLICIT_HUMAN_2CLICK_REQUIRED"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("selftest");
    match cmd {
        "selftest" => {
            assert!(validate_loopback_bind("127.0.0.1").is_ok());
            assert!(validate_loopback_bind("0.0.0.0").is_err());
            assert!(validate_api_request(Some("https://evil.example"), Some("tok"), "tok").is_err());
            assert!(validate_api_request(Some("http://127.0.0.1:3000"), Some("tok"), "tok").is_ok());
            assert!(validate_dmarc_headers(&[("Authentication-Results", "evil.sender; dmarc=pass")], "mx.google.com").is_err());
            assert!(validate_dmarc_headers(&[("Authentication-Results", "mx.google.com; dmarc=pass")], "mx.google.com").is_ok());
            assert!(allow_form_action("Enter", Some("HUMAN_2CLICK_SUBMIT_APPROVED")).is_err());
            assert!(allow_form_action("Space", Some("HUMAN_2CLICK_SUBMIT_APPROVED")).is_err());
            assert!(allow_form_action("click_review_submit", Some("HUMAN_2CLICK_SUBMIT_APPROVED")).is_ok());
            println!(
                "{{\"ok\":true,\"engine\":\"nala-career-guard-rs\",\"version\":\"{}\",\"cve_2026_88061\":\"HARDENED\",\"ghsa_x4g9\":\"HARDENED\",\"ghsa_rm8h\":\"HARDENED\",\"zero_python\":true,\"forbid_unsafe_code\":true}}",
                VERSION
            );
        }
        _ => {
            println!("nala-career-guard-rs {} — usage: nala-career-guard-rs selftest", VERSION);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cve_2026_88061_loopback_and_origin() {
        assert!(validate_loopback_bind("127.0.0.1").is_ok());
        assert!(validate_loopback_bind("::1").is_ok());
        assert!(validate_loopback_bind("localhost").is_ok());
        assert!(validate_loopback_bind("0.0.0.0").is_err());
        assert!(validate_loopback_bind("198.51.100.10").is_err());

        assert!(validate_api_request(Some("https://attacker.com"), Some("secret"), "secret").is_err());
        assert!(validate_api_request(Some("http://127.0.0.1:8080"), None, "secret").is_err());
        assert!(validate_api_request(Some("http://127.0.0.1:8080"), Some("wrong"), "secret").is_err());
        assert!(validate_api_request(Some("http://127.0.0.1:8080"), Some("secret"), "secret").is_ok());
    }

    #[test]
    fn test_ghsa_x4g9_dmarc_anti_spoof() {
        let spoofed = [
            ("Authentication-Results", "mx.google.com; dmarc=pass"),
            ("Authentication-Results", "attacker.mail; dmarc=pass"),
        ];
        assert!(validate_dmarc_headers(&spoofed, "mx.google.com").is_err());
        assert!(validate_dmarc_headers(&[("Authentication-Results", "attacker.mail; dmarc=pass")], "mx.google.com").is_err());
        assert!(validate_dmarc_headers(&[("Authentication-Results", "mx.google.com; spf=pass; dmarc=pass")], "mx.google.com").is_ok());
    }

    #[test]
    fn test_ghsa_rm8h_never_submit_guard() {
        assert!(allow_form_action("Enter", None).is_err());
        assert!(allow_form_action("Enter", Some("HUMAN_2CLICK_SUBMIT_APPROVED")).is_err());
        assert!(allow_form_action(" ", Some("HUMAN_2CLICK_SUBMIT_APPROVED")).is_err());
        assert!(allow_form_action("Space", Some("HUMAN_2CLICK_SUBMIT_APPROVED")).is_err());
        assert!(allow_form_action("click_submit", None).is_err());
        assert!(allow_form_action("click_submit", Some("HUMAN_2CLICK_SUBMIT_APPROVED")).is_ok());
    }
}
