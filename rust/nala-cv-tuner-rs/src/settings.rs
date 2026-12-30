//! Persistent Local Settings & Developer/Lab (BETA) Gate (`#![forbid(unsafe_code)]`, 0 Crates).
//!
//! Safety & UX Defaults:
//! - `developer_mode` is STRICTLY `false` by default (`OFF`): Dream / REA / RSI tabs & endpoints
//!   remain hidden and fail-closed (`403 DEVELOPER_MODE_REQUIRED`) until explicitly opted in by the
//!   user after reading the Lab/Beta disclaimer.
//! - `legal_accepted` is `false` on first run so users explicitly acknowledge the MIT "AS IS"
//!   liability exclusion and third-party license/trademark attribution.
//! - `comfyui_endpoint` & `nala_brain_mcp_url` are empty by default (100% local standalone first).

use crate::hal::scan_hal;
use crate::security::{
    extract_json_bool, extract_json_str, json_esc, validate_external_url_no_ssrf,
};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct AppSettings {
    pub developer_mode: bool,
    pub legal_accepted: bool,
    pub shared_map_consent: bool,
    pub comfyui_endpoint: String,
    pub nala_brain_mcp_url: String,
    pub operating_mode: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            developer_mode: false,
            legal_accepted: false,
            shared_map_consent: false,
            comfyui_endpoint: String::new(),
            nala_brain_mcp_url: String::new(),
            operating_mode: "Easy (Zero-Dep Rust Sandbox)".to_string(),
        }
    }
}

pub fn load_settings(data_dir: &Path) -> AppSettings {
    let path = data_dir.join("settings.json");
    let Ok(txt) = fs::read_to_string(&path) else {
        return AppSettings::default();
    };
    let mut cfg = AppSettings::default();
    if let Some(d) = extract_json_bool(&txt, "developer_mode") {
        cfg.developer_mode = d;
    }
    if let Some(l) = extract_json_bool(&txt, "legal_accepted") {
        cfg.legal_accepted = l;
    }
    if let Some(sm) = extract_json_bool(&txt, "shared_map_consent") {
        cfg.shared_map_consent = sm;
    }
    let ce = extract_json_str(&txt, "comfyui_endpoint");
    if !ce.is_empty() {
        cfg.comfyui_endpoint = ce;
    }
    let nb = extract_json_str(&txt, "nala_brain_mcp_url");
    if !nb.is_empty() {
        cfg.nala_brain_mcp_url = nb;
    }
    let om = extract_json_str(&txt, "operating_mode");
    if !om.is_empty() {
        cfg.operating_mode = om;
    }
    cfg
}

pub fn save_settings(data_dir: &Path, cfg: &AppSettings) -> Result<(), String> {
    if !cfg.comfyui_endpoint.trim().is_empty() {
        validate_external_url_no_ssrf(&cfg.comfyui_endpoint, true)
            .map_err(|e| format!("Invalid ComfyUI endpoint ({e})"))?;
    }
    if !cfg.nala_brain_mcp_url.trim().is_empty() {
        validate_external_url_no_ssrf(&cfg.nala_brain_mcp_url, true)
            .map_err(|e| format!("Invalid NALA Core MCP URL ({e})"))?;
    }
    fs::create_dir_all(data_dir).map_err(|e| format!("mkdir settings dir: {e}"))?;
    let json = settings_to_json(cfg);
    let tmp = data_dir.join("settings.json.tmp");
    let dst = data_dir.join("settings.json");
    fs::write(&tmp, json).map_err(|e| format!("write settings tmp: {e}"))?;
    fs::rename(&tmp, &dst).map_err(|e| format!("rename settings: {e}"))?;
    Ok(())
}

pub fn settings_to_json(cfg: &AppSettings) -> String {
    format!(
        concat!(
            "{{\"ok\":true,\"developer_mode\":{},\"legal_accepted\":{},\"shared_map_consent\":{},",
            "\"comfyui_endpoint\":\"{}\",\"nala_brain_mcp_url\":\"{}\",\"operating_mode\":\"{}\"}}"
        ),
        cfg.developer_mode,
        cfg.legal_accepted,
        cfg.shared_map_consent,
        json_esc(&cfg.comfyui_endpoint),
        json_esc(&cfg.nala_brain_mcp_url),
        json_esc(&cfg.operating_mode)
    )
}

