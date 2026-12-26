//! The location fragment is the sharing channel: a palette snapshot in the
//! hash, no server and no account.

use themr_engine::{Palette, decode_palette, encode_palette};
use wasm_bindgen::JsValue;

const KEY: &str = "#palette=";

fn location() -> Option<web_sys::Location> {
    web_sys::window()?.location().into()
}

fn history() -> Option<web_sys::History> {
    web_sys::window()?.history().ok()
}

/// Replace the address with `url` without adding a history entry.
fn replace(url: &str) {
    if let Some(history) = history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(url));
    }
}

/// A palette carried by the link, if the fragment holds one. The fragment is
/// cleared either way, so a reload falls back to the working palette instead of
/// offering the link payload again.
pub fn read_fragment() -> Option<Palette> {
    let hash = location()?.hash().ok()?;
    let payload = hash.strip_prefix(KEY)?;
    decode_palette(payload).ok()
}

/// Drop the fragment so a reload restores the working palette instead of
/// offering the link payload again.
pub fn clear_fragment() {
    if let Some(location) = location()
        && let Ok(href) = location.href()
        && let Some(base) = href.split('#').next()
    {
        replace(base);
    }
}

pub fn take_shared() -> Option<Palette> {
    let hash = location()?.hash().ok()?;
    if !hash.starts_with(KEY) {
        return None;
    }
    let parsed = read_fragment();
    clear_fragment();
    parsed
}

/// Write the palette into the address and return the full link to copy.
pub fn share_link(palette: &Palette) -> Option<String> {
    let location = location()?;
    let href = location.href().ok()?;
    let base = href.split('#').next().unwrap_or_default();
    let url = format!("{base}{KEY}{}", encode_palette(palette));
    replace(&url);
    Some(url)
}
