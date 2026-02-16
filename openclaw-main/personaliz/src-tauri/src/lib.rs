mod core;
pub mod db;
mod integrations;

use serde::{Deserialize, Serialize};
use tauri::Emitter;

#[derive(Debug, Serialize, Deserialize)]
struct AgentCreateParams {
    name: String,
    workspace: String,
    emoji: Option<String>,
    avatar: Option<String>,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You're using Personaliz Desktop Assistant.", name)
}

fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") || path.starts_with("~\\") {
        let rest = path[1..].trim_start_matches('/').trim_start_matches('\\');
        dirs::home_dir()
            .map(|h| h.join(rest))
            .and_then(|p| p.to_str().map(String::from))
            .unwrap_or_else(|| path.to_string())
    } else if path == "~" {
        dirs::home_dir()
            .and_then(|h| h.to_str().map(String::from))
            .unwrap_or_else(|| path.to_string())
    } else {
        path.to_string()
    }
}

/// Tauri event for streaming command output to the frontend.
pub const COMMAND_LOG_EVENT: &str = "command-log";

#[tauri::command]
async fn create_agent(app: tauri::AppHandle, params: AgentCreateParams) -> Result<serde_json::Value, String> {
    create_agent_impl(app, params).await
}

/// User setting key for stored LLM API key.
const SETTING_LLM_API_KEY: &str = "llm_api_key";

#[tauri::command]
fn get_llm_config(api_key_override: Option<String>) -> core::llm_router::LlmConfig {
    // Use override if passed; otherwise read from DB (automatic model switching when user adds key).
    let api_key = api_key_override.or_else(|| db::get_user_setting(SETTING_LLM_API_KEY).ok().flatten());
    core::llm_router::resolve(api_key)
}

#[tauri::command]
fn set_llm_api_key(api_key: Option<String>) -> Result<(), String> {
    db::log_action("set_llm_api_key", None, None).map_err(|e| e.to_string())?;
    let value = api_key.unwrap_or_default();
    db::set_user_setting(SETTING_LLM_API_KEY, &value).map_err(|e| e.to_string())?;
    Ok(())
}

const SETTING_SANDBOX_MODE: &str = "sandbox_mode";

#[tauri::command]
fn get_sandbox_mode() -> bool {
    db::get_user_setting(SETTING_SANDBOX_MODE)
        .ok()
        .flatten()
        .map(|v| v == "true")
        .unwrap_or(false)
}

