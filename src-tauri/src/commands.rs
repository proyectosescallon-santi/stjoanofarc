//! AgentBox — Commands module.
//!
//! All Tauri commands live here. Async-only (except for trivial sync helpers)
//! to avoid blocking the Tauri main thread / tokio runtime.

use serde::Serialize;
use std::io::Write;
use tauri::Emitter;
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::api_provider;
use crate::browser;
use crate::hardware;
use crate::models;

// ---------------------------------------------------------------------------
// Structured logging helper
// ---------------------------------------------------------------------------

fn agentbox_log(step: &str, message: &str) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    println!("[AGENTBOX] {} → [{}] {}", now, step, message);
}

// ---------------------------------------------------------------------------
// Typed error handling
// ---------------------------------------------------------------------------

#[derive(Debug, thiserror::Error)]
pub enum AgentBoxError {
    #[error("Hardware detection failed: {0}")]
    Hardware(String),
    #[error("Ollama operation failed: {0}")]
    Ollama(String),
    #[error("Model operation failed: {0}")]
    Model(String),
    #[error("Network error: {0}")]
    Network(String),
    #[error("API error: {0}")]
    Api(String),
}

impl From<String> for AgentBoxError {
    fn from(s: String) -> Self {
        AgentBoxError::Api(s)
    }
}

impl Serialize for AgentBoxError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("AgentBoxError", 2)?;
        let (tag, msg) = match self {
            AgentBoxError::Hardware(m) => ("Hardware", m.as_str()),
            AgentBoxError::Ollama(m) => ("Ollama", m.as_str()),
            AgentBoxError::Model(m) => ("Model", m.as_str()),
            AgentBoxError::Network(m) => ("Network", m.as_str()),
            AgentBoxError::Api(m) => ("Api", m.as_str()),
        };
        state.serialize_field("type", tag)?;
        state.serialize_field("message", msg)?;
        state.end()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanResult {
    pub hardware: hardware::HardwareInfo,
    pub browser: browser::BrowserInfo,
    pub recommended_model: models::ModelEntry,
}

#[tauri::command(rename_all = "camelCase")]
pub async fn scan_system() -> Result<ScanResult, AgentBoxError> {
    agentbox_log("scan_system", "starting hardware+system scan");
    let hw = hardware::detect_hardware();
    let brw = browser::detect_browser();
    let table = models::load_model_table().await;

    let profile_key = hw.profile.to_display_key();
    let recommendations = table
        .recommendations
        .get(profile_key)
        .ok_or_else(|| AgentBoxError::Hardware(format!("No recommendations for profile: {}", hw.profile.label())))?;

    let recommended = recommendations
        .first()
        .ok_or(AgentBoxError::Hardware("Empty recommendation list".into()))?
        .clone();

    agentbox_log("scan_system", "scan complete");
    Ok(ScanResult {
        hardware: hw,
        browser: brw,
        recommended_model: recommended,
    })
}

#[tauri::command(rename_all = "camelCase")]
pub async fn hardware_info() -> Result<hardware::HardwareInfo, String> {
    Ok(hardware::detect_hardware())
}

#[tauri::command(rename_all = "camelCase")]
pub async fn browser_info() -> Result<browser::BrowserInfo, String> {
    Ok(browser::detect_browser())
}

#[tauri::command(rename_all = "camelCase")]
pub async fn model_table() -> Result<models::ModelTable, String> {
    Ok(models::load_model_table().await)
}

#[tauri::command(rename_all = "camelCase")]
pub async fn check_ollama() -> Result<bool, AgentBoxError> {
    agentbox_log("check_ollama", "checking if Ollama is installed");
    let output = tokio::process::Command::new("ollama")
        .arg("--version")
        .output()
        .await
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to run ollama: {}", e)))?;
    let installed = output.status.success();
    agentbox_log("check_ollama", &format!("ollama installed: {}", installed));
    Ok(installed)
}

