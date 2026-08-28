# AGENTS.md

Guidance for AI agents working on the Anureo Workflow codebase.

## Project Overview

Anureo Workflow is a Lua-based multi-agent orchestration runtime. Users define complex
multi-agent workflows as concise Lua scripts; the runtime handles scheduling,
concurrency, checkpointing, and progress tracking automatically.

Key capabilities:
- Sandboxed Lua VM (no `io`, `os`, `require`, or shell access)
- Checkpoint / resume for long-running workflows
- Backend-agnostic AI provider support (ACP, mock, custom)
- MCP server (stdio JSON-RPC) for integration with AI clients
- Daemon mode for persistent WebSocket-based execution

## Workspace Structure

| Crate | Description |
|-------|-------------|
| `anureo-workflow-core` | Core contracts — `AgentBackend` trait, event types, skill model, scheduling, journaling, state management. **Contracts are frozen; breaking changes require a major version bump.** |
| `anureo-workflow-runtime` | Lua orchestration VM with sandboxed script execution and SDK primitives (`agent`, `parallel`, `pipeline`, `converge`). |
| `anureo-workflow-storage` | SQLite-based persistence for runs, events, and checkpoints. |
| `anureo-workflow-adapters` | Backend adapters (ACP/agent-client-protocol, mock implementations). |
| `anureo-workflow-planner` | Natural-language to Lua workflow planner via LLM. |
| `anureo-workflow-skills` | Compiled-in workflow authoring skill for Anureo Workflow agents. |
| `anureo-workflow-service` | Unified API surface for CLI, MCP, and library consumers. |
| `anureo-workflow-mcp` | MCP server (stdio JSON-RPC) exposing workflow execution tools. |
| `anureo-workflow-daemon` | Background daemon with WebSocket server for persistent execution. |
| `anureo-workflow-cli` | The main `anureo-workflow` CLI binary. |
| `anureo-workflow` | Main library facade providing easy-to-use API. |

## Build & Development Commands

```bash
# Build (release)
cargo build --release

# Run all tests
cargo test --workspace

# Lint (CI gate — zero warnings allowed)
cargo clippy --workspace --all-targets -- -D warnings

# Format check
cargo fmt -- --check

# Run CLI directly (dev)
cargo run -p anureo-workflow-cli -- <command>
```

## Testing Conventions

- **Integration tests** live in `crates/<crate>/tests/*.rs`.
- **Unit tests** are inline `#[cfg(test)] mod tests` blocks.
- Test isolation: `tempfile` for filesystem, `serial_test` for sequential
  execution, `ANUREO_WORKFLOW_HOME=<tempdir>` for daemon PID-file isolation.
- `MockBackend` (in `anureo-workflow-core`, behind `testing` feature) provides
  deterministic, hermetic test environments.
- Use `ANUREO_WORKFLOW_MOCK_BEHAVIOR=hang|error` to force specific mock behaviors.

## Project Conventions

### Error Handling
- `thiserror` with `#[derive(Error)]` for typed library errors.
- `anyhow::Result` for application-level error propagation.

### Logging
- Structured logging via `tracing` + `tracing-subscriber` (env-filter).
- **Never use `eprintln!` or `println!` for diagnostics.**
- Default log file: `~/.anureo/logs/anureo-workflow.log` (overridable via CLI `--log-file`
  or config `[log].file`).
- Daemon background mode (non-`--foreground`) redirects stdout/stderr to
  `~/.anureo/logs/daemon.log`.
- Logging architecture and troubleshooting: [`docs/dev/logging-and-observability.md`](docs/dev/logging-and-observability.md).
- Keep these observability planes distinct:
  - `tracing`: program diagnostics, retry/error causes, lifecycle, and performance.
  - `AgentEvent`: structured workflow facts broadcast to CLI, MCP, WebSocket, and storage.
  - SQLite/checkpoint: persisted workflow state and final aggregates such as `total_tokens`.
  - ACP observability: `AcpRequest` and `AcpRaw` protocol data; raw ACP payloads are live-only by default.
- For token debugging, follow `PromptResponse.usage` → `AgentResult.tokens_used` →
  `AgentDone.tokens` → `checkpoints.total_tokens`; `UsageUpdate.used` is context-window
  usage and must not be treated as input/output token usage.

### Async Runtime
- Tokio with `full` features.
- Use `CancellationToken` for cooperative cancellation.
- Use `tokio::sync::broadcast` for event fan-out.

### Code Style
- Rust edition 2021, workspace version managed centrally.
- Zero clippy warnings required (`-D warnings`).
- Comments are for non-obvious logic only — do not add redundant comments.
- Prefer `is_some_and` over `map_or(false, ...)`.

### Sandbox Model
Lua workflow scripts are fully sandboxed — no file, network, or shell access.
All I/O flows through Rust host functions exposed to the VM.

### Feature Flags
- `testing` — exposes mock utilities for test consumers.
- `unstable_end_turn_token_usage` — ACP per-turn token usage tracking, enabled by default
  through `anureo-workflow-adapters`.

## CI

CI runs on Ubuntu, Windows, and macOS. All three platforms must pass:
format check, clippy (`-D warnings`), and full test suite. Release binaries
are built as artifacts.

## Environment Notes

- **Windows**: PowerShell only (`bash` unavailable). Use `;` instead of `&&`.
- LLM provider: OpenAI-compatible endpoint (configurable via `OPENAI_API_KEY`
  and `OPENAI_BASE_URL`).
- The daemon auto-detects available backends; when none are found it falls
  back to `mock`.
