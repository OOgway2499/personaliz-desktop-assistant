//! Setup & Dependency Management.
//!
//! Checks for:
//! 1. Node.js (Required for OpenClaw)
//! 2. OpenClaw (Global binary OR local script)
//! 3. Ollama (Required for local LLM)
//! 4. Phi-3 Model (Required for local inference)

use crate::core::command_executor::execute;
use crate::integrations::ollama;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize, Clone)]
pub struct DependencyStatus {
    pub node_installed: bool,
    pub openclaw_installed: bool, // Global or Local
    pub ollama_installed: bool,
    pub ollama_running: bool,
    pub phi3_installed: bool,
    pub openclaw_path: Option<String>,
    pub bash_installed: bool,
    pub bash_path: Option<String>,
    pub bash_error: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct SetupResult {
    pub status: DependencyStatus,
    pub message: String,
}

/// Check all dependencies.
pub async fn check_dependencies() -> DependencyStatus {
    // 1. Check Node
    let node_res = execute("node", &["--version"]).await;
    let node_installed = node_res.success;

    // 2. Check OpenClaw
    // Try global
    let claw_res = execute("openclaw", &["--version"]).await;
    let mut openclaw_path = None;
    let mut openclaw_installed = claw_res.success;

    if openclaw_installed {
        openclaw_path = Some("openclaw".to_string());
    } else {
        // Try local fallback
        if let Some(path) = resolve_openclaw_path().await {
            // Verify it runs with node
            let local_res = execute("node", &[&path, "--version"]).await;
            if local_res.success {
                openclaw_installed = true;
                openclaw_path = Some(path);
            }
        }
    }

    // 3. Check Ollama Binary
    let ollama_res = execute("ollama", &["--version"]).await;
    let ollama_installed = ollama_res.success;

    
    // 4. Check Bash (Required for build)
    // Try global bash or common paths
    let mut bash_installed = false;
    let mut bash_path = None;
    let mut bash_error = None;

    if let Some(path) = resolve_bash_path() {
        bash_path = Some(path.clone());
        // Verify
        let res = execute(&path, &["--version"]).await;
        if res.success {
            bash_installed = true;
        } else {
             bash_error = Some(format!("Found at {} but failed: {}", path, res.stderr));
        }
    } else {
        bash_error = Some("Could not find bash in PATH or common headers.".to_string());
    }

    // 5. Check Ollama Running & Model
    let mut ollama_running = false;
    let mut phi3_installed = false;

    if ollama_installed {
        // Check if running by hitting tags endpoint
        // curl http://localhost:11434/api/tags
        let client = reqwest::Client::new();
        let url = format!("{}/api/tags", ollama::DEFAULT_BASE_URL);
        if let Ok(res) = client.get(&url).send().await {
            if res.status().is_success() {
                ollama_running = true;
                // Check for phi3 in response
                if let Ok(text) = res.text().await {
                    if text.contains("phi3") {
                        phi3_installed = true;
                    }
                }
            }
        }
    }

    DependencyStatus {
        node_installed,
        openclaw_installed,
        ollama_installed,
        ollama_running,
        phi3_installed,
        openclaw_path,
        bash_installed,
        bash_path,
        bash_error,
    }
}

/// Try to find local OpenClaw script.
async fn resolve_openclaw_path() -> Option<String> {
    let paths = [
        "../openclaw-main/openclaw.mjs",
        "../../openclaw-main/openclaw.mjs",
        "D:/Project/openclaw-main/openclaw-main/openclaw.mjs",
    ];

    for path in paths {
        if Path::new(path).exists() {
            return Some(path.to_string());
        }
    }
    None
}

/// Try to find Bash on Windows (Git Bash).
fn resolve_bash_path() -> Option<String> {
    if !cfg!(windows) {
        return Some("bash".to_string());
    }

    // 1. Check common Git Bash locations FIRST (Avoid WSL bash.exe in System32)
    let paths = [
        r"C:\Program Files\Git\bin\bash.exe",
        r"C:\Program Files\Git\usr\bin\bash.exe",
        r"C:\Program Files (x86)\Git\bin\bash.exe",
        r"C:\Program Files (x86)\Git\usr\bin\bash.exe",
        r"D:\Program Files\Git\bin\bash.exe",
    ];

    for path in paths {
        if Path::new(path).exists() {
            return Some(path.to_string());
        }
    }

    // 2. Fallback to PATH (might match WSL, but we try specific paths first)
    if which::which("bash").is_ok() {
        return Some("bash".to_string());
    }

    None
}

/// Install OpenClaw dependencies and build.
pub async fn install_openclaw_deps() -> Result<String, String> {
    // Find package.json directory
    let script_path = resolve_openclaw_path().await.ok_or("OpenClaw script not found")?;
    let path_obj = Path::new(&script_path);
    let dir = path_obj.parent().ok_or("Invalid path")?;
    let dir_str = dir.to_str().unwrap_or(".");
    
    // Prepare env with Git Bash path if available
    let mut envs = std::collections::HashMap::new();
    if let Some(bash) = resolve_bash_path() {
         if let Some(parent) = Path::new(&bash).parent() {
             if let Some(bin_dir) = parent.to_str() {
                 if let Ok(path_var) = std::env::var("PATH") {
                     // Prepend Git Bash path
                     let new_path = format!("{};{}", bin_dir, path_var);
                     envs.insert("PATH".to_string(), new_path);
                 }
             }
        }
    }

    let mut log = String::new();

    // 1. Ensure pnpm
    let pnpm_bin = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };
    let check_pnpm = execute(pnpm_bin, &["--version"]).await;
    
