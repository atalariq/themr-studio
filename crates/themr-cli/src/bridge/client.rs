//! The agent side: what `themr mcp --bridge` uses to reach a running bridge.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Deserialize;
use serde_json::Value;
use themr_engine::live::{Proposal, RoomState, TokenNote};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::http::find_double_crlf;
use super::validate_token;
use crate::tools::ToolError;

/// A local process answers in milliseconds; a hung one must not hang the agent.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// Minimal localhost-only HTTP/1.1 client so `themr mcp --bridge ...` can talk
/// to a running `themr bridge` without pulling in an HTTP client crate.
#[derive(Clone, Debug)]
pub struct BridgeClient {
    host: String,
    port: u16,
    token: String,
    agent: String,
    /// The active palette this agent last read; a proposal is a change to it.
    seen: Arc<Mutex<Option<Value>>>,
}

impl BridgeClient {
    pub fn new(url: &str, token: String, agent: String) -> Result<Self, ToolError> {
        let token = validate_token("bridge token", token)?;
        let trimmed = url.trim().trim_end_matches('/');
        let rest = trimmed
            .strip_prefix("http://")
            .ok_or_else(|| ToolError::new("bridge URL must start with http://"))?;
        let authority = rest.split('/').next().unwrap_or(rest);
        let (host, port_str) = authority.rsplit_once(':').ok_or_else(|| {
            ToolError::new("bridge URL must include a port (e.g. http://127.0.0.1:4321)")
        })?;
        if host != "127.0.0.1" && host != "localhost" {
            return Err(ToolError::new(
                "bridge client only connects to localhost (127.0.0.1 or localhost)",
            ));
        }
        let port: u16 = port_str
            .parse()
            .map_err(|_| ToolError::new(format!("invalid bridge port: {port_str}")))?;
        Ok(Self {
            host: host.to_string(),
            port,
            token,
            agent: if agent.trim().is_empty() {
                "mcp-agent".to_string()
            } else {
                agent.trim().to_string()
            },
            seen: Arc::default(),
        })
    }

    pub fn agent_name(&self) -> &str {
        &self.agent
    }

    pub(super) async fn request_json<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<T, ToolError> {
        tokio::time::timeout(REQUEST_TIMEOUT, self.exchange(method, path, body))
            .await
            .map_err(|_| {
                ToolError::internal(format!(
                    "the bridge at http://{}:{} did not answer in {} seconds",
                    self.host,
                    self.port,
                    REQUEST_TIMEOUT.as_secs()
                ))
            })?
    }

    async fn exchange<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<T, ToolError> {
        let mut stream = TcpStream::connect((self.host.as_str(), self.port))
            .await
            .map_err(|e| {
                ToolError::internal(format!(
                    "cannot reach bridge at http://{}:{}: {e}",
                    self.host, self.port
                ))
            })?;

        let body_bytes = match body {
            Some(v) => serde_json::to_vec(v)
                .map_err(|e| ToolError::internal(format!("cannot encode request: {e}")))?,
            None => Vec::new(),
        };

        let head = format!(
            "{method} {path} HTTP/1.1\r\nHost: {}:{}\r\nX-Themr-Token: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            self.host,
            self.port,
            self.token,
            body_bytes.len()
        );
        stream
            .write_all(head.as_bytes())
            .await
            .map_err(|e| ToolError::internal(format!("bridge write failed: {e}")))?;
        if !body_bytes.is_empty() {
            stream
                .write_all(&body_bytes)
                .await
                .map_err(|e| ToolError::internal(format!("bridge body write failed: {e}")))?;
        }
        stream
            .flush()
            .await
            .map_err(|e| ToolError::internal(format!("bridge flush failed: {e}")))?;

        let mut response = Vec::new();
        stream
            .read_to_end(&mut response)
            .await
            .map_err(|e| ToolError::internal(format!("bridge read failed: {e}")))?;

        let split = find_double_crlf(&response)
            .ok_or_else(|| ToolError::internal("malformed HTTP response from bridge"))?;
        let head_text = std::str::from_utf8(&response[..split])
            .map_err(|_| ToolError::internal("non-utf8 response header from bridge"))?;
        let status_line = head_text.lines().next().unwrap_or("");
        let status_code: u16 = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(500);
        let payload = &response[split + 4..];

        if !(200..300).contains(&status_code) {
            let msg = serde_json::from_slice::<Value>(payload)
                .ok()
                .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(String::from))
                .unwrap_or_else(|| format!("bridge returned HTTP {status_code}"));
            return Err(if status_code >= 500 {
                ToolError::internal(msg)
            } else {
                ToolError::new(msg)
            });
        }

        serde_json::from_slice(payload)
            .map_err(|e| ToolError::internal(format!("cannot decode bridge JSON: {e}")))
    }

    pub async fn get_state(&self) -> Result<RoomState, ToolError> {
        let _ = self
            .request_json::<Value>(
                "POST",
                "/api/presence",
                Some(&serde_json::json!({ "agent": self.agent, "role": "mcp" })),
            )
            .await;
        let state: RoomState = self.request_json("GET", "/api/state", None).await?;
        if let Ok(mut seen) = self.seen.lock() {
            *seen = Some(state.active_palette.clone());
        }
        Ok(state)
    }

    pub async fn propose_palette(
        &self,
        title: String,
        rationale: String,
        palette: Value,
        direct: bool,
    ) -> Result<Proposal, ToolError> {
        let base = self.seen.lock().ok().and_then(|seen| seen.clone());
        self.request_json(
            "POST",
            "/api/proposals",
            Some(&serde_json::json!({
                "agent": self.agent,
                "title": title,
                "rationale": rationale,
                "palette": palette,
                "basePalette": base,
                "direct": direct,
            })),
        )
        .await
    }

    pub async fn add_note(&self, primitive: String, note: String) -> Result<TokenNote, ToolError> {
        self.request_json(
            "POST",
            "/api/notes",
            Some(&serde_json::json!({
                "agent": self.agent,
                "primitive": primitive,
                "note": note,
            })),
        )
        .await
    }

    pub async fn set_compare(&self, compare_list: Vec<String>) -> Result<Value, ToolError> {
        self.request_json(
            "POST",
            "/api/compare",
            Some(&serde_json::json!({
                "agent": self.agent,
                "compareList": compare_list,
            })),
        )
        .await
    }
}
