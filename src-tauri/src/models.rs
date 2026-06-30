use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A model recommendation entry, tied to a hardware profile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEntry {
    pub name: String,
    /// Ollama tag used for `ollama pull <tag>`.
    /// Example: "mistral-nemo:12b-instruct-2407-q4_K_M"
    pub ollama_tag: String,
    pub huggingface_id: String,
    pub size_gb: f64,
    pub tokens_per_sec: u32,
    pub notes: Option<String>,
}

/// The full model recommendation table, versioned.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelTable {
    pub version: String,
    pub updated_at: String,
    pub recommendations: HashMap<String, Vec<ModelEntry>>,
}

const FALLBACK_JSON: &str = include_str!("../model_table_fallback.json");

/// Load the model table — tries remote first, falls back to embedded.
/// Async so the network call doesn't block the Tauri main thread.
pub async fn load_model_table() -> ModelTable {
    // Try remote (non-blocking)
    match fetch_remote_table().await {
        Ok(table) if table.version != "0.0.0" => return table,
        _ => {}
    }

    // Fallback to embedded
    serde_json::from_str(FALLBACK_JSON).expect("Invalid fallback model table")
}

/// Fetch the model table JSON from GitHub using non-blocking HTTP.
async fn fetch_remote_table() -> Result<ModelTable, String> {
    let url = "https://raw.githubusercontent.com/SantiT/agentbox-model-table/main/models.json";

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Client error: {}", e))?;

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("HTTP error: {}", e))?;

    let body = response
        .text()
        .await
        .map_err(|e| format!("Read error: {}", e))?;

    serde_json::from_str(&body).map_err(|e| format!("JSON parse error: {}", e))
}
