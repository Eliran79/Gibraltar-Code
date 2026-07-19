//! Session discovery and auto-cleanup for Gibraltar-Code
//!
//! Automatically discovers sessions and cleans up stale ones.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use chrono::{DateTime, Utc, Duration};

/// Session status for discovery
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionHealth {
    Healthy,
    Stale,
    Dead,
    Unknown,
}

/// Discovered session information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredSession {
    pub name: String,
    pub pid: Option<u32>,
    pub last_heartbeat: DateTime<Utc>,
    pub health: SessionHealth,
    pub uptime_seconds: i64,
    pub message_count: usize,
    pub task_count: usize,
}

/// Session discovery configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryConfig {
    /// Seconds before session is considered stale
    pub stale_threshold: i64,
    /// Seconds before session is considered dead
    pub dead_threshold: i64,
    /// Whether to auto-cleanup dead sessions
    pub auto_cleanup: bool,
}

impl Default for DiscoveryConfig {
    fn default() -> Self {
        Self {
            stale_threshold: 300,  // 5 minutes
            dead_threshold: 3600,  // 1 hour
            auto_cleanup: false,
        }
    }
}

/// Session discovery manager
pub struct SessionDiscovery {
    gibraltar_code_dir: PathBuf,
    config: DiscoveryConfig,
}

impl SessionDiscovery {
    pub fn new(gibraltar_code_dir: PathBuf, config: DiscoveryConfig) -> Self {
        Self {
            gibraltar_code_dir,
            config,
        }
    }

    /// Discover all sessions and their health status
    pub fn discover_all(&self) -> Result<Vec<DiscoveredSession>> {
        let sessions_dir = self.gibraltar_code_dir.join("sessions");
        let mut discovered = Vec::new();

        if !sessions_dir.exists() {
            return Ok(discovered);
        }

        for entry in std::fs::read_dir(&sessions_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map(|e| e == "json").unwrap_or(false) {
                if let Ok(session) = self.analyze_session(&path) {
                    discovered.push(session);
                }
            }
        }

        // Sort by health (healthy first) then by last heartbeat
        discovered.sort_by(|a, b| {
            let health_order = |h: &SessionHealth| match h {
                SessionHealth::Healthy => 0,
                SessionHealth::Stale => 1,
                SessionHealth::Dead => 2,
                SessionHealth::Unknown => 3,
            };
            let health_cmp = health_order(&a.health).cmp(&health_order(&b.health));
            if health_cmp == std::cmp::Ordering::Equal {
                b.last_heartbeat.cmp(&a.last_heartbeat)
            } else {
                health_cmp
            }
        });

        Ok(discovered)
    }

    /// Analyze a single session file
    fn analyze_session(&self, path: &PathBuf) -> Result<DiscoveredSession> {
        let content = std::fs::read_to_string(path)?;
        let session: serde_json::Value = serde_json::from_str(&content)?;

        let name = session["name"].as_str().unwrap_or("unknown").to_string();
        let pid = session["pid"].as_u64().map(|p| p as u32);

        let last_heartbeat = session["last_heartbeat"]
            .as_str()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);

