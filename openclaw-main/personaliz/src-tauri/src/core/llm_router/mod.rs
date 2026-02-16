//! LLM Router — single source of truth for model selection.
//!
//! Routing logic (MANDATORY):
//!   IF user_llm_api_key exists → use external API model
//!   ELSE → use local Phi-3 model via Ollama
//!
//! All other modules must use this module to resolve LLM config.
//! No direct Ollama/OpenAI calls outside this router's resolution.

use serde::{Deserialize, Serialize};

use crate::integrations::ollama;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub provider: LlmProvider,
    pub model: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LlmProvider {
    Local,   // Ollama Phi-3
    External, // OpenAI, Claude, etc.
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: LlmProvider::Local,
            model: ollama::DEFAULT_MODEL.to_string(),
            api_key: None,
            base_url: Some(ollama::DEFAULT_BASE_URL.to_string()),
        }
    }
}

/// Resolve LLM config. This is the ONLY place routing logic lives.
///
/// - `api_key`: if Some(non-empty) → external model; else → local Ollama Phi-3.
pub fn resolve(api_key: Option<String>) -> LlmConfig {
    if api_key.as_ref().map(|k| !k.trim().is_empty()).unwrap_or(false) {
        LlmConfig {
            provider: LlmProvider::External,
            model: "gpt-4o".to_string(), // default external; configurable later
            api_key,
            base_url: None,
        }
    } else {
        LlmConfig {
            provider: LlmProvider::Local,
            model: ollama::DEFAULT_MODEL.to_string(),
            api_key: None,
            base_url: Some(ollama::DEFAULT_BASE_URL.to_string()),
        }
    }
}