/// Evaluates Photo-tUnEr (`NALA-iMaGe` / ComfyUI) connectivity in strict Local-First priority:
/// 1. Local ComfyUI on `127.0.0.1:8188` or `127.0.0.1:7860`
/// 2. Opt-In NALA-OS / NALA Core ComfyUI or MCP Bridge (`NALA_COMFYUI_ENDPOINT` / Settings / `:18700`)
/// 3. Standalone fallback -> offers clean, non-destructive Tri-OS ComfyUI Setup Wizard instructions.
pub fn build_photo_tuner_status_json(cfg: &AppSettings) -> String {
    let hal = scan_hal();
    let local_8188 = hal.services.iter().any(|s| s.id == "comfyui_8188" && s.online);
    let local_7860 = hal.services.iter().any(|s| s.id == "comfyui_7860" && s.online);
    let local_mcp = hal.services.iter().any(|s| s.id == "nala_mcp" && s.online);
    let env_comfy = std::env::var("NALA_COMFYUI_ENDPOINT")
        .ok()
        .filter(|s| !s.trim().is_empty());

    let (mode, active_endpoint, connected, summary) = if local_8188 {
        (
            "local_comfyui",
            "http://127.0.0.1:8188".to_string(),
            true,
            "Lokales ComfyUI auf 127.0.0.1:8188 verbunden (NALA-iMaGe / Photo-tUnEr bereit, 0 % Cloud).".to_string(),
        )
    } else if local_7860 {
        (
            "local_comfyui",
            "http://127.0.0.1:7860".to_string(),
            true,
            "Lokales ComfyUI/Studio auf 127.0.0.1:7860 verbunden (NALA-iMaGe / Photo-tUnEr bereit, 0 % Cloud).".to_string(),
        )
    } else if !cfg.comfyui_endpoint.trim().is_empty() {
        (
            "nala_brain_optin",
            cfg.comfyui_endpoint.clone(),
            true,
            format!("Opt-In NALA-OS / ComfyUI Endpunkt konfiguriert: {}.", cfg.comfyui_endpoint),
        )
    } else if let Some(ep) = env_comfy {
        (
            "nala_brain_optin",
            ep.clone(),
            true,
            format!("NALA_COMFYUI_ENDPOINT aktiv: {}.", ep),
        )
    } else if local_mcp || !cfg.nala_brain_mcp_url.trim().is_empty() {
        (
            "nala_brain_mcp_bridge",
            if cfg.nala_brain_mcp_url.is_empty() {
                "http://127.0.0.1:18700".to_string()
            } else {
                cfg.nala_brain_mcp_url.clone()
            },
            true,
            "NALA Core MCP-Brücke erkannt — Photo-tUnEr kann Portraits über deine lokale NALA-OS ComfyUI-Instanz anfragen.".to_string(),
        )
    } else {
        (
            "not_installed_standalone",
            String::new(),
            false,
            "Kein lokales ComfyUI und kein NALA-OS / NALA Core MCP verbunden. Photo-tUnEr ist optional pausiert (alle CV-Studio-, Vault- & ATS-Funktionen laufen 100 % eigenständig). Nutze den Tri-OS ComfyUI Setup-Wizard unten oder verbinde NALA Core via MCP.".to_string(),
        )
    };

    let (wizard_os, wizard_title, wizard_cmd) = match hal.hardware.os.as_str() {
        "macos" => (
            "macOS (Apple Silicon Metal / Intel)",
            "ComfyUI Desktop / Homebrew lokal für macOS installieren (optional)",
            "1) Offizielles ComfyUI Desktop für macOS laden: https://www.comfy.org/download  ODER via Terminal:\n2) brew install git cmake && git clone https://github.com/comfyanonymous/ComfyUI.git ~/ComfyUI\n3) Starte ComfyUI lokal auf Port 8188 (127.0.0.1:8188) — NALA-CV-tUnEr erkennt es sofort automatisch!",
        ),
        "windows" => (
            "Windows 10/11 (CUDA / DirectML / Vulkan)",
            "ComfyUI Portable / Desktop lokal für Windows installieren (optional)",
            "1) Offizielles ComfyUI Desktop oder Portable ZIP laden: https://www.comfy.org/download\n2) Entpacken und run_nvidia_gpu.bat (oder run_cpu.bat) starten -> lauscht lokal auf http://127.0.0.1:8188\n3) Im Photo-tUnEr auf 'Verbindung prüfen' klicken — 100 % lokal ohne Cloud!",
        ),
        _ => (
            "Linux / Ubuntu (CUDA / ROCm / CPU)",
            "ComfyUI lokal für Linux / Ubuntu einrichten (optional)",
            "1) Offizielles ComfyUI AppImage / Repo von https://github.com/comfyanonymous/ComfyUI beziehen\n2) Lokal auf 127.0.0.1:8188 starten (oder vorhandene NALA-OS ComfyUI-Instanz via Opt-In URL / MCP verbinden)\n3) Im Photo-tUnEr auf 'Verbindung prüfen' klicken.",
        ),
    };

    let ram_advice = if hal.hardware.total_ram_gb >= 24.0 {
        format!("{:.0} GB RAM erkannt: FLUX / SDXL Portrait-Workflows laufen lokal flüssig.", hal.hardware.total_ram_gb)
    } else if hal.hardware.total_ram_gb >= 12.0 {
        format!("{:.0} GB RAM erkannt: SDXL-Turbo / GGUF-Q4 Portrait-Workflows empfohlen.", hal.hardware.total_ram_gb)
    } else {
        format!("{:.0} GB RAM erkannt: Kompakter SD1.5 / Remote NALA Core MCP-Modus empfohlen.", hal.hardware.total_ram_gb)
    };

    format!(
        concat!(
            "{{\"ok\":true,\"brand\":\"NALA-iMaGe / Photo-tUnEr\",\"mode\":\"{}\",",
            "\"connected\":{},\"active_endpoint\":\"{}\",\"summary\":\"{}\",",
            "\"hardware_advice\":\"{}\",\"wizard\":{{\"os\":\"{}\",\"title\":\"{}\",\"steps\":\"{}\"}}}}"
        ),
        json_esc(mode),
        connected,
        json_esc(&active_endpoint),
        json_esc(&summary),
        json_esc(&ram_advice),
        json_esc(wizard_os),
        json_esc(wizard_title),
        json_esc(wizard_cmd)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::now_nanos;

    #[test]
    fn test_developer_mode_defaults_off_and_persists() {
        let dir = std::env::temp_dir().join(format!("nala_cv_cfg_{}", now_nanos()));
        let def = load_settings(&dir);
        assert!(!def.developer_mode, "Developer/Lab mode MUST default to OFF");
        assert!(!def.legal_accepted, "Legal disclaimer MUST require explicit user acceptance");

        let mut next = def.clone();
        next.developer_mode = true;
        next.legal_accepted = true;
        save_settings(&dir, &next).expect("save ok");

        let reloaded = load_settings(&dir);
        assert!(reloaded.developer_mode);
        assert!(reloaded.legal_accepted);
        let _ = fs::remove_dir_all(&dir);
    }
}