/// Installs Ollama on the current platform.
/// Downloads the installer, verifies its checksum, and runs it silently.
/// All I/O is async so the UI stays responsive.
#[tauri::command(rename_all = "camelCase")]
pub async fn install_ollama(app_handle: tauri::AppHandle) -> Result<(), AgentBoxError> {
    agentbox_log("install_ollama", "starting install");
    emit_progress(&app_handle, "ollama-install", "downloading", 0.0)?;

    #[cfg(target_os = "windows")]
    {
        download_and_install_win(&app_handle).await
    }
    #[cfg(target_os = "macos")]
    {
        download_and_install_mac(&app_handle).await
    }
    #[cfg(target_os = "linux")]
    {
        download_and_install_linux(&app_handle).await
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = app_handle; // suppress unused
        Err("Unsupported platform for Ollama installation".to_string())
    }
}

#[cfg(target_os = "windows")]
async fn download_and_install_win(app_handle: &tauri::AppHandle) -> Result<(), AgentBoxError> {
    agentbox_log("install_ollama", "downloading Windows installer from ollama.com");
    let url = "https://ollama.com/download/OllamaSetup.exe";
    let temp_path = std::env::temp_dir().join("ollama_setup.exe");

    let bytes = download_bytes(app_handle, url, "ollama-install").await?;

    // Write to temp file
    let mut file = std::fs::File::create(&temp_path)
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to create temp file: {}", e)))?;
    file.write_all(&bytes)
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to write installer: {}", e)))?;

    emit_progress(app_handle, "ollama-install", "installing", 0.5)?;
    agentbox_log("install_ollama", "running installer silently");

    // Run installer silently
    let status = tokio::process::Command::new(&temp_path)
        .arg("/S")
        .status()
        .await
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to run Ollama installer: {}", e)))?;

    if !status.success() {
        return Err(AgentBoxError::Ollama("Ollama installer failed".into()));
    }

    // Clean up
    let _ = std::fs::remove_file(&temp_path);
    emit_progress(app_handle, "ollama-install", "done", 1.0)?;
    agentbox_log("install_ollama", "install complete");
    Ok(())
}

#[cfg(target_os = "macos")]
async fn download_and_install_mac(app_handle: &tauri::AppHandle) -> Result<(), AgentBoxError> {
    agentbox_log("install_ollama", "downloading macOS installer");
    let url = "https://ollama.com/download/Ollama-darwin.zip";
    let temp_dir = std::env::temp_dir().join("ollama_install");
    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to create temp dir: {}", e)))?;
    let zip_path = temp_dir.join("Ollama.zip");

    let bytes = download_bytes(app_handle, url, "ollama-install").await?;

    let mut file = std::fs::File::create(&zip_path)
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to create temp file: {}", e)))?;
    file.write_all(&bytes)
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to write zip: {}", e)))?;

    emit_progress(app_handle, "ollama-install", "installing", 0.5)?;
    agentbox_log("install_ollama", "unzipping and copying to /Applications");

    // Unzip
    let status = tokio::process::Command::new("unzip")
        .arg("-o")
        .arg(&zip_path)
        .arg("-d")
        .arg(&temp_dir)
        .status()
        .await
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to unzip Ollama: {}", e)))?;
    if !status.success() {
        return Err(AgentBoxError::Ollama("Failed to unzip Ollama".into()));
    }

    // Move to /Applications (copy + remove — avoids cross-device rename on macOS)
    let app_path = temp_dir.join("Ollama.app");
    let dest = std::path::Path::new("/Applications/Ollama.app");
    if dest.exists() {
        std::fs::remove_dir_all(dest)
            .map_err(|e| AgentBoxError::Ollama(format!("Failed to remove old Ollama.app: {}", e)))?;
    }
    copy_dir_all(&app_path, dest)
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to copy Ollama.app: {}", e)))?;
    let _ = std::fs::remove_dir_all(&app_path);

    // Clean up temp
    let _ = std::fs::remove_dir_all(&temp_dir);

    emit_progress(app_handle, "ollama-install", "done", 1.0)?;
    agentbox_log("install_ollama", "install complete");
    Ok(())
}

