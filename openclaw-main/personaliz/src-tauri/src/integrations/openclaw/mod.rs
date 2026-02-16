use crate::core::command_executor::{execute, execute_stream, ExecutorResult};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;
use tokio::time::sleep;

/// OpenClaw binary name. Resolved from PATH.
const OPENCLAW_BIN: &str = "openclaw";

async fn resolve_script_path() -> Option<String> {
    // Try to find openclaw.mjs in sibling directory
    // Assuming structure:
    // /project/
    //   openclaw-main/openclaw.mjs (or package.json)
    //   personaliz/src-tauri/ (CWD)
    
    // Check common locations relative to CWD
    let paths = [
        "../openclaw-main/openclaw.mjs",
        "../../openclaw-main/openclaw.mjs",
        "D:/Project/openclaw-main/openclaw-main/openclaw.mjs", // Fallback for specific user setup
    ];

    for path in paths {
        if Path::new(path).exists() {
            return Some(path.to_string());
        }
    }
    None
}

/// Execute OpenClaw CLI (buffered). 
pub async fn run(args: &[&str]) -> ExecutorResult {
    let result = execute(OPENCLAW_BIN, args).await;
    
    if !result.success && (result.stderr.contains("not found") || result.stderr.contains("program not found")) {
        // Fallback to node
        if let Some(script_path) = resolve_script_path().await {
             let mut node_args = vec![script_path.as_str()];
             node_args.extend_from_slice(args);
             return execute("node", &node_args).await;
        }
    }
    result
}

/// Execute OpenClaw CLI with streaming logs.
pub async fn run_with_stream<F>(args: &[&str], mut on_line: F) -> ExecutorResult
where
    F: FnMut(&str),
{
    // Try generic execute first to check existence? 
    // Problem: execute_stream spawns immediately.
    // We can't easily "try" spawn without side effects if it succeeds.
    // However, if "openclaw" is not in path, spawn fails immediately.
    
    // We'll wrap the stream execution.
    // Since we can't clone the callback easily if it was FnOnce, but it is FnMut.
    // But we can't easily pass it twice if it captures state that is moved.
    // For now, let's check if we should default to node by checking specific paths first?
    // No, keep preference for binary.
    
    // Because checking spawn failure inside execute_stream is hard (it consumes callback),
    // and we can't reuse the callback if we passed it.
    // We will assume that if explicit openclaw binary exists, user set it up.
    // NOTE: For 'personaliz' project, we know the user context implies local repo.
    // But let's try to be smart: Check availability of "openclaw" command first?
    // No, that's slow.
    
    // HACK: For this specific project context where "openclaw" program not found is the issue,
    // and we know the structure.
    // If we are in "personaliz", we likely want the local script if global is missing.
    
    // Let's rely on `which` or similar? No crate available.
    // Let's just try running `openclaw --version`?
    
    // For `run_with_stream`, we will just TRY node if we detect the script exists and failover?
    // Actually, `execute_stream` consumes `on_line`. We can't retry with same closure easily if it's not Copy.
    // But `&mut F` implies we borrow it. So we CAN call it again!
    
    let result = execute_stream(OPENCLAW_BIN, args, |line| on_line(line)).await;
    
    if !result.success && (result.stderr.contains("not found") || result.stderr.contains("program not found") || result.stderr.contains("Failed to spawn")) {
        if let Some(script_path) = resolve_script_path().await {
             let mut node_args = vec![script_path.as_str()];
             node_args.extend_from_slice(args);
             return execute_stream("node", &node_args, on_line).await;
        }
    }
    
    result
}

/// OpenClaw cron add. Requires Gateway to be running.
/// `extra_args`: e.g. ["--name", "job1", "--agent", "main", "--every", "1d", "--message", "Run", "--session", "isolated"]
pub async fn cron_add(extra_args: &[&str]) -> ExecutorResult {
    let mut all = vec!["cron", "add", "--json"];
    all.extend(extra_args.iter().copied());
    run(&all).await
}

/// OpenClaw cron list --json.
pub async fn cron_list(include_disabled: bool) -> ExecutorResult {
    let args: &[&str] = if include_disabled {
        &["cron", "list", "--json", "--all"]
    } else {
        &["cron", "list", "--json"]
    };
    run(args).await
}

/// OpenClaw cron rm <id>.
pub async fn cron_remove(job_id: &str) -> ExecutorResult {
    run(&["cron", "rm", job_id, "--json"]).await
}

/// OpenClaw cron enable <id>.
pub async fn cron_enable(job_id: &str) -> ExecutorResult {
    run(&["cron", "enable", job_id]).await
}

/// OpenClaw cron disable <id>.
pub async fn cron_disable(job_id: &str) -> ExecutorResult {
    run(&["cron", "disable", job_id]).await
}

/// Check if Gateway is running by querying cron status.
pub async fn check_gateway_status() -> bool {
    let res = run(&["cron", "status", "--json"]).await;
    res.success
}

/// Start the OpenClaw Gateway in the background (detached).
pub async fn start_gateway() -> Result<String, String> {
    if check_gateway_status().await {
        return Ok("Gateway already running".to_string());
    }

    // Resolve binary/script
    let (cmd, args) = if let Some(path) = resolve_script_path().await {
        ("node", vec![path, "gateway".to_string(), "--allow-unconfigured".to_string()])
    } else {
        (OPENCLAW_BIN, vec!["gateway".to_string(), "--allow-unconfigured".to_string()])
    };

    println!("Starting Gateway: {} {:?}", cmd, args);

    // Spawn detached
    match Command::new(cmd)
        .args(&args)
        .stdout(Stdio::inherit()) // Debug: see output
        .stderr(Stdio::inherit())
        .spawn() {
            Ok(_) => {
                // Wait for it to initialize
                for _ in 0..30 {
                    sleep(Duration::from_millis(500)).await;
                    if check_gateway_status().await {
                        return Ok("Gateway started successfully".to_string());
                    }
                }
                Err("Gateway started but failed to respond to status check within timeout".to_string())
            },
            Err(e) => Err(format!("Failed to spawn gateway: {}", e))
        }
}
