# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-07-10

### Added

- **Workspace renamed from `maestro` to `anureo-workflow`** across all crates,
  configuration, and documentation. Repository URL and all internal
  path dependencies updated.
- **`anureo-workflow-mcp` crate** — Model Context Protocol (MCP) server exposing
  Anureo Workflow workflow authoring resources and execution tools to external AI
  clients.
- `anureo-workflow-cli` crate with `anureo-workflow` and `fake_acp` binaries and full
  subcommand surface (`artifact`, `backend`, `clear`, `list`, `logs`,
  `mock`, `phases`, `save`, `status`).
- Crate-level documentation for all 9 crates with quick-start examples,
  architecture diagrams, and API reference links.
- `AgentBackend` trait implementation guide with a complete code example.
- `AnureoWorkflowBuilder` and `Anureo Workflow` public API documentation with `# Errors`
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

- SQLite persistence layer (`anureo-workflow-storage`) replacing JSONL event logs.
- NL → Lua planner (`anureo-workflow-planner`) with retry and self-correction.
- `converge()` primitive for multi-round agent consensus.
- `pipeline()` primitive for non-barrier streaming stages.
- `phase_begin()` / `phase_end()` structural spans for observability.
- Run resume from checkpoint with `AnureoWorkflow::start_resume()`.
- `RunHandle` implementing `IntoFuture` for ergonomic `.await`.
- Structured findings collection (`Finding`, `Severity`, `Location`).
- Token usage tracking (`TokenUsage`) with display helpers.
- `AgentStatus::as_str()` — canonical snake_case string mapping for
  checkpoint persistence (fixes silent `Debug` formatting drift).

### Changed

- **BREAKING**: `AgentBackend::run()` signature now takes `RunContext` (was
  bare `CancellationToken` + `EventSender`).
- **BREAKING**: `AnureoWorkflowError` is now `#[non_exhaustive]`.
- **BREAKING**: `BackendError` is now `#[non_exhaustive]`.
- `AnureoWorkflowBuilder` is now the sole constructor for `Anureo Workflow` (direct
  `AnureoWorkflow::new()` removed).
- Run directory layout standardized: `.anureo/runs/<run-id>/`.

### Fixed

- `AgentStatus::TimedOut` persisted as `"timedout"` (missing underscore)
  instead of `"timed_out"` — checkpoint deserialization would silently
  mismatch the storage writer's canonical mapping.

## [0.1.0] - 2025-06-XX

### Added

- Initial release with `anureo-workflow`, `anureo-workflow-core`, `anureo-workflow-runtime`,
  `anureo-workflow-adapters`, and `anureo-workflow-service` crates.
- `Anureo Workflow` facade with `run_script()`, `run_workflow()`, `run_nl()`.
- Sandboxed mlua VM with `agent()`, `parallel()`, `report()`, `log()`.
- OpenCode ACP backend adapter.
- Scheduler with concurrency control and retry policy.
- Journal-based checkpoint store for run resume.
- CLI binary (`anureo-workflow-cli`) with `run`, `list`, `status`, `resume` commands.