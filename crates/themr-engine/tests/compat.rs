//! The compatibility promises in `docs/STABILITY.md`, held against files that
//! released versions wrote.
//!
//! Nothing under `tests/fixtures/` is regenerated to make a test pass. A
//! fixture that no longer reads is a broken promise, not a stale fixture; a
//! new release adds a folder next to the old ones.

use themr_engine::live::{BridgeEvent, RoomState, palette_from_value};
use themr_engine::{
    decode_palette, encode_palette, from_native_json, render_target, to_native_json,
};

macro_rules! fixture {
    ($path:literal) => {
        ($path, include_str!(concat!("fixtures/", $path)))
    };
}

const SLOT_MAPPED: (&str, &str) = fixture!("v0.7.0/slot-mapped.json");
const WANA_DARK: (&str, &str) = fixture!("v0.7.0/wana-dark.json");

#[test]
fn native_files_from_earlier_versions_read_and_write_the_same_bytes() {
    for (path, text) in [
        fixture!("v0.4.0/slot-mapped.json"),
        fixture!("v0.4.0/wana-dark.json"),
        SLOT_MAPPED,
        WANA_DARK,
    ] {
        let palette = from_native_json(text).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(to_native_json(&palette), text, "{path}");
    }
}

#[test]
fn a_share_link_from_an_earlier_version_opens() {
    let (path, text) = fixture!("v0.7.0/share-link.txt");
    let payload = text.trim();
    let palette = decode_palette(payload).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert_eq!(palette.name, "Wana Dark (WIP)");
    assert_eq!(palette.hues.blue.l, 0.6, "the edit travelled with the link");
    assert_eq!(encode_palette(&palette), payload, "{path}");
}

/// The hosted studio updates by itself while the installed `themr` does not, so
/// it has to understand an older bridge.
#[test]
fn messages_from_an_earlier_bridge_are_understood() {
    let (_, state) = fixture!("v0.7.0/bridge-state.json");
    let state: RoomState = serde_json::from_str(state).unwrap();
    assert_eq!(state.wip_names, ["Nord (WIP)"]);
    assert_eq!(state.notes[0].primitive, "red");
    let proposed = palette_from_value(&state.proposals[0].palette).unwrap();
    assert_eq!(proposed.hues.red.l, 0.7);

    let (path, events) = fixture!("v0.7.0/bridge-events.jsonl");
    let mut kinds = Vec::new();
    for line in events.lines().filter(|line| !line.is_empty()) {
        let event: BridgeEvent =
            serde_json::from_str(line).unwrap_or_else(|e| panic!("{path}: {e}: {line}"));
        kinds.push(match event {
            BridgeEvent::StateUpdated { .. } => "state",
            BridgeEvent::ProposalAdded { .. } => "proposal",
            BridgeEvent::NoteAdded { .. } => "note",
            BridgeEvent::CompareUpdated { .. } => "compare",
            _ => "other",
        });
    }
    for kind in ["state", "proposal", "note", "compare"] {
        assert!(kinds.contains(&kind), "{path} has no {kind}: {kinds:?}");
    }
}

/// Other tools parse these files, so both the layout and the colours of a given
/// palette hold. DESIGN.md and PROMPT.md are prose and may be reworded.
#[test]
fn scheme_files_keep_their_layout_and_colours() {
    let slot_mapped = from_native_json(SLOT_MAPPED.1).unwrap();
    let wana_dark = from_native_json(WANA_DARK.1).unwrap();
    for (palette, target, (path, want)) in [
        (
            &slot_mapped,
            "base16",
            fixture!("formats/slot-mapped.base16.yaml"),
        ),
        (
            &slot_mapped,
            "base24",
            fixture!("formats/slot-mapped.base24.yaml"),
        ),
        (
            &slot_mapped,
            "base24-json",
            fixture!("formats/slot-mapped.base24.json"),
        ),
        (
            &wana_dark,
            "base16",
            fixture!("formats/wana-dark.base16.yaml"),
        ),
        (
            &wana_dark,
            "base24",
            fixture!("formats/wana-dark.base24.yaml"),
        ),
        (
            &wana_dark,
            "base24-json",
            fixture!("formats/wana-dark.base24.json"),
        ),
    ] {
        assert_eq!(render_target(target, palette, "").unwrap(), want, "{path}");
    }
}
