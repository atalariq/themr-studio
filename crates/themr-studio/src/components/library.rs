//! Palettes coming in and staying: import, drafts, and saved palettes.

use leptos::prelude::*;
use themr_engine::{Palette, from_native_json, import_scheme, is_native_json};

use crate::backup::{is_backup, palettes};
use crate::dom::{download_file, take_file};
use crate::state::Studio;
use crate::storage;

fn parse(text: &str) -> Result<Palette, String> {
    if is_native_json(text) {
        from_native_json(text).map_err(|e| e.to_string())
    } else {
        import_scheme(text, None).map_err(|e| e.to_string())
    }
}

#[component]
pub fn ImportCard(studio: Studio) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let import = move |source: &str| {
        if is_backup(source) {
            match studio.restore(source) {
                Ok(restored) => {
                    text.set(String::new());
                    error.set(restored.details());
                }
                Err(message) => error.set(message),
            }
            return;
        }
        match parse(source) {
            Ok(palette) => {
                let name = studio.open(palette);
                text.set(String::new());
                error.set(String::new());
                studio.say(format!("imported {name}"));
            }
            Err(message) => error.set(message),
        }
    };
    let import_file =
        move |ev: leptos::ev::Targeted<leptos::ev::Event, web_sys::HtmlInputElement>| {
            let input = ev.target();
            wasm_bindgen_futures::spawn_local(async move {
                match take_file(input).await {
                    Some((_, Some(source))) => import(&source),
                    Some((name, None)) => error.set(format!("{name} cannot be read as text")),
                    None => {}
                }
            });
        };

    view! {
        <h3>"Import"</h3>
        <textarea
            rows="4"
            aria-label="Palette to import"
            aria-describedby="import-help import-error"
            placeholder="base00: \"282828\" …"
            prop:value=move || text.get()
            on:input=move |ev| {
                text.set(event_target_value(&ev));
                error.set(String::new());
            }
        ></textarea>
        <p class="sub" id="import-help">
            "base16/base24 as YAML or JSON, or a themr palette. Paste it or choose the file."
        </p>
        <div class="grid2">
            <button
                type="button"
                class="btn"
                disabled=move || text.with(|t| t.trim().is_empty())
                on:click=move |_| import(&text.get_untracked())
            >"Import"</button>
            <label class="btn file-btn">
                "Choose file"
                <input
                    type="file"
                    class="visually-hidden"
                    accept=".yaml,.yml,.json"
                    on:change:target=import_file
                />
            </label>
        </div>
        <p class="import-error" id="import-error" role="status">{error}</p>
    }
}