        let created_at = session["created_at"]
            .as_str()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);

        let now = Utc::now();
        let seconds_since_heartbeat = (now - last_heartbeat).num_seconds();
        let uptime_seconds = (now - created_at).num_seconds();

        // Determine health
        let health = if seconds_since_heartbeat < self.config.stale_threshold {
            // Check if process is actually running
            if let Some(p) = pid {
                if self.is_process_running(p) {
                    SessionHealth::Healthy
                } else {
                    SessionHealth::Dead
                }
            } else {
                SessionHealth::Healthy
            }
        } else if seconds_since_heartbeat < self.config.dead_threshold {
            SessionHealth::Stale
        } else {
            SessionHealth::Dead
        };

        // Count messages and tasks for this session
        let message_count = self.count_messages(&name)?;
        let task_count = self.count_tasks(&name)?;

        Ok(DiscoveredSession {
            name,
            pid,
            last_heartbeat,
            health,
            uptime_seconds,
            message_count,
            task_count,
        })
    }

    /// Check if a process is running
    fn is_process_running(&self, pid: u32) -> bool {
        #[cfg(unix)]
        {
            use std::process::Command;
            Command::new("kill")
                .args(["-0", &pid.to_string()])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
        #[cfg(windows)]
        {
            // On Windows, just assume running if we have a PID
            true
        }
        #[cfg(not(any(unix, windows)))]
        {
            true
        }
    }

    /// Count pending messages for a session
    fn count_messages(&self, session: &str) -> Result<usize> {
        let messages_dir = self.gibraltar_code_dir.join("messages");
        if !messages_dir.exists() {
            return Ok(0);
        }

        let mut count = 0;
        for entry in std::fs::read_dir(&messages_dir)? {
            let entry = entry?;
            let content = std::fs::read_to_string(entry.path())?;
            if content.contains(&format!("\"to\": \"{}\"", session)) {
                count += 1;
            }
        }
        Ok(count)
    }

    /// Count tasks assigned to a session
    fn count_tasks(&self, session: &str) -> Result<usize> {
        let tasks_dir = self.gibraltar_code_dir.join("tasks");
        if !tasks_dir.exists() {
            return Ok(0);
        }

        let mut count = 0;
        for entry in std::fs::read_dir(&tasks_dir)? {
            let entry = entry?;
            let content = std::fs::read_to_string(entry.path())?;
            if content.contains(&format!("\"assigned_to\": \"{}\"", session)) {
                count += 1;
            }
        }
        Ok(count)
    }

    /// Clean up dead sessions
    pub fn cleanup_dead(&self) -> Result<Vec<String>> {
        let sessions = self.discover_all()?;
        let mut cleaned = Vec::new();

        for session in sessions {
            if session.health == SessionHealth::Dead && self.config.auto_cleanup {
                let file_path = self.gibraltar_code_dir.join("sessions").join(format!("{}.json", session.name));
                if file_path.exists() {
                    std::fs::remove_file(&file_path)?;
                    cleaned.push(session.name);
                }
            }
        }

        Ok(cleaned)
    }

    /// Get summary statistics
    pub fn get_stats(&self) -> Result<DiscoveryStats> {
        let sessions = self.discover_all()?;

        Ok(DiscoveryStats {
            total: sessions.len(),
            healthy: sessions.iter().filter(|s| s.health == SessionHealth::Healthy).count(),
            stale: sessions.iter().filter(|s| s.health == SessionHealth::Stale).count(),
            dead: sessions.iter().filter(|s| s.health == SessionHealth::Dead).count(),
            total_messages: sessions.iter().map(|s| s.message_count).sum(),
            total_tasks: sessions.iter().map(|s| s.task_count).sum(),
        })
    }
}

/// Discovery statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryStats {
    pub total: usize,
    pub healthy: usize,
    pub stale: usize,
    pub dead: usize,
    pub total_messages: usize,
    pub total_tasks: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_session_discovery() {
        let temp_dir = TempDir::new().unwrap();
        let sessions_dir = temp_dir.path().join(".gibraltar-code").join("sessions");
        std::fs::create_dir_all(&sessions_dir).unwrap();

        // Create a session file
        let session_data = format!(r#"{{
            "name": "backend",
            "pid": 12345,
            "created_at": "{}",
            "last_heartbeat": "{}"
        }}"#, Utc::now().to_rfc3339(), Utc::now().to_rfc3339());

        std::fs::write(sessions_dir.join("backend.json"), session_data).unwrap();

        let discovery = SessionDiscovery::new(
            temp_dir.path().join(".gibraltar-code"),
            DiscoveryConfig::default(),
        );

        let sessions = discovery.discover_all().unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].name, "backend");
    }

    #[test]
    fn test_stale_detection() {
        let temp_dir = TempDir::new().unwrap();
        let sessions_dir = temp_dir.path().join(".gibraltar-code").join("sessions");
        std::fs::create_dir_all(&sessions_dir).unwrap();

        // Create a stale session (old heartbeat)
        let old_time = Utc::now() - Duration::seconds(600); // 10 minutes ago
        let session_data = format!(r#"{{
            "name": "stale-session",
            "created_at": "{}",
            "last_heartbeat": "{}"
        }}"#, old_time.to_rfc3339(), old_time.to_rfc3339());

        std::fs::write(sessions_dir.join("stale-session.json"), session_data).unwrap();

        let discovery = SessionDiscovery::new(
            temp_dir.path().join(".gibraltar-code"),
            DiscoveryConfig::default(),
        );

        let sessions = discovery.discover_all().unwrap();
        assert_eq!(sessions[0].health, SessionHealth::Stale);
    }
}
