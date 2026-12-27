//! Optional localhost-only multiplayer client for `themr bridge`.
//!
//! Completely inert and offline when disconnected: zero network calls until
//! the user connects or opens a `#bridge=...&token=...` link.

use leptos::prelude::*;
use serde_json::Value;
use themr_engine::Palette;
use themr_engine::live::{
    AgentPresence, BridgeEvent, Proposal, RoomState, TokenNote, merge, palette_from_value,
    palette_value,
};

use crate::state::{Studio, same_content};
use crate::storage;

#[derive(Clone, Copy)]
pub struct LiveClient {
    pub bridge_url: RwSignal<String>,
    pub token: RwSignal<String>,
    pub connected: RwSignal<bool>,
    pub connecting: RwSignal<bool>,
    /// The stream dropped and the browser is trying to open it again.
    pub retrying: RwSignal<bool>,
    pub error: RwSignal<String>,
    pub allow_direct_edit: RwSignal<bool>,
    pub agents: RwSignal<Vec<AgentPresence>>,
    pub proposals: RwSignal<Vec<Proposal>>,
    pub notes: RwSignal<Vec<TokenNote>>,
    pub preview_proposal_id: RwSignal<Option<String>>,
    /// The state the bridge last got from here, so an unchanged one is not
    /// sent again.
    sent: StoredValue<String>,
    /// The draft a bridge file was opened as, and the name inside the file.
    file: StoredValue<Option<(String, String)>>,
    /// Counts connections, so an answer to an abandoned one is ignored.
    attempt: StoredValue<u32>,
}

impl LiveClient {
    pub fn new() -> Self {
        Self {
            bridge_url: RwSignal::new("http://127.0.0.1:4321".to_string()),
            token: RwSignal::new(String::new()),
            connected: RwSignal::new(false),
            connecting: RwSignal::new(false),
            retrying: RwSignal::new(false),
            error: RwSignal::new(String::new()),
            allow_direct_edit: RwSignal::new(false),
            agents: RwSignal::new(Vec::new()),
            proposals: RwSignal::new(Vec::new()),
            notes: RwSignal::new(Vec::new()),
            preview_proposal_id: RwSignal::new(None),
            sent: StoredValue::new(String::new()),
            file: StoredValue::new(None),
            attempt: StoredValue::new(0),
        }
    }

    pub fn pending_count(&self) -> usize {
        self.proposals
            .with(|list| list.iter().filter(|p| p.status == "pending").count())
    }

    pub fn agent_count(&self) -> usize {
        self.agents.with(Vec::len)
    }

