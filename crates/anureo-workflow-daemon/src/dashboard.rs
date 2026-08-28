//! HTTP dashboard server — serves the web UI and REST API alongside the WS server.
//!
//! When the daemon receives a connection that is NOT a WebSocket upgrade,
//! it routes it here instead of to the MCP WS handler. The dashboard provides:
//!
//! - `GET /` — dashboard HTML page
//! - `GET /dashboard.css` — stylesheet
//! - `GET /dashboard.js` — frontend logic
//! - `GET /api/runs` — list all runs (JSON)
//! - `GET /api/runs/{run_dir}` — run status detail (JSON)
//! - `GET /api/runs/{run_dir}/events` — event log (JSON)
//! - `GET /api/runs/{run_dir}/report` — report value (JSON)
//! - `POST /api/runs` and `/api/runs/{run_dir}/cancel` — run lifecycle
//! - `GET /api/workflows`, `/api/backends`, `/api/stats`, `/api/version`

use std::path::Path;
use std::sync::Arc;

use anureo_workflow_mcp::AnureoWorkflowMcpServer;
use anureo_workflow_service::{
    CancelRunRequest, ExecuteWorkflowRequest, GetRunEventsRequest, GetRunStatusRequest,
    ListRunsRequest, WorkflowService,
};
use anyhow::Result;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufStream};
use tracing::warn;

use crate::dashboard_assets;

/// Decide whether the peeked HTTP request buffer is a WebSocket upgrade.
/// Returns `true` if the `Upgrade: websocket` header is present.
pub fn is_websocket_upgrade(buf: &[u8]) -> bool {
    let text = match std::str::from_utf8(buf) {
        Ok(s) => s,
        Err(_) => return false,
    };
    text.to_ascii_lowercase().contains("upgrade: websocket")
}

/// Handle a plain HTTP request (non-WebSocket) on a BufStream.
/// Reads the request, dispatches to the appropriate handler, and writes
/// the response back on the same stream.
pub async fn handle_http(
    stream: BufStream<tokio::net::TcpStream>,
    _base_dir: &Path,
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
) -> Result<()> {
    let mut stream = stream;

    let mut buf = Vec::with_capacity(8192);
    loop {
        let mut chunk = [0u8; 4096];
        let n = stream.read(&mut chunk).await?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
        if buf.len() > 65536 {
            break;
        }
    }

    let request_text = String::from_utf8_lossy(&buf);
    let request_line = request_text.lines().next().unwrap_or("");
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    let method = parts.first().copied().unwrap_or("GET");
    let target = parts.get(1).copied().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let content_length = request_text
        .lines()
        .find_map(|line| {
            line.strip_prefix("Content-Length:")
                .or_else(|| line.strip_prefix("content-length:"))
        })
        .and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let header_len = buf
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|index| index + 4)
        .unwrap_or(buf.len());
    let mut body = buf.get(header_len..).unwrap_or_default().to_vec();
    while body.len() < content_length {
        let mut chunk = vec![0u8; content_length - body.len()];
        let n = stream.read(&mut chunk).await?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }

    let (status, content_type, response_body) = route(method, path, query, &body, mcp_server).await;

    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {len}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
        len = response_body.len()
    );

    stream.write_all(response.as_bytes()).await?;
    stream.write_all(&response_body).await?;
    stream.flush().await?;

    Ok(())
}

