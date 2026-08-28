# SessionState：纯数据 + fold_update + SessionEffect

## 状态：纯数据 `SessionState`

```rust
// session_state.rs
use agent_client_protocol::schema::SessionUpdate;
use anureo_workflow_core::contract::event::ProgressDelta;
use anureo_workflow_core::contract::ids::TokenUsage;

#[derive(Default)]
pub struct SessionState {
    pub agent_message: String,
    pub token_usage: TokenUsage,        // Copy + Default
    pub schema_result: Option<serde_json::Value>,
}

impl SessionState {
    pub fn take_snapshot(&mut self) -> (String, TokenUsage, Option<serde_json::Value>) {
        (
            std::mem::take(&mut self.agent_message),
            self.token_usage,
            self.schema_result.take(),
        )
    }
}
```

## 副作用：`SessionEffect`

```rust
// session_state.rs
pub enum SessionEffect {
    Progress(ProgressDelta),
    SchemaSubmitted, // None → Some 迁移，由解释器 notify
}
```

## 纯累积：`fold_update`（typed 直接访问 + usage fallback）

```rust
// session_state.rs

/// 累积 session 状态并产出 effect。typed 字段访问为主，JSON 递归提取为 fallback。
pub fn fold_update(state: &mut SessionState, update: &SessionUpdate) -> Vec<SessionEffect> {
    use agent_client_protocol::schema::SessionUpdate as U;
    let mut fx = vec![];

    match update {
        U::AgentMessageChunk(c) => {
            if let Some(text) = extract_chunk_text(c) {
                state.agent_message.push_str(&text);
                fx.push(SessionEffect::Progress(ProgressDelta::Message { text }));
            }
        }
        U::AgentThoughtChunk(c) => {
            if let Some(text) = extract_chunk_text(c) {
                fx.push(SessionEffect::Progress(ProgressDelta::Message {
                    text: format!("[reasoning] {text}"),
                }));
            }
        }
        U::ToolCall(tc) => {
            let title = tc.title.clone();
            let kind = tc.kind.clone().unwrap_or_default();

            if title.contains(WORKFLOW_VALIDATE_SCHEMA_TOOL) {
                if let Some(raw) = &tc.raw_input {
                    if !raw.is_null() && !raw.as_object().is_some_and(|o| o.is_empty()) {
                        let prev = state.schema_result.replace(raw.clone());
                        if prev.is_none() { fx.push(SessionEffect::SchemaSubmitted); }
                    }
                }
            }

            fx.push(SessionEffect::Progress(ProgressDelta::ToolCall {
                name: title,
                summary: kind,
            }));
        }
        U::ToolCallUpdate(u) => {
            let title = u.fields.title.as_deref().unwrap_or_default().to_string();

            if title.contains(WORKFLOW_VALIDATE_SCHEMA_TOOL) {
                if let Some(raw) = &u.fields.raw_input {
                    if !raw.is_null() && !raw.as_object().is_some_and(|o| o.is_empty()) {
                        let prev = state.schema_result.replace(raw.clone());
                        if prev.is_none() { fx.push(SessionEffect::SchemaSubmitted); }
                    }
                }
            }

            if let Some(path) = u.fields.locations.first().map(|l| l.path.clone()) {
                fx.push(SessionEffect::Progress(ProgressDelta::FileEdit { path: path.into() }));
            }
        }
        U::UsageUpdate(u) => {
            // typed 转换 + 立即产出 Tokens delta
            let usage = TokenUsage::from(u);
            state.token_usage = usage;
            fx.push(SessionEffect::Progress(ProgressDelta::Tokens { usage }));
        }
        _ => {}
    }

    // 跨变体 usage fallback：非 UsageUpdate 变体也可能内嵌 usage 对象
    //（兼容非标准 agent），保留 JSON 递归提取。
    if !matches!(update, U::UsageUpdate(_)) {
        if let Some(usage) = extract_usage_from_json(update) {
            state.token_usage = usage;
            fx.push(SessionEffect::Progress(ProgressDelta::Tokens { usage }));
        }
    }

    fx
}

/// 从 ContentChunk 提取文本（typed，不递归 JSON 搜索）。
fn extract_chunk_text(c: &ContentChunk) -> Option<String> {
    use agent_client_protocol::schema::{ContentBlock, TextContent};
    match &c.content {
        ContentBlock::Text(TextContent { text }) => Some(text.clone()),
        _ => None,
    }
}
```

## 设计决策

**Tokens delta**：`UsageUpdate` 分支同时更新 `state.token_usage` 并产出 `ProgressDelta::Tokens`。CLI `phase_renderer.rs:522`、`event_log.rs:171`、`storage/writer.rs:502` 均依赖此 delta 实时显示 token，不能省略。

**跨变体 usage fallback**：现状 `extract_usage`（`update_mapper.rs:257`）对**任意 update 变体**递归搜索 `usage`/`token_usage` 对象，兼容把 usage 嵌在 `AgentMessageChunk`/`ToolCall` 里的非标准 agent。typed 方案中 `UsageUpdate` 用 typed 字段（`TokenUsage::from(u)`），其他变体通过 `extract_usage_from_json(update)` 保留 JSON 递归提取。

> `extract_usage_from_json` 是现有 `extract_usage` 的重命名——逻辑不变（序列化 update → 递归搜索 `usage`/`token_usage` 对象 → 兼容 snake_case/camelCase），只是从「无条件对所有变体执行」改为「仅对非 `UsageUpdate` 变体执行」。

**path 提取**：`ToolCallUpdate` 的 `path` 用 typed `u.fields.locations[0].path`（精确访问），替代现状 `find_str(&v, "path")` 的递归搜索（可能匹配到工具参数中非预期的 `path` 字段）。

**schema_result**：`ToolCall`/`ToolCallUpdate` 用 typed `tc.raw_input` / `u.fields.raw_input`，替代现状 `capture_structured_output` 的 JSON `get("rawInput").or(get("raw_input"))` 挖掘。`TokenUsage::from(&UsageUpdate)` 是新增的 typed 转换，需对齐 ACP schema 的 `used`/`size`/`cost` 字段语义并保留 snake_case/camelCase 兼容。
