//! localStorage persistence: saved palettes, multi-WIP drafts, last WIP pointer,
//! compare column list, and the working palette, all in native JSON v1.

use std::collections::{BTreeMap, BTreeSet};

use themr_engine::{Palette, from_native_json, preset, to_native_json};

const INDEX_KEY: &str = "themr.studio.palettes.v1";
const DRAFTS_KEY: &str = "themr.studio.drafts.v1";
const LAST_WIP_KEY: &str = "themr.studio.last_wip.v1";
const COMPARE_KEY: &str = "themr.studio.compare.v1";
const CURRENT_KEY: &str = "themr.studio.current.v1";
const CHROME_KEY: &str = "themr.studio.chrome.v1";
const ONBOARDED_KEY: &str = "themr.studio.onboarded.v1";
const LESSONS_KEY: &str = "themr.studio.lessons.v1";

/// Appended to a key to keep a copy of a value that could not be read.
const DAMAGED_SUFFIX: &str = ".damaged";
const WIP_SUFFIX: &str = " (WIP)";

/// The three calls this module makes, so the rest of it runs under `cargo test`
/// on a host that has no browser.
#[cfg(target_arch = "wasm32")]
mod raw {
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn get(key: &str) -> Option<String> {
        storage()?.get_item(key).ok().flatten()
    }

    pub fn set(key: &str, value: &str) -> bool {
        storage().is_some_and(|s| s.set_item(key, value).is_ok())
    }

    pub fn remove(key: &str) {
        if let Some(s) = storage() {
            let _ = s.remove_item(key);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod raw {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    std::thread_local! {
        static ITEMS: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
        static FULL: Cell<bool> = const { Cell::new(false) };
        static FULL_KEY: Cell<&'static str> = const { Cell::new("") };
    }

    pub fn get(key: &str) -> Option<String> {
        ITEMS.with_borrow(|items| items.get(key).cloned())
    }

    pub fn set(key: &str, value: &str) -> bool {
        if FULL.get() || FULL_KEY.get() == key {
            return false;
        }
        ITEMS.with_borrow_mut(|items| items.insert(key.to_string(), value.to_string()));
        true
    }

    pub fn remove(key: &str) {
        ITEMS.with_borrow_mut(|items| items.remove(key));
    }

    /// Make every write fail, as a full or blocked browser store does.
    #[cfg(test)]
    pub fn refuse_writes(refuse: bool) {
        FULL.set(refuse);
    }

    /// Make writes to one key fail, as a store that fills up halfway does.
    #[cfg(test)]
    pub fn refuse_key(key: &'static str) {
        FULL_KEY.set(key);
    }
}

/// A map that cannot be read is copied aside first: the next save writes the
/// key again, and that must not be what destroys someone's palettes.
fn read_map(key: &str) -> BTreeMap<String, String> {
    let Some(text) = raw::get(key) else {
        return BTreeMap::new();
    };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        raw::set(&format!("{key}{DAMAGED_SUFFIX}"), &text);
        BTreeMap::new()
    })
}

fn write_map(key: &str, index: &BTreeMap<String, String>) -> bool {
    serde_json::to_string(index).is_ok_and(|text| raw::set(key, &text))
}

/// Every stored palette as native JSON by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lists {
    pub saved: BTreeMap<String, String>,
    pub drafts: BTreeMap<String, String>,
}

impl Lists {
    pub fn has(&self, name: &str) -> bool {
        self.saved.contains_key(name) || self.drafts.contains_key(name)
    }
}

pub fn lists() -> Lists {
    Lists {
        saved: read_map(INDEX_KEY),
        drafts: read_map(DRAFTS_KEY),
    }
}

/// Write both lists, or leave both as they were.
pub fn store_lists(lists: &Lists) -> bool {
    let before = raw::get(INDEX_KEY);
    if !write_map(INDEX_KEY, &lists.saved) {
        return false;
    }
    if write_map(DRAFTS_KEY, &lists.drafts) {
        return true;
    }
    match before {
        Some(text) => {
            raw::set(INDEX_KEY, &text);
        }
        None => raw::remove(INDEX_KEY),
    }
    false
}