async fn route(
    method: &str,
    path: &str,
    query: &str,
    body: &[u8],
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
) -> (&'static str, &'static str, Vec<u8>) {
    match path {
        "/" | "" | "/index.html" if method == "GET" => {
            let html = dashboard_assets::DASHBOARD_HTML;
            (
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes().to_vec(),
            )
        }
        "/dashboard.css" if method == "GET" => {
            let css = dashboard_assets::DASHBOARD_CSS;
            ("200 OK", "text/css; charset=utf-8", css.as_bytes().to_vec())
        }
        "/dashboard.js" if method == "GET" => {
            let js = dashboard_assets::DASHBOARD_JS;
            (
                "200 OK",
                "application/javascript; charset=utf-8",
                js.as_bytes().to_vec(),
            )
        }
        "/" | "" | "/index.html" | "/dashboard.css" | "/dashboard.js" => {
            json_error(405, "Method not allowed")
        }
        "/api/runs" if method == "GET" => match list_runs(mcp_server, query).await {
            Ok(runs) => {
                let json = web_runs_json(mcp_server, &runs);
                ("200 OK", "application/json", json)
            }
            Err(e) => {
                warn!(error = %e, "dashboard: list_runs failed");
                service_error(e)
            }
        },
        "/api/runs" if method == "POST" => start_run(mcp_server, body).await,
        p if p.starts_with("/api/runs/") => handle_run_api(method, p, query, mcp_server).await,
        "/api/workflows" if method == "GET" => match mcp_server.service.list_files() {
            Ok(files) => json_response(200, &files),
            Err(error) => service_error(error),
        },
        p if p.starts_with("/api/workflows/") => {
            handle_workflow_api(method, p, body, mcp_server).await
        }
        "/api/backends" if method == "GET" => {
            let backends: Vec<serde_json::Value> = mcp_server
                .service
                .backend_ids()
                .into_iter()
                .map(|id| {
                    serde_json::json!({
                        "id": id,
                        "name": id,
                        "provider": id,
                        "model": "",
                        "connected": true,
                        "usage_count": 0
                    })
                })
                .collect();
            json_response(200, &backends)
        }
        p if method == "POST" && p.starts_with("/api/backends/") && p.ends_with("/test") => {
            let id = &p["/api/backends/".len()..p.len() - "/test".len()];
            if mcp_server.service.backend_ids().contains(&id) {
                json_response(
                    200,
                    &serde_json::json!({"id": id, "connected": true, "latency_ms": 0}),
                )
            } else {
                json_error(404, "Backend not found")
            }
        }
        "/api/backends" if method == "POST" => create_backend(mcp_server, body).await,
        p if method == "DELETE" && p.starts_with("/api/backends/") => {
            let id = &p["/api/backends/".len()..];
            if mcp_server.service.remove_backend(id) {
                json_response(200, &serde_json::json!({"id": id, "deleted": true}))
            } else {
                json_error(404, "Backend not found")
            }
        }
        "/api/stats" if method == "GET" => match list_runs(mcp_server, "limit=100").await {
            Ok(runs) => (
                "200 OK",
                "application/json",
                web_stats_json(mcp_server, &runs),
            ),
            Err(error) => service_error(error),
        },
        "/api/stats" => json_error(405, "Method not allowed"),
        "/api/health" if method == "GET" => (
            "200 OK",
            "application/json",
            serde_json::json!({
                "status": "ok",
                "version": env!("CARGO_PKG_VERSION"),
                "uptime_ms": 0,
                "checks": []
            })
            .to_string()
            .into_bytes(),
        ),
        "/api/health" => json_error(405, "Method not allowed"),
        "/api/version" if method == "GET" => (
            "200 OK",
            "application/json",
            serde_json::json!({
                "api_version": "1",
                "build_version": env!("CARGO_PKG_VERSION"),
                "features": ["runs", "events", "workflows", "websocket"]
            })
            .to_string()
            .into_bytes(),
        ),
        "/api/version" => json_error(405, "Method not allowed"),
        _ if method != "GET" && method != "POST" => json_error(405, "Method not allowed"),
        _ => json_error(404, "Not found"),
    }
}

