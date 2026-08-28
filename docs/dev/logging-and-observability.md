# Logging and Observability Architecture

> **Status**: Draft — architecture reference and troubleshooting guide
> **Related code**: `crates/anureo-workflow-cli/src/logging.rs`, `crates/anureo-workflow-adapters/src/acp_adapter.rs`, `crates/anureo-workflow-adapters/src/update_mapper.rs`, `crates/anureo-workflow-storage/src/writer.rs`
> **Cross references**: [program-logging.md](../design/program-logging.md), [daemon-architecture.md](../design/daemon-architecture.md), [backend-command.md](../design/backend-command.md), [architecture.md](../architecture.md)

---

## 1. Background and Problem

Anureo Workflow handles four different kinds of operational data: program diagnostics, workflow lifecycle events, persisted state, and raw ACP protocol messages. They may all be called “logs,” but they have different purposes and reliability boundaries.

Without this distinction, several misleading conclusions are easy to draw:

- A fact is missing from `tracing`, so the workflow event must not have happened.
- `workflow_events` does not return `AcpRaw`, so the ACP agent must not have sent the message.
- `UsageUpdate.used` is treated as input/output token usage.
- `AgentDone.tokens` is zero, but it is unclear whether the ACP backend omitted usage or an internal layer dropped it.

This document defines the responsibilities, data flow, persistence boundaries, and troubleshooting procedures for each channel.

## 2. Design Decisions

| Dimension | Decision | Rationale |
|------|------|------|
| Program diagnostics | Use `tracing` | Capture causality, errors, retries, connections, and performance |
| Workflow facts | Use `AgentEvent` | Provide structured data to CLI, MCP, Web, and storage consumers |
| State persistence | Use SQLite/checkpoints | Support queries, resume, and final aggregation |
| ACP observability | Use `AcpRequest` and `AcpRaw`; add `AcpResponse` later | Preserve protocol-boundary requests, notifications, and responses |
| Final token accounting | Persist at `AgentDone.tokens` | Prevent live events from being counted twice |
| Live token data | Expose as progress/UI data | Do not replace authoritative final usage |
| Sensitive data | Do not log full prompts, outputs, or credentials by default | Raw payloads require an explicit diagnostic path |

## 3. System Architecture

```text
                    CLI / MCP / WebSocket
                             │
                             ▼
┌────────────────────────────────────────────────────────┐
│                   Workflow Runtime                     │
│                                                        │
│  tracing ───────────────────────► program log file     │
│       │                                                │
│  AgentEvent broadcast bus                              │
│       ├────────────────────────► SQLite/checkpoint     │
│       ├────────────────────────► CLI renderer           │
│       ├────────────────────────► MCP workflow_events    │
│       └────────────────────────► WebSocket/dashboard    │
│                                                        │
│  ACP protocol adapter                                  │
│       ├─ request  ──────────────► AcpRequest            │
│       ├─ session/update ────────► AcpRaw                │
│       └─ prompt response ───────► AgentResult/AgentDone │
└────────────────────────────────────────────────────────┘
```

The four channels answer different questions:

```text
tracing       = Why did the program do this?
AgentEvent    = What happened in the workflow?
storage       = What happened previously, and what is the current state?
ACP observe   = What did the external agent send over the protocol?
```

## 4. Program Diagnostics: `tracing`

### 4.1 Purpose

`tracing` records program behavior and failure causes. It is not the sole source of truth for workflow results. Typical entries include:

- CLI/daemon startup and shutdown;
- run, phase, agent, and backend lifecycle milestones;
- ACP spawn, initialize, session creation, and prompting;
- timeout, cancellation, retry, and backend errors;
- journal, SQLite, and broadcast failures;
- whether token usage was present and how it was parsed.

### 4.2 Outputs and Levels

The CLI subscriber is implemented in `crates/anureo-workflow-cli/src/logging.rs`.

Default program log:

```text
~/.anureo/logs/anureo-workflow.log
```

Background daemon log:

```text
~/.anureo/logs/daemon.log
```

Log-level precedence:

```text
--log-level > RUST_LOG > subcommand default
```

| Level | Purpose | Example |
|------|------|------|
| `error` | The current execution unit failed or cannot continue | ACP spawn failure, exhausted retries, script failure |
| `warn` | Recoverable issue or degradation | Retry, connection close, event lag |
| `info` | Low-volume lifecycle milestone | Run/backend/agent completion |
| `debug` | Troubleshooting detail | ACP handshake, stop reason, usage parsing |
| `trace` | High-volume protocol observation | Every `session/update` type and payload |

### 4.3 Spans and Correlation Fields

