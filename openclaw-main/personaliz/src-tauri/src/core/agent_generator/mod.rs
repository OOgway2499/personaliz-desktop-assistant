//! Agent Generator — natural language → OpenClaw agent configuration.
//!
//! Translates user intents (e.g. "Create a trending topic agent for LinkedIn")
//! into OpenClaw-compatible agent config: name, workspace.
//! Uses the LLM via chat_service for extraction.

use serde::{Deserialize, Serialize};

use crate::core::chat_service;
use crate::core::llm_router::LlmConfig;

const EXTRACTION_PROMPT: &str = r#"You are an assistant that extracts OpenClaw agent configuration from user requests.
Reply with ONLY a valid JSON object. No other text, no markdown, no code blocks.
Required keys: "name" (kebab-case identifier, e.g. trending-topic-linkedin), "workspace" (path, default ~/openclaw/<name>).
Optional: "description" (brief purpose).

Examples:
- "Create a daily LinkedIn poster" → {"name":"daily-linkedin-poster","workspace":"~/openclaw/daily-linkedin-poster","description":"Posts to LinkedIn daily"}
- "Trending topic agent" → {"name":"trending-topic-agent","workspace":"~/openclaw/trending-topic-agent"}

User message: "{}""#;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub name: String,
    pub workspace: String,
    pub description: Option<String>,
}

fn normalize_agent_name(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .replace([' ', '_'], "-")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

fn strip_json_from_response(text: &str) -> &str {
    let text = text.trim();
    if let Some(start) = text.find('{') {
        if let Some(end) = text.rfind('}') {
            if end >= start {
                return text[start..=end].trim();
            }
        }
    }
    text
}

/// Generate agent config from natural language using the LLM.
pub async fn generate(message: &str, config: &LlmConfig) -> Result<AgentConfig, String> {
    if message.trim().is_empty() {
        return Err("Message cannot be empty".to_string());
    }

    let prompt = EXTRACTION_PROMPT.replace("{}", message);

    let response = chat_service::respond(&prompt, config).await?;
    let json_str = strip_json_from_response(&response);

    let parsed: serde_json::Value = serde_json::from_str(json_str)
        .map_err(|e| format!("LLM did not return valid JSON: {}", e))?;

    let name = parsed
        .get("name")
        .and_then(|v| v.as_str())
        .map(normalize_agent_name)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing or invalid 'name' in LLM response".to_string())?;

    if name == "main" {
        return Err("\"main\" is a reserved agent name. Try another.".to_string());
    }

    let workspace = parsed
        .get("workspace")
        .and_then(|v| v.as_str())
        .map(String::from)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("~/openclaw/{}", name));

    let description = parsed
        .get("description")
        .and_then(|v| v.as_str())
        .map(String::from)
        .filter(|s| !s.trim().is_empty());

    Ok(AgentConfig {
        name,
        workspace,
        description,
    })
}