/// The storage key of a palette list that could not be read, if there is one.
pub fn damaged_list() -> Option<String> {
    [INDEX_KEY, DRAFTS_KEY].into_iter().find_map(|key| {
        let text = raw::get(key)?;
        serde_json::from_str::<BTreeMap<String, String>>(&text)
            .is_err()
            .then(|| format!("{key}{DAMAGED_SUFFIX}"))
    })
}

/// The name without its draft marker: what an export, a link or a bridge sees.
pub fn plain_name(name: &str) -> &str {
    let trimmed = name.trim();
    trimmed.strip_suffix(WIP_SUFFIX).unwrap_or(trimmed).trim()
}

/// A draft name for `base` that no stored palette has, so a fork or a fusion
/// never overwrites one.
pub fn unique_wip_name(base: &str) -> String {
    let stem = match plain_name(base) {
        "" => "Untitled",
        name => name,
    };
    free_name(|n| wip_name(stem, n))
}

/// The `n`th name to try for a draft of `stem`.
pub fn wip_name(stem: &str, n: usize) -> String {
    saved_name(stem, n) + WIP_SUFFIX
}

/// The `n`th name to try for a palette called `base`.
pub fn saved_name(base: &str, n: usize) -> String {
    match n {
        1 => base.to_string(),
        n => format!("{base} {n}"),
    }
}

/// `base`, or the first `base 2`, `base 3`… that no draft, saved palette or
/// preset has.
pub fn unique_name(base: &str) -> String {
    free_name(|n| saved_name(base, n))
}

fn free_name(candidate: impl Fn(usize) -> String) -> String {
    let lists = lists();
    (1..)
        .map(candidate)
        .find(|name| !lists.has(name) && preset(name).is_none())
        .expect("an unbounded range has a free name")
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
    raw::get(LAST_WIP_KEY).filter(|name| !name.is_empty() && load_draft(name).is_some())
}

pub fn set_last_wip(name: Option<&str>) {
    match name {
        Some(n) if !n.is_empty() => {
            raw::set(LAST_WIP_KEY, n);
        }
        _ => raw::remove(LAST_WIP_KEY),
    }
}

pub fn compare_list() -> Vec<String> {
    raw::get(COMPARE_KEY)
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn set_compare_list(list: &[String]) {
    if let Ok(text) = serde_json::to_string(list) {
        raw::set(COMPARE_KEY, &text);
    }
}

/// Resolve a theme name across WIP drafts, Saved palettes, and Built-in presets.
pub fn resolve_any(name: &str) -> Option<Palette> {
    load_draft(name)
        .or_else(|| load(name))
        .or_else(|| preset(name))
}

pub fn persist_current(palette: &Palette) -> bool {
    raw::set(CURRENT_KEY, &to_native_json(palette))
}

pub fn restore_current() -> Option<Palette> {
    raw::get(CURRENT_KEY).and_then(|text| from_native_json(&text).ok())
}

/// A UI preference, not palette data: absent means on.
pub fn chrome_enabled() -> bool {
    raw::get(CHROME_KEY).is_none_or(|v| v != "0")
}

pub fn set_chrome_enabled(on: bool) {
    raw::set(CHROME_KEY, if on { "1" } else { "0" });
}

pub fn onboarded() -> bool {
    raw::get(ONBOARDED_KEY).is_some()
}

pub fn set_onboarded() {
    raw::set(ONBOARDED_KEY, "1");
}

/// Exercise ids the reader has ticked in the Lessons section.
pub fn lessons_done() -> BTreeSet<String> {
    raw::get(LESSONS_KEY)
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn set_lessons_done(done: &BTreeSet<String>) {
    if let Ok(text) = serde_json::to_string(done) {
        raw::set(LESSONS_KEY, &text);
    }
}
