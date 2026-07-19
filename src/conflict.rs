//! Git conflict resolution for Gibraltar-Code sync
//!
//! Handles merge conflicts during distributed team synchronization.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use chrono::{DateTime, Utc};

/// Conflict type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConflictType {
    /// Both sides modified the same file
    BothModified,
    /// Local modified, remote deleted
    ModifiedDeleted,
    /// Local deleted, remote modified
    DeletedModified,
    /// Both sides added the same file
    BothAdded,
}

/// Represents a merge conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conflict {
    pub id: String,
    pub file_path: PathBuf,
    pub conflict_type: ConflictType,
    pub local_content: Option<String>,
    pub remote_content: Option<String>,
    pub base_content: Option<String>,
    pub detected_at: DateTime<Utc>,
    pub resolved: bool,
    pub resolution: Option<ConflictResolution>,
}

/// How a conflict was resolved
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    /// Accept local version
    AcceptLocal,
    /// Accept remote version
    AcceptRemote,
    /// Merge both versions
    Merge,
    /// Custom resolution
    Custom(String),
}

/// Conflict detector for .gibraltar-code files
pub struct ConflictDetector {
    gibraltar_code_dir: PathBuf,
}

impl ConflictDetector {
    pub fn new(gibraltar_code_dir: PathBuf) -> Self {
        Self { gibraltar_code_dir }
    }

    /// Detect conflicts in a file
    pub fn detect_in_file(&self, path: &Path) -> Result<Option<Conflict>> {
        let content = std::fs::read_to_string(path)?;

        // Check for Git conflict markers
        if content.contains("<<<<<<<") && content.contains("=======") && content.contains(">>>>>>>") {
            let conflict = self.parse_conflict(path, &content)?;
            return Ok(Some(conflict));
        }

        Ok(None)
    }

    /// Parse conflict markers from file content
    fn parse_conflict(&self, path: &Path, content: &str) -> Result<Conflict> {
        let mut local_content = String::new();
        let mut remote_content = String::new();
        let mut in_local = false;
        let mut in_remote = false;

        for line in content.lines() {
            if line.starts_with("<<<<<<<") {
                in_local = true;
                continue;
            }
            if line.starts_with("=======") {
                in_local = false;
                in_remote = true;
                continue;
            }
            if line.starts_with(">>>>>>>") {
                in_remote = false;
                continue;
            }

            if in_local {
                local_content.push_str(line);
                local_content.push('\n');
            }
            if in_remote {
                remote_content.push_str(line);
                remote_content.push('\n');
            }
        }

        Ok(Conflict {
            id: format!("conflict-{}", uuid::Uuid::new_v4().to_string()[..8].to_string()),
            file_path: path.to_path_buf(),
            conflict_type: ConflictType::BothModified,
            local_content: Some(local_content),
            remote_content: Some(remote_content),
            base_content: None,
            detected_at: Utc::now(),
            resolved: false,
            resolution: None,
        })
    }

    /// Scan all .gibraltar-code files for conflicts
    pub fn scan_all(&self) -> Result<Vec<Conflict>> {
        let mut conflicts = Vec::new();

        // Scan messages
        let messages_dir = self.gibraltar_code_dir.join("messages");
        if messages_dir.exists() {
            for entry in std::fs::read_dir(&messages_dir)? {
                let entry = entry?;
                if let Some(conflict) = self.detect_in_file(&entry.path())? {
                    conflicts.push(conflict);
                }
            }
        }

        // Scan tasks
        let tasks_dir = self.gibraltar_code_dir.join("tasks");
        if tasks_dir.exists() {
            for entry in std::fs::read_dir(&tasks_dir)? {
                let entry = entry?;
                if let Some(conflict) = self.detect_in_file(&entry.path())? {
                    conflicts.push(conflict);
                }
            }
        }

        // Scan sessions
        let sessions_dir = self.gibraltar_code_dir.join("sessions");
        if sessions_dir.exists() {
            for entry in std::fs::read_dir(&sessions_dir)? {
                let entry = entry?;
                if let Some(conflict) = self.detect_in_file(&entry.path())? {
                    conflicts.push(conflict);
                }
            }
        }

        Ok(conflicts)
    }
}

/// Conflict resolver
pub struct ConflictResolver;

