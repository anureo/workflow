# ProgressDelta 消费方索引

> 本文档梳理 `ProgressDelta` 各变体的消费方，供 `fold_update` 设计参考——哪些 delta 必须产出、哪些消费方依赖它。

## `ProgressDelta::Message { text }`

正常消息和推理消息**共用同一变体**，靠 `[reasoning]` 前缀区分（`update_mapper.rs:107` 对 `AgentThoughtChunk` 追加前缀）。

| 消费方 | 位置 | 用途 |
|--------|------|------|
| CLI spinner | `phase_renderer.rs:528-533` | 按 `[reasoning]` 前缀分类累加 `reasoning_chars`/`assistant_chars`，用于 agent-done 行统计 |
| CLI 事件日志 | `event_log.rs:168` | 打印 `msg: {截断文本}` |
| CLI 产物统计 | `artifact_writer.rs:139` | 计数 `messages += 1` |
| journal 落库 | `storage/writer.rs:462` | 写入 SQLite `turns` 表（`kind='message'`，存 text） |
| journal 回放 | `storage/reader.rs:437` | 从 DB 读 `turns` 重建 delta |

## `ProgressDelta::Tokens { usage }`

中途 token 用量的流式推送。最终 token 结果在 `RunDone` 时由 `record_prompt_result` 从 `PromptResponse.Usage` 写入——此 delta 是运行途中的增量。

| 消费方 | 位置 | 用途 |
|--------|------|------|
| CLI spinner | `phase_renderer.rs:522-523` | 缓存到 `latest_tokens`，spinner 持续显示最新 token 总量（即使后续 delta 是 ToolCall 也不丢失） |
| CLI 事件日志 | `event_log.rs:171` | 打印 `tokens: in=…/out=…/cache_r=…/cache_w=…` |
| journal 落库 | `storage/writer.rs:502-508` | 写入 SQLite `turns` 表（`kind='tokens'`，存 input/output/cache_read/cache_write） |
| CLI 产物统计 | `artifact_writer.rs:146` | 忽略（`=> {}`） |

来源：`UsageUpdate` typed 提取 + 非 `UsageUpdate` 变体 JSON fallback（兼容非标准 agent 把 usage 嵌在 `AgentMessageChunk`/`ToolCall` 里）。

## `ProgressDelta::ToolCall { name, summary }`

| 消费方 | 位置 | 用途 |
|--------|------|------|
| CLI spinner | `phase_renderer.rs:525-526` | 计数 `tool_calls += 1` |
| CLI 事件日志 | `event_log.rs:169` | 打印 `tool: {name}` |
| CLI 产物统计 | `artifact_writer.rs:138` | 计数 `tool_calls += 1` |
| journal 落库 | `storage/writer.rs:487` | 写入 SQLite `turns` 表（`kind='tool_call'`，存 name/summary） |

## `ProgressDelta::FileEdit { path }`

| 消费方 | 位置 | 用途 |
|--------|------|------|
| CLI 事件日志 | `event_log.rs:170` | 打印 `edit: {path}` |
| CLI 产物统计 | `artifact_writer.rs:140` | 收集到 `files: HashSet` |
| journal 落库 | `storage/writer.rs:494` | 写入 SQLite `turns` 表（`kind='file_edit'`，存 path） |

## 消费方汇总

| 消费方 | 处理的 delta | 来源 |
|--------|-------------|------|
| `phase_renderer.rs` | Message / Tokens / ToolCall / FileEdit | `subscribe()` → `drain_events` |
| `event_log.rs` | Message / Tokens / ToolCall / FileEdit | 同上 |
| `artifact_writer.rs` | Message / Tokens / ToolCall / FileEdit | 同上 |
| `storage/writer.rs` | Message / Tokens / ToolCall / FileEdit | `subscribe()` → journal forwarder（`run.rs:428`） |
| `storage/reader.rs` | Message | DB 回放重建 |

## 与 fold_update 的关系

`fold_update` 必须产出以下 `SessionEffect`，否则消费方断裂：

| 变体 | 必须 | 理由 |
|------|------|------|
| `Message` | 是 | CLI 渲染 + journal 落库 + 回放 |
| `Tokens` | 是 | CLI spinner 实时显示 + journal 落库 |
| `ToolCall` | 是 | CLI 计数/渲染 + journal 落库 |
| `FileEdit` | 是 | CLI 产物收集 + journal 落库 |
| `SchemaSubmitted` | 是 | `submit_signal.notify_one()` 唤醒 watchdog |

四个 `ProgressDelta` 变体**全不能省略**——每个都有至少一个消费方在运行途中依赖它。
