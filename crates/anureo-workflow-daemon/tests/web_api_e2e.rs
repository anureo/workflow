//! End-to-end coverage for the HTTP API consumed by the Web dashboard.
//!
//! These tests start the real daemon TCP accept loop and make raw HTTP
//! requests over a socket. They intentionally do not skip when the server or
//! an endpoint is unavailable.

use std::time::Duration;

use anureo_workflow_core::{MockBackend, MockBehavior};
use serde_json::Value;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

struct TestDaemon {
    addr: std::net::SocketAddr,
    task: tokio::task::JoinHandle<anyhow::Result<()>>,
    _home: TempDir,
    _base_dir: TempDir,
}

impl TestDaemon {
    async fn start() -> Self {
        let home = tempfile::tempdir().expect("create isolated ANUREO_WORKFLOW_HOME");
        let base_dir = tempfile::tempdir().expect("create isolated run directory");
        std::env::set_var("ANUREO_WORKFLOW_HOME", home.path());

        let backend = MockBackend::new(
            "mock",
            vec![MockBehavior::Success {
                output: serde_json::json!({}),
                tokens: Default::default(),
                delay: Duration::ZERO,
            }],
        );
        let anureo_workflow = anureo_workflow::AnureoWorkflow::builder()
            .backend(backend)
            .base_dir(base_dir.path())
            .build()
            .expect("build test daemon");
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind test daemon");
        let addr = listener.local_addr().expect("read test daemon address");
        let task = tokio::spawn(anureo_workflow_daemon::serve(anureo_workflow, listener));

        let daemon = Self {
            addr,
            task,
            _home: home,
            _base_dir: base_dir,
        };
        daemon.wait_until_ready().await;
        daemon
    }

    async fn wait_until_ready(&self) {
        for _ in 0..50 {
            if let Ok(response) = request(self.addr, "GET", "/api/health", &[]).await {
                if response.status == 200 {
                    return;
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("test daemon did not become ready at {}", self.addr);
    }
}

impl Drop for TestDaemon {
    fn drop(&mut self) {
        self.task.abort();
        anureo_workflow_daemon::process::remove();
    }
}

struct Response {
    status: u16,
    body: Vec<u8>,
}

async fn request(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    body: &[u8],
) -> anyhow::Result<Response> {
    let mut stream = TcpStream::connect(addr).await?;
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(request.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.shutdown().await?;

    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).await?;
    let separator = bytes
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| anyhow::anyhow!("HTTP response has no header separator"))?;
    let headers = std::str::from_utf8(&bytes[..separator])?;
    let status = headers
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("HTTP response has no status"))?
        .parse()?;
    Ok(Response {
        status,
        body: bytes[separator + 4..].to_vec(),
    })
}

fn json(response: Response) -> Value {
    serde_json::from_slice(&response.body).expect("endpoint returns valid JSON")
}

fn assert_json_endpoint(response: Response) -> Value {
    assert_eq!(response.status, 200);
    json(response)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn web_dashboard_api_contract_over_real_tcp() {
    let daemon = TestDaemon::start().await;

    let health = assert_json_endpoint(
        request(daemon.addr, "GET", "/api/health", &[])
            .await
            .unwrap(),
    );
    assert_eq!(health["status"], "ok");

    let version = assert_json_endpoint(
        request(daemon.addr, "GET", "/api/version", &[])
            .await
            .unwrap(),
    );
    assert!(version["api_version"].is_string());
    assert!(version["build_version"].is_string());

    let stats = assert_json_endpoint(
        request(daemon.addr, "GET", "/api/stats", &[])
            .await
            .unwrap(),
    );
    assert!(stats.is_object());

    let runs = assert_json_endpoint(
        request(daemon.addr, "GET", "/api/runs?limit=1", &[])
            .await
            .unwrap(),
    );
    assert!(runs["runs"].is_array());
    assert_eq!(runs["total"], 0);

    let workflows = assert_json_endpoint(
        request(daemon.addr, "GET", "/api/workflows", &[])
            .await
            .unwrap(),
    );
    assert!(workflows.is_array());

    let backends = assert_json_endpoint(
        request(daemon.addr, "GET", "/api/backends", &[])
            .await
            .unwrap(),
    );
    assert!(backends
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["id"] == "mock"));

    let bad_query = request(daemon.addr, "GET", "/api/runs?limit=not-a-number", &[])
        .await
        .unwrap();
    assert_eq!(bad_query.status, 400);
    assert!(json(bad_query)["error"].is_string());

    let invalid_events = request(
        daemon.addr,
        "GET",
        "/api/runs/run%2Fwith-slash/events?offset=not-a-number",
        &[],
    )
    .await
    .unwrap();
    assert_eq!(invalid_events.status, 400);
    assert!(json(invalid_events)["error"].is_string());

    let wrong_method = request(daemon.addr, "POST", "/api/health", b"{}")
        .await
        .unwrap();
    assert_eq!(wrong_method.status, 405);
    assert!(json(wrong_method)["error"].is_string());
}
