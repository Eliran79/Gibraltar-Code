//! Storage and initialization for Gibraltar-Code

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const CODEGUARD_DIR: &str = ".gibraltar-code";

#[derive(Debug, Serialize, Deserialize)]
pub struct Status {
    pub session_count: usize,
    pub active_count: usize,
    pub pending_messages: usize,
    pub open_tasks: usize,
}

/// Get the .gibraltar-code directory path
pub fn get_gibraltar_code_dir() -> Result<PathBuf> {
    let current_dir = std::env::current_dir()?;
    Ok(current_dir.join(CODEGUARD_DIR))
}

/// Check if Gibraltar-Code is initialized in current directory
pub fn is_initialized() -> bool {
    get_gibraltar_code_dir()
        .map(|p| p.exists())
        .unwrap_or(false)
}

/// Initialize Gibraltar-Code directory structure
pub fn init_gibraltar_code() -> Result<()> {
    let base = get_gibraltar_code_dir()?;

    // Create directory structure
    fs::create_dir_all(base.join("sessions"))?;
    fs::create_dir_all(base.join("messages"))?;
    fs::create_dir_all(base.join("tasks"))?;
    fs::create_dir_all(base.join("state"))?;
    fs::create_dir_all(base.join("locks"))?;
    fs::create_dir_all(base.join("log"))?;

    // Create default config
    let config = r#"# Gibraltar-Code Configuration

[session]
heartbeat_interval_ms = 5000    # How often to update heartbeat
stale_timeout_ms = 30000        # When to consider session dead

[messages]
max_inbox_size = 100            # Max messages before cleanup
retention_hours = 24            # How long to keep read messages

[tasks]
auto_archive_done = true        # Archive completed tasks

[notifications]
use_signals = true              # Use SIGUSR1 for instant notification
"#;
    fs::write(base.join("config.toml"), config)?;

    // Create empty registry
    fs::write(base.join("sessions/_registry.json"), "[]")?;

    // Create empty shared state
    fs::write(base.join("state/shared.json"), "{}")?;

    Ok(())
}

/// Get overall system status
pub fn get_status() -> Result<Status> {
    let base = get_gibraltar_code_dir()?;

    if !base.exists() {
        anyhow::bail!("Gibraltar-Code not initialized. Run 'gibraltar-code init' first.");
    }

    // Count sessions
    let registry_path = base.join("sessions/_registry.json");
    let sessions: Vec<serde_json::Value> = if registry_path.exists() {
        let content = fs::read_to_string(&registry_path)?;
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        vec![]
    };

    let session_count = sessions.len();
    let active_count = sessions.iter()
        .filter(|s| s.get("status").and_then(|v| v.as_str()) == Some("active"))
        .count();

    // Count pending messages across all inboxes
    let mut pending_messages = 0;
    let messages_dir = base.join("messages");
    if messages_dir.exists() {
        for entry in fs::read_dir(&messages_dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let inbox_path = entry.path();
                for msg in fs::read_dir(&inbox_path)? {
                    if let Ok(msg) = msg {
                        if msg.path().extension().map(|e| e == "json").unwrap_or(false) {
                            pending_messages += 1;
                        }
                    }
                }
            }
        }
    }

    // Count open tasks
    let mut open_tasks = 0;
    let tasks_dir = base.join("tasks");
    if tasks_dir.exists() {
        for entry in fs::read_dir(&tasks_dir)? {
            let entry = entry?;
            if entry.path().extension().map(|e| e == "json").unwrap_or(false) {
                if let Ok(content) = fs::read_to_string(entry.path()) {
                    if let Ok(task) = serde_json::from_str::<serde_json::Value>(&content) {
                        let status = task.get("status").and_then(|v| v.as_str()).unwrap_or("");
                        if status != "done" && status != "cancelled" {
                            open_tasks += 1;
                        }
                    }
                }
            }
        }
    }

    Ok(Status {
        session_count,
        active_count,
        pending_messages,
        open_tasks,
    })
}

/// Get session name from environment or registry
pub fn get_current_session() -> Result<String> {
    // First check environment variable
    if let Ok(name) = std::env::var("CODEGUARD_SESSION") {
        return Ok(name);
    }

    // Look for session file matching our PID
    let base = get_gibraltar_code_dir()?;
    let sessions_dir = base.join("sessions");
    let our_pid = std::process::id();

    for entry in fs::read_dir(&sessions_dir).context("Sessions directory not found")? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().map(|e| e == "json").unwrap_or(false)
           && path.file_stem().map(|s| s != "_registry").unwrap_or(false) {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(session) = serde_json::from_str::<serde_json::Value>(&content) {
                    if session.get("pid").and_then(|v| v.as_u64()) == Some(our_pid as u64) {
                        if let Some(name) = session.get("name").and_then(|v| v.as_str()) {
                            return Ok(name.to_string());
                        }
                    }
                }
            }
        }
    }

    anyhow::bail!("No session registered. Run 'gibraltar-code session register --name <NAME>' first or set CODEGUARD_SESSION env var.")
}
