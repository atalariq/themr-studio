//! Localhost-only HTTP/1.1 + SSE bridge for live collaboration between
//! `themr-studio` in the browser and one or more local MCP/CLI agents.
//!
//! Security & protocol invariants:
//! - Separate `owner_token` (Studio browser) and `agent_token` (MCP/CLI agents):
//!   agents receive `403 Forbidden` on owner-only routes (`POST /api/state`,
//!   `POST /api/proposals/resolve`).
//! - Pre-body authentication, strict HTTP/1.1 framing (rejects `Transfer-Encoding`
//!   and invalid/duplicate `Content-Length`), bounded read/write deadlines, and
//!   a connection cap (`64`).
//! - `?token=` query auth is accepted ONLY on `GET /events`; `/api/*` requires
//!   the `X-Themr-Token` header.
//! - Atomic `--file` writes use exclusive `create_new` (`0o600` on Unix) sibling
//!   temp files and complete BEFORE mutating in-memory room state or broadcasting.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use themr_engine::{DEFAULT_PRESET, PrimitiveKey, audit, from_native_json, preset, to_native_json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{RwLock, Semaphore, broadcast};

use crate::tools::{ToolError, native_value};

const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
const MAX_CONCURRENT_CONNECTIONS: usize = 64;
const READ_TIMEOUT: Duration = Duration::from_secs(10);
const SSE_WRITE_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthRole {
    Owner,
    Agent,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AgentPresence {
    pub name: String,
    pub role: String,
    pub last_seen_epoch: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    pub id: String,
    pub agent: String,
    pub title: String,
    pub rationale: String,
    pub palette: Value,
    pub failures_before: usize,
    pub failures_after: usize,
    pub direct: bool,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TokenNote {
    pub id: String,
    pub agent: String,
    pub primitive: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RoomState {
    pub active_palette: Value,
    pub wip_names: Vec<String>,
    pub compare_list: Vec<String>,
    pub agents: Vec<AgentPresence>,
    pub proposals: Vec<Proposal>,
    pub notes: Vec<TokenNote>,
    pub allow_direct_edit: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BridgeEvent {
    StateUpdated {
        state: RoomState,
    },
    PresenceUpdated {
        agents: Vec<AgentPresence>,
    },
    ProposalAdded {
        proposal: Proposal,
    },
    ProposalResolved {
        id: String,
        status: String,
    },
    DirectEdit {
        agent: String,
        title: String,
        palette: Value,
    },
    NoteAdded {
        note: TokenNote,
    },
    CompareUpdated {
        compare_list: Vec<String>,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStateRequest {
    #[serde(default)]
    pub active_palette: Option<Value>,
    #[serde(default)]
    pub wip_names: Option<Vec<String>>,
    #[serde(default)]
    pub compare_list: Option<Vec<String>>,
    #[serde(default)]
    pub allow_direct_edit: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresenceRequest {
    pub agent: String,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitProposalRequest {
    pub agent: String,
    pub title: String,
    #[serde(default)]
    pub rationale: Option<String>,
    pub palette: Value,
    #[serde(default)]
    pub direct: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveProposalRequest {
    pub id: String,
    /// `"accept"` or `"dismiss"`.
    pub action: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddNoteRequest {
    pub agent: String,
    pub primitive: String,
    pub note: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetCompareRequest {
    #[serde(default)]
    pub agent: Option<String>,
    pub compare_list: Vec<String>,
}

struct BridgeInner {
    owner_token: String,
    agent_token: String,
    file: Option<PathBuf>,
    state: RwLock<RoomState>,
    next_seq: std::sync::atomic::AtomicU64,
    tx: broadcast::Sender<String>,
}

impl BridgeInner {
    fn next_id(&self, prefix: &str) -> String {
        let seq = self
            .next_seq
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            + 1;
        format!("{prefix}-{seq}")
    }

    fn emit(&self, event: &BridgeEvent) {
        if let Ok(json) = serde_json::to_string(event) {
            let _ = self.tx.send(json);
        }
    }

    fn write_file_if_configured(&self, palette: &themr_engine::Palette) -> Result<(), String> {
        let Some(path) = &self.file else {
            return Ok(());
        };
        write_atomic(path, &to_native_json(palette))
    }
}

/// Symlink-safe exclusive atomic file write in the same directory as `path`.
fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    if parent != Path::new(".") {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create parent dir for {}: {e}", path.display()))?;
    }
    let stem = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("palette.json");
    let pid = std::process::id();

    let mut tmp_path = None;
    let mut tmp_file = None;
    for _ in 0..16 {
        let candidate = parent.join(format!(".{stem}.themr.{pid}.{}.tmp", generate_token()));
        let mut opts = OpenOptions::new();
        opts.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        match opts.open(&candidate) {
            Ok(file) => {
                tmp_path = Some(candidate);
                tmp_file = Some(file);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "cannot create temporary file in {}: {e}",
                    parent.display()
                ));
            }
        }
    }

    let (tmp_path, mut file) = match (tmp_path, tmp_file) {
        (Some(p), Some(f)) => (p, f),
        _ => return Err("exhausted unique temporary filenames".to_string()),
    };

    let write_res = file
        .write_all(content.as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);

    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!("cannot write {}: {e}", tmp_path.display()));
    }

    if let Err(e) = std::fs::rename(&tmp_path, path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!(
            "cannot rename {} -> {}: {e}",
            tmp_path.display(),
            path.display()
        ));
    }

    Ok(())
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Generate a 32-character hex token using OS entropy when available, falling
/// back to time + pid mixing so it works anywhere without extra crates.
pub fn generate_token() -> String {
    let mut bytes = [0u8; 16];
    let filled = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut bytes))
        .is_ok();
    if !filled {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let pid = std::process::id() as u128;
        let addr = (&bytes as *const [u8; 16] as usize) as u128;
        let mixed = nanos
            .wrapping_mul(6364136223846793005)
            .wrapping_add(pid << 32)
            .wrapping_add(addr);
        bytes = mixed.to_be_bytes();
    }
    let mut hex = String::with_capacity(32);
    for b in bytes {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

fn validate_token(label: &str, raw: String) -> Result<String, ToolError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ToolError::new(format!(
            "{label} cannot be empty or whitespace"
        )));
    }
    if trimmed.bytes().any(|b| b <= 0x20 || b >= 0x7f) {
        return Err(ToolError::new(format!(
            "{label} must contain only printable non-whitespace ASCII characters"
        )));
    }
    Ok(trimmed.to_string())
}

pub struct BridgeServer {
    listener: TcpListener,
    port: u16,
    owner_token: String,
    agent_token: String,
    inner: Arc<BridgeInner>,
}

impl BridgeServer {
    pub async fn bind(
        port: u16,
        owner_token: Option<String>,
        agent_token: Option<String>,
        file: Option<PathBuf>,
    ) -> Result<Self, ToolError> {
        let owner_token = match owner_token {
            Some(tok) => validate_token("owner token", tok)?,
            None => generate_token(),
        };
        let agent_token = match agent_token {
            Some(tok) => validate_token("agent token", tok)?,
            None => generate_token(),
        };
        if constant_time_eq(&owner_token, &agent_token) {
            return Err(ToolError::new(
                "owner token and agent token must be distinct",
            ));
        }

        let initial_palette = match &file {
            Some(path) if path.is_file() => {
                let text = std::fs::read_to_string(path)
                    .map_err(|e| ToolError::new(format!("cannot read {}: {e}", path.display())))?;
                from_native_json(&text).map_err(|e| ToolError::new(e.to_string()))?
            }
            _ => preset(DEFAULT_PRESET).expect("default preset ships"),
        };

        let active_value = native_value(&initial_palette)?;
        let listener = TcpListener::bind(("127.0.0.1", port))
            .await
            .map_err(|e| ToolError::internal(format!("cannot bind 127.0.0.1:{port}: {e}")))?;
        let bound_port = listener
            .local_addr()
            .map_err(|e| ToolError::internal(format!("cannot inspect local address: {e}")))?
            .port();

        let (tx, _rx) = broadcast::channel(128);
        let initial_state = RoomState {
            active_palette: active_value,
            wip_names: Vec::new(),
            compare_list: vec![initial_palette.name],
            agents: Vec::new(),
            proposals: Vec::new(),
            notes: Vec::new(),
            allow_direct_edit: false,
        };

        let inner = Arc::new(BridgeInner {
            owner_token: owner_token.clone(),
            agent_token: agent_token.clone(),
            file,
            state: RwLock::new(initial_state),
            next_seq: std::sync::atomic::AtomicU64::new(0),
            tx,
        });

        Ok(Self {
            listener,
            port: bound_port,
            owner_token,
            agent_token,
            inner,
        })
    }

    pub fn owner_token(&self) -> &str {
        &self.owner_token
    }

    pub fn agent_token(&self) -> &str {
        &self.agent_token
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub async fn run(self) -> Result<(), ToolError> {
        let permits = Arc::new(Semaphore::new(MAX_CONCURRENT_CONNECTIONS));
        loop {
            let permit = match permits.clone().acquire_owned().await {
                Ok(p) => p,
                Err(_) => return Ok(()),
            };
            match self.listener.accept().await {
                Ok((stream, _)) => {
                    let inner = Arc::clone(&self.inner);
                    tokio::spawn(async move {
                        let _permit = permit;
                        let _ = handle_connection(stream, inner).await;
                    });
                }
                Err(e) => {
                    drop(permit);
                    eprintln!("themr bridge: transient accept error: {e}");
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            }
        }
    }
}

struct ParsedHead {
    method: String,
    path: String,
    query: BTreeMap<String, String>,
    headers: BTreeMap<String, String>,
    content_length: usize,
    leftover: Vec<u8>,
}

enum HeadError {
    BadRequest(String),
    PayloadTooLarge(String),
    NotImplemented(String),
    Timeout,
}

fn parse_query(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for pair in raw.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        map.insert(percent_decode(k), percent_decode(v));
    }
    map
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(val) = u8::from_str_radix(hex, 16) {
                out.push(val);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

async fn read_http_head(stream: &mut TcpStream) -> Result<Option<ParsedHead>, HeadError> {
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];

    let header_end = tokio::time::timeout(READ_TIMEOUT, async {
        loop {
            if let Some(pos) = find_double_crlf(&buf) {
                return Ok(Some(pos));
            }
            if buf.len() >= MAX_HEADER_BYTES {
                return Err(HeadError::BadRequest("headers too large".into()));
            }
            let n = stream
                .read(&mut chunk)
                .await
                .map_err(|e| HeadError::BadRequest(format!("read error: {e}")))?;
            if n == 0 {
                if buf.is_empty() {
                    return Ok(None);
                }
                return Err(HeadError::BadRequest(
                    "unexpected EOF while reading headers".into(),
                ));
            }
            buf.extend_from_slice(&chunk[..n]);
        }
    })
    .await
    .map_err(|_| HeadError::Timeout)??;

    let Some(header_end) = header_end else {
        return Ok(None);
    };

    let head_str = std::str::from_utf8(&buf[..header_end])
        .map_err(|_| HeadError::BadRequest("non-utf8 request headers".into()))?;
    let mut lines = head_str.split("\r\n");
    let request_line = lines
        .next()
        .ok_or_else(|| HeadError::BadRequest("missing request line".into()))?;
    let mut parts = request_line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| HeadError::BadRequest("missing method".into()))?
        .to_string();
    let target = parts
        .next()
        .ok_or_else(|| HeadError::BadRequest("missing target".into()))?;
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), parse_query(q)),
        None => (target.to_string(), BTreeMap::new()),
    };

    let mut headers = BTreeMap::new();
    let mut seen_content_length: Option<usize> = None;

    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((name, val)) = line.split_once(':') else {
            return Err(HeadError::BadRequest("malformed header line".into()));
        };
        let key = name.trim().to_ascii_lowercase();
        let value = val.trim().to_string();

        if key == "transfer-encoding" {
            return Err(HeadError::NotImplemented(
                "Transfer-Encoding is not supported".into(),
            ));
        }

        if key == "content-length" {
            if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(HeadError::BadRequest(
                    "invalid Content-Length header".into(),
                ));
            }
            let parsed_len: usize = value
                .parse()
                .map_err(|_| HeadError::BadRequest("invalid Content-Length header".into()))?;
            if seen_content_length.is_some() {
                return Err(HeadError::BadRequest(
                    "duplicate Content-Length header".into(),
                ));
            }
            if parsed_len > MAX_BODY_BYTES {
                return Err(HeadError::PayloadTooLarge("request body too large".into()));
            }
            seen_content_length = Some(parsed_len);
        }

        headers.insert(key, value);
    }

    let content_length = seen_content_length.unwrap_or(0);
    let leftover = buf[header_end + 4..].to_vec();

    Ok(Some(ParsedHead {
        method,
        path,
        query,
        headers,
        content_length,
        leftover,
    }))
}

