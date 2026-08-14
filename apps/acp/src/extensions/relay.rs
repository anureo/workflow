use std::sync::Arc;

use async_trait::async_trait;
use serde::Serialize;
use serde_json::{json, Value};

use super::{ExtensionContext, ExtensionError, ExtensionHandler};

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayStatus {
    pub enabled: bool,
    pub connected: bool,
    pub relay_url: Option<String>,
    pub relay_id: Option<String>,
    pub remote_clients: u32,
    pub last_connected: Option<String>,
    pub last_error: Option<String>,
}

pub trait RelayStatusProvider: Send + Sync {
    fn current(&self) -> RelayStatus;
}

#[derive(Debug, Default)]
pub struct DefaultRelayStatusProvider;

impl RelayStatusProvider for DefaultRelayStatusProvider {
    fn current(&self) -> RelayStatus {
        RelayStatus::default()
    }
}

pub struct RelayHandler {
    provider: Arc<dyn RelayStatusProvider>,
}

impl RelayHandler {
    pub fn new() -> Self {
        Self {
            provider: Arc::new(DefaultRelayStatusProvider),
        }
    }

    pub fn with_provider(provider: Arc<dyn RelayStatusProvider>) -> Self {
        Self { provider }
    }
}

impl Default for RelayHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl RelayHandler {
    fn handle_status(&self) -> Result<Value, ExtensionError> {
        let status = self.provider.current();
        serde_json::to_value(status).map_err(|e| ExtensionError {
            code: -32603,
            message: "internal_error".into(),
            data: Some(Value::String(format!("relay status serialization failed: {e}"))),
        })
    }
}

#[async_trait]
impl ExtensionHandler for RelayHandler {
    async fn handle(
        &self,
        method: &str,
        _params: Value,
        _ctx: &ExtensionContext,
    ) -> Result<Value, ExtensionError> {
        match method {
            "status" => self.handle_status(),
            _ => Err(ExtensionError::method_not_found()),
        }
    }

