# Using Anureo Workflow as a Library

Add the `anureo-workflow` crate and run an orchestration script directly from Rust, without going through the CLI.

```toml
anureo-workflow = { path = "../anureo-workflow", features = ["testing"] }
tokio = { version = "1", features = ["full"] }
```

```rust
use anureo_workflow::core::mock_backend::{MockBackend, MockBehavior};
use anureo_workflow::AnureoWorkflow;
use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let m = AnureoWorkflow::builder()
        .backend(MockBackend::new("mock", vec![MockBehavior::Success {
            output: serde_json::json!({"message": "hello"}),
            tokens: Default::default(),
            delay: Duration::ZERO,
        }]))
        .build()?;

    let outcome = m.run_script(r#"
        function main()
            local r = agent({ prompt = "say hello" })
            report({ output = r.output })
        end
    "#).await?;

    println!("{:#?}", outcome.result?);
    Ok(())
}
```

`AnureoWorkflow::builder()` takes an `AgentBackend` implementation (`MockBackend` above; swap in a real backend like `anureo_workflow_adapters::AcpAdapter` for production use) and returns a `Anureo Workflow` facade. `run_script` executes an inline Lua script synchronously to completion and returns a `RunOutcome` whose `result` is the JSON passed to `report(...)` in the script.

For fire-and-forget execution (start a script, poll or subscribe to progress separately), use `start_script`/`start_resume`, which return a `RunHandle` instead of blocking — see [`crates/anureo-workflow/src/builder.rs`](../crates/anureo-workflow/src/builder.rs).

## Related

- [`docs/design/library-split.md`](./design/library-split.md) — crate boundaries (`core`/`runtime`/`storage`/`planner`/`adapters`)
- [`docs/mcp-server.md`](./mcp-server.md) — driving Anureo Workflow over MCP instead of embedding it as a library
