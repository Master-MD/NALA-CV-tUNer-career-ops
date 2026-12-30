//! Zero-Python Local Evidence Vault & Document Extractor (`#![forbid(unsafe_code)]`, 0 Crates).
//!
//! Replaces Python `Docling` + `ChromaDB` (~520 MB venv) with:
//! - Pure-Rust document text extraction for Markdown, TXT, HTML, RTF, EML, PDF literal/stream text,
//!   and DOCX/ODT XML containers (native `unzip -p` / `textutil` fallback when installed, 0% Python).
//! - Atomic FIPS-SHA-256 Evidence Vault (`vault_docs.jsonl`) storing CVs, work references (`#reference`),
//!   diplomas (`#diploma`), certificates (`#certificate`), and cover letters (`#cover_letter`).
//! - Fast in-memory BM25 + character-trigram cosine similarity search (`< 1 ms`) powering the
//!   **Evidence-Lock Matrix** (binding every CV skill/claim to a real documentary proof!).
//! - Optional Paperless-ngx archiver (`PAPERLESS_URL` + `PAPERLESS_TOKEN` via env, SSRF-guarded).

use crate::security::{
    extract_json_str, json_esc, now_unix, safe_join_filename, sha256_hex,
    validate_external_url_no_ssrf,
};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug)]
pub struct VaultDocument {
    pub id: String,
    pub filename: String,
    pub doc_type: String, // "cv" | "cover_letter" | "reference" | "diploma" | "certificate"
    pub sha256: String,
    pub ingested_unix: u64,
    pub paperless_status: String,
    pub text: String,
    pub extracted_skills: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct EvidenceMatch {
    pub doc_id: String,
    pub filename: String,
    pub doc_type: String,
    pub score: f64,
    pub excerpt: String,
}

pub fn default_data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("NALA_CV_DATA_DIR") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".nala_cv_tuner")
}

/// Extracts plain text from uploaded bytes or file path without Python.
pub fn extract_text_zero_python(filename: &str, bytes: &[u8]) -> String {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".md")
        || lower.ends_with(".txt")
        || lower.ends_with(".eml")
        || lower.ends_with(".tex")
        || lower.ends_with(".json")
        || lower.ends_with(".yml")
        || lower.ends_with(".yaml")
    {
        return String::from_utf8_lossy(bytes).to_string();
    }
    if lower.ends_with(".html") || lower.ends_with(".htm") || lower.ends_with(".xml") {
        return strip_xml_html_tags(&String::from_utf8_lossy(bytes));
    }
    if lower.ends_with(".rtf") {
        return strip_rtf_controls(&String::from_utf8_lossy(bytes));
    }
    if lower.ends_with(".pdf") {
        // Wave-2 Dream CV-RSI-01: Pure Safe Rust RFC-1951 FlateDecode PDF stream decompression FIRST!
        let flate_text = crate::inflate::extract_pdf_flate_streams_text(bytes);
        let raw_text = extract_pdf_text_pure_rust(bytes);
        let combined = if !flate_text.is_empty() && !raw_text.is_empty() {
            format!("{}\n{}", flate_text, raw_text)
        } else if !flate_text.is_empty() {
            flate_text
        } else {
            raw_text
        };
        if combined.len() >= 40 {
            return combined;
        }
        if let Some(native) = extract_via_native_os_helper(filename, bytes) {
            if native.len() > combined.len() {
                return native;
            }
        }
        return combined;
    }
    if lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".tif")
        || lower.ends_with(".tiff")
        || lower.ends_with(".webp")
    {
        // Optional zero-Python local OCR via tesseract CLI if installed on host
        if let Some(ocr) = extract_via_native_os_helper(filename, bytes) {
            if !ocr.trim().is_empty() {
                return ocr;
            }
        }
    }
    if lower.ends_with(".docx") || lower.ends_with(".odt") {
        if let Some(native) = extract_via_native_os_helper(filename, bytes) {
            if !native.trim().is_empty() {
                return native;
            }
        }
    }
    // Fallback: extract printable UTF-8/ASCII runs
    extract_printable_runs(bytes)
}

