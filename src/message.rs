//! Messaging system for Gibraltar-Code

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use clap::Subcommand;
use colored::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::thread;
use std::time::Duration;
use uuid::Uuid;

use crate::session::get_active_sessions;
use crate::storage::{get_gibraltar_code_dir, get_current_session};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub from: String,
    pub to: String,
    pub content: String,
    pub timestamp: DateTime<Utc>,
    pub read: bool,
    pub reply_to: Option<String>,
}

#[derive(Subcommand)]
pub enum MessageCommands {
    /// List message history
    History {
        /// Number of messages to show
        #[arg(long, default_value = "10")]
        count: usize,
    },
}

pub fn send_message(to: &str, content: &str, json: bool) -> Result<()> {
    let from = get_current_session()?;
    send_message_from(&from, to, content, None, json)
}

pub fn send_message_from(from: &str, to: &str, content: &str, reply_to: Option<String>, json: bool) -> Result<()> {
    let base = get_gibraltar_code_dir()?;

    // Check target session exists
    let target_session_file = base.join("sessions").join(format!("{}.json", to));
    if !target_session_file.exists() {
        anyhow::bail!("Session '{}' not found", to);
    }

    // Create message
    let msg_id = format!("msg-{}", Uuid::new_v4().to_string().split('-').next().unwrap());
    let message = Message {
        id: msg_id.clone(),
        from: from.to_string(),
        to: to.to_string(),
        content: content.to_string(),
        timestamp: Utc::now(),
        read: false,
        reply_to,
    };

    // Write to target's inbox
    let inbox_dir = base.join("messages").join(format!("inbox-{}", to));
    fs::create_dir_all(&inbox_dir)?;
    fs::write(
        inbox_dir.join(format!("{}.json", msg_id)),
        serde_json::to_string_pretty(&message)?
    )?;

    // Log activity
    log_activity("send", &message)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&message)?);
    } else {
        println!("{} Message sent to '{}'", "✓".green(), to.cyan());
    }

    Ok(())
}

pub fn receive_messages(wait: bool, timeout: Option<u64>, json: bool) -> Result<()> {
    let session_name = get_current_session()?;
    let base = get_gibraltar_code_dir()?;
    let inbox_dir = base.join("messages").join(format!("inbox-{}", session_name));

    if !inbox_dir.exists() {
        if json {
            println!("[]");
        } else {
            println!("No messages.");
        }
        return Ok(());
    }

    let start = std::time::Instant::now();
    let timeout_duration = timeout.map(|s| Duration::from_secs(s));

    loop {
        let messages = get_pending_messages(&inbox_dir)?;

        if !messages.is_empty() {
            // Mark messages as read
            for msg in &messages {
                mark_as_read(&inbox_dir, &msg.id)?;
            }

            if json {
                println!("{}", serde_json::to_string_pretty(&messages)?);
            } else {
                for msg in &messages {
                    println!("{}", "─".repeat(40).dimmed());
                    println!("{}: {}", "From".cyan(), msg.from.bold());
                    println!("{}: {}", "Time".cyan(), msg.timestamp.format("%H:%M:%S"));
                    if let Some(ref reply) = msg.reply_to {
                        println!("{}: {}", "Reply to".cyan(), reply);
                    }
                    println!("{}", msg.content);
                }
                println!("{}", "─".repeat(40).dimmed());
            }
            return Ok(());
        }

        if !wait {
            if json {
                println!("[]");
            } else {
                println!("No messages.");
            }
            return Ok(());
        }

        // Check timeout
        if let Some(timeout) = timeout_duration {
            if start.elapsed() >= timeout {
                if json {
                    println!("[]");
                } else {
                    println!("Timeout waiting for messages.");
                }
                return Ok(());
            }
        }

        // Poll every 500ms
        thread::sleep(Duration::from_millis(500));
    }
}

