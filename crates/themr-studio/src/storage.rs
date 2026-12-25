//! localStorage persistence. Named palettes plus the working palette, both in
//! the native format so nothing is lost on save.

use std::collections::BTreeMap;

use themr_engine::{Palette, from_native_json, to_native_json};

const INDEX_KEY: &str = "themr.studio.palettes.v1";
const CURRENT_KEY: &str = "themr.studio.current.v1";
const CHROME_KEY: &str = "themr.studio.chrome.v1";
const ONBOARDED_KEY: &str = "themr.studio.onboarded.v1";
const LESSONS_KEY: &str = "themr.studio.lessons.v1";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn read_index() -> BTreeMap<String, String> {
    storage()
        .and_then(|s| s.get_item(INDEX_KEY).ok().flatten())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn write_index(index: &BTreeMap<String, String>) -> bool {
    let Some(s) = storage() else {
        return false;
    };
    let Ok(raw) = serde_json::to_string(index) else {
        return false;
    };
    s.set_item(INDEX_KEY, &raw).is_ok()
}

/// Named palettes, sorted by name.
pub fn saved_names() -> Vec<String> {
    read_index().keys().cloned().collect()
}

pub fn load(name: &str) -> Option<Palette> {
    read_index()
        .get(name)
        .and_then(|raw| from_native_json(raw).ok())
}

pub fn save(name: &str, palette: &Palette) -> bool {
    let mut index = read_index();
    // The saved key is the palette's identity: loading it must show the custom
    // name in the preset select, not the built-in it was derived from.
    let mut named = palette.clone();
    named.name = name.to_string();
    index.insert(name.to_string(), to_native_json(&named));
    write_index(&index)
}

pub fn delete(name: &str) -> bool {
    let mut index = read_index();
    index.remove(name);
    write_index(&index)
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
