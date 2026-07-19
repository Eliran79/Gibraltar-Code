//! Resource locking and barriers for Gibraltar-Code

use anyhow::Result;
use chrono::{DateTime, Utc};
use clap::Subcommand;
use colored::*;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::thread;
use std::time::Duration;

use crate::storage::{get_gibraltar_code_dir, get_current_session};

#[derive(Debug, Serialize, Deserialize)]
struct LockInfo {
    resource: String,
    holder: String,
    pid: u32,
    acquired_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Barrier {
    name: String,
    required_count: usize,
    arrived: Vec<String>,
    created_at: DateTime<Utc>,
}

#[derive(Subcommand)]
pub enum LockCommands {
    /// Acquire a lock on a resource
    Acquire {
        /// Resource name
        resource: String,
        /// Timeout in seconds
        #[arg(long)]
        timeout: Option<u64>,
    },
    /// Release a lock
    Release {
        /// Resource name
        resource: String,
    },
    /// Check lock status
    Status {
        /// Resource name
        resource: String,
    },
}

pub fn handle_command(cmd: LockCommands, json: bool) -> Result<()> {
    match cmd {
        LockCommands::Acquire { resource, timeout } => acquire_lock(&resource, timeout, json),
        LockCommands::Release { resource } => release_lock(&resource, json),
        LockCommands::Status { resource } => lock_status(&resource, json),
    }
}

fn get_lock_file(resource: &str) -> Result<std::path::PathBuf> {
    let base = get_gibraltar_code_dir()?;
    // Sanitize resource name for filename
    let safe_name: String = resource.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    Ok(base.join("locks").join(format!("{}.lock", safe_name)))
}

fn get_lock_info_file(resource: &str) -> Result<std::path::PathBuf> {
    let base = get_gibraltar_code_dir()?;
    let safe_name: String = resource.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    Ok(base.join("locks").join(format!("{}.info.json", safe_name)))
}

fn acquire_lock(resource: &str, timeout: Option<u64>, json: bool) -> Result<()> {
    let session_name = get_current_session()?;
    let lock_file_path = get_lock_file(resource)?;
    let lock_info_path = get_lock_info_file(resource)?;

    // Create the lock file if it doesn't exist
    let lock_file = File::create(&lock_file_path)?;

    let start = std::time::Instant::now();
    let timeout_duration = timeout.map(|s| Duration::from_secs(s));

    loop {
        // Try to acquire exclusive lock
        match lock_file.try_lock_exclusive() {
            Ok(_) => {
                // Write lock info
                let info = LockInfo {
                    resource: resource.to_string(),
                    holder: session_name.clone(),
                    pid: std::process::id(),
                    acquired_at: Utc::now(),
                };
                fs::write(&lock_info_path, serde_json::to_string_pretty(&info)?)?;

                if json {
                    println!("{}", serde_json::to_string_pretty(&info)?);
                } else {
                    println!("{} Lock acquired on '{}'", "✓".green(), resource.cyan());
                }
                return Ok(());
            }
            Err(_) => {
                // Check timeout
                if let Some(timeout) = timeout_duration {
                    if start.elapsed() >= timeout {
                        anyhow::bail!("Timeout acquiring lock on '{}'", resource);
                    }
                }

                // Check if holder is still alive
                if let Ok(content) = fs::read_to_string(&lock_info_path) {
                    if let Ok(info) = serde_json::from_str::<LockInfo>(&content) {
                        if !is_pid_running(info.pid) {
                            // Stale lock, try to clean up
                            let _ = fs::remove_file(&lock_file_path);
                            let _ = fs::remove_file(&lock_info_path);
                            continue;
                        }
                    }
                }

                thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

fn release_lock(resource: &str, json: bool) -> Result<()> {
    let session_name = get_current_session()?;
    let lock_file_path = get_lock_file(resource)?;
    let lock_info_path = get_lock_info_file(resource)?;

    // Check if we hold the lock
    if lock_info_path.exists() {
        let content = fs::read_to_string(&lock_info_path)?;
        let info: LockInfo = serde_json::from_str(&content)?;

        if info.holder != session_name {
            anyhow::bail!("Lock on '{}' is held by '{}', not by us", resource, info.holder);
        }
    }

    // Remove lock files
    let _ = fs::remove_file(&lock_file_path);
    let _ = fs::remove_file(&lock_info_path);

    if json {
        println!(r#"{{"released": true, "resource": "{}"}}"#, resource);
    } else {
        println!("{} Lock released on '{}'", "✓".green(), resource.cyan());
    }

    Ok(())
}

fn lock_status(resource: &str, json: bool) -> Result<()> {
    let lock_info_path = get_lock_info_file(resource)?;

    if lock_info_path.exists() {
        let content = fs::read_to_string(&lock_info_path)?;
        let info: LockInfo = serde_json::from_str(&content)?;

        let alive = is_pid_running(info.pid);

        if json {
            println!(r#"{{"locked": true, "holder": "{}", "pid": {}, "alive": {}}}"#,
                info.holder, info.pid, alive);
        } else {
            if alive {
                println!("{} Locked by '{}' (PID {})", "🔒".yellow(), info.holder.cyan(), info.pid);
            } else {
                println!("{} Stale lock by '{}' (PID {} - dead)", "⚠".yellow(), info.holder, info.pid);
            }
        }
    } else {
        if json {
            println!(r#"{{"locked": false}}"#);
        } else {
            println!("{} Resource '{}' is unlocked", "🔓".green(), resource.cyan());
        }
    }

    Ok(())
}

pub fn barrier_wait(name: &str, count: usize, timeout: Option<u64>, json: bool) -> Result<()> {
    let session_name = get_current_session()?;
    let base = get_gibraltar_code_dir()?;
    let barrier_file = base.join("locks").join(format!("barrier-{}.json", name));

    let start = std::time::Instant::now();
    let timeout_duration = timeout.map(|s| Duration::from_secs(s));

    loop {
        // Read or create barrier
        let mut barrier = if barrier_file.exists() {
            let content = fs::read_to_string(&barrier_file)?;
            serde_json::from_str::<Barrier>(&content)?
        } else {
            Barrier {
                name: name.to_string(),
                required_count: count,
                arrived: vec![],
                created_at: Utc::now(),
            }
        };

        // Add ourselves if not already there
        if !barrier.arrived.contains(&session_name) {
            barrier.arrived.push(session_name.clone());
            fs::write(&barrier_file, serde_json::to_string_pretty(&barrier)?)?;

            if !json {
                println!("Waiting at barrier '{}' ({}/{})",
                    name.cyan(), barrier.arrived.len(), count);
            }
        }

        // Check if all have arrived
        if barrier.arrived.len() >= count {
            // Clean up barrier
            let _ = fs::remove_file(&barrier_file);

            if json {
                println!(r#"{{"barrier": "{}", "passed": true, "participants": {}}}"#,
                    name, serde_json::to_string(&barrier.arrived)?);
            } else {
                println!("{} Barrier '{}' passed! All {} sessions arrived.",
                    "✓".green(), name.cyan(), count);
            }
            return Ok(());
        }

        // Check timeout
        if let Some(timeout) = timeout_duration {
            if start.elapsed() >= timeout {
                anyhow::bail!("Timeout waiting at barrier '{}' ({}/{})",
                    name, barrier.arrived.len(), count);
            }
        }

        thread::sleep(Duration::from_millis(500));
    }
}

fn is_pid_running(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{}", pid)).exists()
}
