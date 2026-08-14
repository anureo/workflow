use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::auth;
use super::{ExtensionContext, ExtensionError, ExtensionHandler};

const DEFAULT_TIMEOUT_MS: u64 = 120_000;
const MIN_TIMEOUT_MS: u64 = 1_000;
const MAX_TIMEOUT_MS: u64 = 600_000;
const MAX_CHOICES: usize = 64;
const MAX_CHOICE_VALUE_LEN: usize = 256;
const MAX_CHOICE_LABEL_LEN: usize = 256;
const MAX_CHOICE_DESC_LEN: usize = 1024;
const MAX_PROMPT_LEN: usize = 4096;
const MAX_TITLE_LEN: usize = 256;
const MAX_FREE_TEXT_LEN: usize = 4096;
const MAX_QUESTION_ID_LEN: usize = 256;
const MAX_REASON_LEN: usize = 256;
const MAX_PLACEHOLDER_LEN: usize = 256;
const STATUS_PENDING: &str = "pending";

pub struct QuestionHandler {
    store: Arc<QuestionStore>,
}

impl QuestionHandler {
    pub fn new() -> Self {
        Self {
            store: Arc::new(QuestionStore::default()),
        }
    }

    pub fn with_store(store: Arc<QuestionStore>) -> Self {
        Self { store }
    }

    pub fn store(&self) -> &Arc<QuestionStore> {
        &self.store
    }
}

impl Default for QuestionHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Default)]
pub struct QuestionStore {
    pending: Mutex<HashMap<String, QuestionRecord>>,
}

