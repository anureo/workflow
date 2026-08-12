# 2. 方案：修复依赖倒置 + 统一 Service 层

## 2.1 根因分析

```
当前依赖方向（倒置）:
  loom-workflow ──> loom-workflow-service ──> loom-workflow-core / loom-workflow-runtime / loom-workflow-storage / loom-workflow-planner
                        ↑
                        └── 这些模块本应在底层：
                            query.rs      (只依赖 loom-workflow-core + chrono)
                            params.rs     (只依赖 serde_json + json_to_lua)
                            phases.rs     (只依赖 loom-workflow-core + loom-workflow-planner)
                            json_to_lua.rs (只依赖 serde_json)
                            run.rs        (依赖 loom-workflow-core + loom-workflow-runtime + loom-workflow-storage + loom-workflow-planner)
```

`loom-workflow` 的 `builder.rs` 调用 `loom_workflow_service::query::*` 和 `loom_workflow_service::run::*` 来执行引擎操作 — 这些函数本质上是引擎层的实现，却被放在了名为 "service" 的上层 crate 里。

## 2.2 修复方案：模块下沉

| 模块 | 当前位置 | 目标位置 | 依赖 | 难度 |
|------|---------|---------|------|------|
| `json_to_lua.rs` | `loom-workflow-service` | `loom-workflow-core` | 纯 `serde_json` | 简单 |
| `params.rs` | `loom-workflow-service` | `loom-workflow-core` | `serde_json` + `json_to_lua` | 简单 |
| `query.rs` | `loom-workflow-service` | `loom-workflow-core` | `loom-workflow-core` 类型 + `chrono` | 简单 |
| `phases.rs` | `loom-workflow-service` | `loom-workflow-core` | `loom-workflow-core` + `loom-workflow-planner` | 中等 |
| `run.rs` | `loom-workflow-service` | `loom-workflow`（合并） | `loom-workflow-runtime` + `loom-workflow-storage` + `loom-workflow-planner` | 中等 |

下沉后 `loom-workflow` 不再依赖 `loom-workflow-service`，依赖方向恢复正常：

```
修复后依赖方向:
  loom-workflow-service ──> loom-workflow ──> loom-workflow-core (含 query/params/phases/json_to_lua)
                │          ├──> loom-workflow-runtime
                │          ├──> loom-workflow-storage
                │          └──> loom-workflow-planner
                ├──> loom-workflow-core
                └──> rmcp (schemars re-export for Request types)

  loom-workflow-cli  ──> loom-workflow-service ──> loom-workflow
  loom-workflow-mcp  ──> loom-workflow-service ──> loom-workflow
  loom      ──> loom-workflow-service ──> loom-workflow
```

`loom-workflow-service` 现在可以正常依赖 `loom-workflow`，`WorkflowServiceImpl`（需要 `Loom Workflow`）可以归入 `loom-workflow-service`。`start_workflow` 返回的 `RunHandle`（`loom-workflow` 类型）也可以放进 trait。
