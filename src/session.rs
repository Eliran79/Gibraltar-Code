//! Session management for Gibraltar-Code

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use clap::Subcommand;
use colored::*;
use serde::{Deserialize, Serialize};
use std::fs;

use crate::storage::get_gibraltar_code_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub name: String,
    pub role: Option<String>,
    pub pid: u32,
    pub started_at: DateTime<Utc>,
    pub last_heartbeat: DateTime<Utc>,
    pub status: SessionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SessionStatus {
    Active,
    Inactive,
    Stale,
}

#[derive(Subcommand)]
pub enum SessionCommands {
    /// Register this terminal as a session
    Register {
        /// Session name (unique identifier)
        #[arg(long)]
        name: String,
        /// Optional role description
        #[arg(long)]
        role: Option<String>,
    },
    /// List all sessions
    List,
    /// Check if a session is alive
    Ping {
        /// Session name to ping
        name: String,
    },
    /// Unregister current session
    Unregister,
}

pub fn handle_command(cmd: SessionCommands, json: bool) -> Result<()> {
    match cmd {
        SessionCommands::Register { name, role } => register_session(&name, role, json),
        SessionCommands::List => list_sessions(json),
        SessionCommands::Ping { name } => ping_session(&name, json),
        SessionCommands::Unregister => unregister_session(json),
    }
}

fn register_session(name: &str, role: Option<String>, json: bool) -> Result<()> {
    let base = get_gibraltar_code_dir()?;
    let sessions_dir = base.join("sessions");

    // Check if name already exists
    let session_file = sessions_dir.join(format!("{}.json", name));
    if session_file.exists() {
        // Check if it's stale
        let content = fs::read_to_string(&session_file)?;
        let existing: Session = serde_json::from_str(&content)?;

        if existing.status == SessionStatus::Active {
            // Check if PID is still running
            if is_pid_running(existing.pid) {
                anyhow::bail!("Session '{}' already registered and active (PID {})", name, existing.pid);
            }
        }
    }

    let now = Utc::now();
    let session = Session {
        id: name.to_string(),
        name: name.to_string(),
        role,
        pid: std::process::id(),
        started_at: now,
        last_heartbeat: now,
        status: SessionStatus::Active,
    };

    // Write session file
    fs::write(&session_file, serde_json::to_string_pretty(&session)?)?;

    // Create inbox for this session
    fs::create_dir_all(base.join("messages").join(format!("inbox-{}", name)))?;

    // Update registry
    update_registry()?;

    if json {
        println!("{}", serde_json::to_string_pretty(&session)?);
    } else {
        println!("{} Session '{}' registered (PID {})", "✓".green(), name.cyan(), session.pid);
    }

    Ok(())
}

fn list_sessions(json: bool) -> Result<()> {
    let sessions = get_all_sessions()?;

    if json {
        println!("{}", serde_json::to_string_pretty(&sessions)?);
    } else {
        if sessions.is_empty() {
            println!("No sessions registered.");
            return Ok(());
        }

        println!("{}", "Sessions:".cyan().bold());
        for session in &sessions {
            let status_icon = match session.status {
                SessionStatus::Active => "●".green(),
                SessionStatus::Inactive => "○".yellow(),
                SessionStatus::Stale => "○".red(),
            };
            let role_str = session.role.as_deref().unwrap_or("-");
            println!(
                "  {} {} (PID {}) - {}",
                status_icon,
                session.name.bold(),
                session.pid,
                role_str.dimmed()
            );
        }
    }

    Ok(())
}

fn ping_session(name: &str, json: bool) -> Result<()> {
    let base = get_gibraltar_code_dir()?;
    let session_file = base.join("sessions").join(format!("{}.json", name));

    if !session_file.exists() {
        if json {
            println!(r#"{{"alive": false, "error": "Session not found"}}"#);
        } else {
            println!("{} Session '{}' not found", "✗".red(), name);
        }
        return Ok(());
    }

    let content = fs::read_to_string(&session_file)?;
    let session: Session = serde_json::from_str(&content)?;

    let alive = session.status == SessionStatus::Active && is_pid_running(session.pid);

    if json {
        println!(r#"{{"alive": {}, "pid": {}, "status": "{}"}}"#,
            alive, session.pid,
            if alive { "active" } else { "inactive" }
        );
    } else {
        if alive {
            println!("{} Session '{}' is alive (PID {})", "✓".green(), name, session.pid);
        } else {
            println!("{} Session '{}' is not responding", "✗".red(), name);
        }
    }

    Ok(())
}

fn unregister_session(json: bool) -> Result<()> {
    let session_name = crate::storage::get_current_session()?;
    let base = get_gibraltar_code_dir()?;
    let session_file = base.join("sessions").join(format!("{}.json", session_name));

    if session_file.exists() {
        // Mark as inactive rather than deleting
        let content = fs::read_to_string(&session_file)?;
        let mut session: Session = serde_json::from_str(&content)?;
        session.status = SessionStatus::Inactive;
        session.last_heartbeat = Utc::now();
        fs::write(&session_file, serde_json::to_string_pretty(&session)?)?;

        update_registry()?;

        if json {
            println!(r#"{{"unregistered": true, "name": "{}"}}"#, session_name);
        } else {
            println!("{} Session '{}' unregistered", "✓".green(), session_name);
        }
    } else {
        anyhow::bail!("Session file not found");
    }

    Ok(())
}

pub fn get_all_sessions() -> Result<Vec<Session>> {
    let base = get_gibraltar_code_dir()?;
    let sessions_dir = base.join("sessions");

    let mut sessions = Vec::new();

    for entry in fs::read_dir(&sessions_dir).context("Sessions directory not found")? {
        let entry = entry?;
        let path = entry.path();

        if path.extension().map(|e| e == "json").unwrap_or(false)
           && path.file_stem().map(|s| s != "_registry").unwrap_or(false) {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(mut session) = serde_json::from_str::<Session>(&content) {
                    // Check if session is still alive
                    if session.status == SessionStatus::Active && !is_pid_running(session.pid) {
                        session.status = SessionStatus::Stale;
                        // Update the file
                        let _ = fs::write(&path, serde_json::to_string_pretty(&session)?);
                    }
                    sessions.push(session);
                }
            }
        }
    }

    Ok(sessions)
}

pub fn get_active_sessions() -> Result<Vec<Session>> {
    Ok(get_all_sessions()?
        .into_iter()
        .filter(|s| s.status == SessionStatus::Active)
        .collect())
}

fn update_registry() -> Result<()> {
    let sessions = get_all_sessions()?;
    let base = get_gibraltar_code_dir()?;
    fs::write(
        base.join("sessions/_registry.json"),
        serde_json::to_string_pretty(&sessions)?
    )?;
    Ok(())
}

fn is_pid_running(pid: u32) -> bool {
    // Check /proc on Linux
    std::path::Path::new(&format!("/proc/{}", pid)).exists()
}

/// Update heartbeat for current session
pub fn update_heartbeat() -> Result<()> {
    let session_name = crate::storage::get_current_session()?;
    let base = get_gibraltar_code_dir()?;
    let session_file = base.join("sessions").join(format!("{}.json", session_name));

    if session_file.exists() {
        let content = fs::read_to_string(&session_file)?;
        let mut session: Session = serde_json::from_str(&content)?;
        session.last_heartbeat = Utc::now();
        session.status = SessionStatus::Active;
        fs::write(&session_file, serde_json::to_string_pretty(&session)?)?;
    }

    Ok(())
}
