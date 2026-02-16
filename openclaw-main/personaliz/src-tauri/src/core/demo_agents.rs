
//! Demo Agents — configurations and setup logic for specific scenarios.


use crate::integrations::openclaw;

pub struct DemoAgent {
    pub name: String,
    pub workspace: String,
    pub description: String,
}

pub fn get_trending_agent() -> DemoAgent {
    DemoAgent {
        name: "trending-linkedin".to_string(),
        workspace: "~/openclaw/trending-linkedin".to_string(),
        description: "Scrapes OpenClaw news -> approval -> posts to LinkedIn".to_string(),
    }
}

pub fn get_hashtag_agent() -> DemoAgent {
    DemoAgent {
        name: "hashtag-promoter".to_string(),
        workspace: "~/openclaw/hashtag-promoter".to_string(),
        description: "Monitors #openclaw -> comments on LinkedIn".to_string(),
    }
}

/// Run the setup for a demo agent.
pub async fn setup_demo_agent(agent_type: &str) -> Result<String, String> {
    let config = match agent_type {
        "trending" => get_trending_agent(),
        "hashtag" => get_hashtag_agent(),
        _ => return Err("Unknown demo agent type".to_string()),
    };

    // Ensure Gateway is running
    println!("Ensuring Gateway is running...");
    if let Err(e) = openclaw::start_gateway().await {
        return Err(format!("Failed to start Gateway: {}", e));
    }

    // 1. Create Agent
    // openclaw agents add <name> --workspace ... --non-interactive
    let args = [
        "agents", "add", 
        &config.name, 
        "--workspace", &config.workspace,
        "--model", "ollama/phi3",
        "--non-interactive"
    ];
    let res = openclaw::run(&args).await;
    
    if !res.success {
        // If agent already exists, execute subsequent logic anyway?
        // Or fail? "Agent already exists"
        if !res.stderr.contains("already exists") {
             return Err(format!("Failed to create agent: {}", res.stderr));
        }
    }

    // 2. Inject Template Code
    let template_content = match agent_type {
        "trending" => include_str!("../../templates/trending-linkedin.ts"),
        "hashtag" => include_str!("../../templates/hashtag-promoter.ts"),
        _ => "",
    };

    if !template_content.is_empty() {
        let expanded_workspace = crate::expand_tilde(&config.workspace);
        // Path: <workspace>/agents/<name>/src/index.ts or just index.ts
        // OpenClaw likely creates: <workspace>/<name>/...
        // Let's assume standard OpenClaw structure: workspace/agents/name/src/index.ts
        
        // We know where we told it to create: --workspace <config.workspace>
        // But `agents add` might treat workspace as the PARENT or the AGENT dir.
        // Usually --workspace implies the root of openclaw workspace.
        // Let's try to find the file in obvious places.
        
        // Based on observation:
        // `openclaw agents add trending-linkedin --workspace ~/openclaw/trending-linkedin`
        // Creates: C:\Users\AKHIL\openclaw\trending-linkedin\src\index.ts
        // So `config.workspace` IS the agent root directory.
        
        let possible_paths = vec![
            std::path::Path::new(&expanded_workspace).join("src").join("index.ts"),
            std::path::Path::new(&expanded_workspace).join("index.ts"),
            // Fallbacks just in case
            std::path::Path::new(&expanded_workspace).join("agents").join(&config.name).join("src").join("index.ts"),
        ];

        let mut injected = false;
        for path in possible_paths {
            if let Some(parent) = path.parent() {
                if parent.exists() {
                     if let Ok(_) = std::fs::write(&path, template_content) {
                         println!("✅ Injected template into {:?}", path);
                         injected = true;
                         break;
                     }
                }
            }
        }
        
        if !injected {
             println!("⚠️ Could not find agent file to inject template. Checked multiple paths.");
        }
    }

    // 3. Add Schedule
    let sched_args: Vec<&str> = if agent_type == "trending" {
        vec![
            "--name", "daily-post",
            "--agent", &config.name,
            "--every", "1d",
            "--message", "Check trending and post",
            "--session", "isolated"
        ]
    } else {
        vec![
            "--name", "hourly-monitor",
            "--agent", &config.name,
            "--every", "1h",
            "--message", "Monitor hashtag",
            "--session", "isolated"
        ]
    };
    
    // We try to add schedule. If fails (already exists), ignore?
    let sres = openclaw::cron_add(&sched_args).await;
     if !sres.success {
         if !sres.stderr.contains("already exists") {
             return Err(format!("Failed to schedule job: {}", sres.stderr));
         }
    }

    Ok(format!("Agent '{}' created and scheduled!", config.name))
}