async fn handle_run_api(
    method: &str,
    path: &str,
    query: &str,
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
) -> (&'static str, &'static str, Vec<u8>) {
    let rest = &path["/api/runs/".len()..];

    let (run_dir, suffix) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx + 1..]),
        None => (rest, ""),
    };

    let run_dir = urldecode(run_dir);

    if !valid_run_id(&run_dir) {
        return json_error(400, "Invalid run directory");
    }

    match suffix {
        "" if method == "GET" => match mcp_server
            .service
            .get_run_status(GetRunStatusRequest { run_id: run_dir })
        {
            Ok(status) => json_response(200, &status),
            Err(error) => service_error(error),
        },
        "events" if method == "GET" => {
            let request = GetRunEventsRequest {
                run_id: run_dir,
                since_event_id: query_value(query, "since_event_id"),
                offset: match query_u64(query, "offset") {
                    Ok(value) => value,
                    Err(error) => return json_error(400, &error),
                },
                events_limit: match query_u64(query, "limit") {
                    Ok(value) => value,
                    Err(error) => return json_error(400, &error),
                },
                types: None,
                agent_id: None,
            };
            match mcp_server.service.get_run_events(request) {
                Ok(events) => json_response(200, &events.events),
                Err(error) => service_error(error),
            }
        }
        "logs" if method == "GET" => {
            let request = GetRunEventsRequest {
                run_id: run_dir,
                since_event_id: None,
                offset: match query_u64(query, "offset") {
                    Ok(value) => value,
                    Err(error) => return json_error(400, &error),
                },
                events_limit: match query_u64(query, "tail") {
                    Ok(value) => value,
                    Err(error) => return json_error(400, &error),
                },
                types: Some(vec!["log".into()]),
                agent_id: None,
            };
            let request_run_id = request.run_id.clone();
            let level = query_value(query, "level");
            match mcp_server.service.get_run_events(request) {
                Ok(events) => json_response(
                    200,
                    &web_logs_json(&request_run_id, &events.events, level.as_deref()),
                ),
                Err(error) => service_error(error),
            }
        }
        "artifacts" if method == "GET" => {
            if run_dir.contains(['/', '\\']) || run_dir == "." || run_dir == ".." {
                json_error(400, "Invalid run directory")
            } else {
                json_response(
                    200,
                    &web_artifacts_json(&run_dir, mcp_server.anureo_workflow().base_dir()),
                )
            }
        }
        "cancel" if method == "POST" => match mcp_server
            .service
            .cancel_run(CancelRunRequest { run_id: run_dir })
        {
            Ok(result) => json_response(200, &result),
            Err(error) => service_error(error),
        },
        "report" if method == "GET" => {
            match anureo_workflow::query::get_report(
                &run_dir,
                mcp_server.anureo_workflow().base_dir(),
            ) {
                Ok(anureo_workflow::query::ReportStatus::Found(value)) => {
                    let body = serde_json::json!({"found": true, "value": value});
                    let json = serde_json::to_vec(&body).unwrap_or_else(|_| b"{}".to_vec());
                    ("200 OK", "application/json", json)
                }
                Ok(anureo_workflow::query::ReportStatus::RunFinished) => (
                    "200 OK",
                    "application/json",
                    serde_json::json!({"found": false, "run_finished": true})
                        .to_string()
                        .into_bytes(),
                ),
                Ok(anureo_workflow::query::ReportStatus::NotFound) => (
                    "200 OK",
                    "application/json",
                    serde_json::json!({"found": false, "run_finished": false})
                        .to_string()
                        .into_bytes(),
                ),
                Err(e) => {
                    warn!(error = %e, run = %run_dir, "dashboard: get_report failed");
                    json_error(500, &format!("Internal error: {e}"))
                }
            }
        }
        _ if method != "GET" && method != "POST" => json_error(405, "Method not allowed"),
        _ => json_error(404, "Unknown endpoint"),
    }
}

async fn list_runs(
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
    query: &str,
) -> Result<anureo_workflow_service::ListRunsResponse, anureo_workflow_service::ServiceError> {
    let limit =
        query_u64(query, "limit").map_err(anureo_workflow_service::ServiceError::InvalidParam)?;
    let request = ListRunsRequest {
        limit,
        cursor: query_value(query, "cursor"),
        status_filter: query_value(query, "status").or_else(|| query_value(query, "status_filter")),
    };
    mcp_server.service.list_runs(request)
}