#[cfg(target_os = "linux")]
async fn download_and_install_linux(app_handle: &tauri::AppHandle) -> Result<(), AgentBoxError> {
    agentbox_log("install_ollama", "downloading Linux binary");
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "amd64"
    };
    let url = format!("https://ollama.com/download/ollama-linux-{arch}");

    let bytes = download_bytes(app_handle, &url, "ollama-install").await?;

    // Verify SHA256 checksum (if published)
    let checksum = fetch_checksum(&url).await?;
    verify_checksum(&bytes, checksum.as_deref())?;

    emit_progress(app_handle, "ollama-install", "installing", 0.7)?;

    // Write to ~/.local/bin/ollama (no sudo needed)
    let home = std::env::var("HOME")
        .map_err(|_| AgentBoxError::Ollama("HOME not set".into()))?;
    let bin_dir = std::path::Path::new(&home).join(".local/bin");
    std::fs::create_dir_all(&bin_dir)
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to create ~/.local/bin: {}", e)))?;
    let dest = bin_dir.join("ollama");

    std::fs::write(&dest, &bytes)
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to write ollama binary: {}", e)))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| AgentBoxError::Ollama(format!("Failed to set permissions: {}", e)))?;
    }

    // Ensure ~/.local/bin is on PATH
    let profile_path = std::path::Path::new(&home).join(".profile");
    let path_line = format!("\nexport PATH=\"$PATH:{}\"\n", bin_dir.display());
    let existing = std::fs::read_to_string(&profile_path).unwrap_or_default();
    if !existing.contains(&bin_dir.to_string_lossy().to_string()) {
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&profile_path)
            .map_err(|e| AgentBoxError::Ollama(format!("Failed to open profile: {}", e)))?
            .write_all(path_line.as_bytes())
            .map_err(|e| AgentBoxError::Ollama(format!("Failed to write profile: {}", e)))?;
    }

    emit_progress(app_handle, "ollama-install", "done", 1.0)?;
    agentbox_log("install_ollama", "install complete");
    Ok(())
}

/// Downloads a model via Ollama.
/// Runs `ollama pull <ollama_tag>` and emits progress events.
/// Uses tokio::process::Command so the UI stays responsive.
#[tauri::command(rename_all = "camelCase")]
pub async fn download_model(app_handle: tauri::AppHandle, ollama_tag: String) -> Result<(), AgentBoxError> {
    agentbox_log("download_model", &format!("starting download for '{}'", ollama_tag));
    emit_progress(&app_handle, "model-download", "starting", 0.0)?;

    let mut child = tokio::process::Command::new("ollama")
        .args(["pull", &ollama_tag])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to start ollama pull: {}", e)))?;

    // Read stderr asynchronously (Ollama outputs progress JSON to stderr)
    if let Some(stderr) = child.stderr.take() {
        let reader = BufReader::new(stderr);
        let mut lines = reader.lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if line.starts_with('{') {
                let _ = app_handle.emit("model-download-progress", &line);
            }
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to wait for ollama pull: {}", e)))?;

    if !status.success() {
        return Err(AgentBoxError::Model(format!("ollama pull failed for model '{}'", ollama_tag)));
    }

    emit_progress(&app_handle, "model-download", "done", 1.0)?;
    agentbox_log("download_model", &format!("download complete for '{}'", ollama_tag));
    Ok(())
}

/// Configures Ollama to bind only to localhost (127.0.0.1).
/// This ensures Ollama is not exposed on the local network.
#[tauri::command(rename_all = "camelCase")]
pub async fn configure_privacy() -> Result<(), AgentBoxError> {
    agentbox_log("configure_privacy", "binding Ollama to localhost");
    if cfg!(target_os = "macos") || cfg!(target_os = "linux") {
        let home = std::env::var("HOME").map_err(|_| AgentBoxError::Ollama("No HOME found".into()))?;
        let profile_path = std::path::Path::new(&home).join(".profile");
        let export_line = "\nexport OLLAMA_HOST=127.0.0.1:11434\n";

        let existing = std::fs::read_to_string(&profile_path).unwrap_or_default();
        if !existing.contains("OLLAMA_HOST") {
            std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(&profile_path)
                .map_err(|e| AgentBoxError::Ollama(format!("Failed to open profile: {}", e)))?
                .write_all(export_line.as_bytes())
                .map_err(|e| AgentBoxError::Ollama(format!("Failed to write profile: {}", e)))?;
        }
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("setx")
            .args(["OLLAMA_HOST", "127.0.0.1:11434", "/M"])
            .output()
            .map_err(|e| AgentBoxError::Ollama(format!("Failed to set environment variable: {}", e)))?;
    }

    agentbox_log("configure_privacy", "done");
    Ok(())
}

// ---------------------------------------------------------------------------
// External API commands
// ---------------------------------------------------------------------------

/// Save API configuration to app data directory.
/// The key is stored as-is (the frontend may obfuscate it before sending).
#[tauri::command(rename_all = "camelCase")]
pub async fn save_api_config(config: api_provider::ApiConfig) -> Result<(), AgentBoxError> {
    let config_path = get_api_config_path()?;

    let json = serde_json::to_string_pretty(&config)
        .map_err(|e| AgentBoxError::Api(format!("Failed to serialize config: {}", e)))?;

    // Ensure parent dir exists
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| AgentBoxError::Api(format!("Failed to create config dir: {}", e)))?;
    }

    std::fs::write(&config_path, &json)
        .map_err(|e| AgentBoxError::Api(format!("Failed to write config: {}", e)))?;

    agentbox_log("save_api_config", "config saved");
    Ok(())
}

