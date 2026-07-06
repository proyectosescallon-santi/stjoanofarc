//! AgentBox — External API Provider Module
//!
//! Handles communication with third-party LLM APIs (DeepSeek, OpenAI, etc.)
//! All endpoints are OpenAI-compatible (/v1/chat/completions).
//!
//! Supported providers:
//! - DeepSeek:  https://api.deepseek.com/v1/chat/completions
//! - OpenAI:    https://api.openai.com/v1/chat/completions
//! - Custom:    any OpenAI-compatible endpoint

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Custom deserializer that treats null/undefined as an empty map.
fn deserialize_null_map<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<HashMap<String, String>, D::Error> {
    use serde::de::Visitor;
    use std::fmt;

    struct MapVisitor;
    impl<'de> Visitor<'de> for MapVisitor {
        type Value = HashMap<String, String>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a map or null/undefined")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut h = HashMap::new();
            while let Some((k, v)) = map.next_entry::<String, String>()? {
                h.insert(k, v);
            }
            Ok(h)
        }
        fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(HashMap::new())
        }
        fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(HashMap::new())
        }
    }
    deserializer.deserialize_any(MapVisitor)
}

/// Provider types the user can choose from.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase")]
pub enum ProviderType {
    DeepSeek,
    OpenAI,
    Custom,
}

impl ProviderType {
    /// Returns the default API URL for a known provider.
    pub fn default_api_url(&self) -> &'static str {
        match self {
            ProviderType::DeepSeek => "https://api.deepseek.com",
            ProviderType::OpenAI => "https://api.openai.com",
            ProviderType::Custom => "",
        }
    }

    /// Returns a human-readable label.
    pub fn label(&self) -> &'static str {
        match self {
            ProviderType::DeepSeek => "DeepSeek",
            ProviderType::OpenAI => "OpenAI",
            ProviderType::Custom => "Custom API",
        }
    }
}

/// Configuration for an external API connection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub provider: ProviderType,
    /// Base URL (e.g. "https://api.deepseek.com"). User-configurable for custom.
    pub api_url: String,
    /// API key — stored obfuscated, never logged.
    pub api_key: String,
    /// Model name (e.g. "deepseek-chat", "gpt-4o-mini").
    pub model: String,
    /// Optional custom headers for custom providers.
    #[serde(default, deserialize_with = "deserialize_null_map")]
    pub custom_headers: HashMap<String, String>,
    /// System prompt override (optional). If empty, uses a default.
    #[serde(default)]
    pub system_prompt: String,
    /// Temperature for generation (0.0 - 2.0).
    #[serde(default = "default_temperature")]
    pub temperature: f64,
    /// Max tokens to generate.
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
}

fn default_temperature() -> f64 { 0.7 }
fn default_max_tokens() -> u32 { 2048 }

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            provider: ProviderType::DeepSeek,
            api_url: ProviderType::DeepSeek.default_api_url().to_string(),
            api_key: String::new(),
            model: "deepseek-chat".to_string(),
            custom_headers: HashMap::new(),
            system_prompt: String::new(),
            temperature: 0.7,
            max_tokens: 2048,
        }
    }
}

/// A single message in a chat conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ChatRole {
    System,
    User,
    Assistant,
}

/// Response from an OpenAI-compatible /v1/chat/completions endpoint.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatCompletionResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<Choice>,
    #[serde(default)]
    pub usage: Option<Usage>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub index: u32,
    pub message: ResponseMessage,
    #[serde(default)]
    pub finish_reason: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Error types from API calls.
#[derive(Debug)]
pub enum ProviderError {
    Network(String),
    Auth(String),
    RateLimit(String),
    ServerError { status: u16, body: String },
    Parse(String),
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProviderError::Network(msg) => write!(f, "Network error: {}", msg),
            ProviderError::Auth(msg) => write!(f, "Authentication error: {}", msg),
            ProviderError::RateLimit(msg) => write!(f, "Rate limit: {}", msg),
            ProviderError::ServerError { status, body } => {
                write!(f, "Server error ({}): {}", status, body)
            }
            ProviderError::Parse(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}

impl std::error::Error for ProviderError {}

/// List available models from a provider (GET /v1/models).
pub async fn list_models(config: &ApiConfig) -> Result<Vec<String>, ProviderError> {
    let url = format!("{}/v1/models", config.api_url.trim_end_matches('/'));

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| ProviderError::Network(e.to_string()))?;

