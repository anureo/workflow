# 4. 详细设计

## 4.1 Phase 1: 模块下沉到 `anureo-workflow-core`

将 4 个纯底层模块从 `anureo-workflow-service` 移到 `anureo-workflow-core`：

| 文件 | 从 | 到 | 说明 |
|------|----|----|------|
| `json_to_lua.rs` | `anureo-workflow-service/src/` | `anureo-workflow-core/src/json_to_lua.rs` | 纯 `serde_json` 工具函数 |
| `params.rs` | `anureo-workflow-service/src/` | `anureo-workflow-core/src/params.rs` | 解析 + 校验工具，依赖 `json_to_lua` |
| `query.rs` | `anureo-workflow-service/src/` | `anureo-workflow-core/src/query.rs` | 磁盘查询函数，依赖 `anureo-workflow-core` 类型 |
| `phases.rs` | `anureo-workflow-service/src/` | `anureo-workflow-core/src/phases.rs` | Phase 树构建，依赖 `anureo-workflow-core` + `anureo-workflow-planner` |

**受影响的导入路径更新**：

| 旧路径 | 新路径 |
|--------|--------|
| `anureo_workflow_service::query::StatusOutput` | `anureo_workflow_core::query::StatusOutput` |
| `anureo_workflow_service::query::ReportStatus` | `anureo_workflow_core::query::ReportStatus` |
| `anureo_workflow_service::query::get_status` | `anureo_workflow_core::query::get_status` |
| `anureo_workflow_service::params::inject_args_globals` | `anureo_workflow_core::params::inject_args_globals` |
| `anureo_workflow_service::params::EventsFilter` | `anureo_workflow_core::params::EventsFilter` |
| `anureo_workflow_service::phases::*` | `anureo_workflow_core::phases::*` |
| `anureo_workflow_service::json_to_lua::*` | `anureo_workflow_core::json_to_lua::*` |

`anureo-workflow-core/Cargo.toml` 新增依赖（如果没有的话）：

```toml
anureo-workflow-planner = { path = "../anureo-workflow-planner" }   # for phases.rs
chrono = "0.4"                                  # for query.rs / phases.rs
```

## 4.2 Phase 2: `run.rs` 合并到 `anureo-workflow`

`run.rs` 依赖 `anureo-workflow-runtime` + `anureo-workflow-storage` + `anureo-workflow-planner`，属于引擎编排逻辑。合并到 `anureo-workflow` crate：

| 文件 | 从 | 到 |
|------|----|----|
| `run.rs` | `anureo-workflow-service/src/run.rs` | `anureo-workflow/src/run.rs` |

**受影响的导入路径更新**：

| 旧路径 | 新路径 |
|--------|--------|
| `anureo_workflow_service::run::execute` | `anureo_workflow::run::execute` |
| `anureo_workflow_service::run::resolve_fresh` | `anureo_workflow::run::resolve_fresh` |
| `anureo_workflow_service::run::prepare` | `anureo_workflow::run::prepare` |

## 4.3 Phase 3: `anureo-workflow` 解除对 `anureo-workflow-service` 的依赖

Phase 1 + 2 完成后，`anureo-workflow` 不再引用任何 `anureo_workflow_service::*` 路径。

- `anureo-workflow/Cargo.toml` 移除 `anureo-workflow-service` 依赖
- `anureo-workflow/src/lib.rs` 移除 `pub use anureo_workflow_service as service;`

## 4.4 Phase 4: `WorkflowServiceImpl` 归入 `anureo-workflow-service`

依赖方向修复后，`anureo-workflow-service` 可以依赖 `anureo-workflow`。

`anureo-workflow-service/Cargo.toml` 新增：

```toml
anureo-workflow        = { path = "../anureo-workflow", version = "0.3.4" }
anureo-workflow-runtime = { path = "../anureo-workflow-runtime", version = "0.3.4" }   # validate_workflow (可能已有)
```

`anureo-workflow-service/src/service.rs` 从纯 trait 定义扩展为 trait + impl：

