# Gibraltar-Code: Inter-Session Communication for Claude Code CLI

> Local-first CLI tool enabling Claude Code sessions to communicate, delegate tasks, and share state.

## Problem Statement

Human developers work with multiple Claude Code CLI sessions simultaneously:
- **Backend session** - Working on Rust/Python API
- **Frontend session** - Working on React/Vue UI
- **API/Tests session** - Integration testing

Currently, these sessions are isolated. There's no way for one Claude Code session to:
- Ask another session for information
- Request another session to fix something
- Share discoveries or state
- Coordinate on shared resources

**Gibraltar-Code solves this** by providing a CLI tool that any Claude Code session can use to communicate with other sessions.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     Human Developer                              │
│   ┌─────────────┐  ┌─────────────┐  ┌─────────────┐             │
│   │ Terminal 1  │  │ Terminal 2  │  │ Terminal 3  │             │
│   │ Backend     │  │ Frontend    │  │ API/Tests   │             │
│   │ Claude Code │  │ Claude Code │  │ Claude Code │             │
│   └──────┬──────┘  └──────┬──────┘  └──────┬──────┘             │
└──────────┼────────────────┼────────────────┼────────────────────┘
           │                │                │
           │ gibraltar-code CLI  │ gibraltar-code CLI  │ gibraltar-code CLI
           ▼                ▼                ▼
┌──────────────────────────────────────────────────────────────────┐
│                         Gibraltar-Code                                 │
│                                                                   │
│  • Session Registry - Track active sessions                      │
│  • Message Bus - Send/receive messages between sessions          │
│  • Task Delegation - Assign work to other sessions               │
│  • Shared State - Key-value store for coordination               │
│  • Locks/Barriers - Prevent conflicts on shared resources        │
│                                                                   │
│  Storage: .gibraltar-code/ (file-based, like DOMGuard)                │
└──────────────────────────────────────────────────────────────────┘
```

---

## Design Philosophy

Following DOMGuard's principles:
- **Local-first** - All data in local files, no server needed
- **CLI-based** - Simple shell commands any AI agent can use
- **File-based IPC** - JSON files for messages, signals for notifications
- **Zero dependencies** - Single Rust binary
- **Any LLM** - Works with Claude Code, Cursor, Windsurf, etc.

Following Gibraltar-Task's patterns:
- **Causality tracking** - Tasks have dependencies
- **Session handoff** - Structured context passing
- **Validation** - Check for orphan tasks/messages

---

## Command Reference

### Session Management

```bash
gibraltar-code init                              # Initialize in project
gibraltar-code session register --name "backend" # Register this terminal as a session
gibraltar-code session list                      # List all active sessions
gibraltar-code session ping <name>               # Check if session is alive
gibraltar-code status                            # Overall system status
```

### Messaging (Core Feature)

```bash
# Send message to another session
gibraltar-code send <session-name> "<message>"
gibraltar-code send backend "Please check the auth middleware"
gibraltar-code send frontend "API endpoint /users is ready to test"

# Receive messages
gibraltar-code receive                           # Get pending messages (non-blocking)
gibraltar-code receive --wait                    # Block until message arrives
gibraltar-code receive --wait --timeout 60       # Wait with timeout (seconds)

# Broadcast to all sessions
gibraltar-code broadcast "Deployment in 5 minutes"
```

### Task Delegation (Gibraltar-Task-inspired)

```bash
# Create task for another session
gibraltar-code task create "<title>" --assign <session> [--priority high|medium|low]
gibraltar-code task create "Fix CORS headers" --assign frontend --priority high

# View tasks
gibraltar-code task list                         # Tasks assigned to me
gibraltar-code task list --all                   # All tasks
gibraltar-code task show <task-id>               # Task details

# Update task status
gibraltar-code task start <task-id>              # Mark in-progress
gibraltar-code task done <task-id> --result "<what was done>"
gibraltar-code task block <task-id> --reason "<why blocked>"
```

### Ask Pattern (Request + Wait)

```bash
# Ask another session a question and wait for response
gibraltar-code ask <session> "<question>"
gibraltar-code ask backend "What format should the auth token be in?"
# This sends a message and waits for a reply
```

### Shared State

```bash
gibraltar-code state set "<key>" "<value>"       # Set shared variable
gibraltar-code state get "<key>"                 # Get value
gibraltar-code state list                        # List all keys
gibraltar-code state delete "<key>"              # Remove key
```

### Coordination

```bash
# Locks (for shared resources)
gibraltar-code lock acquire "<resource>"         # Get exclusive lock
gibraltar-code lock release "<resource>"         # Release lock
gibraltar-code lock status "<resource>"          # Check lock status

# Barriers (sync point)
gibraltar-code barrier wait "<name>" --count 3   # Wait for N sessions
```

### Output Formats

```bash
gibraltar-code --json <command>                  # JSON output for parsing
gibraltar-code receive --json                    # Messages as JSON array
```

---

## Storage Structure

```
.gibraltar-code/
├── config.toml                 # Project configuration
├── sessions/
│   ├── _registry.json          # All registered sessions
│   ├── backend.json            # Session metadata + heartbeat
│   └── frontend.json
├── messages/
│   ├── inbox-backend/          # Messages for backend session
│   │   ├── msg-001.json
│   │   └── msg-002.json
│   └── inbox-frontend/
├── tasks/
│   ├── task-001.json           # Task with status, assignee, result
│   └── task-002.json
├── state/
│   └── shared.json             # Key-value pairs
├── locks/
│   └── <resource>.lock         # Lock files (flock-based)
└── log/
    └── activity.jsonl          # Activity log
