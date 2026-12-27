use leptos::prelude::*;
use themr_engine::{DEFAULT_PRESET, Palette, can_redo, can_undo, chrome_checks, preset};

use crate::chrome::chrome_vars;
use crate::components::checks::Checks;
use crate::components::compare_workspace::CompareWorkspace;
use crate::components::export_card::ExportCard;
use crate::components::fusion_workspace::{FusionMix, FusionWorkspace};
use crate::components::guide::{Guide, Welcome};
use crate::components::icon::Icon;
use crate::components::library::{BackupCard, DraftsCard, ImportCard, SavedCard};
use crate::components::live_panel::LivePanel;
use crate::components::mapping::Mapping;
use crate::components::oklch_map::OklchMap;
use crate::components::palette_options::PaletteOptions;
use crate::components::preview::Preview;
use crate::components::settings::Settings;
use crate::components::token_rail::TokenRail;
use crate::components::tonal_ramp::TonalRamp;
use crate::components::type_workspace::TypeWorkspace;
#[cfg(target_arch = "wasm32")]
use crate::dom::text_field_focused;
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
    let theme_workbench = RwSignal::new(storage::chrome_enabled());
    let welcome_open = RwSignal::new(!storage::onboarded());
    let guide_open = RwSignal::new(false);
    let settings_open = RwSignal::new(false);
    let live_open = RwSignal::new(false);
    let workspace = RwSignal::new(Workspace::Preview);
    let inspect = RwSignal::new(false);
    // A palette that arrived in the link fragment, held until the owner says
    // load it. Opening a link never replaces the working palette on its own.
    let shared = RwSignal::new(None::<Palette>);
    let read_link = move || match crate::share_link::take_shared() {
        Some(Ok(palette)) => shared.set(Some(palette)),
        Some(Err(message)) => studio.say(message),
        None => {}
    };
    read_link();
    let fusion = FusionMix::new();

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

    // Storage waits for the end of a drag, like every other reader of it.
    Effect::new(move |_| {
        if studio.drag.with(Option::is_none) {
            studio
                .history
                .with(|h| storage::persist_current(&h.present));
        }
    });

    // Push the active palette and the name lists to the bridge only while connected
    // and never mid-drag (avoids flooding POST /api/state on slider input).
    Effect::new(move |_| {
        let _p = studio.history.get().present;
        studio.drafts.track();
        studio.saved.track();
        studio.compare_names.track();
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
            if !(ev.ctrl_key() || ev.meta_key()) || ev.alt_key() || text_field_focused() {
                return;
            }
            match (ev.key().to_lowercase().as_str(), ev.shift_key()) {
                ("z", false) => studio.do_undo(),
                ("z", true) | ("y", false) => studio.do_redo(),
                _ => return,
            }
            ev.prevent_default();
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
            read_link();
        });
        on_cleanup(move || handle.remove());

        // Another tab changed the stored palettes.
        let handle = window_event_listener(ev::storage, move |_| studio.refresh_lists());
        on_cleanup(move || handle.remove());
    }

    let load_shared = move |_| {
        let Some(palette) = shared.get_untracked() else {
            return;
        };
        let name = studio.open(palette);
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

    let main = NodeRef::<leptos::html::Main>::new();
    let skip_to_main = move |ev: leptos::ev::MouseEvent| {
        ev.prevent_default();
        if let Some(el) = main.get_untracked() {
            let _ = el.focus();
        }
    };
    let palette_name = Memo::new(move |_| palette.with(|p| p.name.clone()));
    // An import, a shared palette or a deleted draft has no entry of its own.
    let unlisted = Memo::new(move |_| {
        let name = palette_name.get();
        let listed = preset(&name).is_some()
            || studio.saved.with(|names| names.contains(&name))
            || studio.is_draft(&name);
        (!listed).then_some(name)
    });

    view! {
        <div class="studio" style=move || chrome_style.get()>
            <a class="skip-link" href="#main" on:click=skip_to_main>"Skip to the preview"</a>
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
                        title="Ctrl+Shift+Z or Ctrl+Y"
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
                            "Back to draft"
                        </button>
                    }
                })}

                <span class="spacer"></span>

                <select
                    id="preset"
                    aria-label="Palette"
                    on:change=move |ev| studio.load_any(&event_target_value(&ev))
                >
                    {move || unlisted.get().map(|name| view! {
                        <option value=name.clone() prop:selected=true>
                            {format!("{name} · not saved")}
                        </option>
                    })}
                    <PaletteOptions studio selected=palette_name/>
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

            <main id="main" tabindex="-1" node_ref=main>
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
                    <FusionWorkspace studio workspace mix=fusion/>
                </Show>
            </main>

            <aside class="right" aria-label="Checks, export and saved palettes">
                <h2 class="visually-hidden">"Checks, export and saved palettes"</h2>
                <div class="card">
                    <Checks studio />
                </div>

                <div class="card"><Mapping studio/></div>
                <div class="card"><ExportCard studio/></div>
                <div class="card"><ImportCard studio/></div>
                <div class="card"><DraftsCard studio/></div>
                <div class="card"><SavedCard studio/></div>
                <div class="card"><BackupCard studio/></div>
            </aside>

            // The region is always there: a live region that appears together
            // with its first message is not announced.
            <div role="status" aria-live="polite">
                <Show when=move || studio.toast.with(|t| !t.is_empty())>
                    <div class="toast">
                        <Icon name="info"/>
                        <span>{studio.toast}</span>
                        <Show when=move || studio.removed.with(Option::is_some)>
                            <button
                                type="button"
                                class="btn tiny"
                                on:click=move |_| studio.restore_removed()
                            >"Undo"</button>
                        </Show>
                        <button
                            type="button"
                            class="toast-x"
                            aria-label="Dismiss message"
                            on:click=move |_| studio.dismiss_toast()
                        >
                            <Icon name="x"/>
                        </button>
                    </div>
                </Show>
            </div>

            <LivePanel open=live_open studio=studio live=live/>
            <Settings open=settings_open studio=studio theme_workbench=theme_workbench/>
            <Guide open=guide_open studio=studio workspace/>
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
