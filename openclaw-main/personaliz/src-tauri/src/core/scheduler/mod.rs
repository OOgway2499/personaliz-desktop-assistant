//! Scheduler — cron-style background execution.
//!
//! Wraps OpenClaw cron CLI (add, list, remove, enable, disable).
//! Requires OpenClaw Gateway to be running for jobs to execute.

use serde::{Deserialize, Serialize};

use crate::integrations::openclaw;

/// Schedule type: "every" for interval (1h, 1d), "cron" for cron expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ScheduleType {
    Every { interval: String }, // e.g. "1h", "1d", "30m"
    Cron { expr: String },      // e.g. "0 9 * * *" (9am daily)
}

/// Params for adding a scheduled agent run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddScheduleParams {
    pub name: String,
    pub agent_id: String,
    pub message: String,
    pub schedule: ScheduleType,
    pub description: Option<String>,
}

/// A cron job from OpenClaw.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronJob {
    pub id: String,
    pub name: Option<String>,
    pub agent_id: Option<String>,
    pub enabled: Option<bool>,
    pub schedule: Option<serde_json::Value>,
    pub next_run_at_ms: Option<i64>,
}

fn parse_cron_list_output(stdout: &str) -> Result<Vec<CronJob>, String> {
    let v: serde_json::Value = serde_json::from_str(stdout)
        .map_err(|e| format!("Failed to parse cron list: {}", e))?;

    let jobs = v
        .get("jobs")
        .and_then(|j| j.as_array())
        .ok_or_else(|| "Missing 'jobs' array in cron list".to_string())?;

    let mut result = Vec::new();
    for job in jobs {
        let id = job
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let name = job.get("name").and_then(|v| v.as_str()).map(String::from);
        let agent_id = job
            .get("agentId")
            .or_else(|| job.get("agent_id"))
            .and_then(|v| v.as_str())
            .map(String::from);
        let enabled = job.get("enabled").and_then(|v| v.as_bool());
        let schedule = job.get("schedule").cloned();
        let next_run_at_ms = job
            .get("nextRunAtMs")
            .or_else(|| job.get("next_run_at_ms"))
            .and_then(|v| v.as_i64());

        result.push(CronJob {
            id,
            name,
            agent_id,
            enabled,
            schedule,
            next_run_at_ms,
        });
    }
    Ok(result)
}

fn parse_cron_add_output(stdout: &str) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_str(stdout)
        .map_err(|e| format!("Failed to parse cron add response: {}", e))?;

    v.get("id")
        .and_then(|id| id.as_str())
        .map(String::from)
        .ok_or_else(|| "Missing job id in cron add response".to_string())
}

/// Add a scheduled agent run.
pub async fn add_schedule(params: AddScheduleParams) -> Result<String, String> {
    let schedule_args: Vec<String> = match &params.schedule {
        ScheduleType::Every { interval } => {
            vec!["--every".to_string(), interval.clone()]
        }
        ScheduleType::Cron { expr } => {
            vec!["--cron".to_string(), expr.clone()]
        }
    };

    let mut args: Vec<String> = vec![
        "--name".into(),
        params.name.clone(),
        "--agent".into(),
        params.agent_id.clone(),
        "--message".into(),
        params.message.clone(),
        "--session".into(),
        "isolated".into(),
    ];

    if let Some(desc) = &params.description {
        if !desc.is_empty() {
            args.push("--description".into());
            args.push(desc.clone());
        }
    }

    args.extend(schedule_args);

    let args_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let result = openclaw::cron_add(&args_refs).await;

    if !result.success {
        return Err(result.stderr);
    }

    parse_cron_add_output(&result.stdout)
}

/// List cron jobs.
pub async fn list_schedules(include_disabled: bool) -> Result<Vec<CronJob>, String> {
    let result = openclaw::cron_list(include_disabled).await;

    if !result.success {
        return Err(result.stderr);
    }

    parse_cron_list_output(&result.stdout)
}

/// Remove a cron job.
pub async fn remove_schedule(job_id: &str) -> Result<(), String> {
    let result = openclaw::cron_remove(job_id).await;

    if result.success {
        Ok(())
    } else {
        Err(result.stderr)
    }
}

/// Enable a cron job.
pub async fn enable_schedule(job_id: &str) -> Result<(), String> {
    let result = openclaw::cron_enable(job_id).await;

    if result.success {
        Ok(())
    } else {
        Err(result.stderr)
    }
}

/// Disable a cron job.
pub async fn disable_schedule(job_id: &str) -> Result<(), String> {
    let result = openclaw::cron_disable(job_id).await;

    if result.success {
        Ok(())
    } else {
        Err(result.stderr)
    }
}