    /// What the connection is doing, in one or two words.
    pub fn status(&self) -> &'static str {
        if self.retrying.get() {
            "Reconnecting…"
        } else if self.connected.get() {
            "Connected"
        } else if self.connecting.get() {
            "Connecting…"
        } else {
            "Offline"
        }
    }

    fn apply_room(&self, room: RoomState) {
        self.agents.set(room.agents);
        self.proposals.set(room.proposals);
        self.notes.set(room.notes);
    }

    pub fn disconnect(&self) {
        close_active_event_source();
        self.attempt.update_value(|n| *n = n.wrapping_add(1));
        self.connected.set(false);
        self.connecting.set(false);
        self.retrying.set(false);
        self.preview_proposal_id.set(None);
        self.agents.set(Vec::new());
        self.proposals.set(Vec::new());
        self.notes.set(Vec::new());
        self.sent.set_value(String::new());
        self.file.set_value(None);
    }

    pub fn connect(&self, studio: Studio) {
        let raw_url = self.bridge_url.get_untracked().trim().to_string();
        let token = self.token.get_untracked().trim().to_string();
        if raw_url.is_empty() || token.is_empty() {
            self.error
                .set("Enter both the bridge URL and the owner token.".into());
            return;
        }
        let url = match parse_localhost_bridge_url(&raw_url) {
            Ok(url) => url,
            Err(message) => {
                self.error.set(message);
                return;
            }
        };
        self.disconnect();
        self.error.set(String::new());
        self.connecting.set(true);
        self.bridge_url.set(url.clone());

        let live = *self;
        let attempt = self.attempt.get_value();
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            // An event stream cannot report why it was refused, so the
            // credentials are checked with a plain request first.
            let room =
                fetch_json::<RoomState>("GET", &format!("{url}/api/state"), &token, None).await;
            if live.attempt.get_value() != attempt {
                return;
            }
            live.connecting.set(false);
            match room {
                Ok(room) => {
                    let from_file = room.palette_from_file.then(|| room.active_palette.clone());
                    live.apply_room(room);
                    let opened = from_file.and_then(|file| live.open_file(&file, studio));
                    open_event_source(&url, &token, live, studio);
                    studio.say(match opened {
                        Some(name) => format!("connected; opened {name} from the bridge's file"),
                        None => "connected to local bridge".to_string(),
                    });
                    live.push_state(studio);
                }
                Err(message) => live.error.set(message),
            }
        });
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (live, studio, url, token, attempt);
    }

    /// Open the palette the bridge read from its file, as one undo step. The
    /// studio follows the file here; pushing first would overwrite it.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    fn open_file(&self, file: &Value, studio: Studio) -> Option<String> {
        let mut palette = palette_from_value(file).ok()?;
        if same_content(&palette, &studio.palette_untracked()) {
            return None;
        }
        let in_file = palette.name.clone();
        let draft = storage::draft_names().into_iter().find(|name| {
            storage::plain_name(name) == in_file
                && storage::load_draft(name).is_some_and(|d| same_content(&d, &palette))
        });
        match draft {
            Some(name) => {
                palette.name = name;
                studio.commit(palette);
            }
            None => studio.save_as_new_wip(palette),
        }
        self.file
            .set_value(Some((studio.palette_untracked().name, in_file.clone())));
        Some(in_file)
    }

    /// The name the bridge sees: a draft marker means nothing outside this
    /// browser, and a file keeps the name it came with.
    fn wire_name(&self, name: &str) -> String {
        self.file.with_value(|file| match file {
            Some((draft, in_file)) if draft == name => in_file.clone(),
            _ => storage::plain_name(name).to_string(),
        })
    }

    pub fn push_state(&self, studio: Studio) {
        if !self.connected.get_untracked() {
            return;
        }
        let mut palette = studio.palette_untracked();
        palette.name = self.wire_name(&palette.name);
        let mut compare = vec![palette.name.clone()];
        compare.extend(studio.compare_names.get_untracked());
        let body = serde_json::json!({
            "activePalette": palette_value(&palette),
            "wipNames": studio.drafts.get_untracked(),
            "savedNames": studio.saved.get_untracked(),
            "compareList": compare,
            "allowDirectEdit": self.allow_direct_edit.get_untracked(),
        });
        let text = body.to_string();
        if self.sent.with_value(|sent| *sent == text) {
            return;
        }
        self.sent.set_value(text);
        let live = *self;
        self.post("/api/state", body, move |result| match result {
            Ok(()) => live.error.set(String::new()),
            Err(message) => {
                live.sent.set_value(String::new());
                live.error.set(message);
            }
        });
    }

    fn post(
        &self,
        path: &'static str,
        body: Value,
        done: impl FnOnce(Result<(), String>) + 'static,
    ) {
        let url = format!("{}{path}", self.bridge_url.get_untracked());
        let token = self.token.get_untracked().trim().to_string();
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            done(
                fetch_json::<Value>("POST", &url, &token, Some(&body))
                    .await
                    .map(|_| ()),
            );
        });
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (url, token, body, done);
    }

    pub fn accept(&self, id: &str, studio: Studio) {
        let found = self
            .proposals
            .with_untracked(|list| list.iter().find(|p| p.id == id).cloned());
        let Some(proposal) = found else {
            return;
        };
        studio.commit_drag();
        let ours = studio.palette_untracked();
        match proposal_result(&proposal, &ours) {
            Some(merged) if same_content(&merged, &ours) => {
                studio.say("the palette already has everything in this proposal");
            }
            Some(merged) => {
                studio.commit_edit(merged);
                studio.say(format!("applied proposal from {}", proposal.agent));
            }
            None => {
                self.error
                    .set("This proposal does not fit the palette; nothing was changed.".into());
                return;
            }
        }
        self.resolve(id, "accept");
    }

    pub fn dismiss(&self, id: &str) {
        self.resolve(id, "dismiss");
    }

    fn resolve(&self, id: &str, action: &'static str) {
        if self.preview_proposal_id.get_untracked().as_deref() == Some(id) {
            self.preview_proposal_id.set(None);
        }
        self.set_status(
            id,
            if action == "accept" {
                "accepted"
            } else {
                "dismissed"
            },
        );
        let live = *self;
        let id = id.to_string();
        let body = serde_json::json!({ "id": id, "action": action });
        self.post("/api/proposals/resolve", body, move |result| {
            if let Err(message) = result {
                live.set_status(&id, "pending");
                live.error.set(message);
            }
        });
    }

    fn set_status(&self, id: &str, status: &str) {
        self.proposals.update(|list| {
            for proposal in list.iter_mut().filter(|p| p.id == id) {
                proposal.status = status.to_string();
            }
        });
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    fn handle(&self, event: BridgeEvent, studio: Studio) {
        match event {
            BridgeEvent::StateUpdated { state } => {
                self.allow_direct_edit.set(state.allow_direct_edit);
                self.apply_room(state);
            }
            BridgeEvent::PresenceUpdated { agents } => self.agents.set(agents),
            BridgeEvent::ProposalAdded { proposal } => {
                let message = format!("proposal from {}: {}", proposal.agent, proposal.title);
                self.proposals.update(|list| {
                    list.retain(|p| p.id != proposal.id);
                    list.push(proposal);
                });
                studio.say(message);
            }
            BridgeEvent::ProposalResolved { id, status } => self.set_status(&id, &status),
            BridgeEvent::DirectEdit {
                agent,
                title,
                palette,
                base_palette,
            } => {
                if !self.allow_direct_edit.get_untracked() {
                    return;
                }
                studio.commit_drag();
                let ours = studio.palette_untracked();
                if let Some(next) = merged(&base_palette, &palette, &ours)
                    && !same_content(&next, &ours)
                {
                    studio.commit_edit(next);
                    studio.say(format!("co-edit from {agent}: {title}"));
                }
            }
            BridgeEvent::NoteAdded { note } => {
                let message = format!("note from {} on {}", note.agent, note.primitive);
                self.notes.update(|list| {
                    list.retain(|n| n.id != note.id);
                    list.push(note);
                });
                studio.say(message);
            }
            BridgeEvent::CompareUpdated { mut compare_list } => {
                let active = self.wire_name(&studio.palette_untracked().name);
                compare_list.retain(|name| *name != active);
                studio.set_compare_names(compare_list);
            }
        }
    }

    pub fn set_allow_direct(&self, allow: bool, studio: Studio) {
        self.allow_direct_edit.set(allow);
        self.push_state(studio);
    }
}

