//! Notification system for Gibraltar-Code v2 Enterprise
//! Reference: HalluciGuard alerts.rs patterns

use chrono::{DateTime, Utc};
use notify_rust::{Notification, Urgency};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertSeverity {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gibraltar-CodeAlert {
    pub alert_type: AlertType,
    pub severity: AlertSeverity,
    pub title: String,
    pub message: String,
    pub from_user: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertType {
    NewTask,
    TaskAssigned,
    TaskCompleted,
    NewMessage,
    DirectMessage,
    SyncConflict,
    LicenseExpiring,
}

#[derive(Debug, Clone)]
pub struct AlertConfig {
    pub desktop_notifications: bool,
    pub cli_flags: bool,
    pub terminal_output: bool,
    pub log_files: bool,
}

impl Default for AlertConfig {
    fn default() -> Self {
        Self {
            desktop_notifications: true,
            cli_flags: true,
            terminal_output: false,
            log_files: true,
        }
    }
}

pub struct AlertSender {
    config: AlertConfig,
}

impl AlertSender {
    pub fn new(config: AlertConfig) -> Self {
        Self { config }
    }

    pub fn with_defaults() -> Self {
        Self::new(AlertConfig::default())
    }

    /// Send a Gibraltar-Code alert
    pub fn send(&self, alert: &Gibraltar-CodeAlert) {
        if self.config.desktop_notifications {
            self.send_desktop_notification(alert);
        }

        if self.config.cli_flags {
            self.write_flag_file(alert);
        }

        if self.config.terminal_output {
            self.print_terminal(alert);
        }

        if self.config.log_files {
            self.append_to_log(alert);
        }
    }

    /// Quick send for common cases
    pub fn notify_task(&self, task_title: &str, from_user: &str, assigned_to: &str) {
        let alert = Gibraltar-CodeAlert {
            alert_type: AlertType::TaskAssigned,
            severity: AlertSeverity::High,
            title: format!("New task from {}", from_user),
            message: format!("{} → assigned to {}", task_title, assigned_to),
            from_user: Some(from_user.to_string()),
            timestamp: Utc::now(),
        };
        self.send(&alert);
    }

    pub fn notify_message(&self, from_user: &str, preview: &str) {
        let alert = Gibraltar-CodeAlert {
            alert_type: AlertType::NewMessage,
            severity: AlertSeverity::Medium,
            title: format!("Message from {}", from_user),
            message: preview.chars().take(100).collect(),
            from_user: Some(from_user.to_string()),
            timestamp: Utc::now(),
        };
        self.send(&alert);
    }

    pub fn notify_task_completed(&self, task_title: &str, by_user: &str) {
        let alert = Gibraltar-CodeAlert {
            alert_type: AlertType::TaskCompleted,
            severity: AlertSeverity::Medium,
            title: format!("Task completed by {}", by_user),
            message: task_title.to_string(),
            from_user: Some(by_user.to_string()),
            timestamp: Utc::now(),
        };
        self.send(&alert);
    }

    fn send_desktop_notification(&self, alert: &Gibraltar-CodeAlert) {
        let (icon, urgency) = match alert.severity {
            AlertSeverity::Critical => ("🚨", Urgency::Critical),
            AlertSeverity::High => ("⚠️", Urgency::Critical),
            AlertSeverity::Medium => ("📬", Urgency::Normal),
            AlertSeverity::Low => ("ℹ️", Urgency::Low),
        };

        let _ = Notification::new()
            .summary(&format!("{} Gibraltar-Code: {}", icon, alert.title))
            .body(&alert.message)
            .timeout(notify_rust::Timeout::Milliseconds(5000))
            .urgency(urgency)
            .appname("Gibraltar-Code")
            .show();
    }

    fn write_flag_file(&self, alert: &Gibraltar-CodeAlert) {
        let flag_data = json!({
            "alerts": [{
                "type": format!("{:?}", alert.alert_type),
                "severity": format!("{:?}", alert.severity),
                "title": alert.title,
                "message": alert.message,
                "from_user": alert.from_user,
                "timestamp": alert.timestamp.to_rfc3339()
            }]
        });

        let flag_path = get_flag_path();
        if let Some(parent) = flag_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&flag_path, flag_data.to_string());
    }

    fn print_terminal(&self, alert: &Gibraltar-CodeAlert) {
        let icon = match alert.severity {
            AlertSeverity::Critical => "🚨",
            AlertSeverity::High => "⚠️",
            AlertSeverity::Medium => "📬",
            AlertSeverity::Low => "ℹ️",
        };
        println!("\n{} {} - {}", icon, alert.title, alert.message);
    }

    fn append_to_log(&self, alert: &Gibraltar-CodeAlert) {
        let log_entry = format!(
            "{} [{:?}] [{:?}] {}: {}\n",
            alert.timestamp.to_rfc3339(),
            alert.severity,
            alert.alert_type,
            alert.title,
            alert.message
        );

        let log_path = get_log_path();
        if let Some(parent) = log_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        // Append to log
        use std::fs::OpenOptions;
        use std::io::Write;
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
        {
            let _ = file.write_all(log_entry.as_bytes());
        }
    }
}

/// Get path to CLI flag file (for external polling)
pub fn get_flag_path() -> PathBuf {
    dirs::home_dir()
        .map(|home| home.join(".claude").join("Gibraltar-Code_alerts.json"))
        .unwrap_or_else(|| PathBuf::from("Gibraltar-Code_alerts.json"))
}

/// Get path to log file
pub fn get_log_path() -> PathBuf {
    dirs::home_dir()
        .map(|home| home.join(".claude").join("Gibraltar-Code.log"))
        .unwrap_or_else(|| PathBuf::from("Gibraltar-Code.log"))
}

/// Check if there are pending alerts
pub fn has_pending_alerts() -> bool {
    let flag_path = get_flag_path();
    if !flag_path.exists() {
        return false;
    }

    if let Ok(content) = std::fs::read_to_string(&flag_path) {
        if let Ok(data) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(alerts) = data.get("alerts").and_then(|a| a.as_array()) {
                return !alerts.is_empty();
            }
        }
    }

    false
}

/// Clear pending alerts
pub fn clear_alerts() -> std::io::Result<()> {
    let flag_path = get_flag_path();
    if flag_path.exists() {
        std::fs::remove_file(&flag_path)?;
    }
    Ok(())
}

impl Default for AlertSender {
    fn default() -> Self {
        Self::with_defaults()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_creation() {
        let alert = Gibraltar-CodeAlert {
            alert_type: AlertType::NewTask,
            severity: AlertSeverity::High,
            title: "Test".to_string(),
            message: "Test message".to_string(),
            from_user: Some("testuser".to_string()),
            timestamp: Utc::now(),
        };

        assert_eq!(alert.title, "Test");
    }
}
