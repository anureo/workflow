# 2. 方案：修复依赖倒置 + 统一 Service 层

## 2.1 根因分析

```
当前依赖方向（倒置）:
  anureo-workflow ──> anureo-workflow-service ──> anureo-workflow-core / anureo-workflow-runtime / anureo-workflow-storage / anureo-workflow-planner
                        ↑
                        └── 这些模块本应在底层：
                            query.rs      (只依赖 anureo-workflow-core + chrono)
                            params.rs     (只依赖 serde_json + json_to_lua)
                            phases.rs     (只依赖 anureo-workflow-core + anureo-workflow-planner)
                            json_to_lua.rs (只依赖 serde_json)
                            run.rs        (依赖 anureo-workflow-core + anureo-workflow-runtime + anureo-workflow-storage + anureo-workflow-planner)
```

`anureo-workflow` 的 `builder.rs` 调用 `anureo_workflow_service::query::*` 和 `anureo_workflow_service::run::*` 来执行引擎操作 — 这些函数本质上是引擎层的实现，却被放在了名为 "service" 的上层 crate 里。

## 2.2 修复方案：模块下沉

| 模块 | 当前位置 | 目标位置 | 依赖 | 难度 |
|------|---------|---------|------|------|
| `json_to_lua.rs` | `anureo-workflow-service` | `anureo-workflow-core` | 纯 `serde_json` | 简单 |
| `params.rs` | `anureo-workflow-service` | `anureo-workflow-core` | `serde_json` + `json_to_lua` | 简单 |
| `query.rs` | `anureo-workflow-service` | `anureo-workflow-core` | `anureo-workflow-core` 类型 + `chrono` | 简单 |
| `phases.rs` | `anureo-workflow-service` | `anureo-workflow-core` | `anureo-workflow-core` + `anureo-workflow-planner` | 中等 |
| `run.rs` | `anureo-workflow-service` | `anureo-workflow`（合并） | `anureo-workflow-runtime` + `anureo-workflow-storage` + `anureo-workflow-planner` | 中等 |

下沉后 `anureo-workflow` 不再依赖 `anureo-workflow-service`，依赖方向恢复正常：

```
修复后依赖方向:
  anureo-workflow-service ──> anureo-workflow ──> anureo-workflow-core (含 query/params/phases/json_to_lua)
                │          ├──> anureo-workflow-runtime
                │          ├──> anureo-workflow-storage
                │          └──> anureo-workflow-planner
                ├──> anureo-workflow-core
                └──> rmcp (schemars re-export for Request types)

  anureo-workflow-cli  ──> anureo-workflow-service ──> anureo-workflow
  anureo-workflow-mcp  ──> anureo-workflow-service ──> anureo-workflow
  loom      ──> anureo-workflow-service ──> anureo-workflow
```

`anureo-workflow-service` 现在可以正常依赖 `anureo-workflow`，`WorkflowServiceImpl`（需要 `Anureo Workflow`）可以归入 `anureo-workflow-service`。`start_workflow` 返回的 `RunHandle`（`anureo-workflow` 类型）也可以放进 trait。
