use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use config::home::loom_home;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::auth;
use super::pagination::{PaginationParams, PaginatedResult};
use super::{ExtensionContext, ExtensionError, ExtensionHandler};

const DEFAULT_TTL_SECONDS: u64 = 300;
const MIN_TTL_SECONDS: u64 = 60;
const MAX_TTL_SECONDS: u64 = 3600;
const DEFAULT_LIMIT: usize = 20;
const MAX_LIMIT: usize = 100;
const DEFAULT_MAX_ATTEMPTS: u32 = 5;
const SECRET_PREFIX: &str = "pair-secret-";

pub struct PairingHandler {
    store: Arc<Mutex<PairingStore>>,
}

impl PairingHandler {
    pub fn new() -> Self {
        let store = load_store().unwrap_or_default();
        let handler = Self {
            store: Arc::new(Mutex::new(store)),
        };
        handler.sweep();
        handler
    }
}

impl Default for PairingHandler {
    fn default() -> Self {
        Self::new()
    }
}

fn sha256_hex(input: &str) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();
    result.iter().map(|b| format!("{b:02x}")).collect()
}

fn generate_secret() -> String {
    format!("{SECRET_PREFIX}{}", uuid::Uuid::new_v4())
}

fn generate_client_token() -> String {
    format!("ct-{}", uuid::Uuid::new_v4())
}

fn generate_client_id() -> String {
    format!("ct-{}", uuid::Uuid::new_v4())
}

fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339()
}

