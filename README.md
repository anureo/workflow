# Anureo Workflow

A Lua-based multi-agent orchestration runtime. Define complex multi-agent workflows as concise Lua scripts — the runtime handles scheduling, concurrency, checkpointing, and progress tracking automatically.

## Install

```bash
# Linux / macOS
curl -fsSL https://raw.githubusercontent.com/anureo/workflow/main/install.sh | sh

# Windows (PowerShell)
irm https://raw.githubusercontent.com/anureo/workflow/main/install.ps1 | iex

# Specific version
curl -fsSL https://raw.githubusercontent.com/anureo/workflow/main/install.sh | sh -s -- --version v0.4.2

# From source
cargo install anureo-workflow-cli
```

Verify:

```bash
anureo-workflow --version
```

## Quick Start

Run an example workflow with the mock backend (no LLM required):

```bash
anureo-workflow run --workflow examples/hello.lua --backend mock
```

Natural-language prompt — Anureo Workflow generates a workflow plan via LLM, then executes it:

```bash
anureo-workflow run "audit the codebase for security issues" -o report.md
```

Run a saved workflow with arguments:

```bash
anureo-workflow run --workflow workflows/review_code.lua --args '{"target":"src/"}' --max-concurrency 4
```

## How It Works

You write a **Lua orchestration script** that spawns AI subagents to do the real work (reading files, writing code, web search, etc.). The script itself runs in a sandbox with no filesystem or shell access — it only holds the control flow, branching, and intermediate results.

```
┌──────────────────────────────────────────┐
│           User (CLI / Library / MCP)        │
├──────────────────────────────────────────┤
│         Lua Orchestration Runtime           │
│   agent · parallel · pipeline · phase      │
├──────────────────────────────────────────┤
│            Service Layer                    │
│   scheduling · checkpointing · events       │
├──────────────────────────────────────────┤
│            Backend Adapters                 │
│   OpenCode · Claude · Codex · Custom        │
└──────────────────────────────────────────┘
```

**Key properties:**
- **Sandboxed scripts** — no `io`, `os`, `require`, or shell access from Lua
- **Checkpoint & resume** — every run can be resumed from its last checkpoint
- **Progress tracking** — phases, agent counts, token usage, elapsed time
- **Backend-agnostic** — switch between AI providers without changing workflows
- **MCP server** — control workflows programmatically via JSON-RPC

## Orchestration Primitives

| Primitive | Description |
|-----------|-------------|
| `agent(opts)` | Run a single subagent to completion — the fundamental work unit |
| `parallel(items, fn)` | Fan-out: run agents for all items, wait for every result |
| `pipeline{items=, stages=, max_inflight=}` | Streaming multi-stage processing with bounded concurrency |
| `phase(name)` | Declare a progress phase for CLI display |
| `log(msg)` | Emit a status line to CLI and event log |
| `budget(time_ms?, max_rounds?)` | Set resource-limit hints |
| `workflow(path, args?)` | Call another saved workflow as a sub-step |
| `report(value)` | **Required** — set the final output (call exactly once) |
| `json.encode(v)` / `json.decode(s)` | JSON helpers |

## Example: Parallel Code Review

```lua
--------------------------------------------
-- Goal:  Review source files in parallel
-- Arch:  files ==> parallel-review ==> report
-- Flow:  files[] -> results[] -> report
--------------------------------------------
meta = {
    reasoning = "Fan out file review across agents, collect findings",
    phases = {
        { label = "review", dynamic = true },
        { label = "report" },
    },
}

local FILES = { "src/main.rs", "src/lib.rs", "src/cli.rs" }

function main()
    phase("review", #FILES)

    local results = parallel(FILES, function(file)
        return agent({
            prompt = "Review " .. file .. " for security issues. "
                .. "Report any vulnerabilities found.",
        })
    end)

    phase("report")

    local findings = {}
    for i, r in ipairs(results) do
        if r.ok then
            table.insert(findings, { file = FILES[i], output = r.output })
        end
    end

    report({
        summary = "Reviewed " .. #FILES .. " files, "
            .. #findings .. " returned results",
        results = findings,
    })
end
```