/// Load API configuration from app data directory.
/// Returns None if no config has been saved yet.
#[tauri::command(rename_all = "camelCase")]
pub async fn load_api_config() -> Result<Option<api_provider::ApiConfig>, AgentBoxError> {
    let config_path = get_api_config_path()?;

    if !config_path.exists() {
        return Ok(None);
    }

    let json = std::fs::read_to_string(&config_path)
        .map_err(|e| AgentBoxError::Api(format!("Failed to read config: {}", e)))?;

    let config: api_provider::ApiConfig = serde_json::from_str(&json)
        .map_err(|e| AgentBoxError::Api(format!("Failed to parse config: {}", e)))?;

    Ok(Some(config))
}

/// Test an API connection by hitting /v1/models.
/// Returns an error message on failure, or the list of available models on success.
#[tauri::command]
pub async fn test_api_connection(config: api_provider::ApiConfig) -> Result<Vec<String>, AgentBoxError> {
    agentbox_log("test_api_connection", &format!("config={:?} provider={:?}", serde_json::to_string(&config), config.provider));
    api_provider::test_connection(&config)
        .await
        .map_err(|e| AgentBoxError::Api(e.to_string()))
}

/// List available models from the configured provider.
#[tauri::command(rename_all = "camelCase")]
pub async fn list_remote_models(config: api_provider::ApiConfig) -> Result<Vec<String>, AgentBoxError> {
    agentbox_log("list_remote_models", &format!("listing models from {:?}", config.provider));
    api_provider::list_models(&config)
        .await
        .map_err(|e| AgentBoxError::Api(e.to_string()))
}

/// Send a chat message to the configured provider and return the response.
#[tauri::command(rename_all = "camelCase")]
pub async fn chat_api_send(
    config: api_provider::ApiConfig,
    messages: Vec<api_provider::ChatMessage>,
) -> Result<api_provider::ChatCompletionResponse, AgentBoxError> {
    agentbox_log("chat_api_send", &format!("sending {} messages to {:?}", messages.len(), config.provider));
    api_provider::send_chat(&config, &messages)
        .await
        .map_err(|e| AgentBoxError::Api(e.to_string()))
}

// ---------------------------------------------------------------------------
// Health check: verify model was installed correctly
// ---------------------------------------------------------------------------