#[tauri::command]
fn set_sandbox_mode(enabled: bool) -> Result<(), String> {
    db::set_user_setting(SETTING_SANDBOX_MODE, if enabled { "true" } else { "false" })
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn generate_agent_config(message: String) -> Result<core::agent_generator::AgentConfig, String> {
    db::log_action("generate_agent_config", Some(&message), None).map_err(|e| e.to_string())?;
    let api_key = db::get_user_setting(SETTING_LLM_API_KEY).ok().flatten();
    let config = core::llm_router::resolve(api_key);
    core::agent_generator::generate(&message, &config).await
}

#[tauri::command]
async fn create_agent_from_message(
    app: tauri::AppHandle,
    message: String,
) -> Result<serde_json::Value, String> {
    db::log_action("create_agent_from_message", Some(&message), None).map_err(|e| e.to_string())?;
    let api_key = db::get_user_setting(SETTING_LLM_API_KEY).ok().flatten();
    let llm_config = core::llm_router::resolve(api_key);

    let agent_config =
        core::agent_generator::generate(&message, &llm_config).await?;

    let params = AgentCreateParams {
        name: agent_config.name.clone(),
        workspace: agent_config.workspace.clone(),
        emoji: None,
        avatar: None,
    };

    create_agent_impl(app, params).await
}

async fn create_agent_impl(
    app: tauri::AppHandle,
    params: AgentCreateParams,
) -> Result<serde_json::Value, String> {
    db::log_action("create_agent", Some(&params.name), None).map_err(|e| e.to_string())?;
    let workspace = expand_tilde(&params.workspace);

    let args = [
        "agents",
        "add",
        "--non-interactive",
        "--name",
        &params.name,
        "--workspace",
        &workspace,
    ];
    let args_refs: Vec<&str> = args.iter().copied().collect();

    let cmd_summary = format!("openclaw {} {}", "agents add", params.name);
    db::log_action("openclaw_execute", Some(&cmd_summary), None).map_err(|e| e.to_string())?;

    let app_clone = app.clone();
    let result = integrations::openclaw::run_with_stream(&args_refs, move |line| {
        let _ = app_clone.emit(COMMAND_LOG_EVENT, line.trim_end());
    })
    .await;

    if result.success {
        Ok(serde_json::json!({
            "ok": true,
            "agentId": params.name.to_lowercase().replace(' ', "-"),
            "stdout": result.stdout
        }))
    } else {
        Err(result.stderr)
    }
}


pub const CHAT_TOKEN_EVENT: &str = "chat-token";

#[tauri::command]
async fn send_chat_message(message: String) -> Result<String, String> {
    db::log_action("send_chat_message", Some(&message), None).map_err(|e| e.to_string())?;
    let api_key = db::get_user_setting(SETTING_LLM_API_KEY).ok().flatten();
    let config = core::llm_router::resolve(api_key);
    core::chat_service::respond(&message, &config).await
}

#[tauri::command]
async fn send_chat_message_stream(app: tauri::AppHandle, message: String) -> Result<(), String> {
    db::log_action("send_chat_message_stream", Some(&message), None).map_err(|e| e.to_string())?;
    let api_key = db::get_user_setting(SETTING_LLM_API_KEY).ok().flatten();
    let config = core::llm_router::resolve(api_key);
    
    let app_clone = app.clone();
    core::chat_service::respond_stream(&message, &config, move |token| {
        // Emit token to frontend
        let _ = app_clone.emit(CHAT_TOKEN_EVENT, token);
    }).await
}

#[tauri::command]
async fn add_schedule(params: core::scheduler::AddScheduleParams) -> Result<String, String> {
    db::log_action("add_schedule", Some(&params.name), Some(&params.agent_id))
        .map_err(|e| e.to_string())?;
    core::scheduler::add_schedule(params).await
}

#[tauri::command]
async fn list_schedules(include_disabled: bool) -> Result<Vec<core::scheduler::CronJob>, String> {
    core::scheduler::list_schedules(include_disabled).await
}

#[tauri::command]
async fn remove_schedule(job_id: String) -> Result<(), String> {
    db::log_action("remove_schedule", Some(&job_id), None).map_err(|e| e.to_string())?;
    core::scheduler::remove_schedule(&job_id).await
}

#[tauri::command]
async fn enable_schedule(job_id: String) -> Result<(), String> {
    core::scheduler::enable_schedule(&job_id).await
}

#[tauri::command]
async fn disable_schedule(job_id: String) -> Result<(), String> {
    core::scheduler::disable_schedule(&job_id).await
}

#[tauri::command]
fn log_action(action: String, details: Option<String>, agent_id: Option<String>) -> Result<(), String> {
    db::log_action(&action, details.as_deref(), agent_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_action_logs(limit: i64) -> Result<Vec<db::LogEntry>, String> {
    db::get_recent_logs(limit).map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_dependencies() -> core::setup::DependencyStatus {
    core::setup::check_dependencies().await
}

#[tauri::command]
async fn install_openclaw_deps() -> Result<String, String> {
    core::setup::install_openclaw_deps().await
}

#[tauri::command]
async fn pull_model() -> Result<String, String> {
    core::setup::pull_model().await
}

#[tauri::command]
async fn setup_demo_agent(agent_type: String) -> Result<String, String> {
    core::demo_agents::setup_demo_agent(&agent_type).await
}

#[tauri::command]
fn exit_app() {
    std::process::exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    db::init_db().expect("failed to init database");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, create_agent, create_agent_from_message, generate_agent_config, get_llm_config, set_llm_api_key, get_sandbox_mode, set_sandbox_mode, send_chat_message, send_chat_message_stream, add_schedule, list_schedules, remove_schedule, enable_schedule, disable_schedule, log_action, get_action_logs, exit_app, check_dependencies, install_openclaw_deps, pull_model, setup_demo_agent])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
