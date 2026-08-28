//! Daemon auto-start: spawn a daemon child process when none is running.

use std::time::Duration;

use anyhow::{bail, Context, Result};
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{debug, warn};

use crate::process;

/// Default port for the daemon.
pub const DEFAULT_PORT: u16 = 7878;

/// Discover a running daemon, or auto-start one.
///
/// Returns the daemon's address (`"host:port"`) on success.
pub async fn discover_or_autostart() -> Result<String> {
    if let Some(addr) = process::discover()? {
        if try_connect(&addr).await.is_ok() {
            debug!(%addr, "discovered running daemon");
            return Ok(addr);
        }
        warn!("stale daemon PID file, removing");
        process::remove();
    }
    // Serialize the check-then-spawn sequence across separate MCP clients.
    // Re-check after acquiring the lock because another process may have
    // completed startup while we were waiting.
    loop {
        if let Some(lock) = process::try_acquire_start_lock()? {
            let result = async {
                if let Some(addr) = process::discover()? {
                    if try_connect(&addr).await.is_ok() {
                        return Ok(addr);
                    }
                    process::remove();
                }
                autostart().await
            }
            .await;
            drop(lock);
            return result;
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
        if let Some(addr) = process::discover()? {
            if try_connect(&addr).await.is_ok() {
                return Ok(addr);
            }
        }
    }
}

/// Spawn `anureo-workflow daemon` as a child, then poll until it's reachable.
async fn autostart() -> Result<String> {
    let port = std::env::var("ANUREO_WORKFLOW_DAEMON_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let addr = format!("127.0.0.1:{port}");

    let exe = std::env::current_exe()?;
    debug!(exe = %exe.display(), port, "auto-starting daemon");

    let mut cmd = std::process::Command::new(&exe);
    cmd.arg("daemon")
        .arg("start")
        .arg("--port")
        .arg(port.to_string())
        .arg("--foreground");

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
    }

    let log_path = process::pid_file_path()
        .parent()
        .context("daemon PID path has no parent")?
        .join("daemon.log");
    let log_file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .with_context(|| format!("open daemon log {:?}", log_path))?;

    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(log_file.try_clone()?))
        .stderr(std::process::Stdio::from(log_file));

    let mut child = cmd.spawn()?;

    // Poll with backoff: total ~10s
    let mut delay = 50u64;
    for i in 0..40 {
        tokio::time::sleep(Duration::from_millis(delay)).await;
        if let Some(status) = child.try_wait()? {
            bail!(
                "daemon exited before becoming ready: {status}; see {}",
                log_path.display()
            );
        }
        match try_connect(&addr).await {
            Ok(()) => {
                debug!(%addr, attempts = i, "daemon is reachable");
                return Ok(addr);
            }
            Err(_) if i < 39 => {
                delay = (delay + 50).min(500);
            }
            Err(e) => {
                warn!(error = %e, "daemon connect failed on final attempt");
            }
        }
    }
    bail!("daemon failed to start within 10s")
}

/// Perform a real MCP initialize handshake against the MCP endpoint.
///
/// A raw TCP or WebSocket probe is not sufficient here: the daemon can accept
/// the connection before the MCP service is ready. The stdio proxy will only
/// be useful to a client after the MCP initialize request receives a response.
async fn try_connect(addr: &str) -> Result<()> {
    let url = format!("ws://{addr}/mcp");
    let (mut ws, _response) =
        tokio::time::timeout(Duration::from_millis(750), connect_async(&url)).await??;

    ws.send(Message::Text(
        json!({
            "jsonrpc": "2.0",
            "id": 0,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "anureo-workflow-readiness-probe", "version": env!("CARGO_PKG_VERSION")}
            }
        })
        .to_string()
        .into(),
    ))
    .await?;
    ws.flush().await?;

    let response = tokio::time::timeout(Duration::from_millis(750), async {
        while let Some(message) = ws.next().await {
            let message = message?;
            let value = match message {
                Message::Text(text) => serde_json::from_str::<Value>(text.as_str())?,
                Message::Binary(data) => serde_json::from_slice::<Value>(&data)?,
                _ => continue,
            };
            if value.get("id") == Some(&json!(0)) {
                return Ok::<Value, anyhow::Error>(value);
            }
        }
        bail!("MCP endpoint closed before initialize response")
    })
    .await??;

    if let Some(error) = response.get("error") {
        bail!("MCP initialize failed: {error}");
    }
    if response.get("result").is_none() {
        bail!("MCP initialize response had neither result nor error: {response}");
    }

    ws.send(Message::Text(
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
            .to_string()
            .into(),
    ))
    .await?;
    ws.flush().await?;
    // Complete the probe with a WebSocket close frame so the daemon observes
    // a normal short-lived connection rather than an unfinished handshake.
    let _ = ws.close(None).await;
    Ok(())
}
