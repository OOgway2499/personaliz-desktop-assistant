//! Generic subprocess executor.
//! Invokes a binary with args, optionally streams stdout line-by-line.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutorResult {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}

/// Execute a command and return full output (buffered).
pub async fn execute(command: &str, args: &[&str]) -> ExecutorResult {
    let output = Command::new(command)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    match output {
        Ok(output) => ExecutorResult {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code(),
        },
        Err(e) => ExecutorResult {
            success: false,
            stdout: String::new(),
            stderr: format!("Failed to execute {}: {}", command, e),
            exit_code: None,
        },
    }
}

/// Execute a command with custom environment variables.
pub async fn execute_with_env(command: &str, args: &[&str], envs: &HashMap<String, String>) -> ExecutorResult {
    let output = Command::new(command)
        .args(args)
        .envs(envs)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    match output {
        Ok(output) => ExecutorResult {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code(),
        },
        Err(e) => ExecutorResult {
            success: false,
            stdout: String::new(),
            stderr: format!("Failed to execute {}: {}", command, e),
            exit_code: None,
        },
    }
}

/// Execute a command and stream stdout line-by-line via callback.
/// Stderr is captured and returned in the result.
pub async fn execute_stream<F>(command: &str, args: &[&str], mut on_line: F) -> ExecutorResult
where
    F: FnMut(&str),
{
    let mut child = match Command::new(command)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return ExecutorResult {
                success: false,
                stdout: String::new(),
                stderr: format!("Failed to spawn {}: {}", command, e),
                exit_code: None,
            };
        }
    };

    let mut stdout = String::new();
    let mut stderr = String::new();

    // Stream stdout line-by-line
    if let Some(mut out) = child.stdout.take() {
        let mut reader = BufReader::new(&mut out);
        let mut line = String::new();
        while reader.read_line(&mut line).await.unwrap_or(0) > 0 {
            on_line(&line);
            stdout.push_str(&line);
            line.clear();
        }
    }

    // Capture stderr
    if let Some(mut err) = child.stderr.take() {
        use tokio::io::AsyncReadExt;
        let mut buf = Vec::new();
        let _ = err.read_to_end(&mut buf).await;
        stderr = String::from_utf8_lossy(&buf).to_string();
    }

    let status = child.wait().await;
    let exit_code = status.ok().and_then(|s| s.code());

    ExecutorResult {
        success: exit_code == Some(0),
        stdout,
        stderr,
        exit_code,
    }
}
