//! Shared state key-value store for Gibraltar-Code

use anyhow::Result;
use clap::Subcommand;
use colored::*;
use fs2::FileExt;
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};

use crate::storage::get_gibraltar_code_dir;

#[derive(Subcommand)]
pub enum StateCommands {
    /// Set a key-value pair
    Set {
        /// Key name
        key: String,
        /// Value (can be JSON)
        value: String,
    },
    /// Get a value by key
    Get {
        /// Key name
        key: String,
    },
    /// List all keys
    List,
    /// Delete a key
    Delete {
        /// Key name
        key: String,
    },
}

pub fn handle_command(cmd: StateCommands, json: bool) -> Result<()> {
    match cmd {
        StateCommands::Set { key, value } => set_state(&key, &value, json),
        StateCommands::Get { key } => get_state(&key, json),
        StateCommands::List => list_state(json),
        StateCommands::Delete { key } => delete_state(&key, json),
    }
}

fn get_state_file() -> Result<std::path::PathBuf> {
    let base = get_gibraltar_code_dir()?;
    Ok(base.join("state/shared.json"))
}

fn read_state() -> Result<HashMap<String, Value>> {
    let state_file = get_state_file()?;

    if !state_file.exists() {
        return Ok(HashMap::new());
    }

    let file = File::open(&state_file)?;
    file.lock_shared()?;

    let mut content = String::new();
    let mut reader = &file;
    reader.read_to_string(&mut content)?;

    file.unlock()?;

    if content.is_empty() {
        return Ok(HashMap::new());
    }

    Ok(serde_json::from_str(&content)?)
}

fn write_state(state: &HashMap<String, Value>) -> Result<()> {
    let state_file = get_state_file()?;

    let file = File::create(&state_file)?;
    file.lock_exclusive()?;

    let mut writer = &file;
    writer.write_all(serde_json::to_string_pretty(state)?.as_bytes())?;

    file.unlock()?;
    Ok(())
}

fn set_state(key: &str, value: &str, json: bool) -> Result<()> {
    let mut state = read_state()?;

    // Try to parse value as JSON, otherwise store as string
    let parsed_value: Value = serde_json::from_str(value)
        .unwrap_or_else(|_| Value::String(value.to_string()));

    state.insert(key.to_string(), parsed_value.clone());
    write_state(&state)?;

    if json {
        println!(r#"{{"key": "{}", "value": {}}}"#, key, serde_json::to_string(&parsed_value)?);
    } else {
        println!("{} Set '{}' = {}", "✓".green(), key.cyan(), value);
    }

    Ok(())
}

fn get_state(key: &str, json: bool) -> Result<()> {
    let state = read_state()?;

    match state.get(key) {
        Some(value) => {
            if json {
                println!("{}", serde_json::to_string_pretty(value)?);
            } else {
                println!("{}", serde_json::to_string_pretty(value)?);
            }
        }
        None => {
            if json {
                println!("null");
            } else {
                println!("{} Key '{}' not found", "✗".red(), key);
            }
        }
    }

    Ok(())
}

fn list_state(json: bool) -> Result<()> {
    let state = read_state()?;

    if json {
        println!("{}", serde_json::to_string_pretty(&state)?);
    } else {
        if state.is_empty() {
            println!("No state keys set.");
            return Ok(());
        }

        println!("{}", "Shared State:".cyan().bold());
        for (key, value) in &state {
            let value_str = match value {
                Value::String(s) => s.clone(),
                _ => serde_json::to_string(value)?,
            };
            // Truncate long values
            let display_value = if value_str.len() > 50 {
                format!("{}...", &value_str[..47])
            } else {
                value_str
            };
            println!("  {} = {}", key.bold(), display_value.dimmed());
        }
    }

    Ok(())
}

fn delete_state(key: &str, json: bool) -> Result<()> {
    let mut state = read_state()?;

    if state.remove(key).is_some() {
        write_state(&state)?;
        if json {
            println!(r#"{{"deleted": true, "key": "{}"}}"#, key);
        } else {
            println!("{} Deleted '{}'", "✓".green(), key.cyan());
        }
    } else {
        if json {
            println!(r#"{{"deleted": false, "key": "{}", "error": "not found"}}"#, key);
        } else {
            println!("{} Key '{}' not found", "✗".red(), key);
        }
    }

    Ok(())
}