async fn read_http_body(
    stream: &mut TcpStream,
    mut body: Vec<u8>,
    content_length: usize,
) -> Result<Vec<u8>, HeadError> {
    let mut chunk = [0u8; 2048];
    tokio::time::timeout(READ_TIMEOUT, async {
        while body.len() < content_length {
            let to_read = (content_length - body.len()).min(chunk.len());
            let n = stream
                .read(&mut chunk[..to_read])
                .await
                .map_err(|e| HeadError::BadRequest(format!("body read error: {e}")))?;
            if n == 0 {
                return Err(HeadError::BadRequest(
                    "unexpected EOF while reading body".into(),
                ));
            }
            body.extend_from_slice(&chunk[..n]);
        }
        body.truncate(content_length);
        Ok(body)
    })
    .await
    .map_err(|_| HeadError::Timeout)?
}

fn find_double_crlf(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn allowed_cors_origin(origin: Option<&str>) -> Option<&str> {
    let origin = origin?;
    if origin == "https://themr.atalariq.dev"
        || origin == "http://127.0.0.1"
        || origin == "http://localhost"
        || origin.starts_with("http://127.0.0.1:")
        || origin.starts_with("http://localhost:")
    {
        Some(origin)
    } else {
        None
    }
}

fn cors_headers(origin: Option<&str>) -> String {
    let mut out = String::new();
    if let Some(allowed) = allowed_cors_origin(origin) {
        out.push_str(&format!("Access-Control-Allow-Origin: {allowed}\r\n"));
        out.push_str("Vary: Origin\r\n");
    }
    out.push_str("Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n");
    out.push_str("Access-Control-Allow-Headers: Content-Type, X-Themr-Token\r\n");
    out
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.is_empty() || bb.is_empty() || ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn match_role(presented: &str, inner: &BridgeInner) -> Option<AuthRole> {
    if constant_time_eq(presented, &inner.owner_token) {
        Some(AuthRole::Owner)
    } else if constant_time_eq(presented, &inner.agent_token) {
        Some(AuthRole::Agent)
    } else {
        None
    }
}

/// Authenticate using `X-Themr-Token` on every route, and allow `?token=`
/// ONLY on `GET /events` (required by browser `EventSource`).
fn authenticate_head(head: &ParsedHead, inner: &BridgeInner) -> Option<AuthRole> {
    if let Some(hdr) = head.headers.get("x-themr-token")
        && let Some(role) = match_role(hdr, inner)
    {
        return Some(role);
    }
    if head.method == "GET"
        && head.path == "/events"
        && let Some(q) = head.query.get("token")
        && let Some(role) = match_role(q, inner)
    {
        return Some(role);
    }
    None
}

fn requires_owner(method: &str, path: &str) -> bool {
    matches!(
        (method, path),
        ("POST", "/api/state") | ("POST", "/api/proposals/resolve")
    )
}

fn is_known_route(method: &str, path: &str) -> bool {
    matches!(
        (method, path),
        ("GET", "/events")
            | ("GET", "/api/state")
            | ("POST", "/api/state")
            | ("POST", "/api/presence")
            | ("POST", "/api/proposals")
            | ("POST", "/api/proposals/resolve")
            | ("POST", "/api/notes")
            | ("POST", "/api/compare")
    )
}

async fn send_json(
    stream: &mut TcpStream,
    status: &str,
    origin: Option<&str>,
    body: &impl Serialize,
) -> std::io::Result<()> {
    let payload = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    let cors = cors_headers(origin);
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{cors}Connection: close\r\n\r\n",
        payload.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(payload.as_bytes()).await?;
    stream.flush().await
}

async fn send_empty(
    stream: &mut TcpStream,
    status: &str,
    origin: Option<&str>,
) -> std::io::Result<()> {
    let cors = cors_headers(origin);
    let head = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n{cors}Connection: close\r\n\r\n");
    stream.write_all(head.as_bytes()).await?;
    stream.flush().await
}

async fn send_head_error(
    stream: &mut TcpStream,
    origin: Option<&str>,
    err: HeadError,
) -> std::io::Result<()> {
    match err {
        HeadError::BadRequest(msg) => {
            send_json(
                stream,
                "400 Bad Request",
                origin,
                &serde_json::json!({ "error": msg }),
            )
            .await
        }
        HeadError::PayloadTooLarge(msg) => {
            send_json(
                stream,
                "413 Payload Too Large",
                origin,
                &serde_json::json!({ "error": msg }),
            )
            .await
        }
        HeadError::NotImplemented(msg) => {
            send_json(
                stream,
                "501 Not Implemented",
                origin,
                &serde_json::json!({ "error": msg }),
            )
            .await
        }
        HeadError::Timeout => {
            send_json(
                stream,
                "408 Request Timeout",
                origin,
                &serde_json::json!({ "error": "request read timed out" }),
            )
            .await
        }
    }
}

fn upsert_agent(agents: &mut Vec<AgentPresence>, name: &str, role: &str) {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return;
    }
    let now = now_epoch();
    if let Some(existing) = agents.iter_mut().find(|a| a.name == trimmed) {
        existing.role = role.to_string();
        existing.last_seen_epoch = now;
    } else {
        agents.push(AgentPresence {
            name: trimmed.to_string(),
            role: role.to_string(),
            last_seen_epoch: now,
        });
        agents.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    inner: Arc<BridgeInner>,
) -> Result<(), std::io::Error> {
    let head = match read_http_head(&mut stream).await {
        Ok(Some(h)) => h,
        Ok(None) => return Ok(()),
        Err(err) => return send_head_error(&mut stream, None, err).await,
    };

    let origin = head.headers.get("origin").map(String::as_str);

    if head.method == "OPTIONS" {
        return send_empty(&mut stream, "204 No Content", origin).await;
    }

    // Authenticate BEFORE reading request body.
    let Some(role) = authenticate_head(&head, &inner) else {
        return send_json(
            &mut stream,
            "401 Unauthorized",
            origin,
            &serde_json::json!({ "error": "missing or invalid X-Themr-Token" }),
        )
        .await;
    };

    if !is_known_route(&head.method, &head.path) {
        return send_json(
            &mut stream,
            "404 Not Found",
            origin,
            &serde_json::json!({ "error": "not found" }),
        )
        .await;
    }

    if requires_owner(&head.method, &head.path) && role != AuthRole::Owner {
        return send_json(
            &mut stream,
            "403 Forbidden",
            origin,
            &serde_json::json!({ "error": "owner token required for this endpoint" }),
        )
        .await;
    }

    if head.method == "GET" && head.path == "/events" {
        return handle_sse(stream, inner, origin).await;
    }

    let body = if head.content_length > 0 {
        match read_http_body(&mut stream, head.leftover, head.content_length).await {
            Ok(b) => b,
            Err(err) => return send_head_error(&mut stream, origin, err).await,
        }
    } else {
        Vec::new()
    };

    match (head.method.as_str(), head.path.as_str()) {
        ("GET", "/api/state") => {
            let state = inner.state.read().await.clone();
            send_json(&mut stream, "200 OK", origin, &state).await
        }
        ("POST", "/api/state") => {
            let parsed: UpdateStateRequest = match serde_json::from_slice(&body) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        "400 Bad Request",
                        origin,
                        &serde_json::json!({ "error": format!("invalid JSON: {e}") }),
                    )
                    .await;
                }
            };
            let validated_palette = if let Some(val) = &parsed.active_palette {
                match from_native_json(&val.to_string()) {
                    Ok(p) => Some(p),
                    Err(e) => {
                        return send_json(
                            &mut stream,
                            "400 Bad Request",
                            origin,
                            &serde_json::json!({ "error": format!("invalid native palette: {e}") }),
                        )
                        .await;
                    }
                }
            } else {
                None
            };

            let snapshot = {
                let mut state = inner.state.write().await;
                if let Some(p) = &validated_palette {
                    // Persist BEFORE mutating in-memory state or broadcasting.
                    if let Err(e) = inner.write_file_if_configured(p) {
                        return send_json(
                            &mut stream,
                            "500 Internal Server Error",
                            origin,
                            &serde_json::json!({ "error": e }),
                        )
                        .await;
                    }
                    if let Ok(v) = native_value(p) {
                        state.active_palette = v;
                    }
                }
                if let Some(wips) = parsed.wip_names {
                    state.wip_names = wips;
                }
                if let Some(comp) = parsed.compare_list {
                    state.compare_list = comp;
                }
                if let Some(allow) = parsed.allow_direct_edit {
                    state.allow_direct_edit = allow;
                }
                state.clone()
            };
            inner.emit(&BridgeEvent::StateUpdated {
                state: snapshot.clone(),
            });
            send_json(&mut stream, "200 OK", origin, &snapshot).await
        }
        ("POST", "/api/presence") => {
            let parsed: PresenceRequest = match serde_json::from_slice(&body) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        "400 Bad Request",
                        origin,
                        &serde_json::json!({ "error": format!("invalid JSON: {e}") }),
                    )
                    .await;
                }
            };
            let role_label = parsed.role.as_deref().unwrap_or("agent");
            let agents = {
                let mut state = inner.state.write().await;
                upsert_agent(&mut state.agents, &parsed.agent, role_label);
                state.agents.clone()
            };
            inner.emit(&BridgeEvent::PresenceUpdated {
                agents: agents.clone(),
            });
            send_json(
                &mut stream,
                "200 OK",
                origin,
                &serde_json::json!({ "agents": agents }),
            )
            .await
        }
        ("POST", "/api/proposals") => {
            let parsed: SubmitProposalRequest = match serde_json::from_slice(&body) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        "400 Bad Request",
                        origin,
                        &serde_json::json!({ "error": format!("invalid JSON: {e}") }),
                    )
                    .await;
                }
            };
            let proposed = match from_native_json(&parsed.palette.to_string()) {
                Ok(p) => p,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        "400 Bad Request",
                        origin,
                        &serde_json::json!({ "error": format!("invalid native palette: {e}") }),
                    )
                    .await;
                }
            };
            let proposed_value = match native_value(&proposed) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        "500 Internal Server Error",
                        origin,
                        &serde_json::json!({ "error": e.to_string() }),
                    )
                    .await;
                }
            };
            let failures_after = audit(&proposed).failures();
            let direct_requested = parsed.direct.unwrap_or(false);

            let (proposal, apply_direct, snapshot_if_direct) = {
                let mut state = inner.state.write().await;
                let apply_direct = state.allow_direct_edit && direct_requested;
                if apply_direct {
                    // Persist BEFORE mutating room state or broadcasting.
                    if let Err(e) = inner.write_file_if_configured(&proposed) {
                        return send_json(
                            &mut stream,
                            "500 Internal Server Error",
                            origin,
                            &serde_json::json!({ "error": e }),
                        )
                        .await;
                    }
                }
                upsert_agent(&mut state.agents, &parsed.agent, "agent");
                let failures_before = from_native_json(&state.active_palette.to_string())
                    .map(|p| audit(&p).failures())
                    .unwrap_or(0);
                let id = inner.next_id("prop");
                let proposal = Proposal {
                    id,
                    agent: parsed.agent.clone(),
                    title: parsed.title.clone(),
                    rationale: parsed.rationale.unwrap_or_default(),
                    palette: proposed_value.clone(),
                    failures_before,
                    failures_after,
                    direct: apply_direct,
                    status: if apply_direct {
                        "accepted".to_string()
                    } else {
                        "pending".to_string()
                    },
                };
                if apply_direct {
                    state.active_palette = proposed_value;
                    (proposal, true, Some(state.clone()))
                } else {
                    state.proposals.push(proposal.clone());
                    (proposal, false, None)
                }
            };

            if apply_direct {
                inner.emit(&BridgeEvent::DirectEdit {
                    agent: proposal.agent.clone(),
                    title: proposal.title.clone(),
                    palette: proposal.palette.clone(),
                });
                if let Some(snap) = snapshot_if_direct {
                    inner.emit(&BridgeEvent::StateUpdated { state: snap });
                }
            } else {
                inner.emit(&BridgeEvent::ProposalAdded {
                    proposal: proposal.clone(),
                });
            }
            send_json(&mut stream, "200 OK", origin, &proposal).await
        }
        ("POST", "/api/proposals/resolve") => {
            let parsed: ResolveProposalRequest = match serde_json::from_slice(&body) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        "400 Bad Request",
                        origin,
                        &serde_json::json!({ "error": format!("invalid JSON: {e}") }),
                    )
                    .await;
                }
            };
            let new_status = match parsed.action.as_str() {
                "accept" => "accepted",
                "dismiss" => "dismissed",
                other => {
                    return send_json(
                        &mut stream,
                        "400 Bad Request",
                        origin,
                        &serde_json::json!({ "error": format!("unknown action: {other}") }),
                    )
                    .await;
                }
            };

            let snapshot = {
                let mut state = inner.state.write().await;
                let Some(pos) = state.proposals.iter().position(|p| p.id == parsed.id) else {
                    return send_json(
                        &mut stream,
                        "404 Not Found",
                        origin,
                        &serde_json::json!({ "error": format!("unknown proposal id: {}", parsed.id) }),
                    )
                    .await;
                };
                if state.proposals[pos].status != "pending" {
                    return send_json(
                        &mut stream,
                        "409 Conflict",
                        origin,
                        &serde_json::json!({
                            "error": format!(
                                "proposal {} is already {}",
                                parsed.id, state.proposals[pos].status
                            )
                        }),
                    )
                    .await;
                }

                if new_status == "accepted" {
                    let val = state.proposals[pos].palette.clone();
                    let parsed_pal = match from_native_json(&val.to_string()) {
                        Ok(p) => p,
                        Err(e) => {
                            return send_json(
                                &mut stream,
                                "500 Internal Server Error",
                                origin,
                                &serde_json::json!({ "error": e.to_string() }),
                            )
                            .await;
                        }
                    };
                    // Persist BEFORE mutating proposal status, active_palette, or broadcasting.
                    if let Err(e) = inner.write_file_if_configured(&parsed_pal) {
                        return send_json(
                            &mut stream,
                            "500 Internal Server Error",
                            origin,
                            &serde_json::json!({ "error": e }),
                        )
                        .await;
                    }
                    state.proposals[pos].status = new_status.to_string();
                    state.active_palette = val;
                } else {
                    state.proposals[pos].status = new_status.to_string();
                }
                state.clone()
            };

            inner.emit(&BridgeEvent::ProposalResolved {
                id: parsed.id.clone(),
                status: new_status.to_string(),
            });
            if new_status == "accepted" {
                inner.emit(&BridgeEvent::StateUpdated { state: snapshot });
            }
            send_json(
                &mut stream,
                "200 OK",
                origin,
                &serde_json::json!({ "id": parsed.id, "status": new_status }),
            )
            .await
        }
        ("POST", "/api/notes") => {
            let parsed: AddNoteRequest = match serde_json::from_slice(&body) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        "400 Bad Request",
                        origin,
                        &serde_json::json!({ "error": format!("invalid JSON: {e}") }),
                    )
                    .await;
                }
            };
            let primitive = if parsed.primitive.eq_ignore_ascii_case("general")
                || parsed.primitive.trim().is_empty()
            {
                "general".to_string()
            } else if let Some(key) = PrimitiveKey::from_name(&parsed.primitive) {
                key.as_str().to_string()
            } else {
                return send_json(
                    &mut stream,
                    "400 Bad Request",
                    origin,
                    &serde_json::json!({
                        "error": format!("unknown primitive: {}; use a primitive name or 'general'", parsed.primitive)
                    }),
                )
                .await;
            };

            let note = TokenNote {
                id: inner.next_id("note"),
                agent: parsed.agent.clone(),
                primitive,
                note: parsed.note,
            };
            {
                let mut state = inner.state.write().await;
                upsert_agent(&mut state.agents, &parsed.agent, "agent");
                state.notes.push(note.clone());
            }
            inner.emit(&BridgeEvent::NoteAdded { note: note.clone() });
            send_json(&mut stream, "200 OK", origin, &note).await
        }
        ("POST", "/api/compare") => {
            let parsed: SetCompareRequest = match serde_json::from_slice(&body) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        "400 Bad Request",
                        origin,
                        &serde_json::json!({ "error": format!("invalid JSON: {e}") }),
                    )
                    .await;
                }
            };
            if parsed.compare_list.is_empty() || parsed.compare_list.len() > 6 {
                return send_json(
                    &mut stream,
                    "400 Bad Request",
                    origin,
                    &serde_json::json!({ "error": "compareList must contain 1..=6 entries" }),
                )
                .await;
            }
            let list = {
                let mut state = inner.state.write().await;
                if let Some(agent) = &parsed.agent {
                    upsert_agent(&mut state.agents, agent, "agent");
                }
                state.compare_list = parsed.compare_list.clone();
                state.compare_list.clone()
            };
            inner.emit(&BridgeEvent::CompareUpdated {
                compare_list: list.clone(),
            });
            send_json(
                &mut stream,
                "200 OK",
                origin,
                &serde_json::json!({ "compareList": list }),
            )
            .await
        }
        _ => {
            send_json(
                &mut stream,
                "404 Not Found",
                origin,
                &serde_json::json!({ "error": "not found" }),
            )
            .await
        }
    }
}