/// Stored palettes by name, each with a button to open and one to delete it.
#[component]
fn StoredList(
    names: RwSignal<Vec<String>>,
    kind: &'static str,
    empty: &'static str,
    open: Callback<String>,
    delete: Callback<String>,
) -> impl IntoView {
    let list = NodeRef::<leptos::html::Div>::new();
    view! {
        <div class="saved" tabindex="-1" role="group" aria-label=kind node_ref=list>
            {move || {
                let names = names.get();
                if names.is_empty() {
                    return view! { <p class="sub">{empty}</p> }.into_any();
                }
                view! {
                    <ul>
                        {names.into_iter().map(|name| {
                            let (to_open, to_delete) = (name.clone(), name.clone());
                            view! {
                                <li>
                                    <button
                                        type="button"
                                        class="linkish"
                                        on:click=move |_| open.run(to_open.clone())
                                    >{name.clone()}</button>
                                    <button
                                        type="button"
                                        class="del"
                                        aria-label=format!("Delete {name}")
                                        on:click=move |_| {
                                            // The row goes away with its button.
                                            if let Some(el) = list.get_untracked() {
                                                let _ = el.focus();
                                            }
                                            delete.run(to_delete.clone());
                                        }
                                    >"×"</button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }
                .into_any()
            }}
        </div>
    }
}

#[component]
pub fn DraftsCard(studio: Studio) -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let active = Memo::new(move |_| studio.history.with(|h| h.present.name.clone()));
    let is_draft = Memo::new(move |_| studio.is_draft(&active.get()));
    // What pressing the button would save as, so replacing something is a
    // choice the button names rather than a surprise.
    let target = Memo::new(move |_| {
        studio.saved.track();
        let typed = typed.get();
        if typed.trim().is_empty() {
            studio.promote_target(&active.get())
        } else {
            typed.trim().to_string()
        }
    });
    let promote = move |_| match studio.promote_active(&target.get_untracked()) {
        Ok(()) => typed.set(String::new()),
        Err(message) => studio.say(message),
    };

    view! {
        <h3>"WIP Drafts"</h3>
        <button
            type="button"
            class="btn tiny"
            on:click=move |_| studio.save_as_new_wip(studio.palette_untracked())
        >"New WIP copy"</button>
        <Show when=move || is_draft.get()>
            <div class="save-row promote-row">
                <input
                    type="text"
                    aria-label="Name to promote the draft to"
                    placeholder=move || studio.promote_target(&active.get())
                    prop:value=move || typed.get()
                    on:input=move |ev| typed.set(event_target_value(&ev))
                />
                <button type="button" class="btn tiny" on:click=promote>
                    {move || if studio.replaces_saved(&target.get()) {
                        "Replace saved"
                    } else {
                        "Promote → Saved"
                    }}
                </button>
            </div>
        </Show>
        <StoredList
            names=studio.drafts
            kind="WIP drafts"
            empty="Editing a preset or a saved palette starts a draft here."
            open=Callback::new(move |name: String| studio.load_any(&name))
            delete=Callback::new(move |name: String| studio.delete_wip(&name))
        />
    }
}

#[component]
pub fn SavedCard(studio: Studio) -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let save = move |_| match studio.save_active(&typed.get_untracked()) {
        Ok(()) => typed.set(String::new()),
        Err(message) => studio.say(message),
    };
    view! {
        <h3>"Saved locally"</h3>
        <div class="save-row">
            <input
                type="text"
                aria-label="Name to save the palette as"
                placeholder="palette name…"
                prop:value=move || typed.get()
                on:input=move |ev| typed.set(event_target_value(&ev))
            />
            <button type="button" class="btn" on:click=save>
                {move || if studio.replaces_saved(&typed.get()) { "Replace" } else { "Save" }}
            </button>
        </div>
        <StoredList
            names=studio.saved
            kind="Saved palettes"
            empty="Nothing saved yet. The working palette is restored on reload."
            open=Callback::new(move |name: String| studio.load_any(&name))
            delete=Callback::new(move |name: String| studio.delete_saved(&name))
        />
    }
}

/// Local storage is the only copy, so there is a way to take all of it along.
#[component]
pub fn BackupCard(studio: Studio) -> impl IntoView {
    let error = RwSignal::new(String::new());
    let back_up = move |_| {
        let (text, count) = studio.backup();
        // A list that cannot be read reads as empty, which must not look like
        // a complete backup.
        error.set(storage::damaged_list().map_or_else(String::new, |copy| {
            format!("a stored list could not be read and is not in the backup; its copy is in localStorage under {copy}")
        }));
        if count == 0 {
            studio.say("nothing to back up yet: no saved palette and no draft");
            return;
        }
        let day = String::from(js_sys::Date::new_0().to_iso_string());
        download_file(&format!("themr-backup-{}.json", &day[..10]), &text);
        studio.say(format!("backed up {}", palettes(count)));
    };
    let restore = move |ev: leptos::ev::Targeted<leptos::ev::Event, web_sys::HtmlInputElement>| {
        let input = ev.target();
        wasm_bindgen_futures::spawn_local(async move {
            match take_file(input).await {
                Some((_, Some(source))) => match studio.restore(&source) {
                    Ok(restored) => error.set(restored.details()),
                    Err(message) => error.set(message),
                },
                Some((name, None)) => error.set(format!("{name} cannot be read as text")),
                None => {}
            }
        });
    };
    view! {
        <h3>"Backup"</h3>
        <p class="sub" id="backup-help">
            "Saved palettes and drafts exist only in this browser. A backup holds all of them. Restoring adds them back and replaces nothing."
        </p>
        <div class="grid2">
            <button type="button" class="btn" aria-describedby="backup-help" on:click=back_up>
                "Back up all"
            </button>
            <label class="btn file-btn">
                "Restore backup"
                <input
                    type="file"
                    class="visually-hidden"
                    accept=".json"
                    aria-describedby="backup-help backup-error"
                    on:change:target=restore
                />
            </label>
        </div>
        <p class="import-error" id="backup-error" role="status">{error}</p>
    }
}
