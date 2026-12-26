//! Optional localhost-only multiplayer client for `themr bridge`.
//!
//! Completely inert and offline when disconnected: zero network calls until
//! the user connects or opens a `#bridge=...&token=...` link.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use themr_engine::{Palette, from_native_json, to_native_json};

use crate::state::Studio;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LiveAgent {
    pub name: String,
    pub role: String,
    pub last_seen_epoch: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LiveProposal {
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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LiveNote {
    pub id: String,
    pub agent: String,
    pub primitive: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LiveRoomState {
    pub active_palette: Value,
    pub wip_names: Vec<String>,
    pub compare_list: Vec<String>,
    pub agents: Vec<LiveAgent>,
    pub proposals: Vec<LiveProposal>,
    pub notes: Vec<LiveNote>,
    pub allow_direct_edit: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum LiveBridgeEvent {
    StateUpdated {
        state: LiveRoomState,
    },
    PresenceUpdated {
        agents: Vec<LiveAgent>,
    },
    ProposalAdded {
        proposal: LiveProposal,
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
        note: LiveNote,
    },
    CompareUpdated {
        compare_list: Vec<String>,
    },
}

#[derive(Clone, Copy)]
pub struct LiveClient {
    pub bridge_url: RwSignal<String>,
    pub token: RwSignal<String>,
    pub connected: RwSignal<bool>,
    pub connecting: RwSignal<bool>,
    pub error: RwSignal<String>,
    pub allow_direct_edit: RwSignal<bool>,
    pub agents: RwSignal<Vec<LiveAgent>>,
    pub proposals: RwSignal<Vec<LiveProposal>>,
    pub notes: RwSignal<Vec<LiveNote>>,
    pub preview_proposal_id: RwSignal<Option<String>>,
    /// Guard so an incoming direct-edit doesn't immediately echo back.
    pub suppress_echo: RwSignal<bool>,
}

impl LiveClient {
    pub fn new() -> Self {
        Self {
            bridge_url: RwSignal::new("http://127.0.0.1:4321".to_string()),
            token: RwSignal::new(String::new()),
            connected: RwSignal::new(false),
            connecting: RwSignal::new(false),
            error: RwSignal::new(String::new()),
            allow_direct_edit: RwSignal::new(false),
            agents: RwSignal::new(Vec::new()),
            proposals: RwSignal::new(Vec::new()),
            notes: RwSignal::new(Vec::new()),
            preview_proposal_id: RwSignal::new(None),
            suppress_echo: RwSignal::new(false),
        }
    }

    pub fn pending_count(&self) -> usize {
        self.proposals
            .get()
            .iter()
            .filter(|p| p.status == "pending")
            .count()
    }

    pub fn agent_count(&self) -> usize {
        self.agents.get().len()
    }

    pub fn apply_snapshot(&self, snap: LiveRoomState) {
        self.agents.set(snap.agents);
        self.proposals.set(snap.proposals);
        self.notes.set(snap.notes);
        self.allow_direct_edit.set(snap.allow_direct_edit);
    }

    pub fn disconnect(&self) {
        close_active_event_source();
        self.connected.set(false);
        self.connecting.set(false);
        self.preview_proposal_id.set(None);
    }

    pub fn connect(&self, studio: Studio) {
        let raw_url = self.bridge_url.get_untracked().trim().to_string();
        let token = self.token.get_untracked().trim().to_string();
        if raw_url.is_empty() || token.is_empty() {
            self.error
                .set("Enter both bridge URL and owner token.".into());
            return;
        }
        let clean_url = match parse_localhost_bridge_url(&raw_url) {
            Ok(u) => u,
            Err(msg) => {
                self.error.set(msg);
                return;
            }
        };
        self.disconnect();
        self.error.set(String::new());
        self.connecting.set(true);
        self.bridge_url.set(clean_url.clone());

        let live = *self;
        #[cfg(target_arch = "wasm32")]
        {
            wasm_bindgen_futures::spawn_local(async move {
                // Validate credentials via GET /api/state before opening SSE.
                match fetch_json::<LiveRoomState>(
                    "GET",
                    &format!("{clean_url}/api/state"),
                    &token,
                    None,
                )
                .await
                {
                    Ok(snap) => {
                        live.apply_snapshot(snap);
                        open_event_source(clean_url.clone(), token.clone(), live, studio);
                        live.connecting.set(false);
                        live.connected.set(true);
                        studio.say("connected to local bridge");
                        // Immediately sync studio's active palette/WIPs/compare to bridge.
                        live.push_state(studio);
                    }
                    Err(msg) => {
                        live.connecting.set(false);
                        live.connected.set(false);
                        live.error.set(msg);
                    }
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (live, studio);
        }
    }

    pub fn push_state(&self, studio: Studio) {
        if !self.connected.get_untracked() {
            return;
        }
        if self.suppress_echo.get_untracked() {
            self.suppress_echo.set(false);
            return;
        }
        let url = self
            .bridge_url
            .get_untracked()
            .trim()
            .trim_end_matches('/')
            .to_string();
        let token = self.token.get_untracked().trim().to_string();
        let palette = studio.palette_untracked();
        let Ok(palette_val) = serde_json::from_str::<Value>(&to_native_json(&palette)) else {
            return;
        };
        let mut compare = vec![palette.name.clone()];
        compare.extend(studio.compare_names.get_untracked());
        let body = serde_json::json!({
            "activePalette": palette_val,
            "wipNames": studio.drafts.get_untracked(),
            "compareList": compare,
            "allowDirectEdit": self.allow_direct_edit.get_untracked(),
        });
        let live = *self;
        #[cfg(target_arch = "wasm32")]
        {
            wasm_bindgen_futures::spawn_local(async move {
                if let Err(err) =
                    fetch_json::<Value>("POST", &format!("{url}/api/state"), &token, Some(&body))
                        .await
                {
                    live.error.set(err);
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (url, token, body, live);
        }
    }

    pub fn resolve_proposal(&self, id: String, action: &'static str, studio: Studio) {
        let url = self
            .bridge_url
            .get_untracked()
            .trim()
            .trim_end_matches('/')
            .to_string();
        let token = self.token.get_untracked().trim().to_string();

        if action == "accept"
            && let Some(prop) = self
                .proposals
                .get_untracked()
                .into_iter()
                .find(|p| p.id == id)
            && let Ok(mut p) = from_native_json(&prop.palette.to_string())
        {
            // Preserve the active palette's identity: proposals edit colours/tokens, never names.
            p.name = studio.palette_untracked().name;
            self.suppress_echo.set(true);
            studio.commit_edit(p);
            studio.say(format!("applied proposal from {}", prop.agent));
        }
        if self.preview_proposal_id.get_untracked().as_deref() == Some(id.as_str()) {
            self.preview_proposal_id.set(None);
        }

        // Optimistically update local proposal status.
        let status = if action == "accept" {
            "accepted"
        } else {
            "dismissed"
        };
        self.proposals.update(|list| {
            for p in list.iter_mut() {
                if p.id == id {
                    p.status = status.to_string();
                }
            }
        });

        let body = serde_json::json!({ "id": id, "action": action });
        let live = *self;
        #[cfg(target_arch = "wasm32")]
        {
            wasm_bindgen_futures::spawn_local(async move {
                if let Err(err) = fetch_json::<Value>(
                    "POST",
                    &format!("{url}/api/proposals/resolve"),
                    &token,
                    Some(&body),
                )
                .await
                {
                    live.error.set(err);
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (url, token, body, live);
        }
    }

    pub fn set_allow_direct(&self, allow: bool, studio: Studio) {
        self.allow_direct_edit.set(allow);
        self.push_state(studio);
    }
}

/// Parse and validate a localhost-only bridge URL (`http://127.0.0.1:<port>` or
/// `http://localhost:<port>`), rejecting userinfo (`user:pass@host`) and foreign hosts.
fn parse_localhost_bridge_url(raw: &str) -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let parsed = web_sys::Url::new(raw)
            .map_err(|_| "Invalid bridge URL; use http://127.0.0.1:<port>.".to_string())?;
        if parsed.protocol() != "http:" {
            return Err("Bridge URL must use http:// on localhost.".into());
        }
        if !parsed.username().is_empty() || !parsed.password().is_empty() {
            return Err("Bridge URL must not contain credentials.".into());
        }
        let host = parsed.hostname();
        if host != "127.0.0.1" && host != "localhost" {
            return Err("Bridge URL must target 127.0.0.1 or localhost.".into());
        }
        let port = parsed.port();
        if port.is_empty() {
            return Err("Bridge URL must include a port (e.g. http://127.0.0.1:4321).".into());
        }
        Ok(format!("http://{host}:{port}"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Ok(raw.trim_end_matches('/').to_string())
    }
}

/// Read `#bridge=...&token=...` from the URL fragment once on boot or hashchange.
/// Leaves `#palette=...` fragments untouched for `share_link`.
pub fn take_fragment_bridge() -> Option<(String, String)> {
    #[cfg(target_arch = "wasm32")]
    {
        let win = web_sys::window()?;
        let hash = win.location().hash().ok()?;
        let fragment = hash.strip_prefix('#')?;
        if !fragment.starts_with("bridge=") {
            return None;
        }
        let mut bridge = None;
        let mut token = None;
        for part in fragment.split('&') {
            if let Some((k, v)) = part.split_once('=') {
                let val = decode_uri_component(v);
                match k {
                    "bridge" => bridge = Some(val),
                    "token" => token = Some(val),
                    _ => {}
                }
            }
        }
        let pair = match (bridge, token) {
            (Some(b), Some(t)) if !b.is_empty() && !t.is_empty() => Some((b, t)),
            _ => None,
        };
        if pair.is_some()
            && let Ok(history) = win.history()
            && let Ok(href) = win.location().href()
            && let Some(base) = href.split('#').next()
        {
            let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(base));
        }
        pair
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

pub fn proposal_palette(prop: &LiveProposal) -> Option<Palette> {
    from_native_json(&prop.palette.to_string()).ok()
}

#[cfg(target_arch = "wasm32")]
fn decode_uri_component(raw: &str) -> String {
    js_sys::decode_uri_component(raw)
        .ok()
        .and_then(|s| s.as_string())
        .unwrap_or_else(|| raw.to_string())
}

#[cfg(target_arch = "wasm32")]
struct ActiveSse {
    source: web_sys::EventSource,
    _on_snapshot: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::MessageEvent)>,
    _on_message: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::MessageEvent)>,
    _on_error: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
}

#[cfg(target_arch = "wasm32")]
std::thread_local! {
    static ACTIVE_SSE: std::cell::RefCell<Option<ActiveSse>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
fn close_active_event_source() {
    ACTIVE_SSE.with(|slot| {
        if let Some(active) = slot.borrow_mut().take() {
            active.source.close();
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn close_active_event_source() {}

#[cfg(target_arch = "wasm32")]
fn open_event_source(url: String, token: String, live: LiveClient, studio: Studio) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    let encoded_token = js_sys::encode_uri_component(&token)
        .as_string()
        .unwrap_or(token);
    let sse_url = format!("{url}/events?token={encoded_token}");
    let Ok(es) = web_sys::EventSource::new(&sse_url) else {
        live.error
            .set("Failed to open EventSource to bridge.".into());
        return;
    };

    let on_snapshot =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |ev: web_sys::MessageEvent| {
            if let Some(raw) = ev.data().as_string()
                && let Ok(snap) = serde_json::from_str::<LiveRoomState>(&raw)
            {
                live.apply_snapshot(snap);
            }
        });
    let _ = es.add_event_listener_with_callback("snapshot", on_snapshot.as_ref().unchecked_ref());

    let on_message =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |ev: web_sys::MessageEvent| {
            let Some(raw) = ev.data().as_string() else {
                return;
            };
            let Ok(event) = serde_json::from_str::<LiveBridgeEvent>(&raw) else {
                return;
            };
            match event {
                LiveBridgeEvent::StateUpdated { state } => {
                    live.apply_snapshot(state);
                }
                LiveBridgeEvent::PresenceUpdated { agents } => {
                    live.agents.set(agents);
                }
                LiveBridgeEvent::ProposalAdded { proposal } => {
                    let agent = proposal.agent.clone();
                    let title = proposal.title.clone();
                    live.proposals.update(|list| list.push(proposal));
                    studio.say(format!("proposal from {agent}: {title}"));
                }
                LiveBridgeEvent::ProposalResolved { id, status } => {
                    live.proposals.update(|list| {
                        for p in list.iter_mut() {
                            if p.id == id {
                                p.status = status.clone();
                            }
                        }
                    });
                }
                LiveBridgeEvent::DirectEdit {
                    agent,
                    title,
                    palette,
                } => {
                    if live.allow_direct_edit.get_untracked()
                        && let Ok(mut p) = from_native_json(&palette.to_string())
                    {
                        p.name = studio.palette_untracked().name;
                        live.suppress_echo.set(true);
                        studio.commit_edit(p);
                        studio.say(format!("co-edit from {agent}: {title}"));
                    }
                }
                LiveBridgeEvent::NoteAdded { note } => {
                    let agent = note.agent.clone();
                    let prim = note.primitive.clone();
                    live.notes.update(|list| list.push(note));
                    studio.say(format!("note from {agent} on {prim}"));
                }
                LiveBridgeEvent::CompareUpdated { compare_list } => {
                    let active_name = studio.palette_untracked().name;
                    let others: Vec<String> = compare_list
                        .into_iter()
                        .filter(|n| n != &active_name)
                        .take(5)
                        .collect();
                    if !others.is_empty() {
                        studio.set_compare_names(others);
                    }
                }
            }
        });
    es.set_onmessage(Some(on_message.as_ref().unchecked_ref()));

    let on_error = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
        if live.connected.get_untracked() {
            live.error
                .set("Bridge stream interrupted; retrying…".into());
        }
    });
    es.set_onerror(Some(on_error.as_ref().unchecked_ref()));

    ACTIVE_SSE.with(|slot| {
        *slot.borrow_mut() = Some(ActiveSse {
            source: es,
            _on_snapshot: on_snapshot,
            _on_message: on_message,
            _on_error: on_error,
        });
    });
}

#[cfg(target_arch = "wasm32")]
async fn fetch_json<T: for<'de> Deserialize<'de>>(
    method: &str,
    url: &str,
    token: &str,
    body: Option<&Value>,
) -> Result<T, String> {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    let win = web_sys::window().ok_or("no browser window")?;
    let opts = web_sys::RequestInit::new();
    opts.set_method(method);
    opts.set_mode(web_sys::RequestMode::Cors);

    let headers = web_sys::Headers::new().map_err(|_| "cannot allocate headers")?;
    let _ = headers.set("X-Themr-Token", token);
    if let Some(val) = body {
        let _ = headers.set("Content-Type", "application/json");
        let text = serde_json::to_string(val).map_err(|e| e.to_string())?;
        opts.set_body(&JsValue::from_str(&text));
    }
    opts.set_headers(&headers);

    let request = web_sys::Request::new_with_str_and_init(url, &opts)
        .map_err(|_| "failed to construct bridge request")?;
    let resp_val = JsFuture::from(win.fetch_with_request(&request))
        .await
        .map_err(|_| "could not reach local bridge — is `themr bridge` running?".to_string())?;
    let resp: web_sys::Response = resp_val
        .dyn_into()
        .map_err(|_| "unexpected fetch response")?;
    let text = JsFuture::from(resp.text().map_err(|_| "cannot read response")?)
        .await
        .map_err(|_| "cannot decode response body")?
        .as_string()
        .unwrap_or_default();

    if !resp.ok() {
        let detail = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(String::from))
            .unwrap_or_else(|| format!("bridge returned HTTP {}", resp.status()));
        return Err(detail);
    }

    serde_json::from_str(&text).map_err(|e| format!("invalid bridge JSON: {e}"))
}