async fn sse_write(stream: &mut TcpStream, bytes: &[u8]) -> bool {
    tokio::time::timeout(SSE_WRITE_TIMEOUT, async {
        stream.write_all(bytes).await?;
        stream.flush().await
    })
    .await
    .map(|r| r.is_ok())
    .unwrap_or(false)
}

async fn handle_sse(
    mut stream: TcpStream,
    inner: Arc<BridgeInner>,
    origin: Option<&str>,
) -> Result<(), std::io::Error> {
    let mut rx = inner.tx.subscribe();
    let cors = cors_headers(origin);
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n{cors}\r\n"
    );
    if !sse_write(&mut stream, head.as_bytes()).await {
        return Ok(());
    }

    let snapshot = inner.state.read().await.clone();
    if let Ok(json) = serde_json::to_string(&snapshot) {
        let initial = format!("event: snapshot\ndata: {json}\n\n");
        if !sse_write(&mut stream, initial.as_bytes()).await {
            return Ok(());
        }
    }

    let mut keepalive = tokio::time::interval(Duration::from_secs(20));
    keepalive.tick().await;

    loop {
        tokio::select! {
            msg = rx.recv() => {
                match msg {
                    Ok(json) => {
                        let frame = format!("data: {json}\n\n");
                        if !sse_write(&mut stream, frame.as_bytes()).await {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        let state = inner.state.read().await.clone();
                        if let Ok(json) = serde_json::to_string(&BridgeEvent::StateUpdated { state }) {
                            let frame = format!("data: {json}\n\n");
                            if !sse_write(&mut stream, frame.as_bytes()).await {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            _ = keepalive.tick() => {
                if !sse_write(&mut stream, b": keepalive\n\n").await {
                    break;
                }
            }
        }
    }
    Ok(())
}

/// Minimal localhost-only HTTP/1.1 client so `themr mcp --bridge ...` can talk
/// to a running `themr bridge` without pulling in an HTTP client crate.
#[derive(Clone, Debug)]
pub struct BridgeClient {
    host: String,
    port: u16,
    token: String,
    agent: String,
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
        })
    }

    pub fn agent_name(&self) -> &str {
        &self.agent
    }

    async fn request_json<T: for<'de> Deserialize<'de>>(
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
        self.request_json("GET", "/api/state", None).await
    }

    pub async fn propose_palette(
        &self,
        title: String,
        rationale: String,
        palette: Value,
        direct: bool,
    ) -> Result<Proposal, ToolError> {
        self.request_json(
            "POST",
            "/api/proposals",
            Some(&serde_json::json!({
                "agent": self.agent,
                "title": title,
                "rationale": rationale,
                "palette": palette,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::get_palette;

    async fn spawn_test_bridge(
        file: Option<PathBuf>,
    ) -> (String, String, String, tokio::task::JoinHandle<()>) {
        let server = BridgeServer::bind(
            0,
            Some("owner-secret-token".into()),
            Some("agent-secret-token".into()),
            file,
        )
        .await
        .expect("bind bridge on port 0");
        let url = server.url();
        let owner_token = server.owner_token().to_string();
        let agent_token = server.agent_token().to_string();
        let handle = tokio::spawn(async move {
            let _ = server.run().await;
        });
        (url, owner_token, agent_token, handle)
    }

    async fn raw_http(url: &str, request: &str) -> String {
        let port: u16 = url.rsplit_once(':').unwrap().1.parse().unwrap();
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        stream.write_all(request.as_bytes()).await.unwrap();
        stream.flush().await.unwrap();
        let mut out = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(2), stream.read_to_end(&mut out)).await;
        String::from_utf8_lossy(&out).into_owned()
    }

    #[tokio::test]
    async fn rejects_blank_or_identical_tokens() {
        assert!(
            BridgeServer::bind(0, Some("   ".into()), Some("agent-tok".into()), None)
                .await
                .is_err()
        );
        assert!(
            BridgeServer::bind(0, Some("owner-tok".into()), Some("".into()), None)
                .await
                .is_err()
        );
        assert!(
            BridgeServer::bind(0, Some("same-tok".into()), Some("same-tok".into()), None)
                .await
                .is_err()
        );
        assert!(BridgeClient::new("http://127.0.0.1:4321", "  ".into(), "a".into()).is_err());
    }

    #[tokio::test]
    async fn rejects_unauthenticated_requests() {
        let (url, _owner, _agent, handle) = spawn_test_bridge(None).await;
        let bad = BridgeClient::new(&url, "wrong-token".into(), "claude".into()).unwrap();
        let err = bad.get_state().await.unwrap_err();
        assert!(err.message().contains("X-Themr-Token"), "{err}");
        handle.abort();
    }

    #[tokio::test]
    async fn agent_token_gets_403_on_owner_endpoints() {
        let (url, _owner, agent_tok, handle) = spawn_test_bridge(None).await;

        let state_body = r#"{"allowDirectEdit":true}"#;
        let res = raw_http(
            &url,
            &format!(
                "POST /api/state HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {agent_tok}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{state_body}",
                state_body.len()
            ),
        )
        .await;
        assert!(res.starts_with("HTTP/1.1 403 Forbidden"), "{res}");

        let resolve_body = r#"{"id":"prop-1","action":"accept"}"#;
        let res2 = raw_http(
            &url,
            &format!(
                "POST /api/proposals/resolve HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {agent_tok}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{resolve_body}",
                resolve_body.len()
            ),
        )
        .await;
        assert!(res2.starts_with("HTTP/1.1 403 Forbidden"), "{res2}");

        handle.abort();
    }

    #[tokio::test]
    async fn query_token_rejected_on_api_but_allowed_on_events() {
        let (url, owner_tok, _agent_tok, handle) = spawn_test_bridge(None).await;

        let api_res = raw_http(
            &url,
            &format!("GET /api/state?token={owner_tok} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"),
        )
        .await;
        assert!(
            api_res.starts_with("HTTP/1.1 401 Unauthorized"),
            "{api_res}"
        );

        let port: u16 = url.rsplit_once(':').unwrap().1.parse().unwrap();
        let mut sse = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        sse.write_all(
            format!("GET /events?token={owner_tok} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").as_bytes(),
        )
        .await
        .unwrap();
        let mut buf = vec![0u8; 4096];
        let n = tokio::time::timeout(Duration::from_secs(2), sse.read(&mut buf))
            .await
            .unwrap()
            .unwrap();
        let text = String::from_utf8_lossy(&buf[..n]);
        assert!(text.starts_with("HTTP/1.1 200 OK"), "{text}");

        handle.abort();
    }

    #[tokio::test]
    async fn rejects_malformed_framing_and_transfer_encoding() {
        let (url, owner_tok, _agent_tok, handle) = spawn_test_bridge(None).await;

        let te_res = raw_http(
            &url,
            &format!(
                "POST /api/state HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {owner_tok}\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n"
            ),
        )
        .await;
        assert!(
            te_res.starts_with("HTTP/1.1 501 Not Implemented"),
            "{te_res}"
        );

        let bad_cl = raw_http(
            &url,
            &format!(
                "POST /api/state HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {owner_tok}\r\nContent-Length: nope\r\n\r\n"
            ),
        )
        .await;
        assert!(bad_cl.starts_with("HTTP/1.1 400 Bad Request"), "{bad_cl}");

        let dup_cl = raw_http(
            &url,
            &format!(
                "POST /api/state HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {owner_tok}\r\nContent-Length: 2\r\nContent-Length: 4\r\n\r\n{{}}"
            ),
        )
        .await;
        assert!(dup_cl.starts_with("HTTP/1.1 400 Bad Request"), "{dup_cl}");

        handle.abort();
    }

    #[tokio::test]
    async fn proposal_replay_returns_409_conflict() {
        let (url, owner_tok, agent_tok, handle) = spawn_test_bridge(None).await;
        let agent = BridgeClient::new(&url, agent_tok, "claude".into()).unwrap();
        let prop = agent
            .propose_palette(
                "Test".into(),
                "Reason".into(),
                get_palette("Nord").unwrap(),
                false,
            )
            .await
            .unwrap();

        let body = serde_json::json!({ "id": prop.id, "action": "accept" }).to_string();
        let first = raw_http(
            &url,
            &format!(
                "POST /api/proposals/resolve HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {owner_tok}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            ),
        )
        .await;
        assert!(first.starts_with("HTTP/1.1 200 OK"), "{first}");

        let replay = raw_http(
            &url,
            &format!(
                "POST /api/proposals/resolve HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {owner_tok}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            ),
        )
        .await;
        assert!(replay.starts_with("HTTP/1.1 409 Conflict"), "{replay}");

        handle.abort();
    }

    #[tokio::test]
    async fn failed_file_write_leaves_in_memory_state_unchanged() {
        // Point --file at an existing directory so atomic rename fails cleanly.
        let dir_path =
            std::env::temp_dir().join(format!("themr-bridge-dir-target-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir_path);

        let (url, owner_tok, agent_tok, handle) = spawn_test_bridge(Some(dir_path.clone())).await;
        let agent = BridgeClient::new(&url, agent_tok, "agy".into()).unwrap();

        // Try POST /api/state with owner token -> rename over directory fails (500).
        let nord = get_palette("Nord").unwrap();
        let body = serde_json::json!({ "activePalette": nord }).to_string();
        let res = raw_http(
            &url,
            &format!(
                "POST /api/state HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {owner_tok}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            ),
        )
        .await;
        assert!(
            res.starts_with("HTTP/1.1 500 Internal Server Error"),
            "{res}"
        );

        // In-memory state must still be the original Wana Dark palette.
        let state = agent.get_state().await.unwrap();
        assert_eq!(state.active_palette["name"], "Wana Dark");

        // Also test failed write on proposal accept leaves proposal pending and state unchanged.
        let prop = agent
            .propose_palette("Switch".into(), "".into(), nord, false)
            .await
            .unwrap();
        let resolve_body = serde_json::json!({ "id": prop.id, "action": "accept" }).to_string();
        let res2 = raw_http(
            &url,
            &format!(
                "POST /api/proposals/resolve HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Themr-Token: {owner_tok}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{resolve_body}",
                resolve_body.len()
            ),
        )
        .await;
        assert!(
            res2.starts_with("HTTP/1.1 500 Internal Server Error"),
            "{res2}"
        );

        let state2 = agent.get_state().await.unwrap();
        assert_eq!(state2.active_palette["name"], "Wana Dark");
        assert_eq!(state2.proposals[0].status, "pending");

        let _ = std::fs::remove_dir_all(&dir_path);
        handle.abort();
    }

    #[tokio::test]
    async fn state_proposals_notes_compare_and_file_write_work_end_to_end() {
        let tmp_path =
            std::env::temp_dir().join(format!("themr-bridge-test-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&tmp_path);

        let (url, owner_tok, agent_tok, handle) = spawn_test_bridge(Some(tmp_path.clone())).await;
        let agent_client = BridgeClient::new(&url, agent_tok, "agy".into()).unwrap();
        let owner_client = BridgeClient::new(&url, owner_tok.clone(), "owner".into()).unwrap();

        // Subscribe to SSE before mutating so we verify event delivery.
        let port: u16 = url.rsplit_once(':').unwrap().1.parse().unwrap();
        let mut sse = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let sse_req = format!(
            "GET /events?token={owner_tok} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:5173\r\n\r\n"
        );
        sse.write_all(sse_req.as_bytes()).await.unwrap();

        let mut buf = vec![0u8; 8192];
        let n = tokio::time::timeout(Duration::from_secs(2), sse.read(&mut buf))
            .await
            .expect("sse snapshot timeout")
            .unwrap();
        let initial_sse = String::from_utf8_lossy(&buf[..n]).into_owned();
        assert!(initial_sse.contains("text/event-stream"), "{initial_sse}");
        assert!(
            initial_sse.contains("Access-Control-Allow-Origin: http://127.0.0.1:5173"),
            "{initial_sse}"
        );
        assert!(initial_sse.contains("event: snapshot"), "{initial_sse}");

        // Initial room state via agent token.
        let state = agent_client.get_state().await.unwrap();
        assert_eq!(state.active_palette["name"], "Wana Dark");
        assert!(state.agents.iter().any(|a| a.name == "agy"));

        // Submit proposal via agent token (proposal-first default).
        let nord = get_palette("Nord").unwrap();
        let prop = agent_client
            .propose_palette(
                "Try Nord accents".into(),
                "Cooler blues for long sessions".into(),
                nord.clone(),
                true,
            )
            .await
            .unwrap();
        assert_eq!(prop.status, "pending");
        assert!(!prop.direct);

        // Add token note.
        let err = agent_client
            .add_note("accent".into(), "bump lightness slightly".into())
            .await
            .unwrap_err();
        assert!(err.message().contains("unknown primitive"));

        let note = agent_client
            .add_note("green".into(), "keep chroma <= 0.11".into())
            .await
            .unwrap();
        assert_eq!(note.primitive, "green");

        // Suggest compare list.
        let cmp = agent_client
            .set_compare(vec!["Wana Dark".into(), "Nord".into()])
            .await
            .unwrap();
        assert_eq!(cmp["compareList"].as_array().unwrap().len(), 2);

        // Accept proposal via OWNER token and verify atomic --file write.
        let resolved: Value = owner_client
            .request_json(
                "POST",
                "/api/proposals/resolve",
                Some(&serde_json::json!({ "id": prop.id, "action": "accept" })),
            )
            .await
            .unwrap();
        assert_eq!(resolved["status"], "accepted");

        let written = std::fs::read_to_string(&tmp_path).expect("--file was written");
        let parsed = from_native_json(&written).expect("valid native JSON on disk");
        assert_eq!(parsed.name, "Nord");

        // Verify SSE received subsequent event(s).
        let n2 = tokio::time::timeout(Duration::from_secs(2), sse.read(&mut buf))
            .await
            .expect("sse event timeout")
            .unwrap();
        let next_sse = String::from_utf8_lossy(&buf[..n2]).into_owned();
        assert!(next_sse.contains("data: "), "{next_sse}");

        let _ = std::fs::remove_file(&tmp_path);
        handle.abort();
    }

    #[test]
    fn cors_allows_only_localhost_and_production_origin() {
        assert!(allowed_cors_origin(Some("http://127.0.0.1:5173")).is_some());
        assert!(allowed_cors_origin(Some("http://localhost:8080")).is_some());
        assert!(allowed_cors_origin(Some("https://themr.atalariq.dev")).is_some());
        assert!(allowed_cors_origin(Some("https://evil.example.com")).is_none());
        assert!(allowed_cors_origin(Some("http://127.0.0.1.evil.com")).is_none());
    }
}
