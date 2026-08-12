# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-07-10

### Added

- **Workspace renamed from `maestro` to `loom-workflow`** across all crates,
  configuration, and documentation. Repository URL and all internal
  path dependencies updated.
- **`loom-workflow-mcp` crate** — Model Context Protocol (MCP) server exposing
  Loom Workflow workflow authoring resources and execution tools to external AI
  clients.
- `loom-workflow-cli` crate with `loom-workflow` and `fake_acp` binaries and full
  subcommand surface (`artifact`, `backend`, `clear`, `list`, `logs`,
  `mock`, `phases`, `save`, `status`).
- Crate-level documentation for all 9 crates with quick-start examples,
  architecture diagrams, and API reference links.
- `AgentBackend` trait implementation guide with a complete code example.
- `LoomWorkflowBuilder` and `Loom Workflow` public API documentation with `# Errors`
  sections.
- `RunHandle` and `RunOutcome` documentation with `IntoFuture` usage
  example.
- `#[must_use]` attributes on all builder and constructor methods.
- `CONTRIBUTING.md` with development setup and PR checklist.
- `keywords` and `categories` metadata for all 9 crates, so they appear
  properly in crates.io search.

### Changed

- Crate path dependencies now carry both `path` and `version` fields
  for crates.io publishing (preparation for `cargo publish`).

## [0.2.0] - 2025-07-XX

### Added

- SQLite persistence layer (`loom-workflow-storage`) replacing JSONL event logs.
- NL → Lua planner (`loom-workflow-planner`) with retry and self-correction.
- `converge()` primitive for multi-round agent consensus.
- `pipeline()` primitive for non-barrier streaming stages.
- `phase_begin()` / `phase_end()` structural spans for observability.
- Run resume from checkpoint with `LoomWorkflow::start_resume()`.
- `RunHandle` implementing `IntoFuture` for ergonomic `.await`.
- Structured findings collection (`Finding`, `Severity`, `Location`).
- Token usage tracking (`TokenUsage`) with display helpers.
- `AgentStatus::as_str()` — canonical snake_case string mapping for
  checkpoint persistence (fixes silent `Debug` formatting drift).

### Changed

- **BREAKING**: `AgentBackend::run()` signature now takes `RunContext` (was
  bare `CancellationToken` + `EventSender`).
- **BREAKING**: `LoomWorkflowError` is now `#[non_exhaustive]`.
- **BREAKING**: `BackendError` is now `#[non_exhaustive]`.
- `LoomWorkflowBuilder` is now the sole constructor for `Loom Workflow` (direct
  `LoomWorkflow::new()` removed).
- Run directory layout standardized: `.loom/runs/<run-id>/`.

### Fixed

- `AgentStatus::TimedOut` persisted as `"timedout"` (missing underscore)
  instead of `"timed_out"` — checkpoint deserialization would silently
  mismatch the storage writer's canonical mapping.

## [0.1.0] - 2025-06-XX

### Added

- Initial release with `loom-workflow`, `loom-workflow-core`, `loom-workflow-runtime`,
  `loom-workflow-adapters`, and `loom-workflow-service` crates.
- `Loom Workflow` facade with `run_script()`, `run_workflow()`, `run_nl()`.
- Sandboxed mlua VM with `agent()`, `parallel()`, `report()`, `log()`.
- OpenCode ACP backend adapter.
- Scheduler with concurrency control and retry policy.
- Journal-based checkpoint store for run resume.
- CLI binary (`loom-workflow-cli`) with `run`, `list`, `status`, `resume` commands.