```rust
//! WorkflowService trait + WorkflowServiceImpl

use crate::error::ServiceError;
use crate::request::*;
use crate::response::*;
use anureo_workflow::AnureoWorkflow;
use anureo_workflow::run::*;          // 原 anureo-workflow-service::run，现在在 anureo-workflow
use anureo_workflow_core::params;     // 下沉后的 params
use anureo_workflow_core::query;      // 下沉后的 query
use anureo_workflow_core::query::StatusOutput;
use anureo_workflow_runtime::validate_workflow;
use anureo_workflow_core::contract::event::{AgentEvent, LogLevel};
use anureo_workflow_core::contract::ids::AgentId;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

// ── Trait ──

pub trait WorkflowService: Send + Sync {
    async fn start_workflow(
        &self,
        req: ExecuteWorkflowRequest,
    ) -> Result<(ExecuteWorkflowResponse, anureo_workflow::RunHandle), ServiceError>;

    fn list_files(&self) -> Result<Vec<WorkflowFile>, ServiceError>;
    fn list_runs(&self, req: ListRunsRequest) -> Result<ListRunsResponse, ServiceError>;
    fn get_run_status(&self, req: GetRunStatusRequest) -> Result<RunStatusResponse, ServiceError>;
    fn get_run_events(&self, req: GetRunEventsRequest) -> Result<RunEventsResponse, ServiceError>;
    fn cancel_run(&self, req: CancelRunRequest) -> Result<CancelRunResponse, ServiceError>;
}

// ── Implementation ──

pub struct WorkflowServiceImpl {
    anureo-workflow: Anureo Workflow,
    search_dirs: Vec<PathBuf>,
}

impl WorkflowServiceImpl {
    pub fn new(anureo-workflow: Anureo Workflow, search_dirs: Vec<PathBuf>) -> Self { ... }
    pub fn anureo-workflow(&self) -> &AnureoWorkflow { &self.anureo }
}

impl WorkflowService for WorkflowServiceImpl {
    // 全部业务逻辑从当前 anureo-workflow-mcp/src/server_rmcp.rs 原样搬入
    // ...
}

// 私有 helpers 一并搬入
```

`start_workflow` 在 trait 上（不再需要区分 trait / 非 trait），三个调用者统一通过 `Arc<dyn WorkflowService>` 调用。

## 4.5 Phase 5: `anureo-workflow-mcp` 瘦身

`server_rmcp.rs` 删除 `WorkflowServiceImpl` 及所有业务逻辑/helpers/tests，退化为纯 Facade：

```rust
#[derive(Clone)]
pub struct AnureoWorkflowMcpServer {
    service: Arc<dyn anureo_workflow_service::WorkflowService>,
    tool_router: ToolRouter<Self>,
    client_name: Arc<OnceLock<String>>,
}

#[tool_router]
impl AnureoWorkflowMcpServer {
    #[tool(description = "...")]
    async fn execute_workflow(&self, Parameters(req): Parameters<ExecuteWorkflowRequest>)
        -> Result<String, String>
    {
        let (resp, _handle) = self.service.start_workflow(req).await.map_err(|e| e.to_string())?;
        serde_json::to_string(&resp).map_err(|e| e.to_string())
    }
    // 其余 5 个 tool 同构
}
```

## 4.6 Phase 6: `anureo-workflow-cli` 改造（渐进式）

查询类 command（`status.rs` / `list.rs`）改为通过 `WorkflowService` 调用。

`run.rs` 改用 `start_workflow()` + 保留 Presentation 逻辑（交互确认、auto-fix retry、TUI 渲染、artifact 输出）。

## 4.7 Phase 7: Loom `tool-workflow` 改造

`service.rs` / `runtime.rs` 替换为 `Arc<dyn WorkflowService>` 薄包装。7 个 tool 委托 Service。

保留不变：`backend.rs`、`event_bridge.rs`、`lib.rs` 的 `register_workflow_tools()`。
