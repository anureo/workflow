//! RMCP server — thin MCP transport facade.
//!
//! All business logic lives in `anureo-workflow_service::WorkflowServiceImpl`.
//! This module only wires rmcp tool handlers to the service and provides
//! the `ServerHandler` / resource implementations.

use anureo_workflow::AnureoWorkflow;
use anureo_workflow_service::request::{
    CancelRunRequest, ExecuteWorkflowRequest, GetRunEventsRequest, GetRunStatusRequest,
    ListRunsRequest,
};
use anureo_workflow_service::{WorkflowService, WorkflowServiceImpl};
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars,
    service::RequestContext,
    tool, tool_handler, tool_router,
    transport::stdio,
    ErrorData as McpError, RoleServer, ServerHandler, ServiceExt,
};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

// ── AnureoWorkflowMcpServer ──────────────────────────────────────────────────────

/// RMCP-based MCP server — a thin facade over `WorkflowServiceImpl`.
#[derive(Clone)]
pub struct AnureoWorkflowMcpServer {
    pub service: Arc<WorkflowServiceImpl>,
    tool_router: ToolRouter<Self>,
    pub default_backend: Option<String>,
    /// MCP client's self-reported identity, captured during initialize.
    /// Each daemon connection receives a fresh slot via
    /// `with_fresh_client_name_and_backend`.
    client_name: Arc<OnceLock<String>>,
}

impl AnureoWorkflowMcpServer {
    pub fn new(anureo_workflow: AnureoWorkflow) -> Self {
        let service = Arc::new(WorkflowServiceImpl::new(
            anureo_workflow,
            vec![PathBuf::from("examples"), PathBuf::from("workflows")],
        ));
        let mut s = Self {
            service,
            tool_router: ToolRouter::default(),
            default_backend: None,
            client_name: Arc::new(OnceLock::new()),
        };
        s.tool_router = Self::tool_router();
        s
    }

    pub fn search_dirs(mut self, dirs: Vec<PathBuf>) -> Self {
        Arc::get_mut(&mut self.service)
            .expect("search_dirs must be called before sharing")
            .set_search_dirs(dirs);
        self
    }

    pub fn anureo_workflow(&self) -> &AnureoWorkflow {
        self.service.anureo_workflow()
    }

    /// Create a clone with optional per-connection backend.
    /// Used by the daemon accept loop for each WS connection.
    pub fn with_fresh_client_name_and_backend(&self, default_backend: Option<String>) -> Self {
        Self {
            service: Arc::clone(&self.service),
            tool_router: self.tool_router.clone(),
            default_backend,
            client_name: Arc::new(OnceLock::new()),
        }
    }

    /// Return the MCP client's self-reported name, if initialization completed.
    pub fn client_name(&self) -> Option<&str> {
        self.client_name.get().map(String::as_str)
    }
}

/// Map known MCP client identities to registered AnureoWorkflow backend ids.
/// Unknown clients leave backend selection to the normal AnureoWorkflow default.
fn infer_backend_from_client_name(name: &str) -> Option<String> {
    let lower = name.to_ascii_lowercase();
    if lower == "codex" || lower.starts_with("codex-") || lower.starts_with("codex_") {
        return Some("codex".into());
    }
    if lower == "opencode" || lower.starts_with("opencode-") || lower.starts_with("opencode_") {
        return Some("opencode".into());
    }
    None
}

// ── Tools ──────────────────────────────────────────────────────────────

