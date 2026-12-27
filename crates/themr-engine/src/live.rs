//! The wire contract between the studio and `themr bridge`, plus the merge that
//! both ends apply to a proposal.
//!
//! Only shapes and pure functions live here; sockets stay in the CLI and the
//! browser client. One definition means neither end can drift from the other.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::map::primitive_keys;
use crate::model::{Mode, NeutralKey, Palette, PrimitiveKey, dependent_slots};
use crate::native::{NativeError, from_native_json, to_native_json};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AgentPresence {
    pub name: String,
    pub role: String,
    pub last_seen_epoch: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    pub id: String,
    pub agent: String,
    pub title: String,
    pub rationale: String,
    pub palette: Value,
    /// The palette the agent was looking at. Accepting applies the difference
    /// between this and `palette`, so edits made since then survive.
    #[serde(default)]
    pub base_palette: Value,
    /// The tokens the proposal changes, e.g. `text.muted`.
    #[serde(default)]
    pub changes: Vec<String>,
    pub failures_before: usize,
    pub failures_after: usize,
    pub direct: bool,
    /// `pending`, `accepted` or `dismissed`.
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct TokenNote {
    pub id: String,
    pub agent: String,
    pub primitive: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct RoomState {
    pub active_palette: Value,
    /// Names of the owner's drafts. The bridge holds names only, not contents.
    pub wip_names: Vec<String>,
    /// Names of the owner's saved palettes. Names only, as above.
    #[serde(default)]
    pub saved_names: Vec<String>,
    pub compare_list: Vec<String>,
    pub agents: Vec<AgentPresence>,
    pub proposals: Vec<Proposal>,
    pub notes: Vec<TokenNote>,
    pub allow_direct_edit: bool,
    /// The palette came from `--file`, and no studio has replaced it yet: a
    /// studio that connects has to load it instead of overwriting it.
    #[serde(default)]
    pub palette_from_file: bool,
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
        #[serde(default)]
        base_palette: Value,
    },
    NoteAdded {
        note: TokenNote,
    },
    CompareUpdated {
        compare_list: Vec<String>,
    },
}

/// The native document as a JSON value: what the wire carries.
pub fn palette_value(p: &Palette) -> Value {
    serde_json::from_str(&to_native_json(p)).expect("a native document is JSON")
}

pub fn palette_from_value(value: &Value) -> Result<Palette, NativeError> {
    from_native_json(&value.to_string())
}

/// A colour moves as one: mixing one side's lightness with the other's chroma
/// gives a colour nobody chose. Everything else that is an object is a group.
fn is_leaf(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.contains_key("l") && map.contains_key("c"),
        _ => true,
    }
}

fn differences(path: &str, base: Option<&Value>, next: Option<&Value>, out: &mut Vec<String>) {
    if base == next {
        return;
    }
    if base.is_none_or(is_leaf) && next.is_none_or(is_leaf) {
        out.push(path.to_string());
        return;
    }
    let empty = Map::new();
    let a = base.and_then(Value::as_object).unwrap_or(&empty);
    let b = next.and_then(Value::as_object).unwrap_or(&empty);
    for key in a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))) {
        // A palette's name is its identity, never part of a change to it.
        if path.is_empty() && key == "name" {
            continue;
        }
        let child = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        differences(&child, a.get(key), b.get(key), out);
    }
}

/// The tokens that differ between two palettes, in document order.
pub fn changed_tokens(base: &Palette, next: &Palette) -> Vec<String> {
    let mut out = Vec::new();
    differences(
        "",
        Some(&palette_value(base)),
        Some(&palette_value(next)),
        &mut out,
    );
    out
}

