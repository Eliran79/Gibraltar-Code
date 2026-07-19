# Gibraltar-Code

> Inter-session communication for Claude Code CLI

Local-first CLI tool enabling Claude Code sessions to communicate, delegate tasks, and share state.

## Problem

Human developers work with multiple Claude Code CLI sessions simultaneously:
- **Backend session** - Working on Rust/Python API
- **Frontend session** - Working on React/Vue UI
- **API/Tests session** - Integration testing

These sessions are isolated. Gibraltar-Code solves this by providing a CLI tool for inter-session communication.

## Installation

```bash
cargo install --path .
```

## Quick Start

```bash
# Initialize in your project
gibraltar-code init

# Terminal 1: Register as backend session
gibraltar-code session register --name backend

# Terminal 2: Register as frontend session
gibraltar-code session register --name frontend

# Backend sends task to frontend
gibraltar-code task create "Fix CORS headers" --assign frontend --priority high

# Frontend sees and completes task
gibraltar-code task list
gibraltar-code task start task-001
gibraltar-code task done task-001 --result "Fixed in commit abc123"
```

## Features

- **Session Registry** - Track active Claude Code sessions
- **Messaging** - Send/receive messages between sessions
- **Task Delegation** - Assign and track work across sessions
- **Shared State** - Key-value store for coordination
- **Locks & Barriers** - Prevent conflicts on shared resources

## Commands

```bash
gibraltar-code init                              # Initialize in project
gibraltar-code session register --name NAME      # Register session
gibraltar-code session list                      # List sessions
gibraltar-code send SESSION "message"            # Send message
gibraltar-code receive --wait                    # Wait for messages
gibraltar-code task create "title" --assign WHO  # Create task
gibraltar-code task list                         # List my tasks
gibraltar-code state set KEY VALUE               # Set shared state
gibraltar-code lock acquire RESOURCE             # Get exclusive lock
```

## Part of Gibraltar

Gibraltar-Code is part of the Gibraltar "8th Layer" ecosystem for AI governance:
- **Gibraltar-Task** - Project task management
- **DOMGuard** - Browser automation
- **HalluciGuard** - Hallucination detection
- **Gibraltar-Context** - Context window management

## License

MIT
