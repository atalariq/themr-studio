use leptos::prelude::*;
use themr_engine::{
    DEFAULT_PRESET, HueKey, Palette, SemanticKey, SyntaxKey, SyntaxTarget, TextKey, can_redo,
    can_undo, chrome_checks, filename_for, from_native_json, import_scheme, is_native_json,
    model::{semantic_role, syntax_role},
    preset, preset_names, render_target, targets,
};
use wasm_bindgen::JsCast;

use crate::chrome::chrome_vars;
use crate::components::checks::Checks;
use crate::components::compare_workspace::CompareWorkspace;
use crate::components::fusion_workspace::FusionWorkspace;
use crate::components::guide::{Guide, Welcome};
use crate::components::icon::Icon;
use crate::components::live_panel::LivePanel;
use crate::components::oklch_map::OklchMap;
use crate::components::preview::Preview;
use crate::components::settings::Settings;
use crate::components::token_rail::TokenRail;
use crate::components::tonal_ramp::TonalRamp;
use crate::components::type_workspace::TypeWorkspace;
use crate::live::{LiveClient, take_fragment_bridge};
use crate::state::{Scene, Studio, Workspace};
use crate::storage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewVision {
    Original,
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

impl PreviewVision {
    const ALL: [Self; 4] = [
        Self::Original,
        Self::Protanopia,
        Self::Deuteranopia,
        Self::Tritanopia,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::Protanopia => "Protanopia",
            Self::Deuteranopia => "Deuteranopia",
            Self::Tritanopia => "Tritanopia",
        }
    }

    fn filter(self) -> &'static str {
        match self {
            Self::Original => "none",
            Self::Protanopia => "url(#cvd-protanopia)",
            Self::Deuteranopia => "url(#cvd-deuteranopia)",
            Self::Tritanopia => "url(#cvd-tritanopia)",
        }
    }
}