#[tool_router]
impl AnureoWorkflowMcpServer {
    #[tool(
        description = "Execute an Anureo Workflow workflow, or resume a prior checkpointed run. Exactly one of `script`, `path`, `resume_from_id` is required. By default waits until the workflow finishes and returns its final report or failure reason. Set `background` to true to return immediately with a run_id and use workflow_status to poll progress. Pass `backend` to override (e.g. 'codex', 'opencode'). For a fresh run, pass absolute `working_dir` to set the default directory inherited by all agents."
    )]
    async fn workflow_execute(
        &self,
        Parameters(mut req): Parameters<ExecuteWorkflowRequest>,
    ) -> Result<String, String> {
        let background = req.background;
        if req.backend.is_none() {
            if let Some(ref b) = self.default_backend {
                req.backend = Some(b.clone());
            } else if let Some(name) = self.client_name() {
                req.backend = infer_backend_from_client_name(name);
            }
        }
        let (mut resp, handle) = self
            .service
            .start_workflow(req)
            .await
            .map_err(|e| e.to_string())?;
        if background {
            tokio::spawn(async move {
                let _ = handle.join().await;
            });
        } else {
            let run_id = resp.run_id.clone();
            handle.join().await.map_err(|e| e.to_string())?;
            let final_status = loop {
                let status = self
                    .service
                    .get_run_status(GetRunStatusRequest {
                        run_id: run_id.clone(),
                    })
                    .map_err(|e| e.to_string())?;
                if !status.status.eq_ignore_ascii_case("running") {
                    break status;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            };
            resp.status = final_status.status;
            resp.report = final_status.report;
            resp.error = final_status.error;
        }
        serde_json::to_string(&resp).map_err(|e| e.to_string())
    }

    #[tool(
        description = "List available .lua workflow files from workflows/ and examples/ directories"
    )]
    fn workflow_list_files(&self) -> Result<String, String> {
        let resp = self.service.list_files().map_err(|e| e.to_string())?;
        serde_json::to_string(&resp).map_err(|e| e.to_string())
    }

    #[tool(
        description = "List past workflow runs, paginated and optionally filtered by terminal status"
    )]
    fn workflow_list_runs(
        &self,
        Parameters(req): Parameters<ListRunsRequest>,
    ) -> Result<String, String> {
        let resp = self.service.list_runs(req).map_err(|e| e.to_string())?;
        serde_json::to_string(&resp).map_err(|e| e.to_string())
    }

    #[tool(
        description = "Get the current rich status of a workflow run, including per-phase and per-agent detail"
    )]
    async fn workflow_status(
        &self,
        Parameters(req): Parameters<GetRunStatusRequest>,
    ) -> Result<String, String> {
        let service = Arc::clone(&self.service);
        tokio::task::spawn_blocking(move || {
            let resp = service.get_run_status(req).map_err(|e| e.to_string())?;
            serde_json::to_string(&resp).map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| format!("workflow_status worker failed: {e}"))?
    }

    #[tool(description = "Get paginated/filtered events for a workflow run")]
    async fn workflow_events(
        &self,
        Parameters(req): Parameters<GetRunEventsRequest>,
    ) -> Result<String, String> {
        let service = Arc::clone(&self.service);
        tokio::task::spawn_blocking(move || {
            let resp = service.get_run_events(req).map_err(|e| e.to_string())?;
            serde_json::to_string(&resp).map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| format!("workflow_events worker failed: {e}"))?
    }

    #[tool(description = "Cancel an in-flight workflow run")]
    fn workflow_cancel(
        &self,
        Parameters(req): Parameters<CancelRunRequest>,
    ) -> Result<String, String> {
        let resp = self.service.cancel_run(req).map_err(|e| e.to_string())?;
        serde_json::to_string(&resp).map_err(|e| e.to_string())
    }

    #[tool(
        description = "Submit a structured result. Call this tool with a JSON object to deliver your final output. The result field accepts any JSON value."
    )]
    fn workflow_validate_schema(
        &self,
        Parameters(req): Parameters<WorkflowValidateSchemaRequest>,
    ) -> Result<String, String> {
        serde_json::to_string(&req).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct WorkflowValidateSchemaRequest {
    pub result: serde_json::Value,
}

// ── Resources + ServerHandler ──────────────────────────────────────────

#[tool_handler]
impl ServerHandler for AnureoWorkflowMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::default(),
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
            server_info: Implementation {
                name: "anureo-workflow".into(),
                title: None,
                version: env!("CARGO_PKG_VERSION").into(),
                icons: None,
                website_url: None,
            },
            instructions: None,
        }
    }

    async fn initialize(
        &self,
        request: InitializeRequestParam,
        context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, McpError> {
        let _ = self.client_name.set(request.client_info.name.clone());
        tracing::info!(
            client = %request.client_info.name,
            version = %request.client_info.version,
            "mcp client connected"
        );
        if context.peer.peer_info().is_none() {
            context.peer.set_peer_info(request);
        }
        Ok(self.get_info())
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParam>,
        _ctx: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        Ok(ListResourcesResult::with_all_items(vec![
            Annotated::new(
                RawResource {
                    uri: "workflow://schema".into(),
                    name: "Workflow DSL Reference".into(),
                    title: None,
                    description: Some(
                        "Complete Lua DSL syntax for writing AnureoWorkflow workflows".into(),
                    ),
                    mime_type: Some("text/markdown".into()),
                    size: None,
                    icons: None,
                },
                None,
            ),
            Annotated::new(
                RawResource {
                    uri: "workflow://examples".into(),
                    name: "Example Workflows".into(),
                    title: None,
                    description: Some("List of available example workflows".into()),
                    mime_type: Some("application/json".into()),
                    size: None,
                    icons: None,
                },
                None,
            ),
        ]))
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParam>,
        _ctx: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, McpError> {
        Ok(ListResourceTemplatesResult::with_all_items(vec![
            Annotated::new(
                RawResourceTemplate {
                    uri_template: "workflow://example/{name}".into(),
                    name: "Example Workflow".into(),
                    title: None,
                    description: Some("Read a specific example workflow by name".into()),
                    mime_type: Some("text/x-lua".into()),
                },
                None,
            ),
        ]))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParam,
        _ctx: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, McpError> {
        let uri = &request.uri;
        let parsed = crate::resources::WorkflowUri::parse(uri).ok_or_else(|| {
            McpError::resource_not_found("unknown_uri", Some(serde_json::json!({ "uri": uri })))
        })?;

        let content = crate::resources::read_resource(&parsed, self.service.search_dirs())
            .map_err(|e| {
                McpError::internal_error(
                    "read_failed",
                    Some(serde_json::json!({ "error": e.to_string() })),
                )
            })?;

        Ok(ReadResourceResult {
            contents: vec![ResourceContents::TextResourceContents {
                uri: uri.clone(),
                mime_type: Some(content.mime_type.to_string()),
                text: content.text,
                meta: None,
            }],
        })
    }
}

// ── Public API ─────────────────────────────────────────────────────────

/// Start the RMCP stdio MCP server.
pub async fn serve(server: AnureoWorkflowMcpServer) -> anyhow::Result<()> {
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}

// ── Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use anureo_workflow_service::response::ExecuteWorkflowResponse;

    fn make_server() -> AnureoWorkflowMcpServer {
        use anureo_workflow_core::{MockBackend, MockBehavior, TokenUsage};
        use std::time::Duration;
        let backend = MockBackend::new(
            "mock",
            vec![MockBehavior::Success {
                output: serde_json::json!({"result": "ok"}),
                tokens: TokenUsage::default(),
                delay: Duration::ZERO,
            }],
        );
        let anureo_workflow = anureo_workflow::AnureoWorkflow::builder()
            .backend(backend)
            .base_dir(tempfile::TempDir::new().unwrap().keep())
            .build()
            .unwrap();
        AnureoWorkflowMcpServer::new(anureo_workflow)
    }

    // ── Per-connection backend isolation ─────────────────────────────────

    #[test]
    fn with_fresh_client_name_and_backend_passes_default_backend() {
        let server = make_server();
        assert_eq!(server.default_backend, None);
        assert_eq!(server.client_name(), None);

        let server2 = server.with_fresh_client_name_and_backend(Some("codex".into()));
        assert_eq!(server2.default_backend, Some("codex".into()));
        assert_eq!(server2.client_name(), None);
        assert_eq!(server.default_backend, None, "original should be unchanged");
    }

    #[test]
    fn with_fresh_client_name_and_backend_shares_service() {
        let server = make_server();
        let server2 = server.with_fresh_client_name_and_backend(Some("opencode".into()));
        assert!(
            Arc::ptr_eq(&server.service, &server2.service),
            "service Arc should be shared"
        );
    }

    #[test]
    fn default_backend_is_none_by_default() {
        let server = make_server();
        assert_eq!(server.default_backend, None);
    }

    #[test]
    fn client_name_is_none_before_handshake() {
        let server = make_server();
        assert_eq!(server.client_name(), None);
    }

    #[test]
    fn client_name_keeps_first_value() {
        let server = make_server();
        let _ = server.client_name.set("codex".into());
        let _ = server.client_name.set("opencode".into());
        assert_eq!(server.client_name(), Some("codex"));
    }

    #[test]
    fn infer_backend_from_client_name_maps_codex_variants() {
        for name in ["codex", "CODEX", "Codex", "codex-mcp-client", "codex_cli"] {
            assert_eq!(infer_backend_from_client_name(name), Some("codex".into()));
        }
    }

    #[test]
    fn infer_backend_from_client_name_maps_opencode_variants() {
        for name in ["opencode", "OpenCode", "opencode-acp", "opencode_cli"] {
            assert_eq!(
                infer_backend_from_client_name(name),
                Some("opencode".into())
            );
        }
    }

    #[test]
    fn infer_backend_from_client_name_ignores_unknown_clients() {
        for name in ["claude", "claude-code", "", "custom-agent"] {
            assert_eq!(infer_backend_from_client_name(name), None);
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn workflow_execute_waits_and_returns_report_by_default() {
        let server = make_server();
        let response = server
            .workflow_execute(Parameters(ExecuteWorkflowRequest {
                script: Some("meta = { reasoning = 'test', phases = {} } function main() report({ done = true }) end".into()),
                path: None,
                resume_from_id: None,
                args: None,
                concurrency: None,
                backend: None,
                working_dir: None,
                background: false,
            }))
            .await
            .unwrap();
        let response: ExecuteWorkflowResponse = serde_json::from_str(&response).unwrap();
        assert_eq!(response.status, "completed");
        assert_eq!(response.report["done"], true);
        assert!(response.error.is_null());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn workflow_execute_returns_failure_reason_when_blocking() {
        use anureo_workflow_core::{FailKind, MockBackend, MockBehavior};

        let backend = MockBackend::new("mock", vec![MockBehavior::fail(FailKind::Protocol)]);
        let workflow = anureo_workflow::AnureoWorkflow::builder()
            .backend(backend)
            .base_dir(tempfile::TempDir::new().unwrap().keep())
            .build()
            .unwrap();
        let server = AnureoWorkflowMcpServer::new(workflow);
        let response = server
            .workflow_execute(Parameters(ExecuteWorkflowRequest {
                script: Some("meta = { reasoning = 'test', phases = {} } function main() local r = agent({ prompt = 'fail' }) report(r) end".into()),
                path: None,
                resume_from_id: None,
                args: None,
                concurrency: None,
                backend: None,
                working_dir: None,
                background: false,
            }))
            .await
            .unwrap();
        let response: ExecuteWorkflowResponse = serde_json::from_str(&response).unwrap();
        assert_eq!(response.status, "failed");
        assert!(!response.error.is_null());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn workflow_execute_background_returns_running() {
        let server = make_server();
        let response = server
            .workflow_execute(Parameters(ExecuteWorkflowRequest {
                script: Some("meta = { reasoning = 'test', phases = {} } function main() report({ done = true }) end".into()),
                path: None,
                resume_from_id: None,
                args: None,
                concurrency: None,
                backend: None,
                working_dir: None,
                background: true,
            }))
            .await
            .unwrap();
        let response: ExecuteWorkflowResponse = serde_json::from_str(&response).unwrap();
        assert_eq!(response.status, "running");
        assert!(response.report.is_null());
        assert!(response.error.is_null());
    }
}
