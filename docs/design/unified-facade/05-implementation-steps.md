# 5. 实现步骤

| 步骤 | 内容 | 涉及项目 |
|------|------|---------|
| **Phase 1: 模块下沉** | | |
| 1 | `json_to_lua.rs` → `loom-workflow-core`，更新导入 | loom-workflow |
| 2 | `params.rs` → `loom-workflow-core`，更新导入 | loom-workflow |
| 3 | `query.rs` → `loom-workflow-core`，更新导入 | loom-workflow |
| 4 | `phases.rs` → `loom-workflow-core`，更新导入 | loom-workflow |
| 5 | `cargo nextest run -p loom-workflow-core -p loom-workflow-service` | loom-workflow |
| **Phase 2: run.rs 合并** | | |
| 6 | `run.rs` → `loom-workflow`，更新导入 | loom-workflow |
| 7 | `cargo nextest run -p loom-workflow` | loom-workflow |
| **Phase 3: 解除依赖** | | |
| 8 | `loom-workflow/Cargo.toml` 移除 `loom-workflow-service` 依赖；`loom-workflow/src/lib.rs` 移除 re-export | loom-workflow |
| 9 | `cargo build --workspace` | loom-workflow |
| **Phase 4: Service 归位** | | |
| 10 | `loom-workflow-service/Cargo.toml` 新增 `loom-workflow` 依赖；`service.rs` 扩展为 trait + impl + helpers；从 `loom-workflow-mcp` 搬入业务逻辑 + 测试 | loom-workflow |
| 11 | `cargo nextest run -p loom-workflow-service` | loom-workflow |
| **Phase 5: Presentation 瘦身** | | |
| 12 | `loom-workflow-mcp/server_rmcp.rs` 改为纯 Facade；`loom-workflow-cli` 的 `status.rs` / `list.rs` / `run.rs` 改用 Service | loom-workflow |
| 13 | `cargo nextest run -p loom-workflow-mcp -p loom-workflow-cli` | loom-workflow |
| **Phase 6: Loom 改造** | | |
| 14 | Loom `tool-workflow` 替换为 `WorkflowService` 薄包装 | loom |