fn strip_xml_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    let mut last_ws = true;
    for ch in input.chars() {
        if ch == '<' {
            in_tag = true;
            if !last_ws {
                out.push(' ');
                last_ws = true;
            }
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            if ch.is_whitespace() {
                if !last_ws {
                    out.push(' ');
                    last_ws = true;
                }
            } else {
                out.push(ch);
                last_ws = false;
            }
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .trim()
        .to_string()
}

fn strip_rtf_controls(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '{' | '}' => i += 1,
            '\\' => {
                i += 1;
                while i < chars.len() && chars[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                if i < chars.len() && chars[i] == ' ' {
                    out.push(' ');
                    i += 1;
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out.trim().to_string()
}

/// Pure-Rust PDF parenthesized string extractor (extracts readable text chunks from uncompressed PDF streams).
fn extract_pdf_text_pure_rust(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    let mut depth = 0usize;
    let mut buf = String::new();
    let mut escaped = false;
    while i < bytes.len() {
        let b = bytes[i];
        if depth == 0 {
            if b == b'(' {
                depth = 1;
                buf.clear();
            }
        } else if escaped {
            match b {
                b'n' => buf.push('\n'),
                b'r' => buf.push('\r'),
                b't' => buf.push('\t'),
                other => buf.push(other as char),
            }
            escaped = false;
        } else if b == b'\\' {
            escaped = true;
        } else if b == b'(' {
            depth += 1;
            buf.push('(');
        } else if b == b')' {
            depth -= 1;
            if depth == 0 {
                let clean = buf.trim();
                if clean.len() >= 2
                    && clean
                        .chars()
                        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
                        .count()
                        * 2
                        >= clean.len()
                {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(clean);
                }
            } else {
                buf.push(')');
            }
        } else if (0x20..=0x7e).contains(&b) || b >= 0xC0 {
            buf.push(b as char);
        }
        i += 1;
    }
    out
}

/// Uses native OS built-in tools (`textutil` on macOS, `unzip -p` on POSIX for DOCX/ODT, `pdftotext` if installed) — 0% Python!
fn extract_via_native_os_helper(filename: &str, bytes: &[u8]) -> Option<String> {
    let tmp_dir = std::env::temp_dir().join(format!("nala_cv_ext_{}", std::process::id()));
    let _ = fs::create_dir_all(&tmp_dir);
    let safe_path = safe_join_filename(&tmp_dir, filename).ok()?;
    fs::write(&safe_path, bytes).ok()?;

    let lower = filename.to_ascii_lowercase();
    let res = if lower.ends_with(".docx") {
        Command::new("unzip")
            .args(["-p", safe_path.to_str()?, "word/document.xml"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| strip_xml_html_tags(&String::from_utf8_lossy(&o.stdout)))
    } else if lower.ends_with(".odt") {
        Command::new("unzip")
            .args(["-p", safe_path.to_str()?, "content.xml"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| strip_xml_html_tags(&String::from_utf8_lossy(&o.stdout)))
    } else if lower.ends_with(".pdf") {
        Command::new("pdftotext")
            .args([safe_path.to_str()?, "-"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
    } else if lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".tif")
        || lower.ends_with(".tiff")
        || lower.ends_with(".webp")
    {
        Command::new("tesseract")
            .args([safe_path.to_str()?, "stdout", "-l", "deu+eng+fra+ita"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
    } else if cfg!(target_os = "macos") {
        Command::new("textutil")
            .args(["-convert", "txt", "-stdout", safe_path.to_str()?])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
    } else {
        None
    };

    let _ = fs::remove_file(&safe_path);
    res
}

fn extract_printable_runs(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut run = String::new();
    for &b in bytes {
        if (0x20..=0x7e).contains(&b) || b == b'\n' || b == b'\t' {
            run.push(b as char);
        } else {
            if run.len() >= 5 {
                out.push_str(run.trim());
                out.push(' ');
            }
            run.clear();
        }
    }
    if run.len() >= 5 {
        out.push_str(run.trim());
    }
    out.trim().to_string()
}

/// Optional Paperless-ngx document forwarding (strictly env-configured & SSRF-checked).
pub fn maybe_archive_paperless(filename: &str, file_path: &Path, doc_type: &str) -> String {
    let Ok(url) = std::env::var("PAPERLESS_URL") else {
        return "Skipped (PAPERLESS_URL not configured)".to_string();
    };
    let Ok(token) = std::env::var("PAPERLESS_TOKEN") else {
        return "Skipped (PAPERLESS_TOKEN not configured)".to_string();
    };
    if url.trim().is_empty() || token.trim().is_empty() {
        return "Skipped".to_string();
    }
    if validate_external_url_no_ssrf(&url, true).is_err() {
        return "Blocked (sHeriFF SSRF Guard)".to_string();
    }
    let endpoint = format!(
        "{}/api/documents/post_document/",
        url.trim_end_matches('/')
    );
    let auth_hdr = format!("Authorization: Token {}", token.trim());
    let file_arg = format!("document=@{}", file_path.display());
    let title_arg = format!("title={}", filename);
    let tag_arg = format!("tags={}", doc_type);

    match Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "6",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code}",
            "-H",
            &auth_hdr,
            "-F",
            &file_arg,
            "-F",
            &title_arg,
            "-F",
            &tag_arg,
            &endpoint,
        ])
        .output()
    {
        Ok(o) if o.status.success() => {
            let code = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if code == "200" || code == "202" {
                format!("Archived (HTTP {})", code)
            } else {
                format!("Paperless HTTP {}", code)
            }
        }
        _ => "Paperless unreachable (saved in Local Rust Vault)".to_string(),
    }
}

pub fn tokenize_terms(text: &str) -> Vec<String> {
    let mut terms = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '+' || ch == '#' {
            for lc in ch.to_lowercase() {
                cur.push(lc);
            }
        } else if !cur.is_empty() {
            if cur.len() >= 2 {
                terms.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= 2 {
        terms.push(cur);
    }
    terms
}

fn char_trigrams(text: &str) -> HashMap<[char; 3], u32> {
    let chars: Vec<char> = text.to_lowercase().chars().take(4096).collect();
    let mut map = HashMap::new();
    if chars.len() < 3 {
        return map;
    }
    for w in chars.windows(3) {
        *map.entry([w[0], w[1], w[2]]).or_insert(0) += 1;
    }
    map
}

fn trigram_cosine(a: &HashMap<[char; 3], u32>, b: &HashMap<[char; 3], u32>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0f64;
    let mut na = 0.0f64;
    let mut nb = 0.0f64;
    for (k, &va) in a {
        let fa = va as f64;
        na += fa * fa;
        if let Some(&vb) = b.get(k) {
            dot += fa * (vb as f64);
        }
    }
    for &vb in b.values() {
        let fb = vb as f64;
        nb += fb * fb;
    }
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na.sqrt() * nb.sqrt())
    }
}

pub fn extract_known_skills(text: &str) -> Vec<String> {
    const SKILL_BANK: &[&str] = &[
        "Rust", "Swift", "SwiftUI", "TypeScript", "JavaScript", "Go", "C++", "C#", "Java", "SQL",
        "PostgreSQL", "SQLite", "Docker", "Kubernetes", "Linux", "Proxmox", "AWS", "GCP", "Azure",
        "Terraform", "Git", "CI/CD", "REST", "GraphQL", "gRPC", "MCP", "LLM", "RAG", "Ollama",
        "vLLM", "llama.cpp", "PyTorch", "MLX", "CUDA", "ROCm", "Metal", "WebGL", "React", "Vue",
        "HTML5", "CSS3", "Tailwind", "Security", "OWASP", "Zero-Trust", "TLS", "DevOps", "SRE",
        "Scrum", "Agile", "Leadership", "Architecture", "Product Management", "SAP", "ERP",
        "Treuhand", "ISO 27001", "revDSG", "GDPR", "ComfyUI", "CAD", "3D-Druck", "Deutsch",
        "English", "Français", "Italiano", "Rumantsch",
    ];
    let lower = text.to_ascii_lowercase();
    let mut found = Vec::new();
    for &skill in SKILL_BANK {
        let needle = skill.to_ascii_lowercase();
        if lower.contains(&needle) {
            found.push(skill.to_string());
        }
    }
    found
}

pub fn load_vault(data_dir: &Path) -> Vec<VaultDocument> {
    let path = data_dir.join("vault_docs.jsonl");
    let Ok(content) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut docs = Vec::new();
    for line in content.lines() {
        let l = line.trim();
        if l.is_empty() || !l.starts_with('{') {
            continue;
        }
        let id = extract_json_str(l, "id");
        let filename = extract_json_str(l, "filename");
        let doc_type = extract_json_str(l, "doc_type");
        let sha256 = extract_json_str(l, "sha256");
        let paperless_status = extract_json_str(l, "paperless_status");
        let text = extract_json_str(l, "text");
        let skills_raw = extract_json_str(l, "skills_csv");
        let extracted_skills: Vec<String> = skills_raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !id.is_empty() {
            docs.push(VaultDocument {
                id,
                filename,
                doc_type,
                sha256,
                ingested_unix: now_unix(),
                paperless_status,
                text,
                extracted_skills,
            });
        }
    }
    docs
}

pub fn save_vault(data_dir: &Path, docs: &[VaultDocument]) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|e| format!("create vault dir failed: {e}"))?;
    let mut buf = String::new();
    for d in docs {
        let skills_csv = d.extracted_skills.join(", ");
        buf.push_str(&format!(
            "{{\"id\":\"{}\",\"filename\":\"{}\",\"doc_type\":\"{}\",\"sha256\":\"{}\",\"ingested_unix\":{},\"paperless_status\":\"{}\",\"skills_csv\":\"{}\",\"text\":\"{}\"}}\n",
            json_esc(&d.id),
            json_esc(&d.filename),
            json_esc(&d.doc_type),
            json_esc(&d.sha256),
            d.ingested_unix,
            json_esc(&d.paperless_status),
            json_esc(&skills_csv),
            json_esc(&d.text)
        ));
    }
    let tmp = data_dir.join("vault_docs.jsonl.tmp");
    let dst = data_dir.join("vault_docs.jsonl");
    fs::write(&tmp, buf).map_err(|e| format!("write vault tmp failed: {e}"))?;
    fs::rename(&tmp, &dst).map_err(|e| format!("atomic rename vault failed: {e}"))?;
    Ok(())
}

/// Ingests a document into the Zero-Python Rust Evidence Vault (atomic write + optional Paperless archive).
pub fn ingest_document(
    data_dir: &Path,
    raw_filename: &str,
    doc_type: &str,
    raw_bytes: &[u8],
) -> Result<VaultDocument, String> {
    let uploads_dir = data_dir.join("uploads");
    fs::create_dir_all(&uploads_dir).map_err(|e| format!("mkdir uploads: {e}"))?;
    let safe_path = safe_join_filename(&uploads_dir, raw_filename)
        .map_err(|e| format!("security block: {e}"))?;
    let clean_name = safe_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "document.txt".to_string());

    fs::write(&safe_path, raw_bytes).map_err(|e| format!("write upload: {e}"))?;
    let paperless_status = maybe_archive_paperless(&clean_name, &safe_path, doc_type);
    let text = extract_text_zero_python(&clean_name, raw_bytes);
    let digest = sha256_hex(raw_bytes);
    let skills = extract_known_skills(&text);

    let doc = VaultDocument {
        id: format!("{}_{}", doc_type, &digest[..12]),
        filename: clean_name,
        doc_type: doc_type.to_string(),
        sha256: digest,
        ingested_unix: now_unix(),
        paperless_status,
        text,
        extracted_skills: skills,
    };

    let mut docs = load_vault(data_dir);
    docs.retain(|d| d.id != doc.id);
    docs.push(doc.clone());
    save_vault(data_dir, &docs)?;
    Ok(doc)
}

/// Hybrid BM25 + Character-Trigram Cosine Search over the local Rust Evidence Vault (`< 1 ms`).
pub fn search_evidence(docs: &[VaultDocument], query: &str, top_k: usize) -> Vec<EvidenceMatch> {
    if docs.is_empty() || query.trim().is_empty() {
        return Vec::new();
    }
    let q_terms: HashSet<String> = tokenize_terms(query).into_iter().collect();
    let q_tri = char_trigrams(query);
    let n_docs = docs.len() as f64;

    let mut df: HashMap<String, usize> = HashMap::new();
    let doc_tokens: Vec<Vec<String>> = docs.iter().map(|d| tokenize_terms(&d.text)).collect();
    let avg_dl = (doc_tokens.iter().map(|t| t.len()).sum::<usize>() as f64 / n_docs).max(1.0);

    for toks in &doc_tokens {
        let uniq: HashSet<&String> = toks.iter().collect();
        for t in uniq {
            *df.entry(t.clone()).or_insert(0) += 1;
        }
    }

    let mut scored: Vec<EvidenceMatch> = Vec::new();
    for (idx, doc) in docs.iter().enumerate() {
        let toks = &doc_tokens[idx];
        let dl = toks.len() as f64;
        let mut tf_map: HashMap<&str, usize> = HashMap::new();
        for t in toks {
            *tf_map.entry(t.as_str()).or_insert(0) += 1;
        }

        let mut bm25 = 0.0f64;
        for qt in &q_terms {
            let tf = *tf_map.get(qt.as_str()).unwrap_or(&0) as f64;
            if tf > 0.0 {
                let d_freq = *df.get(qt).unwrap_or(&1) as f64;
                let idf = ((n_docs - d_freq + 0.5) / (d_freq + 0.5) + 1.0).ln();
                let k1 = 1.5;
                let b = 0.75;
                bm25 += idf * (tf * (k1 + 1.0)) / (tf + k1 * (1.0 - b + b * (dl / avg_dl)));
            }
        }
        let d_tri = char_trigrams(&doc.text);
        let tri_sim = trigram_cosine(&q_tri, &d_tri);
        let combined = (bm25 * 0.65) + (tri_sim * 3.5);

        if combined > 0.05 {
            let excerpt = build_best_excerpt(&doc.text, &q_terms);
            scored.push(EvidenceMatch {
                doc_id: doc.id.clone(),
                filename: doc.filename.clone(),
                doc_type: doc.doc_type.clone(),
                score: combined,
                excerpt,
            });
        }
    }

    scored.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(top_k);
    scored
}

fn build_best_excerpt(text: &str, q_terms: &HashSet<String>) -> String {
    for line in text.lines() {
        let lt = line.trim();
        if lt.len() < 8 {
            continue;
        }
        let lower = lt.to_ascii_lowercase();
        if q_terms.iter().any(|q| lower.contains(q)) {
            return lt.chars().take(180).collect();
        }
    }
    text.chars().take(180).collect()
}

pub fn vault_list_to_json(docs: &[VaultDocument]) -> String {
    let items: Vec<String> = docs
        .iter()
        .map(|d| {
            let skills: Vec<String> = d
                .extracted_skills
                .iter()
                .map(|s| format!("\"{}\"", json_esc(s)))
                .collect();
            format!(
                "{{\"id\":\"{}\",\"filename\":\"{}\",\"doc_type\":\"{}\",\"sha256\":\"{}\",\"paperless_status\":\"{}\",\"chars\":{},\"skills\":[{}]}}",
                json_esc(&d.id),
                json_esc(&d.filename),
                json_esc(&d.doc_type),
                json_esc(&d.sha256),
                json_esc(&d.paperless_status),
                d.text.len(),
                skills.join(",")
            )
        })
        .collect();
    format!("{{\"ok\":true,\"count\":{},\"documents\":[{}]}}", docs.len(), items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::now_nanos;

    #[test]
    fn test_zero_python_extraction_and_bm25_evidence_search() {
        let dir = std::env::temp_dir().join(format!("nala_cv_vault_test_{}", now_nanos()));
        let sample_ref = b"Arbeitszeugnis: Leitete erfolgreich die Rust Migration, Kubernetes Cluster Betrieb und ISO 27001 Audits mit 99.9% Verfuegbarkeit.";
        let doc = ingest_document(&dir, "Zeugnis_Lead_Engineer.txt", "reference", sample_ref)
            .expect("ingest ok");
        assert!(doc.extracted_skills.iter().any(|s| s == "Rust"));
        assert!(doc.extracted_skills.iter().any(|s| s == "Kubernetes"));

        let loaded = load_vault(&dir);
        assert_eq!(loaded.len(), 1);
        let hits = search_evidence(&loaded, "Rust Kubernetes ISO 27001", 3);
        assert_eq!(hits.len(), 1);
        assert!(hits[0].excerpt.contains("Rust"));
        let _ = fs::remove_dir_all(&dir);
    }
}
