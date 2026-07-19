# Gibraltar-Code for AI Agents

## Quick Reference

```bash
# Core commands - Local mode (FREE)
gibraltar-code init                                    # Initialize .gibraltar-code/
gibraltar-code session register --name backend         # Register session
gibraltar-code send frontend "API ready"               # Send message
gibraltar-code receive                                 # Check messages
gibraltar-code receive --wait                          # Block until message

# Task delegation
gibraltar-code task create "Fix bug" --assign frontend --priority high
gibraltar-code task list                               # List all tasks
gibraltar-code task done task-001 --result "Fixed"     # Complete task

# Shared state
gibraltar-code state set "api_version" "v2"           # Set key-value
gibraltar-code state get "api_version"                # Get value
gibraltar-code state delete "api_version"             # Delete key

# Resource locks
gibraltar-code lock acquire "database"                # Acquire lock
gibraltar-code lock release "database"                # Release lock
gibraltar-code barrier wait "deploy-ready" 3          # Wait for 3 sessions

# Enterprise commands (v2)
gibraltar-code sync                                   # Git pull/push
gibraltar-code sync --check                           # Check for updates only
gibraltar-code sync --watch                           # Background auto-sync
gibraltar-code enterprise register                    # Start 7-day trial
gibraltar-code enterprise status                      # License status
```

## Session Identity

**v1 (Local)**: PID-based sessions on same machine
**v2 (Enterprise)**: GitHub user + machine + role

```bash
# Register with role (recommended)
gibraltar-code session register --name backend

# Session uses GitHub identity automatically
# From: git config user.name or CODEGUARD_USER env var
# Format: <github_user>-<role> (e.g., "Eliran79-backend")
```

## Messaging

```bash
# Send to another session
gibraltar-code send frontend "API endpoint ready at /v1/users"

# Send with priority
gibraltar-code send frontend "URGENT: Server down!" --priority critical

# Check messages
gibraltar-code receive                    # Non-blocking
gibraltar-code receive --wait             # Block until message
gibraltar-code receive --wait --timeout 60  # Wait up to 60s
gibraltar-code receive --from backend     # Filter by sender

# JSON output (for parsing)
gibraltar-code --json receive
```

## Task Delegation

```bash
# Create task for another session
gibraltar-code task create "Implement login API" \
  --assign frontend \
  --priority high \
  --depends task-001

# List tasks
gibraltar-code task list                  # All tasks
gibraltar-code task list --status pending # Filter by status
gibraltar-code task list --mine           # Tasks assigned to me

# Update task
gibraltar-code task update task-002 --status in_progress
gibraltar-code task done task-002 --result "Implemented in auth.rs"

# View task details
gibraltar-code task show task-002
```

## Shared State

```bash
# Set shared values (visible to all sessions)
gibraltar-code state set "db_schema_version" "3"
gibraltar-code state set "feature_flags" '{"dark_mode": true}'

# Get values
gibraltar-code state get "db_schema_version"

# List all state
gibraltar-code state list

# Delete state
gibraltar-code state delete "db_schema_version"
```

## Locks and Barriers

```bash
# Acquire exclusive lock (blocks if already held)
gibraltar-code lock acquire "database_migration"
# ... do critical work ...
gibraltar-code lock release "database_migration"

# Try lock (non-blocking, returns immediately)
gibraltar-code lock try "resource" && echo "Got lock" || echo "Busy"

# Barrier: wait for N sessions to reach same point
gibraltar-code barrier wait "all-ready" 3  # Wait until 3 sessions call this
```

## Enterprise: Git Sync (v2)

```bash
# Manual sync
gibraltar-code sync                       # Pull, detect changes, push

# Check for updates only (no modification)
gibraltar-code sync --check

# Background auto-sync daemon
gibraltar-code sync --watch               # Default: 60s interval
gibraltar-code sync --watch --interval 30 # Custom interval (min 30s)

# Sync triggers desktop notifications for:
# - New tasks assigned to you
# - New messages for your session
# - Conflict detection
```

## Enterprise: Licensing (v2)

```bash
# Register for 7-day free trial
gibraltar-code enterprise register

# Check license status
gibraltar-code enterprise status
# Output: Tier: Trial, Expires: 2025-01-06, Features: sync, notifications

# Remove license
gibraltar-code enterprise logout
```

## Output Formats

```bash
# Human-readable (default)
gibraltar-code task list

# JSON (for parsing in scripts)
gibraltar-code --json task list
gibraltar-code --json receive

# Quiet mode (minimal output)
gibraltar-code sync --quiet
```

## Multi-Session Workflow

### Scenario: Backend + Frontend Coordination

**Session A (Backend)**:
```bash
gibraltar-code init
gibraltar-code session register --name backend

# Notify frontend when API is ready
gibraltar-code send frontend "User API ready at /v1/users"

# Create task for frontend
gibraltar-code task create "Integrate user list component" \
  --assign frontend --priority high
```

**Session B (Frontend)**:
```bash
gibraltar-code session register --name frontend

# Wait for backend message
gibraltar-code receive --wait --from backend

# Accept task
gibraltar-code task list --mine
gibraltar-code task update task-001 --status in_progress

# Complete task
gibraltar-code task done task-001 --result "Component ready"
```

### Scenario: Distributed Team (Enterprise)

**Machine A (Home)**:
```bash
gibraltar-code enterprise register  # 7-day trial
gibraltar-code session register --name backend

# Work and sync
gibraltar-code task create "Review PR #42" --assign DanDev-frontend
gibraltar-code sync  # Push to git
```

**Machine B (Office)**:
```bash
gibraltar-code enterprise register
gibraltar-code session register --name frontend

gibraltar-code sync  # Pull changes
# Desktop notification: "New task from Eliran79"
gibraltar-code task list --mine
```

## File Structure

```
.gibraltar-code/
├── config.toml              # Configuration
├── sessions/
│   ├── backend.json         # Session metadata
│   └── frontend.json
├── messages/
│   ├── msg-001.json         # Individual messages
│   └── msg-002.json
├── tasks/
│   └── task-001.json
├── state/
│   └── shared.json          # Key-value store
├── locks/
│   └── database.lock        # Active locks
└── .license                 # Enterprise license (encrypted)
```

## Common Mistakes

| Wrong | Right |
|-------|-------|
| No `gibraltar-code init` first | **Always run `gibraltar-code init` first** |
| Wrong session name in `send` | Check `gibraltar-code session list` |
| Polling without `--wait` | Use `gibraltar-code receive --wait` |
| Manual JSON editing | Use CLI commands |
| No sync after changes (Enterprise) | Run `gibraltar-code sync` |

## Troubleshooting

```bash
# Check session status
gibraltar-code session list

# Check if .gibraltar-code exists
ls -la .gibraltar-code/

# View raw message files
gibraltar-code --json receive

# Enterprise: check sync status
gibraltar-code sync --check

# Enterprise: verify license
gibraltar-code enterprise status

# Debug: verbose output
RUST_LOG=debug gibraltar-code receive
```

## Integration with Gibraltar-Task

Gibraltar-Code tasks are compatible with Gibraltar-Task format:

```bash
# Create task in Gibraltar-Code
gibraltar-code task create "Implement feature" --assign backend

# View in Gibraltar-Task (if installed)
gibraltar-task list
```

## Security Notes

- All data stored locally in `.gibraltar-code/`
- Enterprise license encrypted with AES-256-GCM
- API keys contain hardware fingerprint
- No data sent to cloud without Enterprise tier

---
**Version**: 0.2.0 | **Config**: `.gibraltar-code/config.toml` | **License**: FREE (local) / ENTERPRISE (sync)