    if !check_pnpm.success {
        log.push_str("Installing pnpm via npm...\n");
        let npm_bin = if cfg!(windows) { "npm.cmd" } else { "npm" };
        // Use execute_with_env just to be safe, though npm install -g pnpm might not need bash
        let install_pnpm = crate::core::command_executor::execute_with_env(npm_bin, &["install", "-g", "pnpm"], &envs).await;
        if !install_pnpm.success {
            return Err(format!("Failed to install pnpm: {}", install_pnpm.stderr));
        }
    }

    // 2. pnpm install
    log.push_str("Running pnpm install...\n");
    // Use envs to ensure bash is found
    let install_res = crate::core::command_executor::execute_with_env(pnpm_bin, &["install", "--dir", dir_str], &envs).await;
    if !install_res.success {
        // Try fallback
        let install_res_c = crate::core::command_executor::execute_with_env(pnpm_bin, &["install", "-C", dir_str], &envs).await;
         if !install_res_c.success {
            return Err(format!("pnpm install failed: {}\nSTDOUT:\n{}\nSTDERR:\n{}", install_res.stderr, install_res_c.stdout, install_res_c.stderr));
         }
    }
    log.push_str("pnpm install completed.\n");

    // 3. pnpm build
    log.push_str("Running pnpm build...\n");
    // CRITICAL: Passing envs with Git Bash path
    // Fix: Pass -C BEFORE "run" to ensure pnpm changes directory, instead of passing it to the script.
    let build_res = crate::core::command_executor::execute_with_env(pnpm_bin, &["-C", dir_str, "run", "build"], &envs).await;
    if !build_res.success {
         return Err(format!("pnpm build failed:\nSTDOUT:\n{}\nSTDERR:\n{}", build_res.stdout, build_res.stderr));
    }
    log.push_str("pnpm build completed.\n");
    
    Ok(log)
}

/// Pull Phi-3 model via Ollama.
pub async fn pull_model() -> Result<String, String> {
    let res = execute("ollama", &["pull", "phi3"]).await;
    if res.success {
        Ok(res.stdout)
    } else {
        Err(res.stderr)
    }
}
