//! Gibraltar-Code: Inter-session communication for Claude Code CLI
//!
//! A local-first CLI tool enabling Claude Code sessions to communicate,
//! delegate tasks, and share state.

pub mod session;
pub mod message;
pub mod task;
pub mod state;
pub mod lock;
pub mod storage;

pub use session::Session;
pub use message::Message;
pub use task::Task;