fn store_path() -> PathBuf {
    loom_home().join("pairing.json")
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PairingStore {
    #[serde(default)]
    pub pending: HashMap<String, PendingPairingRecord>,
    #[serde(default)]
    pub clients: HashMap<String, ClientAuthEntry>,
    #[serde(default = "default_max_attempts")]
    pub max_attempts: u32,
}

fn default_max_attempts() -> u32 {
    DEFAULT_MAX_ATTEMPTS
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingPairingRecord {
    pub pairing_id: String,
    pub secret_hash: String,
    pub created_at: String,
    pub expires_at: String,
    pub attempts: u32,
    pub redeemed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientAuthEntry {
    pub client_id: String,
    pub name: String,
    pub platform: String,
    pub auth_method: String,
    pub created_at: String,
    pub last_active: Option<String>,
    pub revoked: bool,
    pub revoked_at: Option<String>,
    pub scope: Vec<String>,
    pub token_hash: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingPayload {
    pub secret: String,
    pub pairing_id: String,
    pub expires_at: String,
    pub transports: Vec<PairingTransport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairingTransport {
    #[serde(rename = "type")]
    pub r#type: PairingTransportType,
    pub url: Option<String>,
    #[serde(rename = "relayId")]
    pub relay_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairingTransportType {
    Direct,
    Relay,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingPairing {
    pub pairing_id: String,
    pub created_at: String,
    pub expires_at: String,
    pub attempts: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingRedeemResult {
    pub pairing_id: String,
    pub redeemed: bool,
    pub client_token: String,
    pub transport: PairingTransport,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingTransportInfo {
    #[serde(rename = "type")]
    pub r#type: PairingTransportType,
    pub available: bool,
    pub url: Option<String>,
    #[serde(rename = "relayId")]
    pub relay_id: Option<String>,
    pub label: String,
}

fn load_store() -> Result<PairingStore, ExtensionError> {
    let path = store_path();
    match std::fs::read_to_string(&path) {
        Ok(contents) => {
            if contents.trim().is_empty() {
                return Ok(PairingStore::default());
            }
            serde_json::from_str::<PairingStore>(&contents).map_err(|e| ExtensionError {
                code: -32603,
                message: "internal_error".into(),
                data: Some(Value::String(format!(
                    "failed to parse pairing store at {}: {e}",
                    path.display()
                ))),
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(PairingStore::default()),
        Err(e) => Err(ExtensionError {
            code: -32603,
            message: "internal_error".into(),
            data: Some(Value::String(format!(
                "failed to read pairing store at {}: {e}",
                path.display()
            ))),
        }),
    }
}

fn save_store(store: &PairingStore) -> Result<(), ExtensionError> {
    let path = store_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ExtensionError {
            code: -32603,
            message: "internal_error".into(),
            data: Some(Value::String(format!(
                "failed to create directory {}: {e}",
                parent.display()
            ))),
        })?;
    }
    let json = serde_json::to_string_pretty(store).map_err(|e| ExtensionError {
        code: -32603,
        message: "internal_error".into(),
        data: Some(Value::String(format!(
            "failed to serialize pairing store: {e}"
        ))),
    })?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &json).map_err(|e| ExtensionError {
        code: -32603,
        message: "internal_error".into(),
        data: Some(Value::String(format!(
            "failed to write pairing store at {}: {e}",
            tmp.display()
        ))),
    })?;
    std::fs::rename(&tmp, &path).map_err(|e| ExtensionError {
        code: -32603,
        message: "internal_error".into(),
        data: Some(Value::String(format!(
            "failed to rename pairing store: {e}"
        ))),
    })
}

fn is_valid_secret_format(secret: &str) -> bool {
    if !secret.starts_with(SECRET_PREFIX) {
        return false;
    }
    let rest = &secret[SECRET_PREFIX.len()..];
    !rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn is_relay_transport(ctx: &ExtensionContext) -> bool {
    ctx.connection_id.starts_with("relay-")
}

fn build_create_transports(
    ctx: &ExtensionContext,
    allowed: Option<&[String]>,
) -> Vec<PairingTransport> {
    let allowed_list: Option<Vec<&str>> =
        allowed.map(|a| a.iter().map(|s| s.as_str()).collect());
    let mut transports = Vec::new();
    let wants_direct = match &allowed_list {
        None => true,
        Some(list) => list.iter().any(|t| *t == "direct"),
    };
    let wants_relay = match &allowed_list {
        None => true,
        Some(list) => list.iter().any(|t| *t == "relay"),
    };
    if wants_direct {
        transports.push(PairingTransport {
            r#type: PairingTransportType::Direct,
            url: None,
            relay_id: None,
        });
    }
    if wants_relay && is_relay_transport(ctx) {
        transports.push(PairingTransport {
            r#type: PairingTransportType::Relay,
            url: None,
            relay_id: Some(ctx.connection_id.clone()),
        });
    }
    transports
}

impl PairingHandler {
    fn sweep(&self) {
        if let Ok(mut store) = self.store.lock() {
            let now = chrono::Utc::now();
            let mut changed = false;
            store.pending.retain(|_, rec| {
                let keep = !rec.redeemed
                    && chrono::DateTime::parse_from_rfc3339(&rec.expires_at)
                        .map(|t| t > now)
                        .unwrap_or(false);
                if !keep {
                    changed = true;
                }
                keep
            });
            if changed {
                let _ = save_store(&store);
            }
        }
    }

    fn handle_create(
        &self,
        params: Value,
        ctx: &ExtensionContext,
    ) -> Result<Value, ExtensionError> {
        auth::check_server_policy(ctx, "pairing", "create")?;

        let ttl_seconds = params
            .get("ttlSeconds")
            .filter(|v| !v.is_null())
            .and_then(|v| v.as_u64())
            .unwrap_or(DEFAULT_TTL_SECONDS);

        if ttl_seconds < MIN_TTL_SECONDS || ttl_seconds > MAX_TTL_SECONDS {
            return Err(ExtensionError::invalid_params(format!(
                "ttlSeconds must be between {MIN_TTL_SECONDS} and {MAX_TTL_SECONDS}"
            )));
        }

        let allowed_transports: Option<Vec<String>> = params
            .get("allowedTransports")
            .filter(|v| !v.is_null())
            .map(|v| {
                serde_json::from_value::<Vec<String>>(v.clone()).map_err(|e| {
                    ExtensionError::invalid_params(format!(
                        "allowedTransports must be string array: {e}"
                    ))
                })
            })
            .transpose()?;

        if let Some(ref list) = allowed_transports {
            for t in list {
                if t != "direct" && t != "relay" {
                    return Err(ExtensionError::invalid_params(format!(
                        "invalid transport type '{t}'; must be 'direct' or 'relay'"
                    )));
                }
            }
        }

        let pairing_id = format!("pair-{}", uuid::Uuid::new_v4());
        let secret = generate_secret();
        let secret_hash = sha256_hex(&secret);
        let created_at = now_iso();
        let expires_at = (chrono::Utc::now() + chrono::Duration::seconds(ttl_seconds as i64))
            .to_rfc3339();

        let record = PendingPairingRecord {
            pairing_id: pairing_id.clone(),
            secret_hash,
            created_at: created_at.clone(),
            expires_at: expires_at.clone(),
            attempts: 0,
            redeemed: false,
        };

        let transports = build_create_transports(ctx, allowed_transports.as_deref());

        let payload = PairingPayload {
            secret: secret.clone(),
            pairing_id: pairing_id.clone(),
            expires_at: expires_at.clone(),
            transports: transports.clone(),
        };

        {
            let mut store = self.store.lock().map_err(|_| ExtensionError {
                code: -32603,
                message: "internal_error".into(),
                data: Some(Value::String("pairing store lock poisoned".into())),
            })?;
            store.pending.insert(pairing_id, record);
            save_store(&store)?;
        }

        serde_json::to_value(payload).map_err(|e| ExtensionError {
            code: -32603,
            message: "internal_error".into(),
            data: Some(Value::String(format!(
                "pairing create serialization failed: {e}"
            ))),
        })
    }
}

impl PairingHandler {
    fn handle_redeem(
        &self,
        params: Value,
        ctx: &ExtensionContext,
    ) -> Result<Value, ExtensionError> {
        let secret = params
            .get("secret")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| ExtensionError::invalid_params("missing required parameter: secret"))?;

        if !is_valid_secret_format(&secret) {
            return Err(ExtensionError::invalid_params("secret format is invalid"));
        }

        let client_info: ClientInfo = params
            .get("clientInfo")
            .ok_or_else(|| ExtensionError::invalid_params("missing required parameter: clientInfo"))
            .and_then(|v| {
                serde_json::from_value(v.clone())
                    .map_err(|e| ExtensionError::invalid_params(format!("invalid clientInfo: {e}")))
            })?;

        if client_info.name.trim().is_empty() {
            return Err(ExtensionError::invalid_params(
                "clientInfo.name must not be empty",
            ));
        }
        if client_info.platform.trim().is_empty() {
            return Err(ExtensionError::invalid_params(
                "clientInfo.platform must not be empty",
            ));
        }

        let provided_hash = sha256_hex(&secret);
        let mut store = self.store.lock().map_err(|_| ExtensionError {
            code: -32603,
            message: "internal_error".into(),
            data: Some(Value::String("pairing store lock poisoned".into())),
        })?;

        let matching_id: Option<String> = store
            .pending
            .iter()
            .find(|(_, rec)| rec.secret_hash == provided_hash)
            .map(|(id, _)| id.clone());

        let Some(pairing_id) = matching_id else {
            return Err(ExtensionError::not_found(
                "pairing does not exist or was revoked",
            ));
        };

        let now = chrono::Utc::now();
        let rec = store
            .pending
            .get_mut(&pairing_id)
            .ok_or_else(|| ExtensionError::not_found("pairing does not exist"))?;

        let expired = chrono::DateTime::parse_from_rfc3339(&rec.expires_at)
            .map(|t| t <= now)
            .unwrap_or(true);

        if rec.redeemed {
            return Err(ExtensionError::forbidden("pairing secret already redeemed"));
        }
        if expired {
            return Err(ExtensionError::forbidden("pairing secret has expired"));
        }

        rec.attempts += 1;
        if rec.attempts > store.max_attempts {
            rec.redeemed = true;
            let _ = save_store(&store);
            return Err(ExtensionError::forbidden(
                "too many redeem attempts; pairing invalidated",
            ));
        }

        rec.redeemed = true;

        let client_token = generate_client_token();
        let client_token_hash = sha256_hex(&client_token);
        let client_id = generate_client_id();
        let created_at = now_iso();

        let client_entry = ClientAuthEntry {
            client_id: client_id.clone(),
            name: client_info.name.clone(),
            platform: client_info.platform.clone(),
            auth_method: "pairing".to_string(),
            created_at: created_at.clone(),
            last_active: Some(created_at.clone()),
            revoked: false,
            revoked_at: None,
            scope: vec!["session:read".to_string()],
            token_hash: client_token_hash,
        };
        store.clients.insert(client_id, client_entry);

        let transport = if is_relay_transport(ctx) {
            PairingTransport {
                r#type: PairingTransportType::Relay,
                url: None,
                relay_id: Some(ctx.connection_id.clone()),
            }
        } else {
            PairingTransport {
                r#type: PairingTransportType::Direct,
                url: None,
                relay_id: None,
            }
        };

        save_store(&store)?;

        let result = PairingRedeemResult {
            pairing_id: pairing_id.clone(),
            redeemed: true,
            client_token,
            transport,
        };

        serde_json::to_value(result).map_err(|e| ExtensionError {
            code: -32603,
            message: "internal_error".into(),
            data: Some(Value::String(format!(
                "pairing redeem serialization failed: {e}"
            ))),
        })
    }

    fn handle_pending_list(
        &self,
        params: Value,
        ctx: &ExtensionContext,
    ) -> Result<Value, ExtensionError> {
        auth::check_server_policy(ctx, "pairing", "create")?;

        self.sweep();

        let pagination: PaginationParams = serde_json::from_value(params.clone())
            .map_err(|e| ExtensionError::invalid_params(format!("invalid pagination params: {e}")))?;

        let store = self.store.lock().map_err(|_| ExtensionError {
            code: -32603,
            message: "internal_error".into(),
            data: Some(Value::String("pairing store lock poisoned".into())),
        })?;

        let mut pending: Vec<PendingPairing> = store
            .pending
            .values()
            .filter(|rec| !rec.redeemed)
            .map(|rec| PendingPairing {
                pairing_id: rec.pairing_id.clone(),
                created_at: rec.created_at.clone(),
                expires_at: rec.expires_at.clone(),
                attempts: rec.attempts,
            })
            .collect();

        pending.sort_by(|a, b| a.created_at.cmp(&b.created_at));

        let limit = pagination.limit_or_default(DEFAULT_LIMIT, MAX_LIMIT);
        let offset = pagination
            .decode_cursor::<serde_json::Value>()
            .map_err(|e| ExtensionError::invalid_params(format!("invalid cursor: {e}")))?
            .and_then(|v| v.get("offset").and_then(|o| o.as_u64()))
            .map(|n| n as usize)
            .unwrap_or(0);

        let page = PaginatedResult::from_slice(pending, offset, limit);
        Ok(page.to_json())
    }

    fn handle_cancel(
        &self,
        params: Value,
        ctx: &ExtensionContext,
    ) -> Result<Value, ExtensionError> {
        auth::check_server_policy(ctx, "pairing", "create")?;

        let pairing_id = params
            .get("pairingId")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| ExtensionError::invalid_params("missing required parameter: pairingId"))?;

        if pairing_id.is_empty() {
            return Err(ExtensionError::invalid_params("pairingId must not be empty"));
        }

        let mut store = self.store.lock().map_err(|_| ExtensionError {
            code: -32603,
            message: "internal_error".into(),
            data: Some(Value::String("pairing store lock poisoned".into())),
        })?;

        let rec = store
            .pending
            .get(&pairing_id)
            .ok_or_else(|| ExtensionError::not_found("pairing does not exist"))?;

        if rec.redeemed {
            return Err(ExtensionError::not_found(
                "pairing already redeemed; nothing to cancel",
            ));
        }

        let expired = chrono::DateTime::parse_from_rfc3339(&rec.expires_at)
            .map(|t| t <= chrono::Utc::now())
            .unwrap_or(true);
        if expired {
            return Err(ExtensionError::not_found(
                "pairing already expired; nothing to cancel",
            ));
        }

        store.pending.remove(&pairing_id);
        save_store(&store)?;

        Ok(serde_json::json!({
            "pairingId": pairing_id,
            "cancelled": true
        }))
    }

    fn handle_transports(
        &self,
        ctx: &ExtensionContext,
    ) -> Result<Value, ExtensionError> {
        let relay_available = is_relay_transport(ctx);

        let transports = vec![
            PairingTransportInfo {
                r#type: PairingTransportType::Direct,
                available: true,
                url: None,
                relay_id: None,
                label: "Local Network".to_string(),
            },
            PairingTransportInfo {
                r#type: PairingTransportType::Relay,
                available: relay_available,
                url: None,
                relay_id: if relay_available {
                    Some(ctx.connection_id.clone())
                } else {
                    None
                },
                label: "Cloud Relay".to_string(),
            },
        ];

        serde_json::to_value(serde_json::json!({ "transports": transports })).map_err(|e| {
            ExtensionError {
                code: -32603,
                message: "internal_error".into(),
                data: Some(Value::String(format!(
                    "pairing transports serialization failed: {e}"
                ))),
            }
        })
    }
}

#[async_trait]
impl ExtensionHandler for PairingHandler {
    async fn handle(
        &self,
        method: &str,
        params: Value,
        ctx: &ExtensionContext,
    ) -> Result<Value, ExtensionError> {
        match method {
            "create" => self.handle_create(params, ctx),
            "redeem" => self.handle_redeem(params, ctx),
            "pending_list" => self.handle_pending_list(params, ctx),
            "cancel" => self.handle_cancel(params, ctx),
            "transports" => self.handle_transports(ctx),
            _ => Err(ExtensionError::method_not_found()),
        }
    }

    fn capabilities(&self) -> Value {
        serde_json::json!({
            "create": true,
            "redeem": true,
            "pending_list": true,
            "cancel": true,
            "transports": true
        })
    }
}