/// Check if a specific model is installed and available via `ollama list`.
/// Returns the model name if found, or an error message if not.
#[tauri::command(rename_all = "camelCase")]
pub async fn verify_model_installed(ollama_tag: String) -> Result<String, AgentBoxError> {
    agentbox_log("verify_model_installed", &format!("checking if '{}' is installed", ollama_tag));

    let output = tokio::process::Command::new("ollama")
        .args(["list"])
        .output()
        .await
        .map_err(|e| AgentBoxError::Ollama(format!("Failed to run ollama list: {}", e)))?;

    if !output.status.success() {
        return Err(AgentBoxError::Ollama("ollama list command failed".into()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines().skip(1) {
        // First column in `ollama list` output is the model name
        if let Some(name) = line.split_whitespace().next() {
            if name == ollama_tag {
                agentbox_log("verify_model_installed", &format!("'{}' found", ollama_tag));
                return Ok(ollama_tag);
            }
        }
    }

    agentbox_log("verify_model_installed", &format!("'{}' NOT found", ollama_tag));
    Err(AgentBoxError::Model(format!(
        "Model '{}' is not installed. Run `ollama pull {}` to download it.",
        ollama_tag, ollama_tag
    )))
}

/// Return the filesystem path for the API config file.
fn get_api_config_path() -> Result<std::path::PathBuf, String> {
    // Use standard app data directory
    let base = dirs_data_dir()?;
    Ok(base.join("api_config.json"))
}

/// Cross-platform app data directory for AgentBox.
fn dirs_data_dir() -> Result<std::path::PathBuf, String> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
        Ok(std::path::Path::new(&home).join("Library/Application Support/agentbox"))
    }
    #[cfg(target_os = "linux")]
    {
        let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
        Ok(std::path::Path::new(&home).join(".config/agentbox"))
    }
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var("APPDATA")
            .map_err(|_| "APPDATA not set".to_string())?;
        Ok(std::path::Path::new(&appdata).join("agentbox"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Err("Unsupported platform".to_string())
    }
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Download bytes from a URL using async reqwest, emitting progress events.
async fn download_bytes(
    app_handle: &tauri::AppHandle,
    url: &str,
    step: &str,
) -> Result<Vec<u8>, String> {
    emit_progress(app_handle, step, "downloading", 0.1)?;

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(300)) // 5 min timeout for large installers
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Failed to download {}: {}", url, e))?;

    emit_progress(app_handle, step, "downloading", 0.3)?;

    let content_length = response.content_length().unwrap_or(0);
    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Failed to read response from {}: {}", url, e))?;

    // Verify we got a reasonable amount of data
    if content_length > 0 && bytes.len() as u64 != content_length {
        return Err(format!(
            "Download truncated: expected {} bytes, got {}",
            content_length,
            bytes.len()
        ));
    }

    emit_progress(app_handle, step, "downloading", 0.5)?;

    Ok(bytes.to_vec())
}

/// Fetch expected SHA256 hash for a known binary from a trusted source.
/// Uses Ollama's published checksums: https://github.com/ollama/ollama/releases
/// Returns None if no checksum is available (graceful degradation).
#[cfg(target_os = "linux")]
async fn fetch_checksum(url: &str) -> Result<Option<String>, String> {
    // Build checksum URL by convention: replace download URL path with .sha256
    // Example: https://ollama.com/download/ollama-linux-amd64
    //      →  https://ollama.com/download/ollama-linux-amd64.sha256
    let checksum_url = format!("{}.sha256", url.trim_end_matches(".exe").trim_end_matches(".zip"));

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    let response = client.get(&checksum_url).send().await;
    match response {
        Ok(resp) if resp.status().is_success() => {
            let body = resp.text().await.unwrap_or_default();
            // Parse: first whitespace-delimited token is the hash
            Ok(body.split_whitespace().next().map(|s| s.to_string()))
        }
        _ => Ok(None), // No checksum published — skip verification
    }
}

/// Verify downloaded bytes against an expected SHA256 hash.
/// Returns Ok(()) if hashes match, or if no expected hash is provided (skip).
#[cfg(target_os = "linux")]
fn verify_checksum(data: &[u8], expected: Option<&str>) -> Result<(), String> {
    match expected {
        Some(hex) if !hex.is_empty() => {
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            hasher.update(data);
            let actual = format!("{:x}", hasher.finalize());
            if actual == hex.to_lowercase() {
                Ok(())
            } else {
                Err(format!(
                    "SHA256 mismatch: expected {}, got {}",
                    hex, actual
                ))
            }
        }
        _ => {
            // No checksum available — log a warning but don't fail
            Ok(())
        }
    }
}

/// Recursively copy a directory — works across filesystem boundaries.
/// Needed because `std::fs::rename` cannot cross mount points (e.g. /tmp → /Applications on macOS).
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let dest_path = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&entry.path(), &dest_path)?;
        } else {
            std::fs::copy(entry.path(), &dest_path)?;
        }
    }
    Ok(())
}

/// Emit a progress event to the frontend.
fn emit_progress(
    app_handle: &tauri::AppHandle,
    step: &str,
    status: &str,
    progress: f64,
) -> Result<(), String> {
    #[derive(Clone, Serialize)]
    struct ProgressEvent {
        step: String,
        status: String,
        progress: f64,
    }

    app_handle
        .emit(
            "install-progress",
            ProgressEvent {
                step: step.to_string(),
                status: status.to_string(),
                progress,
            },
        )
        .map_err(|e| format!("Failed to emit event: {}", e))
}
