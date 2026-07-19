//! Message threading and replies for Gibraltar-Code
//!
//! Enables conversation threads between sessions.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// A threaded message with reply support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadedMessage {
    pub id: String,
    pub thread_id: Option<String>,
    pub reply_to: Option<String>,
    pub from: String,
    pub to: String,
    pub content: String,
    pub timestamp: DateTime<Utc>,
    pub status: MessageStatus,
    pub metadata: MessageMetadata,
}

/// Message status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageStatus {
    Pending,
    Delivered,
    Read,
    Replied,
}

/// Message metadata
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MessageMetadata {
    pub priority: Option<String>,
    pub tags: Vec<String>,
    pub reactions: Vec<Reaction>,
    pub read_at: Option<DateTime<Utc>>,
}

/// Message reaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reaction {
    pub emoji: String,
    pub from: String,
    pub timestamp: DateTime<Utc>,
}

/// Thread representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thread {
    pub id: String,
    pub subject: Option<String>,
    pub participants: Vec<String>,
    pub message_count: usize,
    pub created_at: DateTime<Utc>,
    pub last_message_at: DateTime<Utc>,
}

/// Thread manager
pub struct ThreadManager {
    messages_dir: PathBuf,
}

impl ThreadManager {
    pub fn new(gibraltar_code_dir: PathBuf) -> Self {
        Self {
            messages_dir: gibraltar_code_dir.join("messages"),
        }
    }

    /// Create a new message (optionally as a reply)
    pub fn create_message(
        &self,
        from: &str,
        to: &str,
        content: &str,
        reply_to: Option<&str>,
        priority: Option<&str>,
    ) -> Result<ThreadedMessage> {
        let id = format!("msg-{}", Uuid::new_v4().to_string()[..8].to_string());

        // Determine thread_id
        let thread_id = if let Some(parent_id) = reply_to {
            // Get thread_id from parent message
            self.get_thread_id(parent_id)?
        } else {
            // New thread
            Some(format!("thread-{}", Uuid::new_v4().to_string()[..8].to_string()))
        };

        let message = ThreadedMessage {
            id: id.clone(),
            thread_id,
            reply_to: reply_to.map(String::from),
            from: from.to_string(),
            to: to.to_string(),
            content: content.to_string(),
            timestamp: Utc::now(),
            status: MessageStatus::Pending,
            metadata: MessageMetadata {
                priority: priority.map(String::from),
                tags: Vec::new(),
                reactions: Vec::new(),
                read_at: None,
            },
        };

        // Save message
        let file_path = self.messages_dir.join(format!("{}.json", id));
        let json = serde_json::to_string_pretty(&message)?;
        std::fs::write(file_path, json)?;

        Ok(message)
    }

    /// Get thread_id from a message
    fn get_thread_id(&self, message_id: &str) -> Result<Option<String>> {
        let file_path = self.messages_dir.join(format!("{}.json", message_id));
        if file_path.exists() {
            let content = std::fs::read_to_string(&file_path)?;
            let message: ThreadedMessage = serde_json::from_str(&content)?;
            Ok(message.thread_id)
        } else {
            Ok(None)
        }
    }

    /// Get all messages in a thread
    pub fn get_thread_messages(&self, thread_id: &str) -> Result<Vec<ThreadedMessage>> {
        let mut messages = Vec::new();

        if !self.messages_dir.exists() {
            return Ok(messages);
        }

        for entry in std::fs::read_dir(&self.messages_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map(|e| e == "json").unwrap_or(false) {
                let content = std::fs::read_to_string(&path)?;
                if let Ok(msg) = serde_json::from_str::<ThreadedMessage>(&content) {
                    if msg.thread_id.as_deref() == Some(thread_id) {
                        messages.push(msg);
                    }
                }
            }
        }

        // Sort by timestamp
        messages.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        Ok(messages)
    }

