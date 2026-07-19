# Changelog

All notable changes to Gibraltar-Code will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned
- REST API server for enterprise deployments
- WebSocket support for real-time updates
- Multi-tenant support
- OpenAPI/Swagger documentation

## [0.2.0] - 2025-12-30

### Added
- **Enterprise Tier**: Distributed team communication via Git sync
- **Git-based sync**: `gibraltar-code sync` for cross-machine communication
- **Background watcher**: `gibraltar-code sync --watch` for auto-sync daemon
- **Enterprise licensing**: 7-day free trial with hardware fingerprinting
- **Desktop notifications**: Alert on new tasks/messages (via notify-rust)
- **Session identity**: GitHub user + machine + role (not just PID)
- **CLI flag files**: `~/.claude/Gibraltar-Code_alerts.json` for external polling

### Changed
- Session format now includes `github_user`, `machine`, `last_sync` fields
- API keys include hardware fingerprint for security
- Version bumped to 0.2.0

### New Commands
- `gibraltar-code sync` - Git pull/push with notifications
- `gibraltar-code sync --check` - Check for updates only
- `gibraltar-code sync --watch` - Background auto-sync
- `gibraltar-code enterprise register` - Start 7-day trial
- `gibraltar-code enterprise status` - Show license status
- `gibraltar-code enterprise logout` - Remove license

## [0.1.0] - 2025-12-30

### Added
- **Core IPC**: Local inter-session communication
- **Session management**: Register, list, heartbeat
- **Messaging**: Send/receive between sessions
- **Task delegation**: Create, assign, complete tasks
- **Shared state**: Key-value store for coordination
- **Locks and barriers**: Resource synchronization
- **JSON output**: `--json` flag for machine parsing

### Commands
- `gibraltar-code init` - Initialize .gibraltar-code/ directory
- `gibraltar-code session register --name <name>` - Register session
- `gibraltar-code session list` - List active sessions
- `gibraltar-code send <target> <message>` - Send message
- `gibraltar-code receive [--wait]` - Receive messages
- `gibraltar-code task create` - Create task
- `gibraltar-code task list` - List tasks
- `gibraltar-code task done` - Complete task
- `gibraltar-code state set/get/delete` - Shared state
- `gibraltar-code lock acquire/release` - Locks
- `gibraltar-code barrier wait` - Barriers

### Technical
- Built with Rust for performance and safety
- File-based IPC using JSON
- flock-based locking for atomicity
- Cross-platform support (Linux, macOS, Windows)

[Unreleased]: https://github.com/Gibraltar-ai/Gibraltar-Code/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/Gibraltar-ai/Gibraltar-Code/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Gibraltar-ai/Gibraltar-Code/releases/tag/v0.1.0
