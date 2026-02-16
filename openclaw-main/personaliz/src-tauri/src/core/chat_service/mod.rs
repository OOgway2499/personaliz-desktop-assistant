//! Chat Service — conversation orchestration layer.
//!
//! Receives user messages, routes to the appropriate LLM (via config),
//! returns assistant responses. No direct OpenClaw or LLM HTTP calls here;
//! all LLM invocations go through integrations (ollama, external_llm).

use crate::core::llm_router::{LlmConfig, LlmProvider};
use crate::integrations::{external_llm, ollama};

/// Process a user message and return the assistant response.
pub async fn respond(message: &str, config: &LlmConfig) -> Result<String, String> {
    match &config.provider {
        LlmProvider::Local => {
            let base_url = config
                .base_url
                .as_deref()
                .unwrap_or(ollama::DEFAULT_BASE_URL);
            ollama::generate(base_url, &config.model, message).await
        }
        LlmProvider::External => {
            let api_key = config.api_key.as_deref().unwrap_or("");
            let base_url = config.base_url.as_deref();
            external_llm::generate(
                base_url,
                &config.model,
                api_key,
                message,
            )
            .await
        }
    }
}
/// Process a user message and stream the assistant response via callback.
pub async fn respond_stream<F>(message: &str, config: &LlmConfig, mut on_token: F) -> Result<(), String>
where
    F: FnMut(String),
{
    match &config.provider {
        LlmProvider::Local => {
            let base_url = config
                .base_url
                .as_deref()
                .unwrap_or(ollama::DEFAULT_BASE_URL);
            ollama::generate_stream(base_url, &config.model, message, on_token).await
        }
        LlmProvider::External => {
            let api_key = config.api_key.as_deref().unwrap_or("");
            let base_url = config.base_url.as_deref();
            // TODO: Implement streaming for external LLM.
            // For now, fall back to buffered and emit as single chunk.
            let full_response = external_llm::generate(
                base_url,
                &config.model,
                api_key,
                message,
            )
            .await?;
            on_token(full_response);
            Ok(())
        }
    }
}
