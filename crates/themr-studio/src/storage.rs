//! localStorage persistence: saved palettes, multi-WIP drafts, last WIP pointer,
//! compare column list, and the working palette, all in native JSON v1.

use std::collections::BTreeMap;

use themr_engine::{Palette, from_native_json, preset, to_native_json};

const INDEX_KEY: &str = "themr.studio.palettes.v1";
const DRAFTS_KEY: &str = "themr.studio.drafts.v1";
const LAST_WIP_KEY: &str = "themr.studio.last_wip.v1";
const COMPARE_KEY: &str = "themr.studio.compare.v1";
const CURRENT_KEY: &str = "themr.studio.current.v1";
const CHROME_KEY: &str = "themr.studio.chrome.v1";
const ONBOARDED_KEY: &str = "themr.studio.onboarded.v1";
const LESSONS_KEY: &str = "themr.studio.lessons.v1";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn read_map(key: &str) -> BTreeMap<String, String> {
    storage()
        .and_then(|s| s.get_item(key).ok().flatten())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn write_map(key: &str, index: &BTreeMap<String, String>) -> bool {
    let Some(s) = storage() else {
        return false;
    };
    let Ok(raw) = serde_json::to_string(index) else {
        return false;
    };
    s.set_item(key, &raw).is_ok()
}

/// Generate a unique, non-colliding WIP draft name for `base` so an auto-fork
/// or fusion never silently overwrites an existing draft.
pub fn unique_wip_name(base: &str) -> String {
    let trimmed = base
        .trim()
        .strip_suffix(" (WIP)")
        .unwrap_or(base.trim())
        .trim();
    let stem = if trimmed.is_empty() {
        "Untitled"
    } else {
        trimmed
    };
    let existing = draft_names();
    let first = format!("{stem} (WIP)");
    if !existing.contains(&first) {
        return first;
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{stem} {n} (WIP)");
        if !existing.contains(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

/// Named saved palettes, sorted by name.
pub fn saved_names() -> Vec<String> {
    read_map(INDEX_KEY).keys().cloned().collect()
}

pub fn load(name: &str) -> Option<Palette> {
    read_map(INDEX_KEY)
        .get(name)
        .and_then(|raw| from_native_json(raw).ok())
}

pub fn save(name: &str, palette: &Palette) -> bool {
    let mut index = read_map(INDEX_KEY);
    // The saved key is the palette's identity: loading it must show the custom
    // name in the preset select, not the built-in it was derived from.
    let mut named = palette.clone();
    named.name = name.to_string();
    index.insert(name.to_string(), to_native_json(&named));
    write_map(INDEX_KEY, &index)
}

pub fn delete(name: &str) -> bool {
    let mut index = read_map(INDEX_KEY);
    index.remove(name);
    write_map(INDEX_KEY, &index)
}

/// Multi-WIP drafts, sorted by name.
pub fn draft_names() -> Vec<String> {
    read_map(DRAFTS_KEY).keys().cloned().collect()
}

pub fn load_draft(name: &str) -> Option<Palette> {
    read_map(DRAFTS_KEY)
        .get(name)
        .and_then(|raw| from_native_json(raw).ok())
}

pub fn save_draft(name: &str, palette: &Palette) -> bool {
    let mut drafts = read_map(DRAFTS_KEY);
    let mut named = palette.clone();
    named.name = name.to_string();
    drafts.insert(name.to_string(), to_native_json(&named));
    write_map(DRAFTS_KEY, &drafts)
}

pub fn delete_draft(name: &str) -> bool {
    let mut drafts = read_map(DRAFTS_KEY);
    drafts.remove(name);
    write_map(DRAFTS_KEY, &drafts)
}

pub fn last_wip() -> Option<String> {
    storage()
        .and_then(|s| s.get_item(LAST_WIP_KEY).ok().flatten())
        .filter(|name| !name.is_empty() && load_draft(name).is_some())
}

pub fn set_last_wip(name: Option<&str>) {
    let Some(s) = storage() else {
        return;
    };
    match name {
        Some(n) if !n.is_empty() => {
            let _ = s.set_item(LAST_WIP_KEY, n);
        }
        _ => {
            let _ = s.remove_item(LAST_WIP_KEY);
        }
    }
}

pub fn compare_list() -> Vec<String> {
    storage()
        .and_then(|s| s.get_item(COMPARE_KEY).ok().flatten())
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .unwrap_or_default()
}

pub fn set_compare_list(list: &[String]) {
    if let (Some(s), Ok(raw)) = (storage(), serde_json::to_string(list)) {
        let _ = s.set_item(COMPARE_KEY, &raw);
    }
}

/// Resolve a theme name across WIP drafts, Saved palettes, and Built-in presets.
pub fn resolve_any(name: &str) -> Option<Palette> {
    load_draft(name)
        .or_else(|| load(name))
        .or_else(|| preset(name))
}

pub fn persist_current(palette: &Palette) {
    if let Some(s) = storage() {
        let _ = s.set_item(CURRENT_KEY, &to_native_json(palette));
    }
}

pub fn restore_current() -> Option<Palette> {
    storage()
        .and_then(|s| s.get_item(CURRENT_KEY).ok().flatten())
        .and_then(|raw| from_native_json(&raw).ok())
}

/// A UI preference, not palette data: absent means on.
pub fn chrome_enabled() -> bool {
    storage()
        .and_then(|s| s.get_item(CHROME_KEY).ok().flatten())
        .map(|v| v != "0")
        .unwrap_or(true)
}

pub fn set_chrome_enabled(on: bool) {
    if let Some(s) = storage() {
        let _ = s.set_item(CHROME_KEY, if on { "1" } else { "0" });
    }
}

pub fn onboarded() -> bool {
    storage()
        .and_then(|s| s.get_item(ONBOARDED_KEY).ok().flatten())
        .is_some()
}

pub fn set_onboarded() {
    if let Some(s) = storage() {
        let _ = s.set_item(ONBOARDED_KEY, "1");
    }
}

/// Exercise ids the reader has ticked in the Lessons section.
pub fn lessons_done() -> std::collections::BTreeSet<String> {
    storage()
        .and_then(|s| s.get_item(LESSONS_KEY).ok().flatten())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn set_lessons_done(done: &std::collections::BTreeSet<String>) {
    if let (Some(s), Ok(raw)) = (storage(), serde_json::to_string(done)) {
        let _ = s.set_item(LESSONS_KEY, &raw);
    }
}