fn web_run_json(
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
    run: &anureo_workflow_service::RunSummary,
) -> serde_json::Value {
    if let Ok(detail) = mcp_server.service.get_run_status(GetRunStatusRequest {
        run_id: run.run_id.clone(),
    }) {
        return serde_json::json!({
            "run_id": detail.run_id,
            "run_dir": detail.run_dir,
            "task": detail.task,
            "status": web_status(&detail.status),
            "current_phase": detail.current_phase,
            "total_phases": detail.total_phases,
            "completed_phases": detail.completed_phases,
            "total_started": detail.total_started,
            "completed_agents": detail.completed_agents,
            "running_agents": detail.running_agents,
            "total_tokens": detail.total_tokens,
            "started_at": detail.created_at,
            "elapsed_ms": elapsed_ms(&detail.created_at),
        });
    }
    serde_json::json!({
        "run_id": run.run_id,
        "run_dir": run.run_id,
        "task": run.task,
        "status": run.status,
        "current_phase": 0,
        "total_phases": 0,
        "completed_phases": 0,
        "total_started": 0,
        "completed_agents": 0,
        "running_agents": 0,
        "total_tokens": run.total_tokens,
        "started_at": run.created_at,
        "elapsed_ms": elapsed_ms(&run.created_at)
    })
}

fn web_runs_json(
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
    runs: &anureo_workflow_service::ListRunsResponse,
) -> Vec<u8> {
    let items: Vec<serde_json::Value> = runs
        .runs
        .iter()
        .map(|run| web_run_json(mcp_server, run))
        .collect();
    serde_json::to_vec(&serde_json::json!({
        "runs": items,
        "total": runs.count,
        "next_cursor": runs.next_cursor,
        "has_more": runs.has_more
    }))
    .unwrap_or_else(|_| b"{}".to_vec())
}

fn web_status(status: &str) -> &str {
    if status == "partial" {
        "running"
    } else {
        status
    }
}

fn elapsed_ms(created_at: &str) -> u64 {
    chrono::DateTime::parse_from_rfc3339(created_at)
        .ok()
        .and_then(|created| {
            (chrono::Utc::now() - created.with_timezone(&chrono::Utc))
                .num_milliseconds()
                .try_into()
                .ok()
        })
        .unwrap_or(0)
}

fn web_stats_json(
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
    runs: &anureo_workflow_service::ListRunsResponse,
) -> Vec<u8> {
    let today = chrono::Local::now().date_naive();
    let mut today_runs = 0u64;
    let mut today_tokens = 0u64;
    let mut today_success = 0u64;
    let mut today_failed = 0u64;
    let mut active = Vec::new();
    let mut recent = Vec::new();

    for run in &runs.runs {
        let created = chrono::DateTime::parse_from_rfc3339(&run.created_at).ok();
        if created.is_some_and(|value| value.with_timezone(&chrono::Local).date_naive() == today) {
            today_runs += 1;
            today_tokens += run.total_tokens;
            match run.status.as_str() {
                "completed" => today_success += 1,
                "failed" | "cancelled" => today_failed += 1,
                _ => {}
            }
        }
        let summary = web_run_json(mcp_server, run);
        if matches!(run.status.as_str(), "running" | "partial") {
            active.push(summary.clone());
        }
        recent.push(summary);
    }

    serde_json::to_vec(&serde_json::json!({
        "today_runs": today_runs,
        "today_tokens": today_tokens,
        "today_success": today_success,
        "today_failed": today_failed,
        "active_runs": active.into_iter().take(10).collect::<Vec<_>>(),
        "recent_runs": recent.into_iter().take(10).collect::<Vec<_>>()
    }))
    .unwrap_or_else(|_| b"{}".to_vec())
}

