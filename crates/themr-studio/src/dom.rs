//! The few browser calls more than one component needs.

use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// True while focus sits in a field whose own undo the browser handles. A
/// slider, checkbox or select has none, so the workbench undo works there.
#[cfg(target_arch = "wasm32")]
pub fn text_field_focused() -> bool {
    let Some(element) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element())
    else {
        return false;
    };
    match element.dyn_ref::<web_sys::HtmlInputElement>() {
        Some(input) => !matches!(
            input.type_().as_str(),
            "range" | "checkbox" | "radio" | "file" | "button"
        ),
        None => {
            element.tag_name() == "TEXTAREA" || element.get_attribute("contenteditable").is_some()
        }
    }
}

/// `false` when the browser blocks the clipboard, or has none because the page
/// is not served over HTTPS or localhost.
pub async fn write_clipboard(text: &str) -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let navigator = win.navigator();
    let available = js_sys::Reflect::get(&navigator, &JsValue::from_str("clipboard"))
        .is_ok_and(|clipboard| clipboard.is_object());
    available
        && JsFuture::from(navigator.clipboard().write_text(text))
            .await
            .is_ok()
}

pub async fn sleep_ms(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(win) = web_sys::window() {
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = JsFuture::from(promise).await;
}

pub fn download_file(name: &str, text: &str) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let parts = js_sys::Array::of1(&JsValue::from_str(text));
    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type("text/plain");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &bag) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(el) = doc.create_element("a")
        && let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>()
    {
        a.set_href(&url);
        a.set_download(name);
        a.click();
    }
    // Safari can start reading the blob after the click has returned.
    wasm_bindgen_futures::spawn_local(async move {
        sleep_ms(40_000).await;
        let _ = web_sys::Url::revoke_object_url(&url);
    });
}

/// Name and text of the file chosen in `input`. The choice is cleared, so the
/// same file can be picked again after it changed on disk.
pub async fn take_file(input: web_sys::HtmlInputElement) -> Option<(String, Option<String>)> {
    let file = input.files()?.get(0)?;
    input.set_value("");
    let text = JsFuture::from(file.text()).await.ok();
    Some((file.name(), text.and_then(|t| t.as_string())))
}