impl QuestionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn count(&self) -> usize {
        self.pending
            .lock()
            .expect("question store mutex poisoned")
            .len()
    }

    pub fn get(&self, question_id: &str) -> Option<QuestionRecord> {
        self.pending
            .lock()
            .expect("question store mutex poisoned")
            .get(question_id)
            .cloned()
    }

    pub fn contains(&self, question_id: &str) -> bool {
        self.pending
            .lock()
            .expect("question store mutex poisoned")
            .contains_key(question_id)
    }

    pub fn insert(&self, record: QuestionRecord) -> Option<QuestionRecord> {
        self.pending
            .lock()
            .expect("question store mutex poisoned")
            .insert(record.question_id.clone(), record)
    }

    pub fn list_ids(&self) -> Vec<String> {
        self.pending
            .lock()
            .expect("question store mutex poisoned")
            .keys()
            .cloned()
            .collect()
    }

    pub fn remove(&self, question_id: &str) -> Option<QuestionRecord> {
        self.pending
            .lock()
            .expect("question store mutex poisoned")
            .remove(question_id)
    }

    pub fn cancel_all(&self) -> Vec<String> {
        let mut pending = self
            .pending
            .lock()
            .expect("question store mutex poisoned");
        let ids: Vec<String> = pending.keys().cloned().collect();
        pending.clear();
        ids
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionChoice {
    pub value: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub disabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionRequest {
    pub question_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<QuestionChoice>,
    #[serde(default)]
    pub allow_free_text: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_text_placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_choice: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionRecord {
    pub question_id: String,
    pub prompt: String,
    pub choices: Vec<QuestionChoice>,
    pub allow_free_text: bool,
    pub default_choice: Option<String>,
    pub timeout_ms: u64,
    pub session_id: Option<String>,
    pub title: Option<String>,
    pub free_text_placeholder: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionRequestResponse {
    pub question_id: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuestionStatus {
    Answered,
    Cancelled,
    Timeout,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionReply {
    pub question_id: String,
    pub status: QuestionStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionReplyRequest {
    pub question_id: String,
    pub status: QuestionStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionReplyResponse {
    pub accepted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionCancelRequest {
    pub question_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionCancelResponse {
    pub cancelled: bool,
}

#[derive(Debug)]
pub enum QuestionOutcome {
    Accepted,
    NotFound,
    InvalidChoice,
}

fn ensure_object_params(method: &str, params: &Value) -> Result<(), ExtensionError> {
    if !params.is_object() {
        return Err(ExtensionError::invalid_params(format!(
            "{method} params must be a JSON object"
        )));
    }
    Ok(())
}

fn internal_error(context: &str, err: impl std::fmt::Display) -> ExtensionError {
    ExtensionError {
        code: -32603,
        message: "internal_error".into(),
        data: Some(Value::String(format!("{context}: {err}"))),
    }
}

fn validate_choice(c: &QuestionChoice) -> Result<(), ExtensionError> {
    if c.value.is_empty() {
        return Err(ExtensionError::invalid_params(
            "choice value must not be empty",
        ));
    }
    if c.value.len() > MAX_CHOICE_VALUE_LEN {
        return Err(ExtensionError::invalid_params(format!(
            "choice value exceeds max length of {MAX_CHOICE_VALUE_LEN}"
        )));
    }
    if c.label.is_empty() {
        return Err(ExtensionError::invalid_params(
            "choice label must not be empty",
        ));
    }
    if c.label.len() > MAX_CHOICE_LABEL_LEN {
        return Err(ExtensionError::invalid_params(format!(
            "choice label exceeds max length of {MAX_CHOICE_LABEL_LEN}"
        )));
    }
    if let Some(desc) = &c.description {
        if desc.len() > MAX_CHOICE_DESC_LEN {
            return Err(ExtensionError::invalid_params(format!(
                "choice description exceeds max length of {MAX_CHOICE_DESC_LEN}"
            )));
        }
    }
    Ok(())
}

#[async_trait]
impl ExtensionHandler for QuestionHandler {
    async fn handle(
        &self,
        method: &str,
        params: Value,
        ctx: &ExtensionContext,
    ) -> Result<Value, ExtensionError> {
        match method {
            "request" => handle_request(params, ctx, &self.store),
            "reply" => handle_reply(params, ctx, &self.store),
            "cancel" => handle_cancel(params, ctx, &self.store),
            _ => Err(ExtensionError::method_not_found()),
        }
    }

    fn capabilities(&self) -> Value {
        json!({
            "request": true,
            "reply": true,
            "cancel": true,
        })
    }
}

fn handle_request(
    params: Value,
    ctx: &ExtensionContext,
    store: &QuestionStore,
) -> Result<Value, ExtensionError> {
    auth::check_server_policy(ctx, "question", "request")?;

    ensure_object_params("request", &params)?;
    let p: QuestionRequest = serde_json::from_value(params)
        .map_err(|e| ExtensionError::invalid_params(format!("invalid request params: {e}")))?;

    if p.question_id.is_empty() {
        return Err(ExtensionError::invalid_params(
            "questionId must not be empty",
        ));
    }
    if p.question_id.len() > MAX_QUESTION_ID_LEN {
        return Err(ExtensionError::invalid_params(format!(
            "questionId exceeds max length of {MAX_QUESTION_ID_LEN}"
        )));
    }
    if p.prompt.is_empty() {
        return Err(ExtensionError::invalid_params(
            "prompt must not be empty",
        ));
    }
    if p.prompt.len() > MAX_PROMPT_LEN {
        return Err(ExtensionError::invalid_params(format!(
            "prompt exceeds max length of {MAX_PROMPT_LEN}"
        )));
    }
    if let Some(title) = &p.title {
        if title.len() > MAX_TITLE_LEN {
            return Err(ExtensionError::invalid_params(format!(
                "title exceeds max length of {MAX_TITLE_LEN}"
            )));
        }
    }
    if p.choices.len() > MAX_CHOICES {
        return Err(ExtensionError::invalid_params(format!(
            "choices exceeds max entries of {MAX_CHOICES}"
        )));
    }
    for c in &p.choices {
        validate_choice(c)?;
    }
    let mut seen_values: HashMap<&str, ()> = HashMap::new();
    for c in &p.choices {
        if seen_values.insert(c.value.as_str(), ()).is_some() {
            return Err(ExtensionError::invalid_params(format!(
                "duplicate choice value '{}'",
                c.value
            )));
        }
    }
    if let Some(placeholder) = &p.free_text_placeholder {
        if placeholder.len() > MAX_PLACEHOLDER_LEN {
            return Err(ExtensionError::invalid_params(format!(
                "freeTextPlaceholder exceeds max length of {MAX_PLACEHOLDER_LEN}"
            )));
        }
    }
    if let Some(default) = &p.default_choice {
        if !p.choices.is_empty() {
            let found = p.choices.iter().any(|c| &c.value == default);
            if !found {
                return Err(ExtensionError::invalid_params(format!(
                    "defaultChoice '{default}' not found in choices"
                )));
            }
        }
    }
    let timeout_ms = p.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS);
    if timeout_ms < MIN_TIMEOUT_MS {
        return Err(ExtensionError::invalid_params(format!(
            "timeoutMs must be >= {MIN_TIMEOUT_MS}"
        )));
    }
    if timeout_ms > MAX_TIMEOUT_MS {
        return Err(ExtensionError::invalid_params(format!(
            "timeoutMs must be <= {MAX_TIMEOUT_MS}"
        )));
    }

    let record = QuestionRecord {
        question_id: p.question_id.clone(),
        prompt: p.prompt,
        choices: p.choices,
        allow_free_text: p.allow_free_text,
        default_choice: p.default_choice,
        timeout_ms,
        session_id: p.session_id,
        title: p.title,
        free_text_placeholder: p.free_text_placeholder,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    store.insert(record);

    let response = QuestionRequestResponse {
        question_id: p.question_id,
        status: STATUS_PENDING.to_string(),
    };
    serde_json::to_value(response).map_err(|e| internal_error("request serialization failed", e))
}

fn handle_reply(
    params: Value,
    ctx: &ExtensionContext,
    store: &QuestionStore,
) -> Result<Value, ExtensionError> {
    auth::check_server_policy(ctx, "question", "reply")?;

    ensure_object_params("reply", &params)?;
    let p: QuestionReplyRequest = serde_json::from_value(params)
        .map_err(|e| ExtensionError::invalid_params(format!("invalid reply params: {e}")))?;

    if p.question_id.is_empty() {
        return Err(ExtensionError::invalid_params(
            "questionId must not be empty",
        ));
    }
    if let Some(free_text) = &p.free_text {
        if free_text.len() > MAX_FREE_TEXT_LEN {
            return Err(ExtensionError::invalid_params(format!(
                "freeText exceeds max length of {MAX_FREE_TEXT_LEN}"
            )));
        }
    }

    let record = match store.get(&p.question_id) {
        Some(r) => r,
        None => {
            let response = QuestionReplyResponse { accepted: false };
            return serde_json::to_value(response)
                .map_err(|e| internal_error("reply serialization failed", e));
        }
    };

    match p.status {
        QuestionStatus::Answered => {
            let has_choices = !record.choices.is_empty();
            let needs_choice = has_choices && !record.allow_free_text;
            if needs_choice {
                let choice = p.choice.as_deref().unwrap_or("");
                if choice.is_empty() {
                    return Err(ExtensionError::invalid_params(
                        "choice is required when question has choices and allowFreeText is false",
                    ));
                }
                let found = record.choices.iter().any(|c| c.value == choice);
                if !found {
                    return Err(ExtensionError::invalid_params(format!(
                        "choice '{choice}' not found in question choices"
                    )));
                }
            }
        }
        QuestionStatus::Cancelled | QuestionStatus::Timeout => {}
    }

    store.remove(&p.question_id);

    let response = QuestionReplyResponse { accepted: true };
    serde_json::to_value(response).map_err(|e| internal_error("reply serialization failed", e))
}

fn handle_cancel(
    params: Value,
    _ctx: &ExtensionContext,
    store: &QuestionStore,
) -> Result<Value, ExtensionError> {
    ensure_object_params("cancel", &params)?;
    let p: QuestionCancelRequest = serde_json::from_value(params)
        .map_err(|e| ExtensionError::invalid_params(format!("invalid cancel params: {e}")))?;

    if p.question_id.is_empty() {
        return Err(ExtensionError::invalid_params(
            "questionId must not be empty",
        ));
    }
    if let Some(reason) = &p.reason {
        if reason.len() > MAX_REASON_LEN {
            return Err(ExtensionError::invalid_params(format!(
                "reason exceeds max length of {MAX_REASON_LEN}"
            )));
        }
    }

    let removed = store.remove(&p.question_id).is_some();
    let response = QuestionCancelResponse {
        cancelled: removed,
    };
    serde_json::to_value(response).map_err(|e| internal_error("cancel serialization failed", e))
}
