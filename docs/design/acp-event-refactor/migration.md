# 迁移计划

## 文件改动清单

| 文件 | 改动 |
|------|------|
| `adapters/session_state.rs` | **新增**：`SessionState`（纯数据）+ `SessionEffect` + `fold_update`（typed 累积） |
| `adapters/update_mapper.rs` | **删除** |
| `adapters/acp_adapter.rs` | `SessionState`(adapter) 拆为 `SessionContext`（Clone）+ 独立 `activity_rx`；`handle_session_update` → `dispatch`；删除逐字段 clone 和 peek before/after |
| `adapters/result_collector.rs` | 适配 `take_snapshot` 签名 |
| `adapters/lib.rs` | `mod update_mapper` → `mod session_state` |

> **不改动**：`anureo-workflow-core`（`AgentEvent`/`ProgressDelta`/`EventSender`）、`anureo-workflow/run.rs`、`cli/.../run.rs`、`daemon/run_session.rs`、`anureo-workflow/builder.rs`。

## 迁移步骤

| 步骤 | 内容 | 影响 | 验证 |
|------|------|------|------|
| M1 | 新增 `session_state.rs`（`SessionState` + `SessionEffect` + `fold_update` typed）；单测断言 `(state, effects)` | 纯新增，不碰生产路径 | `cargo test -p anureo-workflow-adapters session_state` |
| M2 | `acp_adapter.rs`：`SessionContext` 拆分 + `dispatch`；`on_receive_notification` 改用 `ctx.dispatch` | 生产代码 | `cargo test -p anureo-workflow-adapters` |
| M3 | 删除 `update_mapper.rs`，清理 `#[allow(clippy::too_many_arguments)]` | 清理 | `cargo clippy --workspace --all-targets -- -D warnings` |
| M4 | `result_collector.rs` 适配 `take_snapshot` | 收尾 | `cargo test --workspace` |

M1 可独立合并。M2-M4 是切换期。

## 行为不变量

- 消息累积顺序不变（`agent_message.push_str` 顺序不变）。
- `schema_result` 最后写入者胜出（typed `raw_input.clone()`，与现状 `set_structured_output` 一致）。
- `submit_signal` 仅在 `None → Some` 时 notify 一次（`replace` 返回 `None`）。
- `emit_raw=false` 时绝不产生 `AcpRaw`。
- `AgentProgress(ProgressDelta)` 的 delta 类型/顺序与现状一致（CLI/journal/daemon 消费侧不变）。
- `subscribe()` 语义不变。
- `UsageUpdate` typed 提取 + 非 `UsageUpdate` 变体 JSON fallback，与现状 `extract_usage` 行为一致。

## 验证与测试

- `cargo test --workspace` 全量通过。
- `cargo clippy --workspace --all-targets -- -D warnings` 零警告。
- `cargo fmt -- --check` 通过。

| 测试 | 断言 |
|------|------|
| `fold_update` 各变体 | 直接断言 `(state, effects)`，无 channel |
| `SchemaSubmitted` 迁移 | 首次 `workflow_validate_schema` 产生 `SchemaSubmitted`；重复提交不产生第二次 |
| `take_snapshot` | 移动后 state 归零 |
| typed 字段提取 | `AgentMessageChunk` / `ToolCall` / `ToolCallUpdate` typed 字段正确 |

## 风险与回滚

| 风险 | 等级 | 缓解 |
|------|------|------|
| typed 字段访问在 ACP 版本升级时编译断裂 | 中 | 编译期发现优于运行时静默丢失；`Cargo.toml` 锁版本 |
| 非 `UsageUpdate` 内嵌 usage 丢失 | 低 | 遵循 ACP 标准；若确有 agent 违规可后续按变体 typed 补 |
| `ToolCallUpdate.fields` 访问方式需核实 | 低 | ACP schema macro 生成，M1 时验证 |

回滚：按 M1-M4 分步提交；任一阶段 `git revert` 即可。

## 开放问题

| # | 问题 | 结论 |
|---|------|------|
| 1 | `UsageUpdate` 是否需要产出 `ProgressDelta::Tokens` | **是**。CLI `phase_renderer.rs:522`、`event_log.rs:171`、`storage/writer.rs:502` 均依赖 `ProgressDelta::Tokens` 实时显示 token。`fold_update` 必须在 `UsageUpdate` 分支产出 `SessionEffect::Progress(Tokens)`。 |
| 2 | 跨变体 usage 提取是否保留 | **保留**。现状 `extract_usage`（`update_mapper.rs:257`）递归搜索任意变体的 `usage`/`token_usage` 对象，兼容把 usage 嵌在 `AgentMessageChunk`/`ToolCall` 里的非标准 agent。typed 方案在 `UsageUpdate` 分支用 typed 字段，在其他分支**保留 JSON 递归提取**作为 fallback。 |
| 3 | `ToolCallUpdate.path` typed vs `find_str` | **typed 优先**。现状 `find_str(&v, "path")`（`update_mapper.rs:147`）递归搜索 JSON 树任意层级的 `"path"` 字段，可能匹配到工具参数中非预期的 `path`。typed 方案 `u.fields.locations[0].path` 精确访问，行为更正确。 |
| 4 | `TokenUsage::from(&UsageUpdate)` 映射规则 | 需对齐 ACP schema 的 `used`/`size`/`cost` 字段语义；保留 snake_case/camelCase 兼容（`input_tokens`/`inputTokens`）。 |