Standard correlation fields are:

```text
run_id phase_id agent_id agent_seq backend model attempt status elapsed_ms error
```

The intended execution hierarchy is:

```text
run
 └─ phase
     └─ agent
         └─ backend
             ├─ initialize
             ├─ session/new or session/resume
             ├─ session/prompt
             └─ session/update × N
```

ACP sessions run on a separate blocking/current-thread runtime. Tracing span context does not automatically cross that thread boundary, so cross-thread paths must carry `run_id` and `agent_id` explicitly rather than relying only on span nesting.

## 5. Workflow Events: `AgentEvent`

Events are defined in `crates/anureo-workflow-core/src/contract/event.rs` and distributed through `tokio::sync::broadcast`.

| Category | Events | Purpose |
|------|------|------|
| Run | `RunStarted`, `RunDone` | Run lifecycle |
| Phase | `PhaseStarted`, `PhaseDone` | Phase progress |
| Agent | `AgentStarted`, `AgentProgress`, `AgentDone` | Agent lifecycle and result |
| Runtime | `Log`, `ReportEmitted` | Lua workflow output |
| ACP | `AcpRequest`, `AcpRaw` | Protocol observability |

`AgentEvent` is structured domain data and should not be treated as plain text logging.

For example:

```rust
AgentEvent::AgentProgress {
    run_id,
    agent_id,
    delta: ProgressDelta::Tokens { usage },
}
```

The same event can be consumed by CLI, WebSocket, and storage, with each consumer choosing its own rendering or persistence policy.

## 6. Storage and Persistence Boundaries

The storage writer projects events into SQLite:

```text
AgentStarted       → agents table
AgentProgress      → turns table
AgentDone          → agents table + checkpoints.total_tokens
Phase/Run events   → state and audit data
```

### 6.1 Token Accounting

```text
ACP PromptResponse.usage
        ↓
Accumulator
        ↓
AgentResult.tokens_used
        ↓
AgentDone.tokens
        ↓
checkpoints.total_tokens += tokens.total()
```

`AgentProgress::Tokens` represents a live or intermediate value. It must not be used as a second final accumulator. Final accounting is based on `AgentDone`.

### 6.2 Current ACP Raw-Event Boundary

`AcpRaw` is currently a live observability event:

- The ACP adapter emits it to the event bus by default.
- The storage writer does not persist the complete `AcpRaw` payload.
- Historical `workflow_events` queries normally cannot return the raw ACP payload.
- `tracing` records the update kind by default, not the complete JSON payload.

This is an intentional performance and sensitive-data boundary, but it means ACP issues must be investigated through a live subscription or a temporary trace configuration.

## 7. ACP Protocol Observability

### 7.1 Request Direction

`AcpRequest` represents requests sent from Anureo Workflow to the ACP backend:

```text
initialize
session/new
session/resume
session/set_config_option
session/prompt
```

Request parameters are serialized with `serde_json::to_value()` for protocol diagnostics.

### 7.2 Notification Direction

ACP `session/update` notifications enter `update_mapper::handle_update()`:

```text
SessionUpdate
    ├─ raw value        → AcpRaw (when emit_raw_events=true)
    └─ structured view  → AgentProgress
```

The current structured projections include:

```text
agent_message_chunk → ProgressDelta::Message
agent_thought_chunk → ProgressDelta::Message
tool_call            → ProgressDelta::ToolCall
tool_call_update     → ProgressDelta::ToolCall
file edit             → ProgressDelta::FileEdit
usage object          → ProgressDelta::Tokens
```

### 7.3 `UsageUpdate` Semantics

A typical ACP `UsageUpdate` is:

```json
{
  "sessionUpdate": "usage_update",
  "used": 53000,
  "size": 200000,
  "cost": {
    "amount": 0.045,
    "currency": "USD"
  }
}
```

| Field | Meaning |
|------|------|
| `used` | Tokens currently used in the context window |
| `size` | Total context-window capacity |
| `cost` | Cumulative session cost, optional |

`used` is neither the current turn's input tokens nor its output tokens. It must not be mapped directly to `TokenUsage.input` or `TokenUsage.output`.

### 7.4 Final `session/prompt` Response

The final prompt response may contain:

```json
{
  "sessionId": "sess_abc",
  "stopReason": "end_turn",
  "usage": {
    "inputTokens": 1200,
    "outputTokens": 350,
    "totalTokens": 1550,
    "cachedReadTokens": 0,
    "cachedWriteTokens": 0
  }
}
```

This is the authoritative source for per-turn input/output usage. If the backend omits `usage`, `AgentResult.tokens_used` remains zero. The next diagnostic step is to determine whether the backend omitted the field or an internal layer dropped it.