    let mut req = client.get(&url)
        .header("Authorization", format!("Bearer {}", config.api_key));

    // Apply custom headers if any
    for (key, val) in &config.custom_headers {
        req = req.header(key.as_str(), val.as_str());
    }

    let response = req
        .send()
        .await
        .map_err(|e| ProviderError::Network(e.to_string()))?;

        let status = response.status();

    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(ProviderError::Auth(format!(
            "API key rejected (HTTP {})", status.as_u16()
        )));
    }

    if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(ProviderError::RateLimit("Too many requests".to_string()));
    }

    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(ProviderError::ServerError {
            status: status.as_u16(),
            body,
        });
    }

    let body = response
        .text()
        .await
        .map_err(|e| ProviderError::Network(e.to_string()))?;

    // Parse the OpenAI-compatible /v1/models response
    #[derive(Deserialize)]
    struct ModelsResponse {
        data: Vec<ModelEntry>,
    }
    #[derive(Deserialize)]
    struct ModelEntry {
        id: String,
    }

    let parsed: ModelsResponse = serde_json::from_str(&body)
        .map_err(|e| ProviderError::Parse(e.to_string()))?;

    Ok(parsed.data.into_iter().map(|m| m.id).collect())
}

/// Test an API connection by listing models.
/// Returns Ok(list of model ids) on success.
pub async fn test_connection(config: &ApiConfig) -> Result<Vec<String>, ProviderError> {
    list_models(config).await
}

/// Send a chat completion request to an OpenAI-compatible API.
/// Non-streaming — returns the full response text.
pub async fn send_chat(
    config: &ApiConfig,
    messages: &[ChatMessage],
) -> Result<ChatCompletionResponse, ProviderError> {
    let url = format!("{}/v1/chat/completions", config.api_url.trim_end_matches('/'));

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(120)) // 2 min for long responses
        .build()
        .map_err(|e| ProviderError::Network(e.to_string()))?;

    // Build request body
    let mut body = serde_json::json!({
        "model": config.model,
        "messages": messages,
        "temperature": config.temperature,
        "max_tokens": config.max_tokens,
    });

    // Add system prompt if configured
    if !config.system_prompt.is_empty() {
        // Prepend system message to the messages array
        if let Some(arr) = body["messages"].as_array_mut() {
            arr.insert(0, serde_json::json!({
                "role": "system",
                "content": config.system_prompt
            }));
        }
    }

    let mut req = client.post(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json");

    // Apply custom headers
    for (key, val) in &config.custom_headers {
        req = req.header(key.as_str(), val.as_str());
    }

    let response = req
        .json(&body)
        .send()
        .await
        .map_err(|e| ProviderError::Network(e.to_string()))?;

    let status = response.status();

    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(ProviderError::Auth(format!(
            "API key rejected (HTTP {})", status.as_u16()
        )));
    }

    if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(ProviderError::RateLimit("Rate limited — slow down".to_string()));
    }

    if status == reqwest::StatusCode::PAYLOAD_TOO_LARGE {
        return Err(ProviderError::Network("Message too large".to_string()));
    }

    if !status.is_success() {
        let body_text = response.text().await.unwrap_or_default();
        // Try to extract a meaningful error from provider response
        if let Ok(err_body) = serde_json::from_str::<serde_json::Value>(&body_text) {
            if let Some(msg) = err_body["error"]["message"].as_str() {
                return Err(ProviderError::ServerError {
                    status: status.as_u16(),
                    body: msg.to_string(),
                });
            }
        }
        return Err(ProviderError::ServerError {
            status: status.as_u16(),
            body: body_text,
        });
    }

    let text = response
        .text()
        .await
        .map_err(|e| ProviderError::Network(e.to_string()))?;

    serde_json::from_str(&text)
        .map_err(|e| ProviderError::Parse(format!("JSON parse error: {} — body: {}", e, &text[..200.min(text.len())])))
}
