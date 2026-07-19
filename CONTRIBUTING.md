# Contributing to Gibraltar-Code

Thank you for your interest in contributing to Gibraltar-Code! This document provides guidelines for contributions.

## Code of Conduct

Be respectful and constructive. We welcome contributions from everyone.

## Getting Started

### Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs))
- Git
- For Linux: `libdbus-1-dev pkg-config`
- For notifications testing: A desktop environment

### Development Setup

```bash
# Clone the repository
git clone https://github.com/Gibraltar-ai/Gibraltar-Code.git
cd Gibraltar-Code

# Build
cargo build

# Run tests
cargo test

# Run with debug output
RUST_LOG=debug cargo run -- --help
```

### Project Structure

```
Gibraltar-Code/
├── src/
│   ├── main.rs       # CLI entry point (clap)
│   ├── lib.rs        # Library exports
│   ├── session.rs    # Session management
│   ├── message.rs    # Inter-session messaging
│   ├── task.rs       # Task delegation
│   ├── state.rs      # Shared key-value store
│   ├── lock.rs       # Resource locks/barriers
│   ├── storage.rs    # File-based storage
│   ├── sync.rs       # Git-based sync (v2)
│   ├── license.rs    # Enterprise licensing (v2)
│   ├── enterprise.rs # Enterprise commands (v2)
│   ├── alerts.rs     # Desktop notifications (v2)
│   └── watcher.rs    # Background sync daemon (v2)
├── tests/            # Integration tests
├── scripts/          # Installation scripts
└── .github/workflows # CI/CD
```

## How to Contribute

### Reporting Bugs

1. Check existing issues first
2. Use the bug report template
3. Include:
   - OS and version
   - Gibraltar-Code version (`gibraltar-code --version`)
   - Steps to reproduce
   - Expected vs actual behavior
   - Error messages/logs

### Suggesting Features

1. Check existing issues/discussions
2. Describe the use case
3. Explain why existing features don't solve it
4. Propose a solution (optional)

### Pull Requests

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make changes
4. Run tests: `cargo test`
5. Run lints: `cargo clippy`
6. Format code: `cargo fmt`
7. Commit with clear message
8. Push and create PR

### Commit Messages

Follow conventional commits:

```
feat(session): add GitHub user identity
fix(sync): handle merge conflicts gracefully
docs: update installation guide
test: add enterprise license tests
refactor(storage): simplify file locking
```

Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `chore`

## Development Guidelines

### Code Style

- Follow Rust conventions (rustfmt)
- Use `clippy` for linting
- Document public APIs with rustdoc
- Keep functions focused and small
- Handle errors explicitly (no unwrap in library code)

### Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_session

# Run with output
cargo test -- --nocapture

# Run security tests
cargo test security
```

### Adding New Commands

1. Add to `Commands` enum in `main.rs`
2. Implement handler function
3. Add to match statement
4. Update help text
5. Add tests
6. Update documentation

### Adding Dependencies

- Justify new dependencies in PR
- Prefer crates with good maintenance history
- Check for security advisories: `cargo audit`

## Architecture Notes

### Design Principles

1. **Local-first**: All data in `.gibraltar-code/` directory
2. **CLI-based**: Shell commands any AI agent can use
3. **File-based IPC**: JSON files for state, flock for locks
4. **Zero runtime dependencies**: Single Rust binary

### Tiers

- **FREE**: Local-only (single machine, file-based IPC)
- **ENTERPRISE**: Distributed team sync via Git + API

### Storage Format

```
.gibraltar-code/
├── config.toml       # Configuration
├── sessions/         # Session metadata (JSON)
├── messages/         # Individual messages (JSON)
├── tasks/            # Task files (JSON)
├── state/            # Key-value store
├── locks/            # Active locks
└── .license          # Enterprise license (encrypted)
```

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Create PR with version bump
4. After merge, tag: `git tag v0.x.0`
5. Push tag: `git push origin v0.x.0`
6. GitHub Actions builds and releases

## Questions?

- Open an issue for bugs/features
- Discussions for general questions
- Check [CLAUDE.md](CLAUDE.md) for technical details

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
