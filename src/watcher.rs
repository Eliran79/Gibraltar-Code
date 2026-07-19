//! Background sync daemon for Gibraltar-Code v2 Enterprise
//! Watches for remote changes and sends notifications

use anyhow::Result;
use chrono::{DateTime, Utc};
use colored::*;
use std::time::Duration;
use tokio::time::interval;

use crate::alerts::{AlertSender, AlertConfig};
use crate::license::LicenseManager;
use crate::sync::GitSync;

const DEFAULT_POLL_INTERVAL_SECS: u64 = 60;
const MIN_POLL_INTERVAL_SECS: u64 = 30;

#[derive(Debug, Clone)]
pub struct WatcherConfig {
    pub poll_interval: Duration,
    pub desktop_notifications: bool,
    pub verbose: bool,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(DEFAULT_POLL_INTERVAL_SECS),
            desktop_notifications: true,
            verbose: false,
        }
    }
}

pub struct SyncWatcher {
    config: WatcherConfig,
    alert_sender: AlertSender,
    last_sync: Option<DateTime<Utc>>,
}

impl SyncWatcher {
    pub fn new(config: WatcherConfig) -> Self {
        let alert_config = AlertConfig {
            desktop_notifications: config.desktop_notifications,
            cli_flags: true,
            terminal_output: config.verbose,
            log_files: true,
        };

        Self {
            config,
            alert_sender: AlertSender::new(alert_config),
            last_sync: None,
        }
    }

    /// Start the sync watcher daemon
    pub async fn run(&mut self) -> Result<()> {
        // Require enterprise license
        let license_manager = LicenseManager::new()?;
        license_manager.require_enterprise("sync --watch")?;

        println!("{} Starting sync watcher daemon", "→".cyan());
        println!("  Poll interval: {}s", self.config.poll_interval.as_secs());
        println!("  Desktop notifications: {}",
            if self.config.desktop_notifications { "enabled" } else { "disabled" });
        println!();
        println!("Press Ctrl+C to stop");
        println!();

        let mut poll_interval = interval(self.config.poll_interval);

        loop {
            poll_interval.tick().await;

            if let Err(e) = self.check_and_notify().await {
                if self.config.verbose {
                    eprintln!("{} Sync check failed: {}", "⚠".yellow(), e);
                }
            }
        }
    }

    /// Check for remote changes and send notifications
    async fn check_and_notify(&mut self) -> Result<()> {
        let git = GitSync::open()?;

        // Fetch remote changes
        if let Err(e) = git.fetch_remote("origin") {
            if self.config.verbose {
                eprintln!("  Fetch failed: {}", e);
            }
            return Ok(());
        }

        // Check for remote changes
        let has_changes = git.has_remote_changes("origin")?;

        if has_changes {
            if self.config.verbose {
                println!("{} Remote changes detected", "→".cyan());
            }

            // Pull changes
            git.pull("origin")?;

            // Detect what changed
            self.notify_changes(&git)?;

            self.last_sync = Some(Utc::now());
        } else if self.config.verbose {
            println!("  No remote changes");
        }

        // Also push any local changes
        let local_changes = git.get_local_changes()?;
        if !local_changes.is_empty() {
            if self.config.verbose {
                println!("{} Pushing {} local changes", "→".cyan(), local_changes.len());
            }
            git.stage_gibraltar_code_changes()?;
            let user = git.get_git_user().unwrap_or_else(|_| "unknown".to_string());
            let message = format!("gibraltar-code: auto-sync by {}", user);
            git.commit(&message)?;
            let branch = git.current_branch()?;
            git.push_remote("origin", &branch)?;
        }

        Ok(())
    }

    /// Analyze changes and send appropriate notifications
    fn notify_changes(&self, _git: &GitSync) -> Result<()> {
        let base = crate::storage::get_gibraltar_code_dir()?;

        // Check for new tasks
        let tasks_dir = base.join("tasks");
        if tasks_dir.exists() {
            for entry in std::fs::read_dir(&tasks_dir)? {
                let entry = entry?;
                let path = entry.path();

                if path.extension().map(|e| e == "json").unwrap_or(false) {
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        if let Ok(task) = serde_json::from_str::<serde_json::Value>(&content) {
                            // Check if task is new (created after last sync)
                            if let Some(created_at) = task.get("created_at").and_then(|v| v.as_str()) {
                                if let Ok(created) = created_at.parse::<DateTime<Utc>>() {
                                    if let Some(last) = self.last_sync {
                                        if created > last {
                                            let title = task.get("title")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("New task");
                                            let from = task.get("created_by")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("teammate");
                                            let assigned = task.get("assignee")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("you");

                                            self.alert_sender.notify_task(title, from, assigned);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Check for new messages
        let messages_dir = base.join("messages");
        if messages_dir.exists() {
            for inbox_entry in std::fs::read_dir(&messages_dir)? {
                let inbox_entry = inbox_entry?;
                if inbox_entry.file_type()?.is_dir() {
                    for msg_entry in std::fs::read_dir(inbox_entry.path())? {
                        let msg_entry = msg_entry?;
                        let path = msg_entry.path();

                        if path.extension().map(|e| e == "json").unwrap_or(false) {
                            if let Ok(content) = std::fs::read_to_string(&path) {
                                if let Ok(msg) = serde_json::from_str::<serde_json::Value>(&content) {
                                    if let Some(sent_at) = msg.get("sent_at").and_then(|v| v.as_str()) {
                                        if let Ok(sent) = sent_at.parse::<DateTime<Utc>>() {
                                            if let Some(last) = self.last_sync {
                                                if sent > last {
                                                    let from = msg.get("from")
                                                        .and_then(|v| v.as_str())
                                                        .unwrap_or("teammate");
                                                    let preview = msg.get("content")
                                                        .and_then(|v| v.as_str())
                                                        .unwrap_or("");

                                                    self.alert_sender.notify_message(from, preview);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

/// Run the watcher daemon (called from main)
pub async fn run_watcher(poll_secs: Option<u64>, quiet: bool) -> Result<()> {
    let poll_interval = Duration::from_secs(
        poll_secs.unwrap_or(DEFAULT_POLL_INTERVAL_SECS).max(MIN_POLL_INTERVAL_SECS)
    );

    let config = WatcherConfig {
        poll_interval,
        desktop_notifications: true,
        verbose: !quiet,
    };

    let mut watcher = SyncWatcher::new(config);
    watcher.run().await
}

/// One-shot check for changes (non-blocking)
pub fn check_once() -> Result<bool> {
    let git = GitSync::open()?;

    // Try to fetch
    if git.fetch_remote("origin").is_err() {
        return Ok(false);
    }

    git.has_remote_changes("origin")
}
