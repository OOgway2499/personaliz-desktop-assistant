//! Ollama integration. Local Phi-3 via Ollama. No API key required.

use reqwest::Client;
use serde::{Deserialize, Serialize};

/// Default Ollama base URL (local).
pub const DEFAULT_BASE_URL: &str = "http://localhost:11434";

/// Default model for local inference (Phi-3).
pub const DEFAULT_MODEL: &str = "phi3";

#[derive(Debug, Serialize)]
struct GenerateRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct GenerateResponse {
    response: Option<String>,
}

/// Send a prompt to Ollama and return the generated text.
pub async fn generate(base_url: &str, model: &str, prompt: &str) -> Result<String, String> {
    let url = format!("{}/api/generate", base_url.trim_end_matches('/'));
    let body = GenerateRequest {
        model: model.to_string(),
        prompt: prompt.to_string(),
        stream: false,
    };

    let client = Client::new();
    let res = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ollama request failed: {}", e))?;

    if !res.status().is_success() {
        let status = res.status();
        let body = res.text().await.unwrap_or_default();
        return Err(format!("Ollama error {}: {}", status, body));
    }

    let json: GenerateResponse = res
        .json()
        .await
        .map_err(|e| format!("Ollama response parse failed: {}", e))?;

    Ok(json.response.unwrap_or_default())
}

/// Send a prompt to Ollama and stream the generated text via callback.
pub async fn generate_stream<F>(base_url: &str, model: &str, prompt: &str, mut on_token: F) -> Result<(), String> 
where
    F: FnMut(String),
{
    let url = format!("{}/api/generate", base_url.trim_end_matches('/'));
    let body = GenerateRequest {
        model: model.to_string(),
        prompt: prompt.to_string(),
        stream: true,
    };

    let client = Client::new();
    let mut res = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ollama request failed: {}", e))?;

    if !res.status().is_success() {
        let status = res.status();
        let body = res.text().await.unwrap_or_default();
        return Err(format!("Ollama error {}: {}", status, body));
    }

    let mut buffer = String::new();
    while let Some(chunk) = res.chunk().await.map_err(|e| e.to_string())? {
        let s = String::from_utf8_lossy(&chunk);
        buffer.push_str(&s);

        while let Some(pos) = buffer.find('\n') {
            let line = buffer.drain(..=pos).collect::<String>();
            if let Ok(json) = serde_json::from_str::<GenerateResponse>(&line) {
                if let Some(token) = json.response {
                    on_token(token);
                }
            }
        }
    }
    // Process remainder/partial line? Ollama usually ends with newline.
    if !buffer.is_empty() {
        if let Ok(json) = serde_json::from_str::<GenerateResponse>(&buffer) {
             if let Some(token) = json.response {
                on_token(token);
            }
        }
    }

    Ok(())
}
