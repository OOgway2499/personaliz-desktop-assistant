//! External LLM integration. OpenAI-compatible API.
//! Used when user has provided an API key.

use reqwest::Client;
use serde::{Deserialize, Serialize};

const OPENAI_BASE_URL: &str = "https://api.openai.com/v1";

#[derive(Debug, Serialize, Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Option<Vec<ChatChoice>>,
}

/// Send a prompt to an OpenAI-compatible API and return the generated text.
pub async fn generate(
    base_url: Option<&str>,
    model: &str,
    api_key: &str,
    prompt: &str,
) -> Result<String, String> {
    let url = base_url
        .unwrap_or(OPENAI_BASE_URL)
        .trim_end_matches('/');
    let chat_url = format!("{}/chat/completions", url);

    let body = ChatRequest {
        model: model.to_string(),
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        }],
    };

    let client = Client::new();
    let mut req = client.post(&chat_url).json(&body);

    if !api_key.is_empty() {
        req = req.header("Authorization", format!("Bearer {}", api_key));
    }

    let res = req
        .send()
        .await
        .map_err(|e| format!("External LLM request failed: {}", e))?;

    if !res.status().is_success() {
        let status = res.status();
        let body = res.text().await.unwrap_or_default();
        return Err(format!("External LLM error {}: {}", status, body));
    }

    let json: ChatResponse = res
        .json()
        .await
        .map_err(|e| format!("External LLM response parse failed: {}", e))?;

    let content = json
        .choices
        .and_then(|c| c.into_iter().next())
        .map(|c| c.message.content)
        .unwrap_or_default();

    Ok(content)
}
