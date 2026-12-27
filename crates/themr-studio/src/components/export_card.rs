//! Copy, download or share the working palette.

use leptos::prelude::*;
use themr_engine::{audit, filename_for, render_target, targets};

use crate::dom::{download_file, write_clipboard};
use crate::state::Studio;

#[component]
pub fn ExportCard(studio: Studio) -> impl IntoView {
    let target_id = RwSignal::new("base16".to_string());
    let notes = RwSignal::new(String::new());
    let palette = Memo::new(move |_| studio.export_palette());
    let failures = Memo::new(move |_| palette.with(|p| audit(p).failures()));
    let output = Memo::new(move |_| {
        palette
            .with(|p| render_target(&target_id.get(), p, &notes.get()))
            .unwrap_or_else(|e| e)
    });

    let copy = move |_| {
        let text = output.get_untracked();
        let label = target_id.with_untracked(|id| {
            targets()
                .iter()
                .find(|t| t.id == id)
                .map_or("output", |t| t.label)
        });
        wasm_bindgen_futures::spawn_local(async move {
            studio.say(if write_clipboard(&text).await {
                format!("{label} copied")
            } else {
                "clipboard blocked — select the text and press Ctrl+C".to_string()
            });
        });
    };
    let download = move |_| {
        let name = palette.with_untracked(|p| filename_for(&target_id.get_untracked(), p));
        if let Some(name) = name {
            download_file(&name, &output.get_untracked());
            studio.say(format!("downloaded {name}"));
        }
    };
    let share = move |_| match crate::share_link::share_link(&palette.get_untracked()) {
        Ok(url) => wasm_bindgen_futures::spawn_local(async move {
            studio.say(if write_clipboard(&url).await {
                "link copied — it carries this palette"
            } else {
                "clipboard blocked — copy the address bar"
            });
        }),
        Err(message) => studio.say(message),
    };

    view! {
        <h3>"Export"</h3>
        <select
            aria-label="Export target"
            prop:value=move || target_id.get()
            on:change=move |ev| target_id.set(event_target_value(&ev))
        >
            {targets()
                .iter()
                .map(|t| view! { <option value=t.id>{t.label}</option> })
                .collect_view()}
        </select>
        <Show when=move || { failures.get() > 0 }>
            <p class="export-warn">
                {move || {
                    let n = failures.get();
                    let checks = if n == 1 { "check fails" } else { "checks fail" };
                    format!("{n} {checks}. The export keeps the colours as they are; see Contrast above for the fixes.")
                }}
            </p>
        </Show>
        <div class="grid2">
            <button type="button" class="btn" on:click=copy>"Copy"</button>
            <button type="button" class="btn" on:click=download>"Download"</button>
        </div>
        <button type="button" class="btn share-btn" on:click=share>"Share link"</button>
        <textarea
            readonly
            rows="8"
            aria-label="Export output"
            prop:value=move || output.get()
        ></textarea>
        <label class="sub notes-label" for="notes">"Notes → DESIGN.md / PROMPT.md"</label>
        <textarea
            id="notes"
            rows="2"
            placeholder="What is decided, what is still open…"
            prop:value=move || notes.get()
            on:input=move |ev| notes.set(event_target_value(&ev))
        ></textarea>
    }
}
