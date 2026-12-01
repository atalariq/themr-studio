use leptos::prelude::*;
use themr_engine::{Oklch, PrimitiveKey, format_oklch, oklch_to_hex};

use crate::state::Studio;

/// One editable primitive: swatch, hex, and L/C/H sliders.
///
/// A drag is opened on the first input event and closed on `change`, so the
/// whole drag lands in history as one entry.
#[component]
pub fn TokenEditor(
    studio: Studio,
    key: PrimitiveKey,
    label: &'static str,
    role: &'static str,
) -> impl IntoView {
    let color = Memo::new(move |_| studio.history.get().present.primitive(key));
    let hex = Memo::new(move |_| oklch_to_hex(color.get()));
    let spec = Memo::new(move |_| format_oklch(color.get()));
    let l_out = Memo::new(move |_| format!("{:.0}", color.get().l * 100.0));
    let c_out = Memo::new(move |_| format!("{:.3}", color.get().c));
    let h_out = Memo::new(move |_| format!("{:.0}", color.get().h));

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
            studio.set_primitive(key, Oklch::new(c.l, c.c, v.rem_euclid(360.0)));
        }
    };
    let commit = move |_| studio.commit_drag();

    view! {
        <div class="tok">
            <div class="tok-head">
                <span class="swatch" style=move || format!("background: {}", hex.get())></span>
                <span class="tok-name">{label}</span>
                <span class="tok-role">{role}</span>
                <span class="tok-hex">{move || hex.get()}</span>
            </div>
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
                        type="range" min="0" max="0.3" step="0.001"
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
                        type="range" min="0" max="360" step="1"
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
        </div>
    }
}