More examples in [`examples/`](examples/):
- [`hello.lua`](examples/hello.lua) — simplest single-agent call
- [`parallel-demo.lua`](examples/parallel-demo.lua) — parallel fan-out
- [`pipeline-demo.lua`](examples/pipeline-demo.lua) — streaming pipeline
- [`schema-demo.lua`](examples/schema-demo.lua) — structured output with schemas

## CLI Reference

| Command | Description |
|---------|-------------|
| `anureo-workflow run --workflow <file>` | Execute a Lua workflow script |
| `anureo-workflow run "<prompt>"` | Generate a workflow from natural language, then execute |
| `anureo-workflow run --resume` | Resume from the last checkpoint |
| `anureo-workflow run -o <file>` | Write the final report to a file |
| `anureo-workflow run --args '<json>'` | Pass arguments to the workflow |
| `anureo-workflow run --max-concurrency N` | Max parallel agents (default: 1) |
| `anureo-workflow generate "<prompt>"` | Generate a workflow script without executing |
| `anureo-workflow list` | List past runs |
| `anureo-workflow status <run-dir>` | Show run status and results |
| `anureo-workflow logs <run-dir>` | View event log for a run |
| `anureo-workflow phases <run-dir>` | Show planned phases |
| `anureo-workflow backend list` | List available AI backends |
| `anureo-workflow skill-dump <dir>` | Dump the built-in workflow skill to a directory |
| `anureo-workflow install` | Install Anureo Workflow bridges for detected agents |

## Embed as a Library

```rust
use anureo_workflow::AnureoWorkflow;

#[tokio::main]
async fn main() -> Result<(), anureo_workflow::AnureoWorkflowError> {
    let anureo_workflow = AnureoWorkflow::builder()
        .backend(MyBackend::new())
        .build()?;

    let outcome = anureo_workflow.run_script(r#"
        function main()
            local result = agent({ prompt = "analyze code security" })
            report({ findings = result.output })
        end
    "#).await?;

    println!("{:?}", outcome.result);
    Ok(())
}
```

## MCP Integration

Anureo Workflow includes a built-in MCP (Model Context Protocol) server. Any MCP-compatible agent can submit workflows, poll status, and read results:

```bash
anureo-workflow mcp serve
```

Available MCP tools: `workflow_execute`, `workflow_status`, `workflow_events`, `workflow_cancel`, `workflow_list_files`, `workflow_list_runs`.

## Workspace Layout

| Crate | Role |
|-------|------|
| `anureo-workflow-core` | Core contracts: `AgentBackend` trait, event types, skill model |
| `anureo-workflow-runtime` | Lua sandbox, scheduling, pipeline, checkpoint engine |
| `anureo-workflow-storage` | SQLite-based persistence (runs, events, checkpoints) |
| `anureo-workflow-adapters` | Backend adapters (OpenCode, Claude, Codex, mock) |
| `anureo-workflow-planner` | NL-to-Lua planning via LLM |
| `anureo-workflow-skills` | Compiled-in workflow authoring skill |
| `anureo-workflow-service` | Unified API surface for CLI, MCP, and library consumers |
| `anureo-workflow-mcp` | MCP server (stdio JSON-RPC) |
| `anureo-workflow-daemon` | Background daemon for persistent workflow execution |
| `anureo-workflow-cli` | The `anureo-workflow` binary |

## Resources

- [Architecture overview](docs/architecture.md)
- [SDK reference](docs/sdk-reference.md)
- [Library guide](docs/library-guide.md)
- [Tool reference](docs/tool-reference.md)
- [Design documents](docs/design/)
- [Example workflows](examples/)

## License

MIT