#[component]
pub fn App() -> impl IntoView {
    let initial = storage::restore_current()
        .unwrap_or_else(|| preset(DEFAULT_PRESET).expect("default preset ships"));
    let studio = Studio::new(initial);
    let live = LiveClient::new();
    let palette = Memo::new(move |_| studio.history.get().present);

    // Optional auto-connect only when opened with explicit `#bridge=...&token=...`.
    if let Some((bridge_url, token)) = take_fragment_bridge() {
        live.bridge_url.set(bridge_url);
        live.token.set(token);
        live.connect(studio);
    }

    let scene = RwSignal::new(Scene::App);
    let vision = RwSignal::new(PreviewVision::Original);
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
    let promote_name = RwSignal::new(String::new());
    let theme_workbench = RwSignal::new(storage::chrome_enabled());
    let welcome_open = RwSignal::new(!storage::onboarded());
    let guide_open = RwSignal::new(false);
    let settings_open = RwSignal::new(false);
    let live_open = RwSignal::new(false);
    let workspace = RwSignal::new(Workspace::Preview);
    let inspect = RwSignal::new(false);
    // A palette that arrived in the link fragment, held until the owner says
    // load it. Opening a link never replaces the working palette on its own.
    let shared = RwSignal::new(crate::share_link::take_shared());
    // The name a shared palette carries, so the preset select shows it instead
    // of going blank on a name it does not know.
    let shared_name = RwSignal::new(None::<String>);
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

    // Push active palette, WIP names, and compare list to bridge only while connected
    // and never mid-drag (avoids flooding POST /api/state on slider input).
    Effect::new(move |_| {
        let _p = studio.history.get().present;
        let _drafts = studio.drafts.get();
        let _compare = studio.compare_names.get();
        if studio.drag.get().is_some() {
            return;
        }
        if live.connected.get() {
            live.push_state(studio);
        }
    });

    #[cfg(target_arch = "wasm32")]
    {
        use leptos::ev;
        let handle = window_event_listener(ev::keydown, move |ev| {
            let meta = ev.ctrl_key() || ev.meta_key();
            if !meta || ev.key().to_lowercase() != "z" || typing_target() {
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

    #[cfg(target_arch = "wasm32")]
    {
        use leptos::ev;
        // A link pasted into the address bar of an already-open studio fires a
        // hash change, not a load, so handle both `#bridge=` and `#palette=`.
        let handle = window_event_listener(ev::hashchange, move |_| {
            if let Some((bridge_url, token)) = take_fragment_bridge() {
                live.bridge_url.set(bridge_url);
                live.token.set(token);
                live.connect(studio);
                return;
            }
            if let Some(palette) = crate::share_link::take_shared() {
                shared.set(Some(palette));
            }
        });
        on_cleanup(move || handle.remove());
    }

    let load_preset = move |ev| {
        let name = event_target_value(&ev);
        shared_name.set(None);
        studio.load_any(&name);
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
        if preset(&name).is_some() {
            studio.say("that name is a built-in preset; choose another");
            return;
        }
        if storage::save(&name, &studio.palette_untracked()) {
            studio.refresh_lists();
            save_name.set(String::new());
            studio.say(format!("saved {name}"));
        } else {
            studio.say("browser storage refused the save; the palette is unsaved");
        }
    };

    let promote_active_wip = move |_| {
        let active = studio.palette_untracked();
        if !studio.is_wip_name(&active.name) {
            studio.say("active palette is not a WIP draft");
            return;
        }
        let target = promote_name.get_untracked();
        let target = if target.trim().is_empty() {
            active
                .name
                .strip_suffix(" (WIP)")
                .map(|b| format!("{b} Custom"))
                .unwrap_or_else(|| format!("{} Saved", active.name))
        } else {
            target
        };
        match studio.promote_wip(&active.name, &target) {
            Ok(()) => promote_name.set(String::new()),
            Err(err) => studio.say(err),
        }
    };

    let do_share = move |_| {
        let palette = studio.palette_untracked();
        match crate::share_link::share_link(&palette) {
            Some(url) => wasm_bindgen_futures::spawn_local(async move {
                if write_clipboard(&url).await {
                    studio.say("link copied — it carries this palette");
                } else {
                    studio.say("clipboard blocked — copy the address bar");
                }
            }),
            None => studio.say("could not read the address"),
        }
    };

    let load_shared = move |_| {
        let Some(palette) = shared.get_untracked() else {
            return;
        };
        let name = palette.name.clone();
        shared_name.set(Some(name.clone()));
        studio.commit(palette);
        shared.set(None);
        studio.say(format!("loaded {name} from the link"));
    };

    let dismiss_shared = move |_| shared.set(None);

    let return_wip = Memo::new(move |_| {
        let last = studio.last_wip.get()?;
        if last == palette.get().name {
            None
        } else {
            Some(last)
        }
    });

    view! {
        <div class="studio" style=move || chrome_style.get()>
            <header>
                <h1 class="studio-title">"themr studio"</h1>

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

                {move || return_wip.get().map(|wip_name| {
                    let target = wip_name.clone();
                    view! {
                        <button
                            type="button"
                            class="btn wip-return"
                            title=format!("Return to {wip_name}")
                            on:click=move |_| {
                                studio.load_any(&target);
                            }
                        >
                            <Icon name="corner-up-left"/>
                            {format!("Back to {wip_name}")}
                        </button>
                    }
                })}

                <span class="spacer"></span>

                <select
                    id="preset"
                    aria-label="Preset"
                    prop:value=move || palette.get().name.clone()
                    on:change=load_preset
                >
                    <optgroup label="WIP Drafts">
                        {move || {
                            studio
                                .drafts
                                .get()
                                .into_iter()
                                .map(|name| {
                                    let value = name.clone();
                                    view! { <option value=value>{name}</option> }
                                })
                                .collect_view()
                        }}
                    </optgroup>
                    <optgroup label="Saved">
                        {move || {
                            studio
                                .saved
                                .get()
                                .into_iter()
                                .map(|name| {
                                    let value = name.clone();
                                    view! { <option value=value>{name}</option> }
                                })
                                .collect_view()
                        }}
                    </optgroup>
                    <optgroup label="Built-in Presets">
                        {preset_options
                            .iter()
                            .map(|name| view! { <option value=*name>{*name}</option> })
                            .collect_view()}
                    </optgroup>
                    {move || {
                        let name = palette.get().name;
                        let known = preset_options.iter().any(|preset| *preset == name)
                            || studio.saved.get().contains(&name)
                            || studio.drafts.get().contains(&name);
                        if known {
                            return None;
                        }
                        let suffix = if shared_name.get().as_deref() == Some(name.as_str()) {
                            " (shared)"
                        } else {
                            ""
                        };
                        let selected_name = name.clone();
                        Some(view! {
                            <option value=selected_name.clone() selected=true>
                                {format!("{selected_name}{suffix}")}
                            </option>
                        })
                    }}
                </select>

                {[
                    (Workspace::Type, "type", "Type", "Typography workspace"),
                    (Workspace::Map, "map", "Map", "OKLCH map of the palette"),
                    (Workspace::Ramp, "ramp", "Ramp", "Tonal ramp for one hue"),
                    (Workspace::Compare, "columns", "Compare", "Compare 2 to 6 palettes side-by-side"),
                    (Workspace::Fusion, "blend", "Fusion", "Blend 2 to 6 palettes in OKLCH"),
                ]
                    .into_iter()
                    .map(|(ws, icon, label, title)| view! {
                        <button
                            type="button"
                            class="btn toggle"
                            aria-pressed=move || (workspace.get() == ws).to_string()
                            title=title
                            on:click=move |_| workspace.update(|w| {
                                *w = if *w == ws { Workspace::Preview } else { ws };
                            })
                        >
                            <Icon name=icon/>
                            {label}
                        </button>
                    })
                    .collect_view()}

                <button
                    type="button"
                    class="btn live-btn"
                    title="Local AI collaboration bridge"
                    on:click=move |_| live_open.set(true)
                >
                    <span class="live-dot" class:on=move || live.connected.get() aria-hidden="true"></span>
                    <Icon name="radio"/>
                    {move || {
                        let agents = live.agent_count();
                        let pending = live.pending_count();
                        if live.connected.get() {
                            if pending > 0 {
                                format!("Live · {agents} ({pending})")
                            } else {
                                format!("Live · {agents}")
                            }
                        } else {
                            "Live".to_string()
                        }
                    }}
                </button>

                <button
                    type="button"
                    class="btn"
                    title="Settings"
                    on:click=move |_| settings_open.set(true)
                >
                    <Icon name="settings"/>
                    "Settings"
                </button>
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

            <div class="warn-stack">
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

            <Show when=move || shared.get().is_some()>
                <div class="share-banner" role="status">
                    <Icon name="external"/>
                    <span>
                        {move || {
                            shared
                                .get()
                                .map(|p| format!("This link carries the palette \"{}\".", p.name))
                                .unwrap_or_default()
                        }}
                    </span>
                    <button type="button" class="btn" on:click=load_shared>"Load it"</button>
                    <button
                        type="button"
                        class="btn"
                        aria-label="Dismiss the shared palette"
                        on:click=dismiss_shared
                    >"Dismiss"</button>
                </div>
            </Show>
            </div>

            <TokenRail studio/>

            <main>
                <h2 class="visually-hidden">"Preview"</h2>
                <div class="preview-pane" class:hidden=move || workspace.get() != Workspace::Preview>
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
                    <div class="preview-tools">
                        <label>
                            "Colour vision"
                            <select
                                prop:value=move || vision.get().label()
                                on:change=move |ev| {
                                    let label = event_target_value(&ev);
                                    if let Some(mode) = PreviewVision::ALL.into_iter().find(|mode| mode.label() == label) {
                                        vision.set(mode);
                                    }
                                }
                            >
                                {PreviewVision::ALL.into_iter().map(|mode| view! {
                                    <option value=mode.label()>{mode.label()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <button
                            type="button"
                            class="btn tiny"
                            aria-pressed=move || inspect.get().to_string()
                            title="Show which token each element uses"
                            on:click=move |_| inspect.update(|value| *value = !*value)
                        >
                            <Icon name="eye"/>
                            "Inspect"
                        </button>
                    </div>
                </div>
                <div
                    class="stage"
                    id="scene-panel"
                    style:--preview-filter=move || vision.get().filter()
                    role="tabpanel"
                    tabindex="0"
                    aria-labelledby=move || format!("scene-tab-{}", scene.get().label().to_lowercase())
                >
                    <Preview studio scene inspect/>
                </div>
                <span class="visually-hidden" role="status">
                    {move || format!("{} preview shown", scene.get().label())}
                </span>
                </div>
                <Show when=move || workspace.get() == Workspace::Type>
                    <TypeWorkspace studio workspace/>
                </Show>
                <Show when=move || workspace.get() == Workspace::Map>
                    <OklchMap studio workspace/>
                </Show>
                <Show when=move || workspace.get() == Workspace::Ramp>
                    <TonalRamp studio workspace/>
                </Show>
                <Show when=move || workspace.get() == Workspace::Compare>
                    <CompareWorkspace studio workspace/>
                </Show>
                <Show when=move || workspace.get() == Workspace::Fusion>
                    <FusionWorkspace studio workspace/>
                </Show>
            </main>

            <aside class="right" aria-label="Checks, export and saved palettes">
                <h2 class="visually-hidden">"Checks, export and saved palettes"</h2>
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
                        aria-label="Export target"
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
                    <button type="button" class="btn" on:click=do_share>"Share link"</button>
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
                    <h3>"WIP Drafts"</h3>
                    <div class="grid2">
                        <button
                            type="button"
                            class="btn tiny"
                            on:click=move |_| studio.save_as_new_wip(studio.palette_untracked())
                        >"New WIP copy"</button>
                        <Show when=move || studio.is_wip_name(&palette.get().name)>
                            <button
                                type="button"
                                class="btn tiny"
                                on:click=promote_active_wip
                            >"Promote → Saved"</button>
                        </Show>
                    </div>
                    <Show when=move || studio.is_wip_name(&palette.get().name)>
                        <div class="save-row">
                            <input
                                type="text"
                                aria-label="Promote WIP as saved name"
                                placeholder="saved name (optional)…"
                                prop:value=move || promote_name.get()
                                on:input=move |ev| promote_name.set(event_target_value(&ev))
                            />
                        </div>
                    </Show>
                    <div class="saved">
                        {move || {
                            let names = studio.drafts.get();
                            if names.is_empty() {
                                view! { <p class="sub">"Editing any built-in preset auto-creates a WIP draft here."</p> }.into_any()
                            } else {
                                view! {
                                    <ul>
                                        {names.into_iter().map(|name| {
                                            let load_name = name.clone();
                                            let del_name = name.clone();
                                            view! {
                                                <li>
                                                    <button
                                                        type="button"
                                                        class="linkish"
                                                        on:click=move |_| {
                                                            studio.load_any(&load_name);
                                                        }
                                                    >{name}</button>
                                                    <button
                                                        type="button"
                                                        class="del"
                                                        title="Delete WIP draft"
                                                        aria-label=format!("Delete WIP draft {del_name}")
                                                        on:click=move |_| studio.delete_wip(&del_name)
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
                            let names = studio.saved.get();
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
                                                            if storage::delete(&del_name) {
                                                                studio.refresh_lists();
                                                                studio.say(format!("deleted {del_name}"));
                                                            } else {
                                                                studio.say("browser storage refused the delete");
                                                            }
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

            <LivePanel open=live_open studio=studio live=live/>
            <Settings open=settings_open studio=studio theme_workbench=theme_workbench/>
            <Guide open=guide_open studio=studio workspace/>
            <Welcome open=welcome_open guide=guide_open/>
        </div>
    }
}

/// True while focus sits in a field that owns its own undo.
#[cfg(target_arch = "wasm32")]
fn typing_target() -> bool {
    let Some(element) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element())
    else {
        return false;
    };
    matches!(element.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
        || element.get_attribute("contenteditable").is_some()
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