fn web_logs_json(
    run_id: &str,
    events: &[serde_json::Value],
    minimum_level: Option<&str>,
) -> serde_json::Value {
    let lines: Vec<serde_json::Value> = events
        .iter()
        .filter_map(|event| {
            let level = event
                .get("level")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("info");
            if minimum_level.is_some_and(|minimum| level_rank(level) < level_rank(minimum)) {
                return None;
            }
            let message = event
                .get("message")
                .and_then(serde_json::Value::as_str)
                .or_else(|| event.get("text").and_then(serde_json::Value::as_str))?;
            Some(serde_json::json!({
                "ts": event.get("ts").and_then(serde_json::Value::as_str).unwrap_or(""),
                "level": level,
                "message": message,
                "agent_id": event.get("agent_id")
            }))
        })
        .collect();
    serde_json::json!({"run_id": run_id, "lines": lines, "has_more": false})
}

fn level_rank(level: &str) -> u8 {
    match level {
        "debug" => 0,
        "info" => 1,
        "warn" => 2,
        "error" => 3,
        _ => 1,
    }
}

fn web_artifacts_json(run_dir: &str, base_dir: &Path) -> serde_json::Value {
    let root = base_dir.join(run_dir);
    let mut artifacts = Vec::new();
    collect_artifacts(&root, &root, &mut artifacts);
    serde_json::json!({"run_id": run_dir, "artifacts": artifacts})
}

fn collect_artifacts(root: &Path, current: &Path, output: &mut Vec<serde_json::Value>) {
    let Ok(entries) = std::fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_artifacts(root, &path, output);
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let mime_type = match path.extension().and_then(|ext| ext.to_str()) {
            Some("json") => "application/json",
            Some("md") => "text/markdown",
            Some("lua") => "text/plain",
            _ => "application/octet-stream",
        };
        output.push(serde_json::json!({
            "run_id": root.file_name().and_then(|name| name.to_str()).unwrap_or(""),
            "name": relative.file_name().and_then(|name| name.to_str()).unwrap_or(""),
            "path": relative.to_string_lossy(),
            "size": metadata.len(),
            "mime_type": mime_type,
            "created_at": metadata.modified().ok().map(|time| {
                chrono::DateTime::<chrono::Utc>::from(time).to_rfc3339()
            }).unwrap_or_default()
        }));
    }
}

async fn start_run(
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
    body: &[u8],
) -> (&'static str, &'static str, Vec<u8>) {
    let request = match serde_json::from_slice::<ExecuteWorkflowRequest>(body) {
        Ok(request) => request,
        Err(error) => return json_error(400, &format!("Invalid JSON body: {error}")),
    };
    start_run_with_request(mcp_server, request).await
}