pub fn broadcast_message(content: &str, json: bool) -> Result<()> {
    let from = get_current_session()?;
    let sessions = get_active_sessions()?;

    let mut sent_count = 0;
    for session in &sessions {
        if session.name != from {
            send_message_from(&from, &session.name, content, None, false)?;
            sent_count += 1;
        }
    }

    if json {
        println!(r#"{{"broadcast": true, "recipients": {}}}"#, sent_count);
    } else {
        println!("{} Broadcast sent to {} session(s)", "✓".green(), sent_count);
    }

    Ok(())
}

pub fn ask_question(to: &str, question: &str, json: bool) -> Result<()> {
    let from = get_current_session()?;

    // Send the question
    let base = get_gibraltar_code_dir()?;
    let msg_id = format!("msg-{}", Uuid::new_v4().to_string().split('-').next().unwrap());

    let message = Message {
        id: msg_id.clone(),
        from: from.clone(),
        to: to.to_string(),
        content: format!("[QUESTION] {}", question),
        timestamp: Utc::now(),
        read: false,
        reply_to: None,
    };

    // Write to target's inbox
    let inbox_dir = base.join("messages").join(format!("inbox-{}", to));
    fs::create_dir_all(&inbox_dir)?;
    fs::write(
        inbox_dir.join(format!("{}.json", msg_id)),
        serde_json::to_string_pretty(&message)?
    )?;

    if !json {
        println!("Waiting for response from '{}'...", to.cyan());
    }

    // Wait for reply
    let my_inbox = base.join("messages").join(format!("inbox-{}", from));
    let start = std::time::Instant::now();
    let timeout = Duration::from_secs(300); // 5 minute timeout

    loop {
        // Check for replies to our message
        if my_inbox.exists() {
            for entry in fs::read_dir(&my_inbox)? {
                let entry = entry?;
                if let Ok(content) = fs::read_to_string(entry.path()) {
                    if let Ok(reply) = serde_json::from_str::<Message>(&content) {
                        if reply.reply_to.as_deref() == Some(&msg_id) {
                            // Found our reply
                            mark_as_read(&my_inbox, &reply.id)?;

                            if json {
                                println!("{}", serde_json::to_string_pretty(&reply)?);
                            } else {
                                println!("{}: {}", "Response".green(), reply.content);
                            }
                            return Ok(());
                        }
                    }
                }
            }
        }

        if start.elapsed() >= timeout {
            anyhow::bail!("Timeout waiting for response");
        }

        thread::sleep(Duration::from_millis(500));
    }
}

fn get_pending_messages(inbox_dir: &std::path::Path) -> Result<Vec<Message>> {
    let mut messages = Vec::new();

    for entry in fs::read_dir(inbox_dir)? {
        let entry = entry?;
        if entry.path().extension().map(|e| e == "json").unwrap_or(false) {
            let content = fs::read_to_string(entry.path())?;
            let msg: Message = serde_json::from_str(&content)?;
            if !msg.read {
                messages.push(msg);
            }
        }
    }

    // Sort by timestamp
    messages.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    Ok(messages)
}

fn mark_as_read(inbox_dir: &std::path::Path, msg_id: &str) -> Result<()> {
    let msg_file = inbox_dir.join(format!("{}.json", msg_id));
    if msg_file.exists() {
        let content = fs::read_to_string(&msg_file)?;
        let mut msg: Message = serde_json::from_str(&content)?;
        msg.read = true;
        fs::write(&msg_file, serde_json::to_string_pretty(&msg)?)?;
    }
    Ok(())
}

fn log_activity(action: &str, message: &Message) -> Result<()> {
    let base = get_gibraltar_code_dir()?;
    let log_file = base.join("log/activity.jsonl");

    let entry = serde_json::json!({
        "timestamp": Utc::now(),
        "action": action,
        "message_id": message.id,
        "from": message.from,
        "to": message.to,
    });

    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_file)?;
    writeln!(file, "{}", serde_json::to_string(&entry)?)?;

    Ok(())
}
