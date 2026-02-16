//! Command Executor — safe subprocess execution with streaming logs.
//!
//! Single responsibility: spawn external commands, capture output,
//! stream lines to a callback, return structured results.
//! Never interprets output; never knows about OpenClaw.

mod executor;

pub use executor::ExecutorResult;

pub async fn execute(command: &str, args: &[&str]) -> ExecutorResult {
    let cmd_display = format!("{} {}", command, args.join(" "));
    let _ = crate::db::log_action("system_exec_start", Some(&cmd_display), None);

    let res = executor::execute(command, args).await;

    let details = format!("success: {}, code: {:?}", res.success, res.exit_code);
    let _ = crate::db::log_action("system_exec_end", Some(&details), None);

    res
}

pub async fn execute_with_env(command: &str, args: &[&str], envs: &std::collections::HashMap<String, String>) -> ExecutorResult {
    // Log intent (omitting envs for brevity/security unless needed)
    let cmd_display = format!("{} {}", command, args.join(" "));
    let _ = crate::db::log_action("system_exec_env_start", Some(&cmd_display), None);

    let res = executor::execute_with_env(command, args, envs).await;

    let details = format!("success: {}, code: {:?}", res.success, res.exit_code);
    let _ = crate::db::log_action("system_exec_end", Some(&details), None);

    res
}

pub async fn execute_stream<F>(command: &str, args: &[&str], on_line: F) -> ExecutorResult 
where
    F: FnMut(&str),
{
    let cmd_display = format!("{} {}", command, args.join(" "));
    let _ = crate::db::log_action("system_exec_start", Some(&cmd_display), None);

    let res = executor::execute_stream(command, args, on_line).await;

    let details = format!("success: {}, code: {:?}", res.success, res.exit_code);
    let _ = crate::db::log_action("system_exec_end", Some(&details), None);

    res
}

