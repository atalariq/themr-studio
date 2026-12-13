use leptos::prelude::*;
use themr_engine::{
    DEFAULT_PRESET, HueKey, Palette, PrimitiveKey, SemanticKey, SyntaxKey, SyntaxTarget, TextKey,
    can_redo, can_undo, chrome_checks, filename_for, from_native_json, import_scheme,
    is_native_json,
    model::{hue_role, neutral_role, semantic_role, syntax_role, text_role},
    preset, preset_names, render_target, targets,
};
use wasm_bindgen::JsCast;

use crate::chrome::chrome_vars;
use crate::components::checks::Checks;
use crate::components::guide::{Guide, Welcome};
use crate::components::icon::Icon;
use crate::components::preview::Preview;
use crate::components::token_editor::TokenEditor;
use crate::state::{Scene, Studio};
use crate::storage;

#[component]
pub fn App() -> impl IntoView {
    let initial = storage::restore_current()
        .unwrap_or_else(|| preset(DEFAULT_PRESET).expect("default preset ships"));
    let studio = Studio::new(initial);
    let palette = Memo::new(move |_| studio.history.get().present);

    let scene = RwSignal::new(Scene::App);
    // Roving tabindex: an arrow-key move selects a tab and moves focus to it,
    // so each tab needs a handle of its own.
    let scene_tabs: Vec<NodeRef<leptos::html::Button>> =
        Scene::ALL.iter().map(|_| NodeRef::new()).collect();
    // NodeRef is Copy, so the key handler keeps its own copy of the handles
    // while the picker still binds the same refs.
    let key_tabs = scene_tabs.clone();
    let step_scene = move |ev: leptos::ev::KeyboardEvent| {
        let index = Scene::ALL
            .iter()
            .position(|s| *s == scene.get_untracked())
            .unwrap_or(0);
        let Some(next) = scene_after_key(&ev.key(), index) else {
            return;
        };
        ev.prevent_default();
        scene.set(Scene::ALL[next]);
        if let Some(tab) = key_tabs[next].get() {
            tab.focus().ok();
        }
    };
    let target_id = RwSignal::new("base16".to_string());
    let notes = RwSignal::new(String::new());
    let import_text = RwSignal::new(String::new());
    let save_name = RwSignal::new(String::new());
    let saved = RwSignal::new(storage::saved_names());
    let theme_workbench = RwSignal::new(storage::chrome_enabled());
    let welcome_open = RwSignal::new(!storage::onboarded());
    let guide_open = RwSignal::new(false);
    let preset_options = {
        let mut names = preset_names().to_vec();
        names.sort_by_key(|name| name.to_lowercase());
        names
    };

    let chrome_style = Memo::new(move |_| {
        if theme_workbench.get() {
            chrome_vars(&palette.get())
        } else {
            String::new()
        }
    });
    // The worst failing pair, so the warning names one number instead of five.
    let chrome_warn = Memo::new(move |_| {
        if !theme_workbench.get() {
            return None;
        }
        chrome_checks(&palette.get())
            .into_iter()
            .filter(|c| !c.pass())
            .min_by(|a, b| (a.ratio / a.floor).total_cmp(&(b.ratio / b.floor)))
    });

    let toggle_chrome = move |_| {
        let next = !theme_workbench.get_untracked();
        theme_workbench.set(next);
        storage::set_chrome_enabled(next);
    };
    let use_neutral_chrome = move |_| {
        theme_workbench.set(false);
        storage::set_chrome_enabled(false);
        studio.say("chrome switched to neutral");
    };

    let output = Signal::derive(move || {
        render_target(
            &target_id.get(),
            &studio.history.get().present,
            &notes.get(),
        )
        .unwrap_or_else(|e| e)
    });

    Effect::new(move |_| {
        let p = studio.history.get().present;
        storage::persist_current(&p);
    });

    #[cfg(target_arch = "wasm32")]
    {
        use leptos::ev;
        let handle = window_event_listener(ev::keydown, move |ev| {
            let meta = ev.ctrl_key() || ev.meta_key();
            if !meta || ev.key().to_lowercase() != "z" {
                return;
            }
            ev.prevent_default();
            if ev.shift_key() {
                studio.do_redo();
            } else {
                studio.do_undo();
            }
        });
        on_cleanup(move || handle.remove());
    }

    let load_preset = move |ev| {
        let name = event_target_value(&ev);
        studio.load_preset(&name);
    };

    let do_import = move |_| {
        let text = import_text.get_untracked();
        let parsed: Result<Palette, String> = if is_native_json(&text) {
            from_native_json(&text).map_err(|e| e.to_string())
        } else {
            import_scheme(&text, None).map_err(|e| e.to_string())
        };
        match parsed {
            Ok(p) => {
                let name = p.name.clone();
                studio.commit(p);
                import_text.set(String::new());
                studio.say(format!("imported {name}"));
            }
            Err(e) => studio.say(e),
        }
    };

    let copy = move |_| {
        let text = output.get_untracked();
        let label = targets()
            .iter()
            .find(|t| t.id == target_id.get_untracked())
            .map(|t| t.label)
            .unwrap_or("output");
        wasm_bindgen_futures::spawn_local(async move {
            if write_clipboard(&text).await {
                studio.say(format!("{label} copied"));
            } else {
                studio.say("clipboard blocked — select the text and press Ctrl+C");
            }
        });
    };

    let download = move |_| {
        let text = output.get_untracked();
        let id = target_id.get_untracked();
        if let Some(name) = filename_for(&id, &studio.palette_untracked()) {
            download_file(&name, &text);
            studio.say(format!("downloaded {name}"));
        }
    };

    let save_current = move |_| {
        let name = save_name.get_untracked().trim().to_string();
        if name.is_empty() {
            studio.say("give the palette a name first");
            return;
        }
        storage::save(&name, &studio.palette_untracked());
        saved.set(storage::saved_names());
        save_name.set(String::new());
        studio.say(format!("saved {name}"));
    };

    view! {
        <div class="studio" style=move || chrome_style.get()>
            <header>
                <strong>"themr studio"</strong>
                <span class="sub">"oklch → tokens → checks → portable export"</span>
                <span class="spacer"></span>

                <button
                    type="button"
                    class="btn toggle"
                    aria-pressed=move || theme_workbench.get().to_string()
                    title="Theme the workbench from the palette"
                    on:click=toggle_chrome
                >
                    <Icon name="palette"/>
                    "theme workbench"
                </button>

                <label class="sub" for="preset">"preset"</label>
                <select
                    id="preset"
                    prop:value=move || palette.get().name.clone()
                    on:change=load_preset
                >
                    {preset_options
                        .iter()
                        .map(|name| view! { <option value=*name>{*name}</option> })
                        .collect_view()}
                </select>

                <div class="seg">
                    <button
                        class="btn"
                        title="Ctrl+Z"
                        disabled=move || !can_undo(&studio.history.get())
                        on:click=move |_| studio.do_undo()
                    >
                        <Icon name="undo"/>
                        "Undo"
                    </button>
                    <button
                        class="btn"
                        title="Ctrl+Shift+Z"
                        disabled=move || !can_redo(&studio.history.get())
                        on:click=move |_| studio.do_redo()
                    >
                        <Icon name="redo"/>
                        "Redo"
                    </button>
                </div>
                <span class="chip mode">
                    {move || palette.get().mode.as_str()}
                </span>
                <button
                    type="button"
                    class="btn"
                    title="Open the guide"
                    on:click=move |_| guide_open.set(true)
                >
                    <Icon name="book"/>
                    "Guide"
                </button>
            </header>

            <Show when=move || chrome_warn.get().is_some()>
                <div class="chrome-warn" role="status">
                    <span>
                        {move || {
                            chrome_warn
                                .get()
                                .map(|c| {
                                    format!(
                                        "chrome contrast {} {:.2}:1, needs {:.1}:1",
                                        c.name, c.ratio, c.floor,
                                    )
                                })
                                .unwrap_or_default()
                        }}
                    </span>
                    <button type="button" class="btn" on:click=use_neutral_chrome>
                        "neutral chrome"
                    </button>
                </div>
            </Show>

            <aside class="rail">
                <section>
                    <h3>"Neutral"</h3>
                    {themr_engine::model::NeutralKey::ALL
                        .iter()
                        .map(|k| {
                            view! {
                                <TokenEditor
                                    studio
                                    key=PrimitiveKey::Neutral(*k)
                                    label=k.as_str()
                                    role=neutral_role(*k)
                                />
                            }
                        })
                        .collect_view()}
                </section>
                <section>
                    <h3>"Text"</h3>
                    {TextKey::ALL
                        .iter()
                        .map(|k| {
                            view! {
                                <TokenEditor
                                    studio
                                    key=PrimitiveKey::Text(*k)
                                    label=k.as_str()
                                    role=text_role(*k)
                                />
                            }
                        })
                        .collect_view()}
                </section>
                <section>
                    <h3>"Hues"</h3>
                    {HueKey::ALL
                        .iter()
                        .map(|k| {
                            view! {
                                <TokenEditor
                                    studio
                                    key=PrimitiveKey::Hue(*k)
                                    label=k.as_str()
                                    role=hue_role(*k)
                                />
                            }
                        })
                        .collect_view()}
                </section>
            </aside>

            <main>
                <div class="tabs">
                    <div
                        class="tablist"
                        role="tablist"
                        aria-label="Preview scene"
                        on:keydown=step_scene
                    >
                        {Scene::ALL
                            .into_iter()
                            .enumerate()
                            .map(|(slot, s)| {
                                let tab_id = format!("scene-tab-{}", s.label().to_lowercase());
                                view! {
                                    <button
                                        type="button"
                                        role="tab"
                                        id=tab_id
                                        aria-controls="scene-panel"
                                        aria-selected=move || (scene.get() == s).to_string()
                                        tabindex=move || if scene.get() == s { "0" } else { "-1" }
                                        class:on=move || scene.get() == s
                                        on:click=move |_| scene.set(s)
                                        node_ref=scene_tabs[slot]
                                    >{s.label()}</button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <span class="spacer"></span>
                    <span class="sub">"dE ladder and contrast update as you drag"</span>
                </div>
                <div
                    class="stage"
                    id="scene-panel"
                    role="tabpanel"
                    tabindex="0"
                    aria-labelledby=move || format!("scene-tab-{}", scene.get().label().to_lowercase())
                >
                    <Preview studio scene />
                </div>
                <span class="visually-hidden" role="status">
                    {move || format!("{} preview shown", scene.get().label())}
                </span>
            </main>

            <aside class="right">
                <div class="card">
                    <Checks studio />
                </div>

                <div class="card">
                    <h3>"Mapping"</h3>
                    {SemanticKey::ALL
                        .iter()
                        .map(|k| {
                            let key = *k;
                            view! {
                                <label class="map">
                                    <span>{key.as_str()}</span>
                                    <select
                                        prop:value=move || palette.get().semantic.get(key).as_str()
                                        on:change=move |ev| {
                                            let v = event_target_value(&ev);
                                            if let Some(h) = HueKey::ALL.iter().find(|h| h.as_str() == v).copied() {
                                                studio.set_semantic(key, h);
                                            }
                                        }
                                    >
                                        {HueKey::ALL
                                            .iter()
                                            .map(|h| view! { <option value=h.as_str()>{h.as_str()}</option> })
                                            .collect_view()}
                                    </select>
                                    <span class="hint">{semantic_role(key)}</span>
                                </label>
                            }
                        })
                        .collect_view()}

                    <details class="syntax">
                        <summary>{format!("Syntax roles · {}", SyntaxKey::ALL.len())}</summary>
                        {SyntaxKey::ALL
                            .iter()
                            .map(|k| {
                                let key = *k;
                                view! {
                                    <label class="map">
                                        <span>{format!("syntax-{}", key.as_str())}</span>
                                        <select
                                            prop:value=move || palette.get().syntax.get(key).as_str()
                                            on:change=move |ev| {
                                                let v = event_target_value(&ev);
                                                let target = if let Some(h) = HueKey::ALL
                                                    .iter()
                                                    .find(|h| h.as_str() == v)
                                                    .copied()
                                                {
                                                    Some(SyntaxTarget::Hue(h))
                                                } else {
                                                    TextKey::ALL
                                                        .iter()
                                                        .find(|t| t.as_str() == v)
                                                        .copied()
                                                        .map(SyntaxTarget::Text)
                                                };
                                                if let Some(t) = target {
                                                    studio.set_syntax(key, t);
                                                }
                                            }
                                        >
                                            {HueKey::ALL
                                                .iter()
                                                .map(|h| view! { <option value=h.as_str()>{h.as_str()}</option> })
                                                .chain(
                                                    TextKey::ALL
                                                        .iter()
                                                        .map(|t| view! { <option value=t.as_str()>{t.as_str()}</option> }),
                                                )
                                                .collect_view()}
                                        </select>
                                        <span class="hint">{syntax_role(key)}</span>
                                    </label>
                                }
                            })
                            .collect_view()}
                    </details>
                </div>

                <div class="card">
                    <h3>"Export"</h3>
                    <select
                        prop:value=move || target_id.get()
                        on:change=move |ev| target_id.set(event_target_value(&ev))
                    >
                        {targets()
                            .iter()
                            .map(|t| view! { <option value=t.id>{t.label}</option> })
                            .collect_view()}
                    </select>
                    <div class="grid2">
                        <button type="button" class="btn" on:click=copy>"Copy"</button>
                        <button type="button" class="btn" on:click=download>"Download"</button>
                    </div>
                    <textarea readonly rows="8" prop:value=move || output.get()></textarea>
                    <label class="sub notes-label" for="notes">"Notes → DESIGN.md / PROMPT.md"</label>
                    <textarea
                        id="notes"
                        rows="2"
                        placeholder="What is decided, what is still open…"
                        prop:value=move || notes.get()
                        on:input=move |ev| notes.set(event_target_value(&ev))
                    ></textarea>
                </div>

                <div class="card">
                    <h3>"Import"</h3>
                    <textarea
                        rows="4"
                        placeholder="base00: \"282828\" …"
                        prop:value=move || import_text.get()
                        on:input=move |ev| import_text.set(event_target_value(&ev))
                    ></textarea>
                    <p class="sub">"base16/base24 YAML or themr palette JSON v1."</p>
                    <button
                        class="btn"
                        disabled=move || import_text.get().trim().is_empty()
                        on:click=do_import
                    >"Import"</button>
                </div>

                <div class="card">
                    <h3>"Saved locally"</h3>
                    <div class="save-row">
                        <input
                            type="text"
                            placeholder="palette name…"
                            prop:value=move || save_name.get()
                            on:input=move |ev| save_name.set(event_target_value(&ev))
                        />
                        <button class="btn" on:click=save_current>"Save"</button>
                    </div>
                    <div class="saved">
                        {move || {
                            let names = saved.get();
                            if names.is_empty() {
                                view! { <p class="sub">"Nothing saved yet. The working palette is restored on reload."</p> }.into_any()
                            } else {
                                view! {
                                    <ul>
                                        {names.into_iter().map(|name| {
                                            let load_name = name.clone();
                                            let del_name = name.clone();
                                            view! {
                                                <li>
                                                    <button
                                                        class="linkish"
                                                        on:click=move |_| {
                                                            if let Some(p) = storage::load(&load_name) {
                                                                studio.commit(p);
                                                                studio.say(format!("loaded {load_name}"));
                                                            }
                                                        }
                                                    >{name}</button>
                                                    <button
                                                        class="del"
                                                        title="delete"
                                                        on:click=move |_| {
                                                            storage::delete(&del_name);
                                                            saved.set(storage::saved_names());
                                                            studio.say(format!("deleted {del_name}"));
                                                        }
                                                    >"×"</button>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }
                        }}
                    </div>
                </div>
            </aside>

            <Show when=move || !studio.toast.get().is_empty()>
                <div class="toast" role="status" aria-live="polite">
                    <Icon name="info"/>
                    {move || studio.toast.get()}
                    <button
                        type="button"
                        class="toast-x"
                        aria-label="Dismiss message"
                        on:click=move |_| studio.toast.set(String::new())
                    >
                        <Icon name="x"/>
                    </button>
                </div>
            </Show>

            <Guide open=guide_open studio=studio/>
            <Welcome open=welcome_open guide=guide_open/>
        </div>
    }
}

/// Scene picker keys: arrows wrap, Home/End jump. `None` leaves the scene alone.
fn scene_after_key(key: &str, index: usize) -> Option<usize> {
    let last = Scene::ALL.len() - 1;
    match key {
        "ArrowRight" | "ArrowDown" => Some((index + 1) % Scene::ALL.len()),
        "ArrowLeft" | "ArrowUp" => Some((index + last) % Scene::ALL.len()),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

pub(crate) async fn write_clipboard(text: &str) -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let promise = win.navigator().clipboard().write_text(text);
    wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()
}

fn download_file(name: &str, text: &str) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(text));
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
    let _ = web_sys::Url::revoke_object_url(&url);
}
