# Gibraltar-Code Documentation

Welcome to Gibraltar-Code - inter-session communication for Claude Code CLI.

## What is Gibraltar-Code?

Gibraltar-Code enables Claude Code sessions to communicate with each other, delegate tasks, and share state. It's part of the Gibraltar "8th Layer" AI governance ecosystem.

## Key Features

- **Local IPC**: File-based inter-session communication on the same machine
- **Messaging**: Send and receive messages between sessions
- **Task Delegation**: Assign tasks with priorities and dependencies
- **Shared State**: Key-value store for coordination
- **Locks & Barriers**: Resource synchronization primitives
- **Enterprise Sync**: Git-based distributed team communication

## Quick Example

```bash
# Session A (Backend Developer)
gibraltar-code init
gibraltar-code session register --name backend
gibraltar-code send frontend "API ready for testing"
gibraltar-code task create "Integrate login form" --assign frontend

# Session B (Frontend Developer)
gibraltar-code session register --name frontend
gibraltar-code receive --wait
gibraltar-code task list --mine
gibraltar-code task done task-001 --result "Form integrated"
```

## Tiers

| Feature | FREE | ENTERPRISE |
|---------|------|------------|
| Same-machine IPC | ✅ | ✅ |
| Cross-machine sync | ❌ | ✅ |
| Desktop notifications | ❌ | ✅ |

## Getting Started

1. [Install Gibraltar-Code](getting-started/installation.md)
2. [Quick Start Guide](getting-started/quickstart.md)
3. [AI Agent Guide](ai-agents/guide.md)

## Related Projects

- [Gibraltar-Task](https://github.com/Gibraltar-ai/Gibraltar-Task) - Task management
- [DOMGuard](https://github.com/Gibraltar-ai/DOMGuard) - Browser automation
- [HalluciGuard](https://github.com/Gibraltar-ai/HalluciGuard) - AI verification
