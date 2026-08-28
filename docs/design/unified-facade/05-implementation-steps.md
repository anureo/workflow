# 5. 实现步骤

| 步骤 | 内容 | 涉及项目 |
|------|------|---------|
| **Phase 1: 模块下沉** | | |
| 1 | `json_to_lua.rs` → `anureo-workflow-core`，更新导入 | anureo-workflow |
| 2 | `params.rs` → `anureo-workflow-core`，更新导入 | anureo-workflow |
| 3 | `query.rs` → `anureo-workflow-core`，更新导入 | anureo-workflow |
| 4 | `phases.rs` → `anureo-workflow-core`，更新导入 | anureo-workflow |
| 5 | `cargo nextest run -p anureo-workflow-core -p anureo-workflow-service` | anureo-workflow |
| **Phase 2: run.rs 合并** | | |
| 6 | `run.rs` → `anureo-workflow`，更新导入 | anureo-workflow |
| 7 | `cargo nextest run -p anureo-workflow` | anureo-workflow |
| **Phase 3: 解除依赖** | | |
| 8 | `anureo-workflow/Cargo.toml` 移除 `anureo-workflow-service` 依赖；`anureo-workflow/src/lib.rs` 移除 re-export | anureo-workflow |
| 9 | `cargo build --workspace` | anureo-workflow |
| **Phase 4: Service 归位** | | |
| 10 | `anureo-workflow-service/Cargo.toml` 新增 `anureo-workflow` 依赖；`service.rs` 扩展为 trait + impl + helpers；从 `anureo-workflow-mcp` 搬入业务逻辑 + 测试 | anureo-workflow |
| 11 | `cargo nextest run -p anureo-workflow-service` | anureo-workflow |
| **Phase 5: Presentation 瘦身** | | |
| 12 | `anureo-workflow-mcp/server_rmcp.rs` 改为纯 Facade；`anureo-workflow-cli` 的 `status.rs` / `list.rs` / `run.rs` 改用 Service | anureo-workflow |
| 13 | `cargo nextest run -p anureo-workflow-mcp -p anureo-workflow-cli` | anureo-workflow |
| **Phase 6: Loom 改造** | | |
| 14 | Loom `tool-workflow` 替换为 `WorkflowService` 薄包装 | loom |