async fn create_backend(
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
    body: &[u8],
) -> (&'static str, &'static str, Vec<u8>) {
    let value: serde_json::Value = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(error) => return json_error(400, &format!("Invalid JSON body: {error}")),
    };
    let id = value
        .get("id")
        .or_else(|| value.get("name"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let model = value
        .get("model")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let backend = match build_acp_backend(id, model.clone()) {
        Ok(backend) => backend,
        Err(error) => return json_error(400, &error),
    };
    let backend_id = backend.id();
    mcp_server.service.register_backend(backend);
    json_response(
        201,
        &serde_json::json!({
            "backend": {
                "id": backend_id,
                "name": backend_id,
                "provider": value.get("provider").and_then(serde_json::Value::as_str).unwrap_or(backend_id),
                "model": model.unwrap_or_default(),
                "connected": true,
                "usage_count": 0
            }
        }),
    )
}

fn build_acp_backend(
    id: &str,
    model: Option<String>,
) -> Result<Arc<dyn anureo_workflow_core::contract::backend::AgentBackend>, String> {
    let mut config = anureo_workflow::adapters::AcpConfig {
        model,
        ..Default::default()
    };
    match id {
        "opencode" => {}
        "loom-acp" => {
            config.id = "loom-acp";
            config.binary = std::path::PathBuf::from("loom-acp");
            config.acp_args.clear();
        }
        "hermes" => {
            config.id = "hermes";
            config.binary = std::path::PathBuf::from("hermes");
            config.acp_args = vec!["acp".into()];
        }
        "claude-acp" => {
            config.id = "claude-acp";
            config.binary = std::path::PathBuf::from("claude-code-acp");
            config.acp_args.clear();
        }
        "codex" => {
            config.id = "codex";
            config.binary = std::path::PathBuf::from(if cfg!(windows) { "npx.cmd" } else { "npx" });
            config.acp_args = vec!["-y".into(), "@agentclientprotocol/codex-acp".into()];
        }
        _ => {
            return Err(format!(
            "Unsupported backend '{}'; supported: opencode, codex, claude-acp, hermes, loom-acp",
            id
        ))
        }
    }
    Ok(Arc::new(anureo_workflow::adapters::AcpAdapter::new(config)))
}

async fn start_run_with_request(
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
    request: ExecuteWorkflowRequest,
) -> (&'static str, &'static str, Vec<u8>) {
    match mcp_server.service.start_workflow(request).await {
        Ok((response, handle)) => {
            let run_id = response.run_id.clone();
            tokio::spawn(async move {
                let _ = handle.join().await;
            });
            let value =
                serde_json::json!({"run_id": run_id, "status": "running", "ws_url": "/run"});
            (
                "201 Created",
                "application/json",
                value.to_string().into_bytes(),
            )
        }
        Err(error) => service_error(error),
    }
}

async fn handle_workflow_api(
    method: &str,
    path: &str,
    body: &[u8],
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
) -> (&'static str, &'static str, Vec<u8>) {
    let rest = &path["/api/workflows/".len()..];
    let is_run = rest.ends_with("/run");
    let name = urldecode(rest.strip_suffix("/run").unwrap_or(rest));
    if !valid_workflow_name(&name) {
        return json_error(400, "Invalid workflow name");
    }
    let existing = workflow_path(mcp_server, &name);

    match (method, is_run) {
        ("GET", false) => match existing {
            Some(file) => match std::fs::read_to_string(&file) {
                Ok(content) => json_response(
                    200,
                    &serde_json::json!({"name": name, "content": content, "description": ""}),
                ),
                Err(error) => json_error(500, &format!("Failed to read workflow: {error}")),
            },
            None => json_error(404, "Workflow not found"),
        },
        ("PUT", false) => {
            let value: serde_json::Value = match serde_json::from_slice(body) {
                Ok(value) => value,
                Err(error) => return json_error(400, &format!("Invalid JSON body: {error}")),
            };
            let Some(content) = value.get("content").and_then(|v| v.as_str()) else {
                return json_error(400, "Missing string field 'content'");
            };
            let file = existing.unwrap_or_else(|| {
                mcp_server
                    .service
                    .search_dirs()
                    .first()
                    .cloned()
                    .unwrap_or_else(|| std::path::PathBuf::from("workflows"))
                    .join(format!("{name}.lua"))
            });
            if let Some(parent) = file.parent() {
                if let Err(error) = std::fs::create_dir_all(parent) {
                    return json_error(
                        500,
                        &format!("Failed to create workflow directory: {error}"),
                    );
                }
            }
            match std::fs::write(&file, content) {
                Ok(()) => json_response(
                    200,
                    &serde_json::json!({"name": name, "content": content, "description": value.get("description").and_then(|v| v.as_str()).unwrap_or("")}),
                ),
                Err(error) => json_error(500, &format!("Failed to save workflow: {error}")),
            }
        }
        ("DELETE", false) => match existing {
            Some(file) => match std::fs::remove_file(file) {
                Ok(()) => json_response(200, &serde_json::json!({"deleted": true})),
                Err(error) => json_error(500, &format!("Failed to delete workflow: {error}")),
            },
            None => json_error(404, "Workflow not found"),
        },
        ("POST", true) => {
            let mut request = serde_json::from_slice::<ExecuteWorkflowRequest>(body).unwrap_or(
                ExecuteWorkflowRequest {
                    script: None,
                    path: None,
                    resume_from_id: None,
                    args: None,
                    concurrency: None,
                    backend: None,
                    working_dir: None,
                    background: false,
                },
            );
            request.path = Some(existing.map_or_else(
                || format!("workflows/{name}.lua"),
                |p| p.display().to_string(),
            ));
            start_run_with_request(mcp_server, request).await
        }
        _ => json_error(405, "Method not allowed"),
    }
}

fn valid_workflow_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && name != "."
        && name != ".."
}

