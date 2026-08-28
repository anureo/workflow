# ACP adapter 事件链重构

> **状态**: 设计阶段
> **目标**: 把 `update_mapper.rs` 重构为 `session_state.rs`（纯数据 `SessionState` + typed `fold_update` + `SessionEffect`）；把 `acp_adapter.rs` 的 `SessionState` 拆为 `SessionContext`（Clone）+ 独立 `activity_rx`。消除 JSON 挖掘、位置参数爆炸、跨层迁移检测、逐字段 clone。
> **范围**: 仅 `anureo-workflow-adapters` crate。不改动 `AgentEvent`、`ProgressDelta`、`EventSender`（broadcast）等 core 事件类型。

## 文档索引

| 文档 | 内容 |
|------|------|
| [现状与问题](./current-state.md) | 当前调用链、源码位置、问题清单（P1-P6）、目标与非目标 |
| [目标架构](./architecture.md) | 代码架构总览、上下文与所有权、数据流、分层职责、端到端调用链 |
| [SessionState](./session-state.md) | 纯数据结构 + `fold_update` typed 累积 + `SessionEffect` |
| [SessionContext](./session-context.md) | `dispatch` 解释器 + 连接层重构（`SessionState` 拆分） |
| [迁移计划](./migration.md) | 文件改动清单、M1-M4 迁移步骤、行为不变量、验证、风险、开放问题 |
| [ProgressDelta 消费方](./progress-delta-consumers.md) | 各 delta 变体的消费方索引，`fold_update` 必须产出哪些 delta |