    /// List all threads
    pub fn list_threads(&self) -> Result<Vec<Thread>> {
        let mut threads_map: std::collections::HashMap<String, Vec<ThreadedMessage>> = std::collections::HashMap::new();

        if !self.messages_dir.exists() {
            return Ok(Vec::new());
        }

        for entry in std::fs::read_dir(&self.messages_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map(|e| e == "json").unwrap_or(false) {
                let content = std::fs::read_to_string(&path)?;
                if let Ok(msg) = serde_json::from_str::<ThreadedMessage>(&content) {
                    if let Some(thread_id) = &msg.thread_id {
                        threads_map.entry(thread_id.clone()).or_default().push(msg);
                    }
                }
            }
        }

        let mut threads = Vec::new();
        for (thread_id, messages) in threads_map {
            let mut participants: Vec<String> = messages.iter()
                .flat_map(|m| vec![m.from.clone(), m.to.clone()])
                .collect();
            participants.sort();
            participants.dedup();

            let first_msg = messages.iter().min_by_key(|m| m.timestamp);
            let last_msg = messages.iter().max_by_key(|m| m.timestamp);

            threads.push(Thread {
                id: thread_id,
                subject: first_msg.map(|m| m.content.chars().take(50).collect()),
                participants,
                message_count: messages.len(),
                created_at: first_msg.map(|m| m.timestamp).unwrap_or_else(Utc::now),
                last_message_at: last_msg.map(|m| m.timestamp).unwrap_or_else(Utc::now),
            });
        }

        // Sort by last message time
        threads.sort_by(|a, b| b.last_message_at.cmp(&a.last_message_at));

        Ok(threads)
    }

    /// Mark message as read
    pub fn mark_read(&self, message_id: &str) -> Result<()> {
        let file_path = self.messages_dir.join(format!("{}.json", message_id));
        if file_path.exists() {
            let content = std::fs::read_to_string(&file_path)?;
            let mut message: ThreadedMessage = serde_json::from_str(&content)?;
            message.status = MessageStatus::Read;
            message.metadata.read_at = Some(Utc::now());
            let json = serde_json::to_string_pretty(&message)?;
            std::fs::write(&file_path, json)?;
        }
        Ok(())
    }

    /// Add reaction to message
    pub fn add_reaction(&self, message_id: &str, emoji: &str, from: &str) -> Result<()> {
        let file_path = self.messages_dir.join(format!("{}.json", message_id));
        if file_path.exists() {
            let content = std::fs::read_to_string(&file_path)?;
            let mut message: ThreadedMessage = serde_json::from_str(&content)?;
            message.metadata.reactions.push(Reaction {
                emoji: emoji.to_string(),
                from: from.to_string(),
                timestamp: Utc::now(),
            });
            let json = serde_json::to_string_pretty(&message)?;
            std::fs::write(&file_path, json)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_create_message() {
        let temp_dir = TempDir::new().unwrap();
        let messages_dir = temp_dir.path().join(".gibraltar-code").join("messages");
        std::fs::create_dir_all(&messages_dir).unwrap();

        let manager = ThreadManager::new(temp_dir.path().join(".gibraltar-code"));
        let msg = manager.create_message("backend", "frontend", "Hello!", None, None).unwrap();

        assert!(msg.id.starts_with("msg-"));
        assert!(msg.thread_id.is_some());
        assert_eq!(msg.from, "backend");
        assert_eq!(msg.to, "frontend");
    }

    #[test]
    fn test_reply_to_message() {
        let temp_dir = TempDir::new().unwrap();
        let messages_dir = temp_dir.path().join(".gibraltar-code").join("messages");
        std::fs::create_dir_all(&messages_dir).unwrap();

        let manager = ThreadManager::new(temp_dir.path().join(".gibraltar-code"));

        // Create original message
        let original = manager.create_message("backend", "frontend", "Question?", None, None).unwrap();

        // Create reply
        let reply = manager.create_message("frontend", "backend", "Answer!", Some(&original.id), None).unwrap();

        assert_eq!(reply.thread_id, original.thread_id);
        assert_eq!(reply.reply_to, Some(original.id));
    }
}
