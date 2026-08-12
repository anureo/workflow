# Using Loom Workflow as a Library

Add the `loom-workflow` crate and run an orchestration script directly from Rust, without going through the CLI.

```toml
loom-workflow = { path = "../loom-workflow", features = ["testing"] }
tokio = { version = "1", features = ["full"] }
```

```rust
use loom-workflow::core::mock_backend::{MockBackend, MockBehavior};
use loom-workflow::Loom Workflow;
use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let m = LoomWorkflow::builder()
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

`LoomWorkflow::builder()` takes an `AgentBackend` implementation (`MockBackend` above; swap in a real backend like `loom_workflow_adapters::AcpAdapter` for production use) and returns a `Loom Workflow` facade. `run_script` executes an inline Lua script synchronously to completion and returns a `RunOutcome` whose `result` is the JSON passed to `report(...)` in the script.

For fire-and-forget execution (start a script, poll or subscribe to progress separately), use `start_script`/`start_resume`, which return a `RunHandle` instead of blocking — see [`crates/loom-workflow/src/builder.rs`](../crates/loom-workflow/src/builder.rs).

## Related

- [`docs/design/library-split.md`](./design/library-split.md) — crate boundaries (`core`/`runtime`/`storage`/`planner`/`adapters`)
- [`docs/mcp-server.md`](./mcp-server.md) — driving Loom Workflow over MCP instead of embedding it as a library
