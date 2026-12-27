use leptos::prelude::*;
use themr_engine::{
    HexError, Oklch, PrimitiveKey, format_oklch, oklch_to_hex, parse_hex, parse_hex_keeping_hue,
};
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

use crate::components::icon::Icon;
use crate::role_help;
use crate::state::Studio;

/// A little past the most chroma any sRGB colour has (magenta, 0.322), so every
/// colour a screen can show is on the slider.
pub const C_SLIDER_MAX: &str = "0.33";

/// A partial hex is not a mistake yet: `#7a` still becomes valid.
fn typing_error(value: &str) -> Option<&'static str> {
    let trimmed = value.trim();
    let h = trimmed.strip_prefix('#').unwrap_or(trimmed);
    let partial = h.len() != 4 && h.len() < 6 && h.bytes().all(|b| b.is_ascii_hexdigit());
    if partial {
        None
    } else {
        parse_hex(value).err().map(HexError::message)
    }
}

/// One editable primitive: swatch, hex field, and L/C/H sliders.
///
/// A drag is opened on the first input event and closed on `change`, so the
/// whole drag lands in history as one entry. A typed hex commits once, on Enter
/// or blur, and never merges into an open drag.
#[component]
pub fn TokenEditor(
    studio: Studio,
    key: PrimitiveKey,
    label: &'static str,
    role: &'static str,
    open: RwSignal<bool>,
) -> impl IntoView {
    let color = Memo::new(move |_| studio.history.get().present.primitive(key));
    let hex = Memo::new(move |_| oklch_to_hex(color.get()));
    let spec = Memo::new(move |_| format_oklch(color.get()));
    let l_out = Memo::new(move |_| format!("{:.0}", color.get().l * 100.0));
    let c_out = Memo::new(move |_| format!("{:.3}", color.get().c));
    let h_out = Memo::new(move |_| format!("{:.0}", color.get().h));

    let draft = RwSignal::new(String::new());
    let focused = RwSignal::new(false);
    let error = RwSignal::new(None::<&'static str>);
    let escaped = StoredValue::new(false);
    let last_canonical = StoredValue::new(String::new());

    // Follow the palette (slider, preset, undo) unless the person is mid-edit.
    // Undo while focused still wins when the field has not been touched.
    Effect::new(move |_| {
        let canonical = hex.get();
        let untouched = draft.get_untracked() == last_canonical.get_value();
        if !focused.get_untracked() || untouched {
            draft.set(canonical.clone());
            error.set(None);
        }
        last_canonical.set_value(canonical);
    });

    let set_l = move |ev| {
        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
            let c = color.get_untracked();
            studio.set_primitive(key, Oklch::new((v / 100.0).clamp(0.0, 1.0), c.c, c.h));
        }
    };
    let set_c = move |ev| {
        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
            let c = color.get_untracked();
            studio.set_primitive(key, Oklch::new(c.l, v.max(0.0), c.h));
        }
    };
    let set_h = move |ev| {
        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
            let c = color.get_untracked();
            studio.set_primitive(key, Oklch::new(c.l, c.c, v));
        }
    };
    let commit = move |_| studio.commit_drag();

    let commit_hex = move || -> bool {
        let previous = color.get_untracked();
        match parse_hex_keeping_hue(&draft.get_untracked(), previous) {
            Ok(value) => {
                studio.set_primitive_commit(key, value);
                draft.set(oklch_to_hex(value));
                error.set(None);
                true
            }
            Err(e) => {
                error.set(Some(e.message()));
                false
            }
        }
    };

    let on_focus = move |_| focused.set(true);
    let on_input = move |ev| {
        let value = event_target_value(&ev);
        error.set(typing_error(&value));
        draft.set(value);
    };
    let on_keydown = move |ev: KeyboardEvent| match ev.key().as_str() {
        "Enter" => {
            ev.prevent_default();
            commit_hex();
        }
        "Escape" => {
            ev.prevent_default();
            escaped.set_value(true);
            focused.set(false);
            error.set(None);
            draft.set(hex.get_untracked());
            if let Some(el) = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = el.blur();
            }
        }
        _ => {}
    };
    let on_blur = move |_| {
        focused.set(false);
        if escaped.get_value() {
            escaped.set_value(false);
            return;
        }
        // The field shows a rounded hex. Re-parsing it on an untouched field
        // would shift the colour and add an undo step nobody asked for.
        if draft.get_untracked() == hex.get_untracked() {
            return;
        }
        if !commit_hex() {
            draft.set(hex.get_untracked());
            error.set(None);
        }
    };

    let error_id = format!("hex-err-{}", key.as_str());
    let help_id = StoredValue::new(format!("token-help-{}", key.as_str()));
    let help = role_help::find(label);
    let help_open = RwSignal::new(false);

    view! {
        <div class="tok" class:closed=move || !open.get()>
            <div class="tok-head">
                <span class="swatch" style=move || format!("background: {}", hex.get())></span>
                <span class="tok-name">{label}</span>
                <button
                    type="button"
                    class="tok-role"
                    title=format!("What is {label} for?")
                    aria-expanded=move || help_open.get().to_string()
                    aria-controls=move || help_open.get().then(|| help_id.get_value())
                    on:click=move |_| help_open.update(|value| *value = !*value)
                >{role}</button>
                <input
                    class="tok-hex-input"
                    type="text"
                    spellcheck="false"
                    autocomplete="off"
                    aria-label=format!("{label} hex")
                    aria-invalid=move || error.get().is_some().to_string()
                    aria-describedby=error_id.clone()
                    prop:value=move || draft.get()
                    on:focus=on_focus
                    on:input=on_input
                    on:keydown=on_keydown
                    on:blur=on_blur
                />
                <button
                    type="button"
                    class="tok-toggle"
                    title=format!("Collapse or expand {label}")
                    aria-label=format!("Collapse or expand {label}")
                    aria-expanded=move || open.get().to_string()
                    on:click=move |_| open.update(|value| *value = !*value)
                >
                    <span class="tok-caret"><Icon name="chevron-down"/></span>
                </button>
            </div>
            <p class="tok-error" id=error_id.clone() role="status">
                {move || error.get().unwrap_or_default()}
            </p>
            <Show when=move || open.get()>
                <div class="sliders">
                    <label>
                        <span class="ch">"L"</span>
                        <input
                            type="range" min="0" max="100" step="0.5"
                            aria-label=format!("{label} lightness")
                            aria-valuetext=move || format!("{:.0} percent", color.get().l * 100.0)
                            prop:value=move || (color.get().l * 100.0).to_string()
                            on:input=set_l
                            on:change=commit
                        />
                        <output>{move || l_out.get()}</output>
                    </label>
                    <label>
                        <span class="ch">"C"</span>
                        <input
                            type="range" min="0" max=C_SLIDER_MAX step="0.001"
                            aria-label=format!("{label} chroma")
                            aria-valuetext=move || format!("{:.3}", color.get().c)
                            prop:value=move || color.get().c.to_string()
                            on:input=set_c
                            on:change=commit
                        />
                        <output>{move || c_out.get()}</output>
                    </label>
                    <label>
                        <span class="ch">"H"</span>
                        <input
                            type="range" min="0" max="359" step="1"
                            aria-label=format!("{label} hue")
                            aria-valuetext=move || format!("{:.0} degrees", color.get().h)
                            prop:value=move || color.get().h.to_string()
                            on:input=set_h
                            on:change=commit
                        />
                        <output>{move || h_out.get()}</output>
                    </label>
                </div>
                <p class="tok-spec">{move || spec.get()}</p>
            </Show>
            {help.map(|h| {
                view! {
                    <Show when=move || help_open.get()>
                        <div class="token-help-body" id=help_id.get_value()>
                            <p>{h.purpose}</p>
                            <p><strong>"Used in"</strong> " " {h.used_in}</p>
                            <p><strong>"Exports"</strong> " " {h.exports}</p>
                        </div>
                    </Show>
                }
            })}
        </div>
    }
}