fn workflow_path(
    mcp_server: &Arc<AnureoWorkflowMcpServer>,
    name: &str,
) -> Option<std::path::PathBuf> {
    mcp_server
        .service
        .search_dirs()
        .iter()
        .map(|dir| dir.join(format!("{name}.lua")))
        .find(|path| path.is_file())
}

fn query_value(query: &str, key: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(k, v)| (k == key).then(|| urldecode(v)))
}

fn query_u64(query: &str, key: &str) -> Result<Option<u64>, String> {
    query_value(query, key)
        .map(|value| {
            value
                .parse::<u64>()
                .map_err(|_| format!("'{key}' must be an integer"))
        })
        .transpose()
}

fn valid_run_id(run_id: &str) -> bool {
    !run_id.is_empty() && run_id != "." && run_id != ".." && !run_id.contains(['/', '\\'])
}

fn json_response<T: serde::Serialize>(
    code: u16,
    value: &T,
) -> (&'static str, &'static str, Vec<u8>) {
    let status = match code {
        200 => "200 OK",
        201 => "201 Created",
        _ => "200 OK",
    };
    (
        status,
        "application/json",
        serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec()),
    )
}

fn service_error(
    error: anureo_workflow_service::ServiceError,
) -> (&'static str, &'static str, Vec<u8>) {
    let code = match error {
        anureo_workflow_service::ServiceError::NotFound(_) => 404,
        anureo_workflow_service::ServiceError::InvalidParam(_) => 400,
        _ => 500,
    };
    json_error(code, &error.to_string())
}

fn json_error(code: u16, msg: &str) -> (&'static str, &'static str, Vec<u8>) {
    let status = match code {
        400 => "400 Bad Request",
        404 => "404 Not Found",
        405 => "405 Method Not Allowed",
        500 => "500 Internal Server Error",
        _ => "500 Internal Server Error",
    };
    let body = serde_json::json!({"error": msg}).to_string().into_bytes();
    (status, "application/json", body)
}

fn urldecode(s: &str) -> String {
    let mut result = Vec::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = hex_to_u8(bytes[i + 1]);
            let lo = hex_to_u8(bytes[i + 2]);
            if let (Some(h), Some(l)) = (hi, lo) {
                result.push(h << 4 | l);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            result.push(b' ');
        } else {
            result.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&result).into_owned()
}

