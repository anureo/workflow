# 现状与问题

## 当前调用链

```
SessionNotification
  └─ handle_session_update (acp_adapter.rs:611)
       ├─ activity_tx.send(())                                    // 活动信号
       ├─ kind = to_json(&n.update).get("sessionUpdate")          // 第 1 次序列化取 tag
       ├─ was_submitted = acc.structured_output_submitted()       // peek before
       ├─ update_mapper::handle_update(                           // 6 个位置参数
       │      &n.update, run_id, agent_id, acc, events, emit_raw)
       │    ├─ if emit_raw: kind = to_json(...).get(...)          // 第 2 次序列化
       │    ├─ match update { 各分支: acc.append_message + emit(...) }
       │    ├─ other => kind = to_json(...).get(...)              // 第 3 次序列化
       │    └─ extract_usage: acc.set_tokens + emit(Tokens)
       └─ if !was_submitted && acc.structured_output_submitted()  // peek after
              submit_signal.notify_one()
```

## 相关源码位置

| 符号 | 位置 |
|------|------|
| `Accumulator` 及方法 | `crates/anureo-workflow-adapters/src/update_mapper.rs:17-63` |
| `handle_update` | `crates/anureo-workflow-adapters/src/update_mapper.rs:70-189` |
| `emit` / `to_json` | `crates/anureo-workflow-adapters/src/update_mapper.rs:191-201` |
| `handle_session_update` | `crates/anureo-workflow-adapters/src/acp_adapter.rs:611-643` |
| 调用方 kind 提取 | `crates/anureo-workflow-adapters/src/acp_adapter.rs:622-629` |
| 迁移检测 peek | `crates/anureo-workflow-adapters/src/acp_adapter.rs:635-642` |
| `Accumulator` 字段声明 | `crates/anureo-workflow-adapters/src/acp_adapter.rs:99,322` |
| 最终快照消费 | `crates/anureo-workflow-adapters/src/acp_adapter.rs:1189` |
| prompt 结果写 token | `crates/anureo-workflow-adapters/src/acp_adapter.rs:1055-1083` |

## 问题清单

| # | 问题 | 证据 | 影响 |
|---|------|------|------|
| P1 | 副作用与纯投影耦合 | `update_mapper.rs:94-175` 每个 match 分支既改 accumulator 又 `emit` | 无法脱离 broadcast channel 单测 |
| P2 | `None → Some` 迁移检测跨层 | `acp_adapter.rs:635-642` peek before/after | 契约脆弱 |
| P3 | 判别字符串三次序列化 | `acp_adapter.rs:622-629`、`update_mapper.rs:80-84`、`update_mapper.rs:165-173` | 重复 CPU 开销 |
| P4 | 位置参数爆炸 | `handle_update` 6 参数、`handle_session_update` 7 参数 | 可读性差 |
| P5 | 每次 update 多次加锁 | `append_message`/`set_structured_output`/`set_tokens` 各自 `lock().unwrap()` | 锁竞争 |
| P6 | JSON 挖掘不必要的间接层 | `find_str`/`find_object`/`json_find_text` 绕过 typed ACP schema | 字段名靠猜、脆、无法编译期校验 |

## 目标

- `update_mapper.rs` → `session_state.rs`：`SessionState`（纯数据）+ `fold_update`（typed 累积，返回 `Vec<SessionEffect>`）。
- `fold_update` 直接访问 ACP typed 字段，消除 JSON 挖掘工具（`find_str`/`find_object`/`extract_usage`）。
- `acp_adapter.rs` 的 `SessionState` 拆为 `SessionContext`（Clone）+ 独立 `activity_rx`。
- `handle_session_update` → `SessionContext::dispatch`，消除位置参数和逐字段 clone。
- `dispatch` 把 `SessionEffect` 映射到现有 `AgentEvent`（`AgentProgress`/`AcpRaw` 不变）。

## 非目标

- 不改 `AgentEvent`、`ProgressDelta`、`EventSender`（broadcast）等 core 事件类型。
- 不引入 `EventBus` 双通道。
- 不改动 `anureo-workflow-core` crate（不加 ACP 依赖）。
- 不改 `SessionUpdate` 的字段提取语义（哪个变体捕获什么）。
