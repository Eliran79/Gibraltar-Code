//! Task delegation system for Gibraltar-Code

use anyhow::Result;
use chrono::{DateTime, Utc};
use clap::Subcommand;
use colored::*;
use serde::{Deserialize, Serialize};
use std::fs;

use crate::storage::{get_gibraltar_code_dir, get_current_session};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub from: String,
    pub assigned_to: String,
    pub priority: Priority,
    pub status: TaskStatus,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub result: Option<String>,
    pub gibraltar_task_ref: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Pending,
    #[serde(rename = "in_progress")]
    InProgress,
    Done,
    Blocked,
    Cancelled,
}

#[derive(Subcommand)]
pub enum TaskCommands {
    /// Create a new task
    Create {
        /// Task title
        title: String,
        /// Assign to session
        #[arg(long)]
        assign: String,
        /// Priority level
        #[arg(long, default_value = "medium")]
        priority: String,
        /// Task description
        #[arg(long)]
        description: Option<String>,
        /// Reference to Gibraltar-Task task
        #[arg(long)]
        gibraltar_task_ref: Option<String>,
    },
    /// List tasks
    List {
        /// Show all tasks, not just mine
        #[arg(long)]
        all: bool,
    },
    /// Show task details
    Show {
        /// Task ID
        task_id: String,
    },
    /// Start working on a task
    Start {
        /// Task ID
        task_id: String,
    },
    /// Mark task as done
    Done {
        /// Task ID
        task_id: String,
        /// Result description
        #[arg(long)]
        result: String,
    },
    /// Mark task as blocked
    Block {
        /// Task ID
        task_id: String,
        /// Reason for blocking
        #[arg(long)]
        reason: String,
    },
}

pub fn handle_command(cmd: TaskCommands, json: bool) -> Result<()> {
    match cmd {
        TaskCommands::Create { title, assign, priority, description, gibraltar_task_ref } => {
            create_task(&title, &assign, &priority, description, gibraltar_task_ref, json)
        }
        TaskCommands::List { all } => list_tasks(all, json),
        TaskCommands::Show { task_id } => show_task(&task_id, json),
        TaskCommands::Start { task_id } => start_task(&task_id, json),
        TaskCommands::Done { task_id, result } => complete_task(&task_id, &result, json),
        TaskCommands::Block { task_id, reason } => block_task(&task_id, &reason, json),
    }
}

fn create_task(
    title: &str,
    assign: &str,
    priority: &str,
    description: Option<String>,
    gibraltar_task_ref: Option<String>,
    json: bool
) -> Result<()> {
    let from = get_current_session()?;
    let base = get_gibraltar_code_dir()?;
    let tasks_dir = base.join("tasks");

    // Generate task ID
    let task_num = get_next_task_number(&tasks_dir)?;
    let task_id = format!("task-{:03}", task_num);

    let priority = match priority.to_lowercase().as_str() {
        "high" => Priority::High,
        "low" => Priority::Low,
        _ => Priority::Medium,
    };

    let task = Task {
        id: task_id.clone(),
        title: title.to_string(),
        description,
        from,
        assigned_to: assign.to_string(),
        priority,
        status: TaskStatus::Pending,
        created_at: Utc::now(),
        started_at: None,
        completed_at: None,
        result: None,
        gibraltar_task_ref,
    };

    fs::write(
        tasks_dir.join(format!("{}.json", task_id)),
        serde_json::to_string_pretty(&task)?
    )?;

    if json {
        println!("{}", serde_json::to_string_pretty(&task)?);
    } else {
        println!("{} Task {} created", "✓".green(), task_id.cyan());
    }

    Ok(())
}

fn list_tasks(all: bool, json: bool) -> Result<()> {
    let current_session = if all {
        None
    } else {
        Some(get_current_session()?)
    };

    let tasks = get_all_tasks()?;
    let filtered: Vec<_> = tasks.into_iter()
        .filter(|t| {
            current_session.as_ref()
                .map(|s| &t.assigned_to == s)
                .unwrap_or(true)
        })
        .filter(|t| t.status != TaskStatus::Done && t.status != TaskStatus::Cancelled)
        .collect();

    if json {
        println!("{}", serde_json::to_string_pretty(&filtered)?);
    } else {
        if filtered.is_empty() {
            println!("No open tasks.");
            return Ok(());
        }

        for task in &filtered {
            let priority_color = match task.priority {
                Priority::High => "HIGH".red(),
                Priority::Medium => "MED".yellow(),
                Priority::Low => "LOW".dimmed(),
            };
            let status_icon = match task.status {
                TaskStatus::Pending => "⭕",
                TaskStatus::InProgress => "🔄",
                TaskStatus::Blocked => "🚫",
                _ => "✓",
            };
            println!(
                "{} {} | {} | from:{} | {}",
                status_icon,
                task.id.cyan(),
                task.title,
                task.from.dimmed(),
                priority_color
            );
        }
    }

    Ok(())
}

