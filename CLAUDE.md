# CLAUDE.md

This file provides guidance to Claude Code when working with this repository.

## Project Overview

**Gibraltar-Code** is a local-first CLI tool enabling Claude Code sessions to communicate, delegate tasks, and share state. Part of the Gibraltar "8th Layer" AI governance ecosystem.

## Quick Reference

```bash
# Initialize in project
gibraltar-code init

# Register this session
gibraltar-code session register --name "backend"

# Send message
gibraltar-code send frontend "API ready for testing"

# Receive messages
gibraltar-code receive --wait

# Task delegation
gibraltar-code task create "Fix bug" --assign frontend --priority high
gibraltar-code task list
gibraltar-code task done task-001 --result "Fixed in commit abc123"

# Shared state
gibraltar-code state set "api_version" "v2"
gibraltar-code state get "api_version"

# Locks
gibraltar-code lock acquire "database"
gibraltar-code lock release "database"
```

## Build Commands

```bash
cargo build           # Debug build
cargo build --release # Release build
cargo test            # Run tests
cargo run -- --help   # Show CLI help
```

## Project Structure

- `src/main.rs` - CLI entry point with clap
- `src/session.rs` - Session registration and heartbeat
- `src/message.rs` - Inter-session messaging
- `src/task.rs` - Task delegation (Gibraltar-Task-inspired)
- `src/state.rs` - Shared key-value store
- `src/lock.rs` - Resource locks and barriers
- `src/storage.rs` - File-based storage management

## Design Philosophy

- **Local-first**: All data in `.gibraltar-code/` directory
- **CLI-based**: Shell commands any AI agent can use
- **File-based IPC**: JSON files for state, flock for locks
- **Zero runtime dependencies**: Single Rust binary

## Related Tools

- **Gibraltar-Task** - Project task management with causality tracking
- **DOMGuard** - Browser automation for Claude Code