impl ConflictResolver {
    /// Resolve a conflict with the specified strategy
    pub fn resolve(conflict: &mut Conflict, resolution: ConflictResolution) -> Result<String> {
        let resolved_content = match &resolution {
            ConflictResolution::AcceptLocal => {
                conflict.local_content.clone()
                    .ok_or_else(|| anyhow!("No local content"))?
            }
            ConflictResolution::AcceptRemote => {
                conflict.remote_content.clone()
                    .ok_or_else(|| anyhow!("No remote content"))?
            }
            ConflictResolution::Merge => {
                Self::merge_contents(
                    conflict.local_content.as_deref(),
                    conflict.remote_content.as_deref(),
                )?
            }
            ConflictResolution::Custom(content) => content.clone(),
        };

        conflict.resolved = true;
        conflict.resolution = Some(resolution);

        Ok(resolved_content)
    }

    /// Attempt to merge local and remote content
    fn merge_contents(local: Option<&str>, remote: Option<&str>) -> Result<String> {
        let local = local.unwrap_or("");
        let remote = remote.unwrap_or("");

        // Simple merge: try to parse as JSON and merge objects
        if let (Ok(local_json), Ok(remote_json)) = (
            serde_json::from_str::<serde_json::Value>(local),
            serde_json::from_str::<serde_json::Value>(remote),
        ) {
            if let (Some(local_obj), Some(remote_obj)) = (local_json.as_object(), remote_json.as_object()) {
                let mut merged = local_obj.clone();
                for (key, value) in remote_obj {
                    // Remote wins for conflicting keys, except timestamps where newer wins
                    if key.contains("timestamp") || key.contains("updated_at") {
                        if let (Some(local_ts), Some(remote_ts)) = (
                            merged.get(key).and_then(|v| v.as_str()),
                            value.as_str(),
                        ) {
                            if remote_ts > local_ts {
                                merged.insert(key.clone(), value.clone());
                            }
                        }
                    } else if !merged.contains_key(key) {
                        merged.insert(key.clone(), value.clone());
                    }
                }
                return Ok(serde_json::to_string_pretty(&merged)?);
            }
        }

        // Fallback: concatenate with separator
        Ok(format!("{}\n---\n{}", local, remote))
    }

    /// Auto-resolve conflicts based on rules
    pub fn auto_resolve(conflicts: &mut [Conflict]) -> Result<Vec<String>> {
        let mut resolved_files = Vec::new();

        for conflict in conflicts {
            if conflict.resolved {
                continue;
            }

            // Auto-resolution rules based on file type
            let file_name = conflict.file_path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");

            let resolution = if file_name.starts_with("msg-") {
                // Messages: accept remote (newer message wins)
                ConflictResolution::AcceptRemote
            } else if file_name.starts_with("task-") {
                // Tasks: merge (preserve both changes)
                ConflictResolution::Merge
            } else if file_name.ends_with(".json") && conflict.file_path.to_str().map(|s| s.contains("sessions")).unwrap_or(false) {
                // Sessions: accept local (local session state is authoritative)
                ConflictResolution::AcceptLocal
            } else {
                // Default: merge
                ConflictResolution::Merge
            };

            let resolved_content = Self::resolve(conflict, resolution)?;
            std::fs::write(&conflict.file_path, resolved_content)?;
            resolved_files.push(conflict.file_path.display().to_string());
        }

        Ok(resolved_files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_conflict_detection() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.json");

        let conflict_content = r#"<<<<<<< HEAD
{"status": "local"}
=======
{"status": "remote"}
>>>>>>> remote"#;

        std::fs::write(&file_path, conflict_content).unwrap();

        let detector = ConflictDetector::new(temp_dir.path().to_path_buf());
        let conflict = detector.detect_in_file(&file_path).unwrap();

        assert!(conflict.is_some());
        let conflict = conflict.unwrap();
        assert!(conflict.local_content.unwrap().contains("local"));
        assert!(conflict.remote_content.unwrap().contains("remote"));
    }

    #[test]
    fn test_conflict_resolution() {
        let mut conflict = Conflict {
            id: "test".to_string(),
            file_path: PathBuf::from("test.json"),
            conflict_type: ConflictType::BothModified,
            local_content: Some("local content".to_string()),
            remote_content: Some("remote content".to_string()),
            base_content: None,
            detected_at: Utc::now(),
            resolved: false,
            resolution: None,
        };

        let resolved = ConflictResolver::resolve(&mut conflict, ConflictResolution::AcceptLocal).unwrap();
        assert_eq!(resolved, "local content");
        assert!(conflict.resolved);
    }
}
