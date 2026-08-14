# SessionContext：dispatch + 连接层重构

## 解释器：`SessionContext::dispatch`

`dispatch` 是唯一副作用入口：raw 透传 → fold → effect 映射到现有 `AgentEvent`。

```rust
impl SessionContext {
    fn dispatch(&self, update: &SessionUpdate) {
        let _ = self.activity_tx.send(());

        // raw 透传（不变）
        if self.emit_raw {
            let raw = to_json(update);
            let kind = raw.get("sessionUpdate")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let _ = self.events.send(AgentEvent::AcpRaw {
                run_id: self.run_id,
                agent_id: self.agent_id,
                kind,
                raw,
            });
        }

        // 纯累积 + effect 产出
        let effects = {
            let mut guard = self.acc.lock().unwrap();
            session_state::fold_update(&mut guard, update)
        };

        // effect → AgentEvent 映射
        for effect in effects {
            match effect {
                SessionEffect::Progress(delta) => {
                    let _ = self.events.send(AgentEvent::AgentProgress {
                        run_id: self.run_id,
                        agent_id: self.agent_id,
                        delta,
                    });
                }
                SessionEffect::SchemaSubmitted => {
                    self.submit_signal.notify_one();
                }
            }
        }
    }
}
```

> **单锁**：`fold_update` 在锁作用域内完成，返回 effect 后释放锁，再执行 `events.send`——不持锁发事件。
>
> `submit_signal.notify_one()` 唤醒 `idle_watchdog` 从「等提交」模式（长超时）切到「等结束」模式（短超时）。迁移检测在 `fold_update` 内部通过 `replace` 返回值完成，不再跨层 peek。

## 连接层重构：`SessionState` 拆分 + `Arc<SessionContext>`

**现状问题**（`acp_adapter.rs:96-115,502-605`）：

`SessionState` 持有单消费者 `activity_rx` 与可共享字段混合，无法 `Clone`/`Arc` 化，`drive_connection` 逐字段 clone 进闭包。

**方案**：拆成共享上下文 + 独立接收端。

```rust
#[derive(Clone)]
struct SessionContext {
    acc: Arc<Mutex<SessionState>>,
    stop_holder: Arc<Mutex<Option<StopReasonKind>>>,
    events: EventSender,
    activity_tx: UnboundedSender<()>,
    submit_signal: Arc<Notify>,
    run_id: RunId,
    agent_id: AgentId,
    emit_raw: bool,
    policy: Option<ToolPolicy>,
    prompt: String,
    cwd: PathBuf,
    session_id: Arc<Mutex<Option<String>>>,
    resume_session_id: Option<String>,
    requested_session_id: Option<String>,
    connect_timeout: Duration,
    backend_id: &'static str,
}

// run_acp_session:
let (activity_tx, mut activity_rx) = unbounded_channel();
let ctx = Arc::new(SessionContext { activity_tx, .. });
// drive_connection(&ctx, ...)
// idle_watchdog(&mut activity_rx, ctx.submit_signal.clone())
```

`drive_connection` 从逐字段 clone 改为单次 `ctx.clone()`：

```rust
.on_receive_notification({
    let ctx = ctx.clone();
    move |n, _cx| {
        let ctx = ctx.clone();
        async move {
            ctx.dispatch(&n.update);
            Ok(())
        }
    }
}, ...)
```