/// `theirs` applied to `ours`. Without a base the agent sent a whole palette.
fn merged(base: &Value, theirs: &Value, ours: &Palette) -> Option<Palette> {
    let theirs = palette_from_value(theirs).ok()?;
    let base = if base.is_null() {
        ours.clone()
    } else {
        palette_from_value(base).ok()?
    };
    merge(&base, &theirs, ours).ok()
}

/// What accepting `proposal` would make of `ours`.
pub fn proposal_result(proposal: &Proposal, ours: &Palette) -> Option<Palette> {
    merged(&proposal.base_palette, &proposal.palette, ours)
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
fn open_event_source(url: &str, token: &str, live: LiveClient, studio: Studio) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    let token = String::from(js_sys::encode_uri_component(token));
    let Ok(source) = web_sys::EventSource::new(&format!("{url}/events?token={token}")) else {
        live.error
            .set("The browser refused to open the bridge's event stream.".into());
        return;
    };
    live.connected.set(true);

    let on_snapshot =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |ev: web_sys::MessageEvent| {
            if let Some(raw) = ev.data().as_string()
                && let Ok(room) = serde_json::from_str::<RoomState>(&raw)
            {
                live.apply_room(room);
                // A bridge that restarted knows nothing about this palette.
                if live.retrying.get_untracked() {
                    live.retrying.set(false);
                    live.error.set(String::new());
                    live.sent.set_value(String::new());
                    live.push_state(studio);
                }
            }
        });
    let _ =
        source.add_event_listener_with_callback("snapshot", on_snapshot.as_ref().unchecked_ref());

    let on_message =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |ev: web_sys::MessageEvent| {
            if let Some(raw) = ev.data().as_string()
                && let Ok(event) = serde_json::from_str::<BridgeEvent>(&raw)
            {
                live.handle(event, studio);
            }
        });
    source.set_onmessage(Some(on_message.as_ref().unchecked_ref()));

    let stream = source.clone();
    let on_error = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
        if stream.ready_state() == web_sys::EventSource::CLOSED {
            // `disconnect` drops this closure, so it has to wait for the end
            // of the callback.
            wasm_bindgen_futures::spawn_local(async move {
                live.disconnect();
                live.error.set(
                    "The bridge closed the connection. If it was restarted, it has a new owner \
                     token."
                        .into(),
                );
            });
        } else {
            live.retrying.set(true);
        }
    });
    source.set_onerror(Some(on_error.as_ref().unchecked_ref()));

    ACTIVE_SSE.with(|slot| {
        *slot.borrow_mut() = Some(ActiveSse {
            source,
            _on_snapshot: on_snapshot,
            _on_message: on_message,
            _on_error: on_error,
        });
    });
}