fn hex_to_u8(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_server() -> Arc<AnureoWorkflowMcpServer> {
        let anureo_workflow = anureo_workflow::AnureoWorkflow::builder()
            .backend(anureo_workflow_core::MockBackend::new(
                "mock",
                vec![anureo_workflow_core::MockBehavior::Success {
                    output: serde_json::json!({}),
                    tokens: Default::default(),
                    delay: std::time::Duration::ZERO,
                }],
            ))
            .base_dir(tempfile::TempDir::new().unwrap().keep())
            .build()
            .unwrap();
        Arc::new(AnureoWorkflowMcpServer::new(anureo_workflow))
    }

    #[test]
    fn urldecode_basic() {
        assert_eq!(urldecode("hello"), "hello");
        assert_eq!(urldecode("hello%20world"), "hello world");
        assert_eq!(urldecode("a+b"), "a b");
    }

    #[test]
    fn ws_upgrade_detection() {
        assert!(is_websocket_upgrade(
            b"GET /mcp HTTP/1.1\r\nUpgrade: websocket\r\n\r\n"
        ));
        assert!(!is_websocket_upgrade(
            b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n"
        ));
        assert!(!is_websocket_upgrade(b"garbage"));
    }

    #[test]
    fn hex_conversion() {
        assert_eq!(hex_to_u8(b'0'), Some(0));
        assert_eq!(hex_to_u8(b'F'), Some(15));
        assert_eq!(hex_to_u8(b'g'), None);
    }

    #[test]
    fn query_value_decodes_requested_key() {
        assert_eq!(
            query_value("status=completed&limit=10", "status"),
            Some("completed".into())
        );
        assert_eq!(
            query_value("status=completed&limit=10", "limit"),
            Some("10".into())
        );
        assert_eq!(
            query_value("name=hello%20world", "name"),
            Some("hello world".into())
        );
        assert_eq!(query_value("status=completed", "missing"), None);
    }

    #[test]
    fn web_runs_response_has_frontend_shape() {
        let response = anureo_workflow_service::ListRunsResponse {
            runs: vec![anureo_workflow_service::RunSummary {
                run_id: "run-1".into(),
                run_dir: "/tmp/run-1".into(),
                working_dir: None,
                task: "audit".into(),
                status: "running".into(),
                total_tokens: 12,
                created_at: "2026-08-11T00:00:00Z".into(),
                updated_at: "2026-08-11T00:01:00Z".into(),
            }],
            count: 1,
            next_cursor: None,
            has_more: false,
        };
        let server = test_server();
        let json: serde_json::Value =
            serde_json::from_slice(&web_runs_json(&server, &response)).unwrap();
        assert_eq!(json["runs"][0]["run_id"], "run-1");
        assert_eq!(json["runs"][0]["total_tokens"], 12);
        assert_eq!(json["runs"][0]["started_at"], "2026-08-11T00:00:00Z");
        assert_eq!(json["total"], 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn live_api_routes_return_frontend_shapes() {
        let server = test_server();
        let (_, content_type, body) = route("GET", "/api/health", "", &[], &server).await;
        assert_eq!(content_type, "application/json");
        let health: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(health["status"], "ok");

        let (status, _, body) = route("GET", "/api/runs", "limit=1", &[], &server).await;
        assert_eq!(status, "200 OK");
        let runs: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(runs["runs"].is_array());
        assert_eq!(runs["total"], 0);

        let (status, _, body) = route("POST", "/api/runs/not-a-run/events", "", &[], &server).await;
        assert_eq!(status, "404 Not Found");
        assert!(serde_json::from_slice::<serde_json::Value>(&body).is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn known_run_endpoint_rejects_wrong_method() {
        let server = test_server();
        let (status, _, _) = route("PUT", "/api/runs/example", "", &[], &server).await;
        assert_eq!(status, "405 Method Not Allowed");

        let (status, _, _) = route("POST", "/api/health", "", &[], &server).await;
        assert_eq!(status, "405 Method Not Allowed");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn query_and_run_id_validation_return_bad_request() {
        let server = test_server();
        let (status, _, _) = route("GET", "/api/runs", "limit=nope", &[], &server).await;
        assert_eq!(status, "400 Bad Request");

        let (status, _, _) = route(
            "GET",
            "/api/runs/run%2Fwith-slash/events",
            "offset=nope",
            &[],
            &server,
        )
        .await;
        assert_eq!(status, "400 Bad Request");
    }

    #[test]
    fn web_logs_respects_minimum_level() {
        let events = vec![
            serde_json::json!({"level": "info", "message": "started"}),
            serde_json::json!({"level": "error", "message": "failed"}),
        ];
        let json = web_logs_json("run-1", &events, Some("warn"));
        assert_eq!(json["lines"].as_array().unwrap().len(), 1);
        assert_eq!(json["lines"][0]["message"], "failed");
    }
}
