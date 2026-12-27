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
//! - `--file` writes complete BEFORE in-memory room state changes or anything is
//!   broadcast, and a palette read from the file is never replaced by a studio
//!   that merely connects.

mod client;
mod file;
mod http;
#[cfg(test)]
mod tests;

use std::hash::{BuildHasher, Hasher};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use themr_engine::live::{
    AgentPresence, BridgeEvent, Proposal, RoomState, TokenNote, changed_tokens, merge,
    palette_from_value, palette_value,
};
use themr_engine::{DEFAULT_PRESET, Palette, PrimitiveKey, audit, from_native_json, preset};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{RwLock, RwLockWriteGuard, Semaphore, broadcast};

pub use client::BridgeClient;
use file::PaletteFile;
use http::{
    ParsedHead, read_http_body, read_http_head, send_empty, send_head_error, send_json, sse_write,
};

use crate::tools::ToolError;

const MAX_CONCURRENT_CONNECTIONS: usize = 64;
const KEEPALIVE: Duration = Duration::from_secs(20);

/// Every change is broadcast with the room, so what the room keeps is bounded.
const MAX_PENDING_PROPOSALS: usize = 20;
const MAX_RESOLVED_PROPOSALS: usize = 10;
const MAX_NOTES: usize = 100;
/// An agent that has made no call for this long is gone, not idle.
const AGENT_TTL_SECS: u64 = 10 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthRole {
    Owner,
    Agent,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateStateRequest {
    #[serde(default)]
    active_palette: Option<Value>,
    #[serde(default)]
    wip_names: Option<Vec<String>>,
    #[serde(default)]
    saved_names: Option<Vec<String>>,
    #[serde(default)]
    compare_list: Option<Vec<String>>,
    #[serde(default)]
    allow_direct_edit: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct PresenceRequest {
    agent: String,
    #[serde(default)]
    role: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitProposalRequest {
    agent: String,
    title: String,
    #[serde(default)]
    rationale: Option<String>,
    palette: Value,
    /// The active palette the agent last read, when it has read one.
    #[serde(default)]
    base_palette: Option<Value>,
    #[serde(default)]
    direct: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct ResolveProposalRequest {
    id: String,
    /// `"accept"` or `"dismiss"`.
    action: String,
}

#[derive(Debug, Deserialize)]
struct AddNoteRequest {
    agent: String,
    primitive: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetCompareRequest {
    #[serde(default)]
    agent: Option<String>,
    compare_list: Vec<String>,
}

/// A refused request: the status line and the reason in the JSON body.
#[derive(Debug)]
struct ApiError(&'static str, String);

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self("400 Bad Request", message.into())
    }

    fn internal(message: impl Into<String>) -> Self {
        Self("500 Internal Server Error", message.into())
    }
}

fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(body).map_err(|e| ApiError::bad_request(format!("invalid JSON: {e}")))
}

fn parse_palette(value: &Value) -> Result<Palette, ApiError> {
    palette_from_value(value)
        .map_err(|e| ApiError::bad_request(format!("invalid native palette: {e}")))
}

struct BridgeInner {
    owner_token: String,
    agent_token: String,
    origins: Vec<String>,
    file: Option<PaletteFile>,
    state: RwLock<RoomState>,
    next_seq: AtomicU64,
    tx: broadcast::Sender<String>,
}

impl BridgeInner {
    fn next_id(&self, prefix: &str) -> String {
        format!(
            "{prefix}-{}",
            self.next_seq.fetch_add(1, Ordering::Relaxed) + 1
        )
    }

    fn emit(&self, event: &BridgeEvent) {
        if let Ok(json) = serde_json::to_string(event) {
            let _ = self.tx.send(json);
        }
    }

    /// Make `palette` the room's active one. The file is written first, so a
    /// failed write leaves the room as it was.
    fn activate(
        &self,
        state: &mut RwLockWriteGuard<'_, RoomState>,
        palette: &Palette,
    ) -> Result<(), ApiError> {
        if let Some(file) = &self.file {
            file.write(palette).map_err(ApiError::internal)?;
        }
        state.active_palette = palette_value(palette);
        state.palette_from_file = false;
        Ok(())
    }

    /// Record a call from `name` and tell the studio who is here now.
    fn seen(&self, state: &mut RoomState, name: &str, role: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let now = now_epoch();
        match state.agents.iter_mut().find(|a| a.name == name) {
            Some(existing) => {
                existing.role = role.to_string();
                existing.last_seen_epoch = now;
            }
            None => {
                state.agents.push(AgentPresence {
                    name: name.to_string(),
                    role: role.to_string(),
                    last_seen_epoch: now,
                });
                state.agents.sort_by(|a, b| a.name.cmp(&b.name));
            }
        }
        drop_absent_agents(&mut state.agents, now);
        self.emit(&BridgeEvent::PresenceUpdated {
            agents: state.agents.clone(),
        });
    }

    async fn update_state(&self, body: &[u8]) -> Result<Value, ApiError> {
        let parsed: UpdateStateRequest = parse(body)?;
        let palette = parsed
            .active_palette
            .as_ref()
            .map(parse_palette)
            .transpose()?;
        let mut state = self.state.write().await;
        if let Some(palette) = &palette {
            self.activate(&mut state, palette)?;
        }
        if let Some(names) = parsed.wip_names {
            state.wip_names = names;
        }
        if let Some(names) = parsed.saved_names {
            state.saved_names = names;
        }
        if let Some(list) = parsed.compare_list {
            state.compare_list = list;
        }
        if let Some(allow) = parsed.allow_direct_edit {
            state.allow_direct_edit = allow;
        }
        self.emit(&BridgeEvent::StateUpdated {
            state: state.clone(),
        });
        Ok(json!({ "ok": true }))
    }

    async fn presence(&self, body: &[u8]) -> Result<Value, ApiError> {
        let parsed: PresenceRequest = parse(body)?;
        let mut state = self.state.write().await;
        self.seen(
            &mut state,
            &parsed.agent,
            parsed.role.as_deref().unwrap_or("agent"),
        );
        Ok(json!({ "agents": state.agents }))
    }

    async fn propose(&self, body: &[u8]) -> Result<Value, ApiError> {
        let parsed: SubmitProposalRequest = parse(body)?;
        let proposed = parse_palette(&parsed.palette)?;
        let mut state = self.state.write().await;
        let active = parse_palette(&state.active_palette)?;
        let base = match &parsed.base_palette {
            Some(value) => parse_palette(value)?,
            None => active.clone(),
        };
        let merged = merge(&base, &proposed, &active)
            .map_err(|e| ApiError::bad_request(format!("proposal cannot be applied: {e}")))?;
        let direct = state.allow_direct_edit && parsed.direct.unwrap_or(false);
        let pending = state
            .proposals
            .iter()
            .filter(|p| p.status == "pending")
            .count();
        if !direct && pending >= MAX_PENDING_PROPOSALS {
            return Err(ApiError(
                "429 Too Many Requests",
                format!("{pending} proposals are waiting for the owner; wait for a decision"),
            ));
        }
        if direct {
            self.activate(&mut state, &merged)?;
        }
        self.seen(&mut state, &parsed.agent, "agent");

        let proposal = Proposal {
            id: self.next_id("prop"),
            agent: parsed.agent,
            title: parsed.title,
            rationale: parsed.rationale.unwrap_or_default(),
            changes: changed_tokens(&base, &proposed),
            palette: palette_value(&proposed),
            base_palette: palette_value(&base),
            failures_before: audit(&active).failures(),
            failures_after: audit(&merged).failures(),
            direct,
            status: if direct { "accepted" } else { "pending" }.to_string(),
        };
        if direct {
            self.emit(&BridgeEvent::DirectEdit {
                agent: proposal.agent.clone(),
                title: proposal.title.clone(),
                palette: proposal.palette.clone(),
                base_palette: proposal.base_palette.clone(),
            });
            self.emit(&BridgeEvent::StateUpdated {
                state: state.clone(),
            });
        } else {
            state.proposals.push(proposal.clone());
            self.emit(&BridgeEvent::ProposalAdded {
                proposal: proposal.clone(),
            });
        }
        to_value(&proposal)
    }

    async fn resolve(&self, body: &[u8]) -> Result<Value, ApiError> {
        let parsed: ResolveProposalRequest = parse(body)?;
        let status = match parsed.action.as_str() {
            "accept" => "accepted",
            "dismiss" => "dismissed",
            other => return Err(ApiError::bad_request(format!("unknown action: {other}"))),
        };
        let mut state = self.state.write().await;
        let at = state
            .proposals
            .iter()
            .position(|p| p.id == parsed.id)
            .ok_or_else(|| {
                ApiError(
                    "404 Not Found",
                    format!("unknown proposal id: {}", parsed.id),
                )
            })?;
        let proposal = &state.proposals[at];
        if proposal.status != "pending" {
            return Err(ApiError(
                "409 Conflict",
                format!("proposal {} is already {}", parsed.id, proposal.status),
            ));
        }
        if status == "accepted" {
            let merged = merge(
                &parse_palette(&proposal.base_palette)?,
                &parse_palette(&proposal.palette)?,
                &parse_palette(&state.active_palette)?,
            )
            .map_err(|e| ApiError::internal(e.to_string()))?;
            self.activate(&mut state, &merged)?;
        }
        state.proposals[at].status = status.to_string();
        forget_old_decisions(&mut state.proposals);
        self.emit(&BridgeEvent::ProposalResolved {
            id: parsed.id.clone(),
            status: status.to_string(),
        });
        if status == "accepted" {
            self.emit(&BridgeEvent::StateUpdated {
                state: state.clone(),
            });
        }
        Ok(json!({ "id": parsed.id, "status": status }))
    }

    async fn add_note(&self, body: &[u8]) -> Result<Value, ApiError> {
        let parsed: AddNoteRequest = parse(body)?;
        let wanted = parsed.primitive.trim();
        let primitive = if wanted.is_empty() || wanted.eq_ignore_ascii_case("general") {
            "general"
        } else {
            PrimitiveKey::from_name(wanted)
                .ok_or_else(|| {
                    ApiError::bad_request(format!(
                        "unknown primitive: {wanted}; use a primitive name or 'general'"
                    ))
                })?
                .as_str()
        };
        let note = TokenNote {
            id: self.next_id("note"),
            agent: parsed.agent,
            primitive: primitive.to_string(),
            note: parsed.note,
        };
        let mut state = self.state.write().await;
        self.seen(&mut state, &note.agent, "agent");
        state.notes.push(note.clone());
        let extra = state.notes.len().saturating_sub(MAX_NOTES);
        state.notes.drain(..extra);
        self.emit(&BridgeEvent::NoteAdded { note: note.clone() });
        to_value(&note)
    }

    async fn set_compare(&self, body: &[u8]) -> Result<Value, ApiError> {
        let parsed: SetCompareRequest = parse(body)?;
        if !(1..=6).contains(&parsed.compare_list.len()) {
            return Err(ApiError::bad_request(
                "compareList must contain 1..=6 entries",
            ));
        }
        let mut state = self.state.write().await;
        let unknown: Vec<&str> = parsed
            .compare_list
            .iter()
            .filter(|name| {
                preset(name).is_none()
                    && !state.wip_names.contains(name)
                    && !state.saved_names.contains(name)
                    && state.active_palette["name"] != ***name
            })
            .map(String::as_str)
            .collect();
        if !unknown.is_empty() {
            return Err(ApiError::bad_request(format!(
                "the studio has no palette named: {}",
                unknown.join(", ")
            )));
        }
        if let Some(agent) = &parsed.agent {
            self.seen(&mut state, agent, "agent");
        }
        state.compare_list = parsed.compare_list;
        self.emit(&BridgeEvent::CompareUpdated {
            compare_list: state.compare_list.clone(),
        });
        Ok(json!({ "compareList": state.compare_list }))
    }

    async fn route(
        &self,
        role: AuthRole,
        head: &ParsedHead,
        body: &[u8],
    ) -> Result<Value, ApiError> {
        let owner_only = || match role {
            AuthRole::Owner => Ok(()),
            AuthRole::Agent => Err(ApiError(
                "403 Forbidden",
                "owner token required for this endpoint".into(),
            )),
        };
        match (head.method.as_str(), head.path.as_str()) {
            ("GET", "/api/state") => to_value(&*self.state.read().await),
            ("POST", "/api/state") => {
                owner_only()?;
                self.update_state(body).await
            }
            ("POST", "/api/presence") => self.presence(body).await,
            ("POST", "/api/proposals") => self.propose(body).await,
            ("POST", "/api/proposals/resolve") => {
                owner_only()?;
                self.resolve(body).await
            }
            ("POST", "/api/notes") => self.add_note(body).await,
            ("POST", "/api/compare") => self.set_compare(body).await,
            _ => Err(ApiError("404 Not Found", "not found".into())),
        }
    }

    fn cors_headers(&self, origin: Option<&str>) -> String {
        let mut out = String::from("Vary: Origin\r\n");
        if let Some(allowed) = origin.filter(|o| origin_allowed(o, &self.origins)) {
            out.push_str(&format!(
                "Access-Control-Allow-Origin: {allowed}\r\n\
                 Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
                 Access-Control-Allow-Headers: Content-Type, X-Themr-Token\r\n"
            ));
        }
        out
    }

    fn role_of(&self, presented: &str) -> Option<AuthRole> {
        if constant_time_eq(presented, &self.owner_token) {
            Some(AuthRole::Owner)
        } else if constant_time_eq(presented, &self.agent_token) {
            Some(AuthRole::Agent)
        } else {
            None
        }
    }

    /// Authenticate using `X-Themr-Token` on every route, and allow `?token=`
    /// ONLY on `GET /events` (required by browser `EventSource`).
    fn authenticate(&self, head: &ParsedHead) -> Option<AuthRole> {
        head.headers
            .get("x-themr-token")
            .and_then(|token| self.role_of(token))
            .or_else(|| {
                let events = head.method == "GET" && head.path == "/events";
                head.query
                    .get("token")
                    .filter(|_| events)
                    .and_then(|token| self.role_of(token))
            })
    }
}

fn to_value(value: &impl serde::Serialize) -> Result<Value, ApiError> {
    serde_json::to_value(value).map_err(|e| ApiError::internal(e.to_string()))
}

/// Returns whether anyone was dropped.
fn drop_absent_agents(agents: &mut Vec<AgentPresence>, now: u64) -> bool {
    let before = agents.len();
    agents.retain(|a| now.saturating_sub(a.last_seen_epoch) <= AGENT_TTL_SECS);
    agents.len() != before
}

/// Keep the latest decisions, so an agent can still read what became of its
/// proposal, and drop the older ones.
fn forget_old_decisions(proposals: &mut Vec<Proposal>) {
    let decided = proposals.iter().filter(|p| p.status != "pending").count();
    let mut extra = decided.saturating_sub(MAX_RESOLVED_PROPOSALS);
    proposals.retain(|p| {
        let drop = extra > 0 && p.status != "pending";
        extra -= usize::from(drop);
        !drop
    });
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// A 32-character hex token from OS entropy, without an extra crate.
/// `RandomState` is seeded by the OS, which covers systems without urandom.
fn generate_token() -> String {
    let mut bytes = [0u8; 16];
    let filled = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut bytes))
        .is_ok();
    if !filled {
        for half in bytes.chunks_mut(8) {
            let hash = std::hash::RandomState::new().build_hasher().finish();
            half.copy_from_slice(&hash.to_be_bytes());
        }
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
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

fn validate_origin(raw: &str) -> Result<String, ToolError> {
    let origin = raw.trim().trim_end_matches('/');
    let host = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"));
    let plain = |h: &str| !h.is_empty() && h.bytes().all(|b| b.is_ascii_graphic() && b != b'/');
    if host.is_some_and(plain) {
        Ok(origin.to_string())
    } else {
        Err(ToolError::new(format!(
            "invalid --origin '{raw}'; use scheme and host only, like https://themr.example.com"
        )))
    }
}

fn origin_allowed(origin: &str, extra: &[String]) -> bool {
    origin == "https://themr.atalariq.dev"
        || origin == "http://127.0.0.1"
        || origin == "http://localhost"
        || origin.starts_with("http://127.0.0.1:")
        || origin.starts_with("http://localhost:")
        || extra.iter().any(|allowed| allowed == origin)
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.is_empty() || a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// How to start a bridge. Tokens left out are generated.
#[derive(Default)]
pub struct BridgeConfig {
    pub port: u16,
    pub owner_token: Option<String>,
    pub agent_token: Option<String>,
    pub file: Option<PathBuf>,
    /// Origins a studio may connect from, besides localhost and the hosted app.
    pub origins: Vec<String>,
}

pub struct BridgeServer {
    listener: TcpListener,
    port: u16,
    inner: Arc<BridgeInner>,
}

impl BridgeServer {
    pub async fn bind(config: BridgeConfig) -> Result<Self, ToolError> {
        let owner_token = match config.owner_token {
            Some(tok) => validate_token("owner token", tok)?,
            None => generate_token(),
        };
        let agent_token = match config.agent_token {
            Some(tok) => validate_token("agent token", tok)?,
            None => generate_token(),
        };
        if constant_time_eq(&owner_token, &agent_token) {
            return Err(ToolError::new(
                "owner token and agent token must be distinct",
            ));
        }
        let origins = config
            .origins
            .iter()
            .map(|o| validate_origin(o))
            .collect::<Result<Vec<_>, _>>()?;

        let from_file = match &config.file {
            Some(path) if path.is_file() => {
                let text = std::fs::read_to_string(path)
                    .map_err(|e| ToolError::new(format!("cannot read {}: {e}", path.display())))?;
                Some(
                    from_native_json(&text)
                        .map_err(|e| ToolError::new(format!("{}: {e}", path.display())))?,
                )
            }
            _ => None,
        };
        let palette_from_file = from_file.is_some();
        let initial =
            from_file.unwrap_or_else(|| preset(DEFAULT_PRESET).expect("default preset ships"));

        let port = config.port;
        let listener = TcpListener::bind(("127.0.0.1", port))
            .await
            .map_err(|e| ToolError::internal(format!("cannot bind 127.0.0.1:{port}: {e}")))?;
        let port = listener
            .local_addr()
            .map_err(|e| ToolError::internal(format!("cannot inspect local address: {e}")))?
            .port();

        let (tx, _rx) = broadcast::channel(128);
        let inner = Arc::new(BridgeInner {
            owner_token,
            agent_token,
            origins,
            file: config.file.map(PaletteFile::new),
            state: RwLock::new(RoomState {
                active_palette: palette_value(&initial),
                wip_names: Vec::new(),
                saved_names: Vec::new(),
                compare_list: vec![initial.name],
                agents: Vec::new(),
                proposals: Vec::new(),
                notes: Vec::new(),
                allow_direct_edit: false,
                palette_from_file,
            }),
            next_seq: AtomicU64::new(0),
            tx,
        });

        Ok(Self {
            listener,
            port,
            inner,
        })
    }

    pub fn owner_token(&self) -> &str {
        &self.inner.owner_token
    }

    pub fn agent_token(&self) -> &str {
        &self.inner.agent_token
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

async fn handle_connection(mut stream: TcpStream, inner: Arc<BridgeInner>) -> std::io::Result<()> {
    let mut head = match read_http_head(&mut stream).await {
        Ok(Some(head)) => head,
        Ok(None) => return Ok(()),
        Err(err) => return send_head_error(&mut stream, "", err).await,
    };
    let cors = inner.cors_headers(head.headers.get("origin").map(String::as_str));

    if head.method == "OPTIONS" {
        return send_empty(&mut stream, "204 No Content", &cors).await;
    }

    // Authenticate BEFORE reading the request body.
    let Some(role) = inner.authenticate(&head) else {
        let body = json!({ "error": "missing or invalid X-Themr-Token" });
        return send_json(&mut stream, "401 Unauthorized", &cors, &body).await;
    };
    if head.method == "GET" && head.path == "/events" {
        return handle_sse(stream, inner, &cors).await;
    }

    let start = std::mem::take(&mut head.leftover);
    let body = match read_http_body(&mut stream, start, head.content_length).await {
        Ok(body) => body,
        Err(err) => return send_head_error(&mut stream, &cors, err).await,
    };
    match inner.route(role, &head, &body).await {
        Ok(value) => send_json(&mut stream, "200 OK", &cors, &value).await,
        Err(ApiError(status, message)) => {
            send_json(&mut stream, status, &cors, &json!({ "error": message })).await
        }
    }
}

async fn handle_sse(
    mut stream: TcpStream,
    inner: Arc<BridgeInner>,
    cors: &str,
) -> std::io::Result<()> {
    let mut rx = inner.tx.subscribe();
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

    let mut keepalive = tokio::time::interval(KEEPALIVE);
    keepalive.tick().await;

    loop {
        let frame = tokio::select! {
            msg = rx.recv() => match msg {
                Ok(json) => format!("data: {json}\n\n"),
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    let state = inner.state.read().await.clone();
                    match serde_json::to_string(&BridgeEvent::StateUpdated { state }) {
                        Ok(json) => format!("data: {json}\n\n"),
                        Err(_) => continue,
                    }
                }
                Err(broadcast::error::RecvError::Closed) => break,
            },
            _ = keepalive.tick() => {
                let mut state = inner.state.write().await;
                if drop_absent_agents(&mut state.agents, now_epoch()) {
                    inner.emit(&BridgeEvent::PresenceUpdated {
                        agents: state.agents.clone(),
                    });
                }
                ": keepalive\n\n".to_string()
            }
        };
        if !sse_write(&mut stream, frame.as_bytes()).await {
            break;
        }
    }
    Ok(())
}