#[cfg(target_arch = "wasm32")]
async fn fetch_json<T: serde::de::DeserializeOwned>(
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
        .map_err(|_| {
            "Could not reach the bridge. Check that `themr bridge` is running, and that the \
             browser may reach your local network if it asked."
                .to_string()
        })?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use themr_engine::{Oklch, preset};

    fn studio(name: &str) -> (Owner, Studio, LiveClient) {
        let owner = Owner::new();
        owner.set();
        (owner, Studio::new(preset(name).unwrap()), LiveClient::new())
    }

    fn proposal(base: &Palette, next: &Palette) -> Proposal {
        Proposal {
            id: "p1".into(),
            agent: "claude".into(),
            title: "Warmer red".into(),
            rationale: String::new(),
            palette: palette_value(next),
            base_palette: palette_value(base),
            changes: vec!["hues.red".into()],
            failures_before: 0,
            failures_after: 0,
            direct: false,
            status: "pending".into(),
        }
    }

    #[test]
    fn accepting_keeps_edits_made_since_and_is_one_undo_step() {
        let (_owner, studio, live) = studio("Nord");
        let base = studio.palette_untracked();
        let mut next = base.clone();
        next.hues.red = Oklch::new(0.6, 0.1, 30.0);
        live.proposals.set(vec![proposal(&base, &next)]);

        let blue = Oklch::new(0.7, 0.1, 250.0);
        studio.edit_foundations(|f| f.motion.fast_ms = 90);
        let mut mine = studio.palette_untracked();
        mine.hues.blue = blue;
        studio.commit_edit(mine);
        let steps = studio.history.get_untracked().past.len();

        live.accept("p1", studio);
        let after = studio.palette_untracked();
        assert_eq!(after.hues.red, next.hues.red);
        assert_eq!(after.hues.blue, blue);
        assert_eq!(after.name, "Nord (WIP)");
        assert_eq!(studio.history.get_untracked().past.len(), steps + 1);
        assert_eq!(live.pending_count(), 0);
    }

    #[test]
    fn a_direct_edit_needs_permission() {
        let (_owner, studio, live) = studio("Nord");
        let base = studio.palette_untracked();
        let mut next = base.clone();
        next.hues.red = Oklch::new(0.6, 0.1, 30.0);
        let edit = || BridgeEvent::DirectEdit {
            agent: "claude".into(),
            title: "red".into(),
            palette: palette_value(&next),
            base_palette: palette_value(&base),
        };
        live.handle(edit(), studio);
        assert_eq!(studio.palette_untracked(), base);
        live.allow_direct_edit.set(true);
        live.handle(edit(), studio);
        assert_eq!(studio.palette_untracked().hues.red, next.hues.red);
    }

    #[test]
    fn a_bridge_file_opens_as_a_draft_and_keeps_its_own_name() {
        let (_owner, studio, live) = studio("Nord");
        let mut file = preset("Wana Dark").unwrap();
        file.hues.red = Oklch::new(0.6, 0.1, 30.0);
        for expected in ["Wana Dark (WIP)", "Wana Dark (WIP)"] {
            live.open_file(&palette_value(&file), studio);
            assert_eq!(studio.palette_untracked().name, expected);
            studio.load_any("Nord");
        }
        file.hues.red = Oklch::new(0.7, 0.1, 30.0);
        live.open_file(&palette_value(&file), studio);
        assert_eq!(studio.palette_untracked().name, "Wana Dark 2 (WIP)");
        assert_eq!(live.wire_name("Wana Dark 2 (WIP)"), "Wana Dark");
        assert_eq!(live.wire_name("Nord (WIP)"), "Nord");
        studio.do_undo();
        assert_eq!(studio.palette_untracked().name, "Nord");
    }
}
