/**
 * Tauri invoke wrappers for Personaliz backend.
 */

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/** Event emitted when OpenClaw CLI streams a log line. Subscribe for real-time progress. */
export const COMMAND_LOG_EVENT = "command-log";

/** Subscribe to command output streaming (e.g. during create_agent). */
export function onCommandLog(callback: (line: string) => void): Promise<() => void> {
  return listen<string>(COMMAND_LOG_EVENT, (ev) => callback(ev.payload ?? ""));
}

export interface AgentCreateParams {
  name: string;
  workspace: string;
  emoji?: string;
  avatar?: string;
}

export interface LlmConfig {
  provider: "local" | "external";
  model: string;
  api_key?: string;
  base_url?: string;
}

export async function createAgent(params: AgentCreateParams): Promise<{ ok: boolean; agentId: string; stdout: string }> {
  return invoke("create_agent", { params });
}

export async function getLlmConfig(apiKeyOverride?: string | null): Promise<LlmConfig> {
  return invoke("get_llm_config", { apiKeyOverride: apiKeyOverride ?? null });
}

/** Persist API key. When set, getLlmConfig will automatically use external model. */
export async function setLlmApiKey(apiKey: string | null): Promise<void> {
  return invoke("set_llm_api_key", { apiKey: apiKey ?? null });
}

export async function getSandboxMode(): Promise<boolean> {
  return await invoke("get_sandbox_mode");
}

export async function setSandboxMode(enabled: boolean): Promise<void> {
  await invoke("set_sandbox_mode", { enabled });
}

/** Event emitted for streaming chat tokens. */
export const CHAT_TOKEN_EVENT = "chat-token";

/** Send a chat message and get the assistant response. Uses LLM from getLlmConfig. */
export async function sendChatMessage(message: string): Promise<string> {
  return invoke("send_chat_message", { message });
}

/** Send a chat message and stream response tokens via "chat-token" event. */
export async function sendChatMessageStream(message: string): Promise<void> {
  return invoke("send_chat_message_stream", { message });
}

export function onChatToken(callback: (token: string) => void): Promise<() => void> {
  return listen<string>(CHAT_TOKEN_EVENT, (ev) => callback(ev.payload ?? ""));
}

export interface AgentConfig {
  name: string;
  workspace: string;
  description?: string;
}

/** Generate OpenClaw agent config from natural language (e.g. "Create a daily LinkedIn poster"). */
export async function generateAgentConfig(message: string): Promise<AgentConfig> {
  return invoke("generate_agent_config", { message });
}

/** Create an agent from natural language. Generates config via LLM, then runs openclaw agents add. */
export async function createAgentFromMessage(
  message: string
): Promise<{ ok: boolean; agentId: string; stdout: string }> {
  return invoke("create_agent_from_message", { message });
}

// --- Scheduler (requires OpenClaw Gateway) ---

export type ScheduleType =
  | { kind: "every"; interval: string }
  | { kind: "cron"; expr: string };

export interface AddScheduleParams {
  name: string;
  agent_id: string;
  message: string;
  schedule: ScheduleType;
  description?: string;
}

export interface CronJob {
  id: string;
  name?: string;
  agent_id?: string;
  enabled?: boolean;
  schedule?: unknown;
  next_run_at_ms?: number;
}

export async function addSchedule(params: AddScheduleParams): Promise<string> {
  return invoke("add_schedule", { params });
}

export async function listSchedules(includeDisabled = false): Promise<CronJob[]> {
  return invoke("list_schedules", { includeDisabled });
}

export async function removeSchedule(jobId: string): Promise<void> {
  return invoke("remove_schedule", { jobId });
}

export async function enableSchedule(jobId: string): Promise<void> {
  return invoke("enable_schedule", { jobId });
}

export async function disableSchedule(jobId: string): Promise<void> {
  return invoke("disable_schedule", { jobId });
}

export async function logAction(
  action: string,
  details?: string,
  agentId?: string
): Promise<void> {
  return invoke("log_action", { action, details, agentId });
}
// --- Setup & Dependencies ---

export interface DependencyStatus {
  node_installed: boolean;
  openclaw_installed: boolean;
  ollama_installed: boolean;
  ollama_running: boolean;
  phi3_installed: boolean;
  openclaw_path?: string;
  bash_installed: boolean;
  bash_path?: string;
  bash_error?: string;
}

export async function checkDependencies(): Promise<DependencyStatus> {
  return invoke("check_dependencies");
}

export async function installOpenClawDeps(): Promise<string> {
  return invoke("install_openclaw_deps");
}

export async function pullModel(): Promise<string> {
  return invoke("pull_model");
}

export async function setupDemoAgent(agentType: "trending" | "hashtag"): Promise<string> {
  return invoke("setup_demo_agent", { agentType });
}
export interface LogEntry {
  id: number;
  action: string;
  details?: string;
  agent_id?: string;
  created_at: number;
}

export async function getActionLogs(limit: number): Promise<LogEntry[]> {
  return invoke("get_action_logs", { limit });
}