fn merge_value(
    base: Option<&Value>,
    theirs: Option<&Value>,
    ours: Option<&Value>,
) -> Option<Value> {
    if theirs == base {
        return ours.cloned();
    }
    let group = |v: Option<&Value>| v.is_none_or(|v| !is_leaf(v));
    if !(group(base) && group(theirs) && group(ours)) {
        return theirs.cloned();
    }
    let empty = Map::new();
    let map = |v: Option<&'_ Value>| v.and_then(Value::as_object).unwrap_or(&empty).clone();
    let (base, theirs, ours) = (map(base), map(theirs), map(ours));
    let mut out = Map::new();
    for key in ours.keys().chain(theirs.keys()) {
        if let Some(value) = merge_value(base.get(key), theirs.get(key), ours.get(key)) {
            out.insert(key.clone(), value);
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// Apply what `theirs` changed relative to `base` onto `ours`. Tokens only
/// `ours` touched stay; on a token both touched, `theirs` wins, because the
/// owner is the one accepting it.
pub fn merge(base: &Palette, theirs: &Palette, ours: &Palette) -> Result<Palette, NativeError> {
    let merged = merge_value(
        Some(&palette_value(base)),
        Some(&palette_value(theirs)),
        Some(&palette_value(ours)),
    )
    .unwrap_or_default();
    let mut palette = palette_from_value(&merged)?;
    palette.name = ours.name.clone();
    // An agent that edits a colour in the document rarely updates what follows
    // from it, which `set_primitive` does for an edit made here.
    for key in primitive_keys() {
        if palette.primitive(key) == ours.primitive(key) {
            continue;
        }
        for slot in dependent_slots(key) {
            if palette.passthrough.get(*slot) == ours.passthrough.get(*slot) {
                palette.passthrough.remove(*slot);
            }
        }
        if key == PrimitiveKey::Neutral(NeutralKey::Bg) && palette.mode == ours.mode {
            palette.mode = Mode::of_canvas(palette.neutral.bg);
        }
    }
    Ok(palette)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Oklch;
    use crate::model::HueKey;
    use crate::presets::preset;

    #[test]
    fn accepting_a_stale_proposal_keeps_newer_edits() {
        let base = preset("Wana Dark").unwrap();
        let mut theirs = base.clone();
        theirs.name = "Agent idea".into();
        theirs.hues.red = Oklch::new(0.6, 0.12, 25.0);
        let mut ours = base.clone();
        ours.name = "Wana Dark (WIP)".into();
        ours.hues.blue = Oklch::new(0.7, 0.1, 250.0);
        ours.semantic.accent = HueKey::Blue;

        let merged = merge(&base, &theirs, &ours).unwrap();
        assert_eq!(merged.hues.red, theirs.hues.red);
        assert_eq!(merged.hues.blue, ours.hues.blue);
        assert_eq!(merged.semantic.accent, HueKey::Blue);
        assert_eq!(merged.name, "Wana Dark (WIP)");
        assert_eq!(changed_tokens(&base, &theirs), ["hues.red"]);
    }

    #[test]
    fn merging_a_whole_other_palette_gives_that_palette() {
        let base = preset("Wana Dark").unwrap();
        let theirs = preset("Flexoki Light").unwrap();
        let mut merged = merge(&base, &theirs, &base).unwrap();
        assert_eq!(merged.name, "Wana Dark");
        merged.name = theirs.name.clone();
        assert_eq!(merged, theirs, "defaults that serde skips are removed too");
    }

    #[test]
    fn a_changed_colour_takes_what_follows_from_it_along() {
        let mut base = preset("Wana Dark").unwrap();
        for slot in ["base12", "base14"] {
            base.passthrough.insert(slot.into(), "123456".into());
        }
        let mut theirs = base.clone();
        theirs.hues.red = Oklch::new(0.6, 0.12, 25.0);
        theirs.neutral.bg = Oklch::new(0.96, 0.01, 85.0);
        let merged = merge(&base, &theirs, &base).unwrap();
        assert_eq!(merged.mode, Mode::Light);
        assert_eq!(merged.passthrough.keys().collect::<Vec<_>>(), ["base14"]);
    }

    #[test]
    fn merging_is_idempotent_and_an_unchanged_proposal_is_a_no_op() {
        let base = preset("Nord").unwrap();
        let mut theirs = base.clone();
        theirs.text.muted.l = 0.9;
        let once = merge(&base, &theirs, &base).unwrap();
        assert_eq!(merge(&base, &theirs, &once).unwrap(), once);
        assert_eq!(merge(&base, &base, &once).unwrap(), once);
        assert!(changed_tokens(&base, &base).is_empty());
    }
}