fn show_task(task_id: &str, json: bool) -> Result<()> {
    let task = get_task(task_id)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&task)?);
    } else {
        println!("{}", "─".repeat(50).dimmed());
        println!("{}: {}", "Task".cyan(), task.id.bold());
        println!("{}: {}", "Title".cyan(), task.title);
        if let Some(ref desc) = task.description {
            println!("{}: {}", "Description".cyan(), desc);
        }
        println!("{}: {}", "From".cyan(), task.from);
        println!("{}: {}", "Assigned to".cyan(), task.assigned_to);
        println!("{}: {:?}", "Priority".cyan(), task.priority);
        println!("{}: {:?}", "Status".cyan(), task.status);
        println!("{}: {}", "Created".cyan(), task.created_at.format("%Y-%m-%d %H:%M:%S"));
        if let Some(started) = task.started_at {
            println!("{}: {}", "Started".cyan(), started.format("%Y-%m-%d %H:%M:%S"));
        }
        if let Some(completed) = task.completed_at {
            println!("{}: {}", "Completed".cyan(), completed.format("%Y-%m-%d %H:%M:%S"));
        }
        if let Some(ref result) = task.result {
            println!("{}: {}", "Result".cyan(), result);
        }
        if let Some(ref tg_ref) = task.gibraltar_task_ref {
            println!("{}: {}", "Gibraltar-Task Ref".cyan(), tg_ref);
        }
        println!("{}", "─".repeat(50).dimmed());
    }

    Ok(())
}

fn start_task(task_id: &str, json: bool) -> Result<()> {
    let mut task = get_task(task_id)?;

    if task.status != TaskStatus::Pending {
        anyhow::bail!("Task is not in pending status");
    }

    task.status = TaskStatus::InProgress;
    task.started_at = Some(Utc::now());

    save_task(&task)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&task)?);
    } else {
        println!("{} Task {} started", "✓".green(), task_id.cyan());
    }

    Ok(())
}

fn complete_task(task_id: &str, result: &str, json: bool) -> Result<()> {
    let mut task = get_task(task_id)?;

    task.status = TaskStatus::Done;
    task.completed_at = Some(Utc::now());
    task.result = Some(result.to_string());

    save_task(&task)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&task)?);
    } else {
        println!("{} Task {} completed", "✓".green(), task_id.cyan());
    }

    Ok(())
}

fn block_task(task_id: &str, reason: &str, json: bool) -> Result<()> {
    let mut task = get_task(task_id)?;

    task.status = TaskStatus::Blocked;
    task.result = Some(format!("BLOCKED: {}", reason));

    save_task(&task)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&task)?);
    } else {
        println!("{} Task {} blocked: {}", "⚠".yellow(), task_id.cyan(), reason);
    }

    Ok(())
}

fn get_all_tasks() -> Result<Vec<Task>> {
    let base = get_gibraltar_code_dir()?;
    let tasks_dir = base.join("tasks");

    let mut tasks = Vec::new();

    if !tasks_dir.exists() {
        return Ok(tasks);
    }

    for entry in fs::read_dir(&tasks_dir)? {
        let entry = entry?;
        if entry.path().extension().map(|e| e == "json").unwrap_or(false) {
            let content = fs::read_to_string(entry.path())?;
            if let Ok(task) = serde_json::from_str::<Task>(&content) {
                tasks.push(task);
            }
        }
    }

    tasks.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    Ok(tasks)
}

fn get_task(task_id: &str) -> Result<Task> {
    let base = get_gibraltar_code_dir()?;
    let task_file = base.join("tasks").join(format!("{}.json", task_id));

    if !task_file.exists() {
        anyhow::bail!("Task '{}' not found", task_id);
    }

    let content = fs::read_to_string(&task_file)?;
    Ok(serde_json::from_str(&content)?)
}

fn save_task(task: &Task) -> Result<()> {
    let base = get_gibraltar_code_dir()?;
    let task_file = base.join("tasks").join(format!("{}.json", task.id));
    fs::write(&task_file, serde_json::to_string_pretty(task)?)?;
    Ok(())
}

fn get_next_task_number(tasks_dir: &std::path::Path) -> Result<u32> {
    let mut max_num = 0;

    if tasks_dir.exists() {
        for entry in fs::read_dir(tasks_dir)? {
            let entry = entry?;
            if let Some(stem) = entry.path().file_stem() {
                if let Some(stem_str) = stem.to_str() {
                    if stem_str.starts_with("task-") {
                        if let Ok(num) = stem_str[5..].parse::<u32>() {
                            max_num = max_num.max(num);
                        }
                    }
                }
            }
        }
    }

    Ok(max_num + 1)
}