```

---

## Data Structures

### Session

```json
{
  "id": "backend",
  "name": "backend",
  "role": "Rust API development",
  "pid": 12345,
  "started_at": "2025-12-29T10:00:00Z",
  "last_heartbeat": "2025-12-29T10:05:00Z",
  "status": "active"
}
```

### Message

```json
{
  "id": "msg-001",
  "from": "backend",
  "to": "frontend",
  "content": "Please fix the CORS headers on /api/users",
  "timestamp": "2025-12-29T10:05:00Z",
  "read": false,
  "reply_to": null
}
```

### Task

```json
{
  "id": "task-001",
  "title": "Fix CORS headers",
  "description": "Browser console shows origin blocked",
  "from": "backend",
  "assigned_to": "frontend",
  "priority": "high",
  "status": "done",
  "created_at": "2025-12-29T10:00:00Z",
  "started_at": "2025-12-29T10:10:00Z",
  "completed_at": "2025-12-29T10:30:00Z",
  "result": "Fixed in commit fe8a321"
}
```

---

## Use Cases

### Use Case 1: Backend asks Frontend to fix something

**Backend session:**
```bash
$ gibraltar-code task create "CORS headers missing on /api/users" \
    --assign frontend --priority high
✓ Task task-007 created

# Later, check status
$ gibraltar-code task show task-007
Status: done
Result: Fixed in commit fe8a321
```

**Frontend session:**
```bash
$ gibraltar-code task list
task-007 | CORS headers missing... | from:backend | HIGH

$ gibraltar-code task start task-007
# ... fix the issue ...
$ gibraltar-code task done task-007 --result "Fixed in commit fe8a321"
```

### Use Case 2: Quick question between sessions

**API session:**
```bash
$ gibraltar-code ask backend "What's the auth token format?"
Waiting for response from 'backend'...
Response: "Bearer JWT, format: eyJhbG..."
```

**Backend session:**
```bash
$ gibraltar-code receive --wait
From: api
Question: What's the auth token format?

$ gibraltar-code send api "Bearer JWT, format: eyJhbG..."
```

### Use Case 3: Coordinate deployment

**Any session:**
```bash
$ gibraltar-code broadcast "Starting deployment, please commit your work"
$ gibraltar-code barrier wait "pre-deploy" --count 3
# Blocks until all 3 sessions reach this point
$ gibraltar-code broadcast "All clear, deploying now"
```

---

## Implementation Notes

### IPC Strategy (Hybrid)

1. **File-based** for persistence and state
   - JSON files in `.gibraltar-code/`
   - Works across restarts
   - Easy to debug (human-readable)

2. **Unix signals** for notifications
   - SIGUSR1 to wake waiting sessions
   - Sub-second latency
   - No polling needed

3. **flock** for locks
   - OS-level file locking
   - Automatic release on crash

### Rust Crates to Use

- `clap` - CLI argument parsing
- `serde` / `serde_json` - Serialization
- `chrono` - Timestamps
- `uuid` - Message/task IDs
- `nix` - Unix signals
- `notify` - File system watching (optional)
- `colored` - Terminal output

### Key Design Decisions

1. **No daemon process** - Each CLI invocation is stateless (like DOMGuard)
2. **Heartbeat via file mtime** - Sessions update their file periodically
3. **Stale session cleanup** - Sessions with old heartbeat marked inactive
4. **Message delivery** - Write to inbox directory, signal if process alive

---

## Configuration

```toml
# .gibraltar-code/config.toml

[session]
heartbeat_interval_ms = 5000    # How often to update heartbeat
stale_timeout_ms = 30000        # When to consider session dead

[messages]
max_inbox_size = 100            # Max messages before cleanup
retention_hours = 24            # How long to keep read messages

[tasks]
auto_archive_done = true        # Archive completed tasks

[notifications]
use_signals = true              # Use SIGUSR1 for instant notification
```

---

## Integration with Gibraltar Tools

### With DOMGuard (Browser Automation)

```bash
# Backend session asks browser session to verify UI
gibraltar-code send browser "Take screenshot of /users page"

# Browser session
gibraltar-code receive --wait
domguard interact screenshot --output /tmp/users.png
gibraltar-code send backend "Screenshot saved to /tmp/users.png"
```

### With Gibraltar-Task (Task Management)

```bash
# Gibraltar-Code tasks can reference Gibraltar-Task tasks
gibraltar-code task create "Implement backend-001" --assign backend
# Links to existing Gibraltar-Task task for context
```

---

## CLI Quick Reference (for AI Agents)

```bash
# SETUP
gibraltar-code init                              # First time setup
gibraltar-code session register --name "NAME"   # Register this session

# MESSAGING
gibraltar-code send SESSION "message"            # Send message
gibraltar-code receive                           # Check messages
gibraltar-code receive --wait                    # Wait for message
gibraltar-code broadcast "message"               # Send to all

# TASKS
gibraltar-code task create "title" --assign SESSION
gibraltar-code task list
gibraltar-code task done TASK_ID --result "what was done"

# STATE
gibraltar-code state set KEY VALUE
gibraltar-code state get KEY

# JSON OUTPUT
gibraltar-code --json receive                    # For parsing
```

---

## Success Metrics

- Claude Code sessions can communicate without human intervention
- Tasks can be delegated and tracked across sessions
- Shared state enables coordination
- Zero setup beyond `gibraltar-code init`
- Works offline, no network required

---

## Next Steps

1. Create Rust project structure
2. Implement session registry
3. Build message send/receive
4. Add task delegation
5. Create AGENTIC_AI_CODEGUARD_GUIDE.md
6. Test with multiple Claude Code sessions
7. Integration with DOMGuard

---

**Gibraltar-Code** - Let your Claude Code sessions talk to each other.
