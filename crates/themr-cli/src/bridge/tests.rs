use std::path::PathBuf;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::*;
use crate::tools::get_palette;

async fn spawn_test_bridge(
    file: Option<PathBuf>,
) -> (String, String, String, tokio::task::JoinHandle<()>) {
    let server = BridgeServer::bind(BridgeConfig {
        owner_token: Some("owner-secret-token".into()),
        agent_token: Some("agent-secret-token".into()),
        file,
        ..Default::default()
    })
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
    for (owner, agent) in [("   ", "agent-tok"), ("owner-tok", ""), ("same", "same")] {
        let config = BridgeConfig {
            owner_token: Some(owner.into()),
            agent_token: Some(agent.into()),
            ..Default::default()
        };
        assert!(BridgeServer::bind(config).await.is_err(), "{owner}/{agent}");
    }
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
    assert_eq!(
        parsed.name, "Wana Dark",
        "a proposal changes colours, not names"
    );
    assert_eq!(parsed.neutral, preset("Nord").unwrap().neutral);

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
fn cors_allows_localhost_the_hosted_app_and_configured_origins() {
    let extra = vec![validate_origin("https://themr.example.com/").unwrap()];
    for ok in [
        "http://127.0.0.1:5173",
        "http://localhost:8080",
        "https://themr.atalariq.dev",
        "https://themr.example.com",
    ] {
        assert!(origin_allowed(ok, &extra), "{ok}");
    }
    for no in ["https://evil.example.com", "http://127.0.0.1.evil.com"] {
        assert!(!origin_allowed(no, &extra), "{no}");
    }
    for bad in [
        "",
        "example.com",
        "https://",
        "https://a/b",
        "https://a\r\nX: y",
    ] {
        assert!(validate_origin(bad).is_err(), "{bad:?}");
    }
}

fn owner(url: &str, token: String) -> BridgeClient {
    BridgeClient::new(url, token, "owner".into()).unwrap()
}

#[tokio::test]
async fn a_palette_from_the_file_is_marked_until_the_studio_replaces_it() {
    let path = std::env::temp_dir().join(format!("themr-bridge-mark-{}.json", std::process::id()));
    std::fs::write(
        &path,
        themr_engine::to_native_json(&preset("Nord").unwrap()),
    )
    .unwrap();
    let (url, owner_tok, _agent, handle) = spawn_test_bridge(Some(path.clone())).await;
    let owner = owner(&url, owner_tok);

    let state: RoomState = owner.request_json("GET", "/api/state", None).await.unwrap();
    assert!(state.palette_from_file);
    assert_eq!(state.active_palette["name"], "Nord");

    // Lists and settings alone do not claim the palette.
    let lists = json!({ "wipNames": [], "allowDirectEdit": false });
    let _: Value = owner
        .request_json("POST", "/api/state", Some(&lists))
        .await
        .unwrap();
    let state: RoomState = owner.request_json("GET", "/api/state", None).await.unwrap();
    assert!(state.palette_from_file);

    let own = json!({ "activePalette": state.active_palette });
    let _: Value = owner
        .request_json("POST", "/api/state", Some(&own))
        .await
        .unwrap();
    let state: RoomState = owner.request_json("GET", "/api/state", None).await.unwrap();
    assert!(!state.palette_from_file);

    let _ = std::fs::remove_file(&path);
    handle.abort();
}

#[tokio::test]
async fn a_proposal_from_an_old_read_keeps_the_owners_newer_edit() {
    let (url, owner_tok, agent_tok, handle) = spawn_test_bridge(None).await;
    let owner = owner(&url, owner_tok);
    let agent = BridgeClient::new(&url, agent_tok, "claude".into()).unwrap();

    let read = agent.get_state().await.unwrap();
    let mut proposed = palette_from_value(&read.active_palette).unwrap();
    proposed.hues.red.l = 0.6;
    let mut newer = palette_from_value(&read.active_palette).unwrap();
    newer.hues.blue.l = 0.8;
    let body = json!({ "activePalette": palette_value(&newer) });
    let _: Value = owner
        .request_json("POST", "/api/state", Some(&body))
        .await
        .unwrap();

    let prop = agent
        .propose_palette("Red".into(), "".into(), palette_value(&proposed), false)
        .await
        .unwrap();
    assert_eq!(prop.changes, ["hues.red"]);
    let accept = json!({ "id": prop.id, "action": "accept" });
    let _: Value = owner
        .request_json("POST", "/api/proposals/resolve", Some(&accept))
        .await
        .unwrap();
    let after = agent.get_state().await.unwrap();
    let after = palette_from_value(&after.active_palette).unwrap();
    assert_eq!(after.hues.red.l, 0.6);
    assert_eq!(after.hues.blue.l, 0.8, "the owner's edit survived");
    handle.abort();
}

#[tokio::test]
async fn the_room_stays_bounded_and_unknown_names_are_refused() {
    let (url, owner_tok, agent_tok, handle) = spawn_test_bridge(None).await;
    let owner = owner(&url, owner_tok);
    let agent = BridgeClient::new(&url, agent_tok, "claude".into()).unwrap();
    let nord = get_palette("Nord").unwrap();

    for _ in 0..(MAX_RESOLVED_PROPOSALS + 5) {
        let prop = agent
            .propose_palette("p".into(), "".into(), nord.clone(), false)
            .await
            .unwrap();
        let body = json!({ "id": prop.id, "action": "dismiss" });
        let _: Value = owner
            .request_json("POST", "/api/proposals/resolve", Some(&body))
            .await
            .unwrap();
    }
    for _ in 0..MAX_PENDING_PROPOSALS {
        agent
            .propose_palette("p".into(), "".into(), nord.clone(), false)
            .await
            .unwrap();
    }
    let full = agent
        .propose_palette("p".into(), "".into(), nord, false)
        .await
        .unwrap_err();
    assert!(full.message().contains("waiting"), "{full}");
    let state = agent.get_state().await.unwrap();
    assert_eq!(
        state.proposals.len(),
        MAX_RESOLVED_PROPOSALS + MAX_PENDING_PROPOSALS
    );

    let err = agent
        .set_compare(vec!["Nord".into(), "Nope".into()])
        .await
        .unwrap_err();
    assert!(err.message().contains("Nope"), "{err}");
    handle.abort();
}

#[test]
fn agents_expire_after_the_ttl() {
    let agent = |name: &str, at| AgentPresence {
        name: name.into(),
        role: "mcp".into(),
        last_seen_epoch: at,
    };
    let mut agents = vec![agent("old", 0), agent("new", AGENT_TTL_SECS)];
    assert!(drop_absent_agents(&mut agents, AGENT_TTL_SECS + 1));
    assert_eq!(agents.len(), 1);
    assert_eq!(agents[0].name, "new");
}
