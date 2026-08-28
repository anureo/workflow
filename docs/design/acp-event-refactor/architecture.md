# 目标架构

## 代码架构总览

```
            ┌──────────────────────────────────────────┐
            │ core/contract (event.rs, ids.rs)          │  ← 不改动
            │ AgentEvent · ProgressDelta · EventSender   │
            └───────────────────┬──────────────────────┘
        纯函数层 ┌──────────────┴──────────────┐ 副作用层
      ┌──────────┴────────────┐     ┌──────────┴───────────────┐
      │ session_state.rs      │     │ acp_adapter.rs            │
      │ SessionState (纯数据)  │◄────┤ SessionContext (Clone)     │
      │ SessionEffect         │     │ dispatch()                 │
      │ fold_update() (纯)    │     │ drive_connection()          │
      └───────────────────────┘     └──────────┬───────────────┘
        依赖 agent_client_protocol              │ EventSender (broadcast)
        不依赖 tokio/broadcast/lock             │
                                    ┌───────────┼───────────┐
                            ┌───────┴────┐ ┌────┴─────┐ ┌────┴────────┐
                            │ run.rs     │ │cli/run   │ │daemon        │
                            │journal sub │ │drain_evts│ │live sub→WS   │
                            └────────────┘ └──────────┘ └──────────────┘
```

| 文件 | 拥有 | 纯度 | 依赖 |
|------|------|------|------|
| `core/contract/event.rs` | `AgentEvent`、`ProgressDelta`、`EventSender`（不变） | — | serde、tokio |
| `adapters/session_state.rs` | `SessionState`、`SessionEffect`、`fold_update` | **纯** | agent_client_protocol schema（不碰 tokio） |
| `adapters/acp_adapter.rs` | `SessionContext`、`dispatch`、`drive_connection` | **副作用层** | session_state + EventSender + tokio |
| `anureo-workflow/run.rs` | journal forwarder（不变） | 消费侧 | `subscribe()`(broadcast) |
| `cli/.../run.rs` | renderer（不变） | 消费侧 | `subscribe()`(broadcast) |
| `daemon/run_session.rs` | WS 转发（不变） | 消费侧 | `subscribe()`(broadcast) |

**核心变化**：`update_mapper.rs` 消失，拆为 `session_state.rs`（纯领域）+ 内联 typed 提取。消费侧（run.rs / CLI / daemon）全部不变。

## 上下文与所有权

- **一次 ACP 会话对应一个 `SessionState`**，由 `SessionContext.acc` 持有，类型 `Arc<Mutex<SessionState>>`。三个消费者：`dispatch`（每次 update 写）、`record_prompt_result`（结束时写 token）、`collect_session_result`（`take_snapshot`）。
- **一次会话对应一个 `Arc<SessionContext>`**（Clone），不随 update 变化：

```rust
#[derive(Clone)]
struct SessionContext {
    run_id: RunId,
    agent_id: AgentId,
    acc: Arc<Mutex<SessionState>>,
    events: EventSender,             // 现有 broadcast，不变
    emit_raw: bool,
    submit_signal: Arc<Notify>,
    activity_tx: UnboundedSender<()>,
    // ... handshake 字段（见 session-context.md）
}
```

- **入口**：`on_receive_notification` → `ctx.dispatch(&n.update)`。

## 数据流

```
on_receive_notification(SessionNotification)
  └─ ctx.dispatch(&n.update)
       ├─ activity_tx.send(())                        // 重置 watchdog
       ├─ if emit_raw: events.send(AcpRaw { .. })     // 原样透传（不变）
       ├─ fold_update(&mut state, &update) → effects  // 纯累积 + typed
       └─ for effect in effects:
            Progress(delta)   → events.send(AgentProgress { delta })
            SchemaSubmitted   → submit_signal.notify_one()
```

## 分层职责

| 层 | 类型/函数 | 职责 | 副作用 |
|----|-----------|------|--------|
| 状态 | `SessionState` | 纯数据：agent_message/token_usage/schema_result | 否 |
| 纯函数 | `fold_update` | `(&mut state, &update) → Vec<SessionEffect>` | 否 |
| 解释器 | `dispatch` | raw 透传 + fold + effect → AgentEvent 映射 | 是（唯一） |

## 端到端调用链

```
agent_client_protocol
  │ SessionNotification 到达
  ▼
acp_adapter.rs · drive_connection
  │ move |n, _cx| { let ctx = ctx.clone(); async move { ctx.dispatch(&n.update); Ok(()) } }
  ▼
SessionContext::dispatch                                     [唯一副作用入口]
  ├─ activity_tx.send(())                    mpsc ─► idle_watchdog
  ├─ if emit_raw: events.send(AcpRaw { kind, raw })
  ├─ { let mut g = acc.lock(); fold_update(&mut g, &update) } → Vec<SessionEffect>
  └─ for effect in effects:
       ├─ SessionEffect::Progress(d) ─► events.send(AgentProgress { delta: d })
       └─ SessionEffect::SchemaSubmitted ─► submit_signal.notify_one()

EventSender (broadcast)
  │  send() ──► 所有订阅者
  ▼
┌──────────────────────────┬──────────────────────────┬────────────────────────┐
│ journal forwarder        │ CLI drain_events         │ daemon run_session.rs  │
│ run.rs                   │ cli run.rs               │ subscribe() → WS JSON  │
│ subscribe() → append     │ subscribe() → renderer   │ 全收转发 → web         │
│ 跳过 AcpRaw               │ 跳过 AcpRaw               │                        │
└──────────────────────────┴──────────────────────────┴────────────────────────┘
```