    fn capabilities(&self) -> Value {
        json!({
            "status": true
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn empty_ctx() -> ExtensionContext {
        ExtensionContext::default()
    }

    #[tokio::test]
    async fn status_default_enabled_is_false() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["enabled"], json!(false));
    }

    #[tokio::test]
    async fn status_default_connected_is_false() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["connected"], json!(false));
    }

    #[tokio::test]
    async fn status_default_relay_url_is_null() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["relayUrl"], Value::Null);
    }

    #[tokio::test]
    async fn status_default_relay_id_is_null() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["relayId"], Value::Null);
    }

    #[tokio::test]
    async fn status_default_remote_clients_is_zero() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["remoteClients"], json!(0));
    }

    #[tokio::test]
    async fn status_default_last_connected_is_null() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["lastConnected"], Value::Null);
    }

    #[tokio::test]
    async fn status_default_last_error_is_null() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["lastError"], Value::Null);
    }

    #[tokio::test]
    async fn status_with_no_params_succeeds() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert!(v.is_object());
    }

    #[tokio::test]
    async fn status_returns_json_object_not_array_or_null() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert!(v.is_object());
        assert!(!v.is_array());
        assert!(!v.is_null());
        assert!(!v.is_string());
        assert!(!v.is_number());
        assert!(!v.is_boolean());
    }

    #[tokio::test]
    async fn status_is_readonly_with_empty_principal() {
        let h = RelayHandler::new();
        let v = h
            .handle("status", json!({}), &empty_ctx())
            .await
            .expect("status should succeed for read-only context");
        assert!(v.is_object());
    }

    #[tokio::test]
    async fn status_succeeds_with_extra_params() {
        let h = RelayHandler::new();
        let v = h
            .handle(
                "status",
                json!({"unexpected": "value", "n": 42, "nested": {"a": 1}}),
                &empty_ctx(),
            )
            .await
            .unwrap();
        assert!(v.is_object());
        assert_eq!(v["enabled"], json!(false));
    }

    #[tokio::test]
    async fn status_succeeds_with_null_params() {
        let h = RelayHandler::new();
        let v = h
            .handle("status", Value::Null, &empty_ctx())
            .await
            .unwrap();
        assert!(v.is_object());
    }

    #[tokio::test]
    async fn status_response_has_exactly_seven_keys() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        let obj = v.as_object().expect("status must return a JSON object");
        let mut keys: Vec<&String> = obj.keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            vec![
                "connected",
                "enabled",
                "lastConnected",
                "lastError",
                "relayId",
                "relayUrl",
                "remoteClients",
            ]
        );
        assert_eq!(obj.len(), 7);
    }

    #[tokio::test]
    async fn status_uses_camel_case_keys() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("relayUrl"));
        assert!(obj.contains_key("relayId"));
        assert!(obj.contains_key("remoteClients"));
        assert!(obj.contains_key("lastConnected"));
        assert!(obj.contains_key("lastError"));
        assert!(!obj.contains_key("relay_url"));
        assert!(!obj.contains_key("relay_id"));
        assert!(!obj.contains_key("remote_clients"));
        assert!(!obj.contains_key("last_connected"));
        assert!(!obj.contains_key("last_error"));
    }

    #[tokio::test]
    async fn status_default_response_excludes_secrets() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        let s = serde_json::to_string(&v).unwrap().to_lowercase();
        assert!(!s.contains("token"), "default response leaked 'token'");
        assert!(!s.contains("password"), "default response leaked 'password'");
        assert!(!s.contains("secret"), "default response leaked 'secret'");
        assert!(!s.contains("apikey"), "default response leaked 'apikey'");
        assert!(!s.contains("api_key"), "default response leaked 'api_key'");
    }

    #[tokio::test]
    async fn unknown_method_returns_method_not_found() {
        let h = RelayHandler::new();
        let err = h
            .handle("does_not_exist", json!({}), &empty_ctx())
            .await
            .unwrap_err();
        assert_eq!(err.code, -32601);
    }

    #[tokio::test]
    async fn unknown_method_empty_string_returns_method_not_found() {
        let h = RelayHandler::new();
        let err = h
            .handle("", json!({}), &empty_ctx())
            .await
            .unwrap_err();
        assert_eq!(err.code, -32601);
    }

    #[tokio::test]
    async fn list_method_returns_method_not_found() {
        let h = RelayHandler::new();
        let err = h.handle("list", json!({}), &empty_ctx()).await.unwrap_err();
        assert_eq!(err.code, -32601);
    }

    #[tokio::test]
    async fn get_method_returns_method_not_found() {
        let h = RelayHandler::new();
        let err = h.handle("get", json!({}), &empty_ctx()).await.unwrap_err();
        assert_eq!(err.code, -32601);
    }

    #[tokio::test]
    async fn close_method_returns_method_not_found() {
        let h = RelayHandler::new();
        let err = h
            .handle("close", json!({}), &empty_ctx())
            .await
            .unwrap_err();
        assert_eq!(err.code, -32601);
    }

    #[tokio::test]
    async fn capabilities_returns_status_true() {
        let h = RelayHandler::new();
        let cap = h.capabilities();
        assert_eq!(cap, json!({"status": true}));
    }

    #[tokio::test]
    async fn capabilities_has_exactly_one_key() {
        let h = RelayHandler::new();
        let cap = h.capabilities();
        let obj = cap.as_object().expect("capabilities must return a JSON object");
        assert_eq!(obj.len(), 1);
        assert!(obj.contains_key("status"));
        assert_eq!(obj["status"], json!(true));
    }

    #[tokio::test]
    async fn capabilities_does_not_include_other_methods() {
        let h = RelayHandler::new();
        let cap = h.capabilities();
        let obj = cap.as_object().unwrap();
        assert!(!obj.contains_key("list"));
        assert!(!obj.contains_key("get"));
        assert!(!obj.contains_key("close"));
    }

    #[test]
    fn relay_status_default_values() {
        let s = RelayStatus::default();
        assert!(!s.enabled);
        assert!(!s.connected);
        assert!(s.relay_url.is_none());
        assert!(s.relay_id.is_none());
        assert_eq!(s.remote_clients, 0);
        assert!(s.last_connected.is_none());
        assert!(s.last_error.is_none());
    }

    #[test]
    fn relay_status_clone_preserves_all_fields() {
        let original = RelayStatus {
            enabled: true,
            connected: true,
            relay_url: Some("wss://relay.example.com/ws".into()),
            relay_id: Some("relay-abc-123".into()),
            remote_clients: 7,
            last_connected: Some("2026-08-13T12:34:56Z".into()),
            last_error: Some("transient".into()),
        };
        let cloned = original.clone();
        assert_eq!(cloned.enabled, original.enabled);
        assert_eq!(cloned.connected, original.connected);
        assert_eq!(cloned.relay_url, original.relay_url);
        assert_eq!(cloned.relay_id, original.relay_id);
        assert_eq!(cloned.remote_clients, original.remote_clients);
        assert_eq!(cloned.last_connected, original.last_connected);
        assert_eq!(cloned.last_error, original.last_error);
    }

    #[test]
    fn relay_status_serializes_to_camel_case() {
        let s = RelayStatus {
            enabled: true,
            connected: true,
            relay_url: Some("wss://relay.example.com/ws".into()),
            relay_id: Some("relay-abc-123".into()),
            remote_clients: 3,
            last_connected: Some("2026-08-13T12:00:00Z".into()),
            last_error: None,
        };
        let v = serde_json::to_value(s).unwrap();
        assert_eq!(v["relayUrl"], "wss://relay.example.com/ws");
        assert_eq!(v["relayId"], "relay-abc-123");
        assert_eq!(v["remoteClients"], 3);
        assert_eq!(v["lastConnected"], "2026-08-13T12:00:00Z");
        assert_eq!(v["lastError"], Value::Null);
        assert_eq!(v["enabled"], true);
        assert_eq!(v["connected"], true);
    }

    #[test]
    fn relay_status_field_order_in_json() {
        let s = RelayStatus::default();
        let v = serde_json::to_value(s).unwrap();
        let obj = v.as_object().unwrap();
        let keys: Vec<&String> = obj.keys().collect();
        assert_eq!(
            keys,
            vec![
                "enabled",
                "connected",
                "relayUrl",
                "relayId",
                "remoteClients",
                "lastConnected",
                "lastError",
            ]
        );
    }

    #[test]
    fn default_provider_returns_default_status() {
        let p = DefaultRelayStatusProvider;
        let s = p.current();
        let d = RelayStatus::default();
        assert_eq!(s.enabled, d.enabled);
        assert_eq!(s.connected, d.connected);
        assert_eq!(s.relay_url, d.relay_url);
        assert_eq!(s.relay_id, d.relay_id);
        assert_eq!(s.remote_clients, d.remote_clients);
        assert_eq!(s.last_connected, d.last_connected);
        assert_eq!(s.last_error, d.last_error);
    }

    struct FixedProvider {
        status: RelayStatus,
    }

    impl RelayStatusProvider for FixedProvider {
        fn current(&self) -> RelayStatus {
            self.status.clone()
        }
    }

    #[tokio::test]
    async fn custom_provider_is_used_by_handler() {
        let status = RelayStatus {
            enabled: true,
            connected: true,
            relay_url: Some("wss://relay.example.com/ws".into()),
            relay_id: Some("relay-xyz".into()),
            remote_clients: 5,
            last_connected: Some("2026-08-13T00:00:00Z".into()),
            last_error: Some("connection timeout".into()),
        };
        let h = RelayHandler::with_provider(Arc::new(FixedProvider { status }));
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["enabled"], true);
        assert_eq!(v["connected"], true);
        assert_eq!(v["relayUrl"], "wss://relay.example.com/ws");
        assert_eq!(v["relayId"], "relay-xyz");
        assert_eq!(v["remoteClients"], 5);
        assert_eq!(v["lastConnected"], "2026-08-13T00:00:00Z");
        assert_eq!(v["lastError"], "connection timeout");
    }

    #[tokio::test]
    async fn custom_provider_with_none_optionals() {
        let status = RelayStatus {
            enabled: false,
            connected: false,
            relay_url: None,
            relay_id: None,
            remote_clients: 0,
            last_connected: None,
            last_error: None,
        };
        let h = RelayHandler::with_provider(Arc::new(FixedProvider { status }));
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        assert_eq!(v["enabled"], false);
        assert_eq!(v["connected"], false);
        assert_eq!(v["relayUrl"], Value::Null);
        assert_eq!(v["relayId"], Value::Null);
        assert_eq!(v["remoteClients"], 0);
        assert_eq!(v["lastConnected"], Value::Null);
        assert_eq!(v["lastError"], Value::Null);
    }

    #[test]
    fn relay_handler_default_uses_default_provider() {
        let h = RelayHandler::default();
        let v = h.capabilities();
        assert_eq!(v, json!({"status": true}));
    }

    #[test]
    fn relay_handler_new_uses_default_provider() {
        let h = RelayHandler::new();
        let v = h.capabilities();
        assert_eq!(v, json!({"status": true}));
    }

    #[tokio::test]
    async fn status_callable_concurrently() {
        let h = std::sync::Arc::new(RelayHandler::new());
        let mut handles = Vec::new();
        for _ in 0..16 {
            let h2 = h.clone();
            handles.push(tokio::spawn(async move {
                h2.handle("status", json!({}), &empty_ctx()).await
            }));
        }
        for handle in handles {
            let v = handle.await.unwrap().unwrap();
            assert!(v.is_object());
            assert_eq!(v["enabled"], false);
        }
    }

    #[tokio::test]
    async fn status_response_serializes_to_string() {
        let h = RelayHandler::new();
        let v = h.handle("status", json!({}), &empty_ctx()).await.unwrap();
        let s = serde_json::to_string(&v).expect("status must serialize to a string");
        assert!(s.contains("\"enabled\":false"));
        assert!(s.contains("\"connected\":false"));
        assert!(s.contains("\"relayUrl\":null"));
        assert!(s.contains("\"relayId\":null"));
        assert!(s.contains("\"remoteClients\":0"));
        assert!(s.contains("\"lastConnected\":null"));
        assert!(s.contains("\"lastError\":null"));
    }
}
