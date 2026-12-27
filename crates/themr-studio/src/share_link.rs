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

/// The palette the link carries, if it carries one. The fragment is cleared
/// either way; a payload that cannot be read is an error to show, because the
/// person who opened the link expects a palette.
pub fn take_shared() -> Option<Result<Palette, String>> {
    let hash = location()?.hash().ok()?;
    let payload = hash.strip_prefix(KEY)?;
    let parsed = decode_palette(payload).map_err(|e| format!("this link cannot be read: {e}"));
    clear_fragment();
    Some(parsed)
}

/// Write the palette into the address and return the full link to copy. A link
/// nobody could open is refused here, where there is still something to do.
pub fn share_link(palette: &Palette) -> Result<String, String> {
    let payload = encode_palette(palette);
    decode_palette(&payload)
        .map_err(|e| format!("this palette does not fit in a link ({e}); download it instead"))?;
    let href = location()
        .and_then(|l| l.href().ok())
        .ok_or("could not read the address")?;
    let base = href.split('#').next().unwrap_or_default();
    let url = format!("{base}{KEY}{payload}");
    replace(&url);
    Ok(url)
}
