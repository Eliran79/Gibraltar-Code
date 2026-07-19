use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::*;

mod session;
mod message;
mod task;
mod state;
mod lock;
mod storage;

use session::SessionCommands;
use message::MessageCommands;
use task::TaskCommands;
use state::StateCommands;
use lock::LockCommands;

/// Gibraltar-Code: Inter-session communication for Claude Code CLI
#[derive(Parser)]
#[command(name = "gibraltar-code")]
#[command(author = "Gibraltar")]
#[command(version = "0.1.0")]
#[command(about = "Let your Claude Code sessions talk to each other", long_about = None)]
struct Cli {
    /// Output in JSON format
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize Gibraltar-Code in current project
    Init,

    /// Overall system status
    Status,

    /// Session management
    #[command(subcommand)]
    Session(SessionCommands),

    /// Send a message to another session
    Send {
        /// Target session name
        session: String,
        /// Message content
        message: String,
    },

    /// Receive pending messages
    Receive {
        /// Wait for messages (blocking)
        #[arg(long)]
        wait: bool,
        /// Timeout in seconds (with --wait)
        #[arg(long)]
        timeout: Option<u64>,
    },

    /// Broadcast message to all sessions
    Broadcast {
        /// Message content
        message: String,
    },

    /// Ask a question and wait for response
    Ask {
        /// Target session name
        session: String,
        /// Question to ask
        question: String,
    },

    /// Task delegation
    #[command(subcommand)]
    Task(TaskCommands),

    /// Shared state management
    #[command(subcommand)]
    State(StateCommands),

    /// Resource locking
    #[command(subcommand)]
    Lock(LockCommands),

    /// Barrier synchronization
    Barrier {
        /// Wait at a named barrier
        #[command(subcommand)]
        action: BarrierAction,
    },
}

#[derive(Subcommand)]
enum BarrierAction {
    /// Wait for N sessions at barrier
    Wait {
        /// Barrier name
        name: String,
        /// Number of sessions to wait for
        #[arg(long)]
        count: usize,
        /// Timeout in seconds
        #[arg(long)]
        timeout: Option<u64>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            storage::init_gibraltar_code()?;
            if !cli.json {
                println!("{}", "✓ Gibraltar-Code initialized".green());
            }
        }
        Commands::Status => {
            let status = storage::get_status()?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&status)?);
            } else {
                println!("{}", "Gibraltar-Code Status".cyan().bold());
                println!("  Sessions: {}", status.session_count);
                println!("  Active: {}", status.active_count);
                println!("  Pending messages: {}", status.pending_messages);
                println!("  Open tasks: {}", status.open_tasks);
            }
        }
        Commands::Session(cmd) => session::handle_command(cmd, cli.json)?,
        Commands::Send { session, message } => {
            message::send_message(&session, &message, cli.json)?;
        }
        Commands::Receive { wait, timeout } => {
            message::receive_messages(wait, timeout, cli.json)?;
        }
        Commands::Broadcast { message } => {
            message::broadcast_message(&message, cli.json)?;
        }
        Commands::Ask { session, question } => {
            message::ask_question(&session, &question, cli.json)?;
        }
        Commands::Task(cmd) => task::handle_command(cmd, cli.json)?,
        Commands::State(cmd) => state::handle_command(cmd, cli.json)?,
        Commands::Lock(cmd) => lock::handle_command(cmd, cli.json)?,
        Commands::Barrier { action } => match action {
            BarrierAction::Wait { name, count, timeout } => {
                lock::barrier_wait(&name, count, timeout, cli.json)?;
            }
        },
    }

    Ok(())
}