## 8. Token-Usage Troubleshooting

```text
1. Confirm that the daemon/CLI uses the new binary
        ↓
2. Enable debug logging
        ↓
3. Check the ACP handshake/backend
        ↓
4. Check that session/prompt completed
        ↓
5. Check whether PromptResponse.usage exists
        ↓
6. Check AgentResult.tokens_used
        ↓
7. Check AgentDone.tokens
        ↓
8. Check checkpoints.total_tokens
        ↓
9. Check workflow_status/dashboard output
```

Temporary PowerShell configuration:

```powershell
$env:RUST_LOG = "anureo_workflow_adapters=debug,anureo_workflow_core=debug,anureo_workflow_service=debug"
anureo-workflow mcp serve
```

To inspect every `session/update` type:

```powershell
$env:RUST_LOG = "anureo_workflow_adapters=trace"
```

The current trace output primarily records update kinds. To verify the complete `PromptResponse.usage`, add a structured `usage=?pr.usage` log or introduce an `AcpResponse` event.

## 9. CLI, MCP, Daemon, and Web Consumers

```text
CLI run
 ├─ tracing → program log
 ├─ AgentEvent → terminal renderer
 └─ optional event log / JSONL

MCP server
 ├─ tracing → daemon.log / program log
 ├─ AgentEvent → internal storage
 └─ workflow_status/events → MCP response

Daemon WebSocket
 ├─ tracing → daemon.log
 └─ AgentEvent → WebSocket event stream

Web dashboard
 └─ status/events API → run/phase/agent view
```

MCP and Web query structured state; they should not parse text logs. Text logs are for diagnostics.

## 10. Sensitive Data, Performance, and Security

- Do not log full prompts, full model output, auth tokens, or environment variables by default.
- A `trace`-level raw ACP payload may contain business data and must be treated accordingly.
- Serialize raw payloads only after checking `tracing::enabled!(Level::TRACE)` to avoid unnecessary work at lower levels.
- Do not persist every `AcpRaw` payload unconditionally; this can significantly increase SQLite and disk usage.
- Diagnostic export should support filtering by `run_id`, `agent_id`, and time range.
- Token counts, cost, and context capacity are different metrics; display final values separately from live snapshots.

## 11. Current Gaps and Follow-Up Work

| Gap | Current behavior | Recommendation |
|------|------|------|
| Raw `PromptResponse` | Not emitted as an event | Add `AcpResponse`; keep a field summary by default and the full payload at trace level |
| Complete ACP payload logging | Only the update kind is logged | Add controlled JSON payload logging at trace level |
| Live `UsageUpdate` display | `used/size/cost` is available but is not input/output usage | Add a separate `ContextUsage` event; do not reuse `TokenUsage` |
| Historical `AcpRaw` queries | Raw payloads are not persisted | Add optional diagnostic persistence or per-run export |
| Protocol correlation | Primarily uses `run_id`/`agent_id` | Add `session_id` and `direction` to all ACP request/response events |

## 12. Test Plan

| Test | Verification |
|------|------|
| Logging subscriber unit tests | `--log-level`, `RUST_LOG`, and default-level precedence |
| ACP raw-event unit tests | `emit_raw_events` switch and payload preservation |
| PromptResponse usage integration test | `usage` reaches `AgentResult.tokens_used` |
| AgentProgress token unit test | Live token values reach the service phase view |
| Storage writer unit test | `AgentDone` persists final usage without double-counting live events |
| Redaction tests | Default logs contain no credentials, full prompts, or full output |
| End-to-end observability test | Fields remain consistent from ACP response to dashboard/status |

## 13. Implementation Files

| File | Responsibility |
|------|------|
| `crates/anureo-workflow-cli/src/logging.rs` | Tracing subscriber and log files |
| `crates/anureo-workflow-cli/src/main.rs` | Log flags and initialization entry point |
| `crates/anureo-workflow-adapters/src/acp_adapter.rs` | ACP session lifecycle, requests, and final response |
| `crates/anureo-workflow-adapters/src/update_mapper.rs` | Projection from ACP `session/update` to structured events |
| `crates/anureo-workflow-core/src/contract/event.rs` | `AgentEvent` and `ProgressDelta` contracts |
| `crates/anureo-workflow-storage/src/writer.rs` | Event-to-SQLite persistence projection |
| `crates/anureo-workflow-service/src/service.rs` | Status/event queries and phase aggregation |
| `crates/anureo-workflow-daemon/src/autostart.rs` | Background daemon log redirection |
