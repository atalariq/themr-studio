//! Workbench settings and palette foundation controls.

use leptos::prelude::*;
use themr_engine::{Spacing, Typography};

use crate::components::icon::Icon;
use crate::components::typography::TypeSpecimen;
use crate::state::Studio;
use crate::storage;

const PAIRINGS: &[(&str, &str, &str)] = &[
    (
        "System",
        "ui-sans-serif, system-ui, -apple-system, \"Segoe UI\", Roboto, sans-serif",
        "ui-monospace, \"SFMono-Regular\", Menlo, Consolas, monospace",
    ),
    (
        "Inter + JetBrains Mono",
        "Inter, ui-sans-serif, system-ui, sans-serif",
        "JetBrains Mono, ui-monospace, \"SFMono-Regular\", monospace",
    ),
    (
        "IBM Plex",
        "IBM Plex Sans, ui-sans-serif, system-ui, sans-serif",
        "IBM Plex Mono, ui-monospace, monospace",
    ),
    (
        "Source Sans + Source Code",
        "Source Sans 3, ui-sans-serif, system-ui, sans-serif",
        "Source Code Pro, ui-monospace, monospace",
    ),
    (
        "Atkinson + IBM Plex Mono",
        "Atkinson Hyperlegible, ui-sans-serif, system-ui, sans-serif",
        "IBM Plex Mono, ui-monospace, monospace",
    ),
];

const WEIGHTS: &[u16] = &[300, 400, 500, 600, 700, 800];
const SCALES: &[(f64, &str)] = &[
    (1.125, "tight"),
    (1.2, "compact"),
    (1.25, "classic"),
    (1.333, "editorial"),
];
const EASINGS: [&str; 5] = ["ease", "ease-in", "ease-out", "ease-in-out", "linear"];

#[component]
pub fn Settings(
    open: RwSignal<bool>,
    studio: Studio,
    theme_workbench: RwSignal<bool>,
) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let foundations = Memo::new(move |_| studio.history.get().present.foundations.clone());

    Effect::new(move |_| {
        let Some(el) = dialog.get() else {
            return;
        };
        if open.get() {
            if !el.open() {
                let _ = el.show_modal();
            }
        } else if el.open() {
            el.close();
        }
    });

    let close = move |_| open.set(false);
    let close_backdrop = move |ev: leptos::ev::MouseEvent| {
        if ev.target() == ev.current_target() {
            open.set(false);
        }
    };
    let toggle_theme = move |_| {
        let next = !theme_workbench.get_untracked();
        theme_workbench.set(next);
        storage::set_chrome_enabled(next);
    };

    view! {
        <dialog
            class="settings-dialog"
            node_ref=dialog
            on:close=move |_| open.set(false)
            on:click=close_backdrop
            aria-labelledby="settings-title"
        >
            <div class="settings-shell">
                <header class="settings-top">
                    <div>
                        <p class="eyebrow">"Settings · local"</p>
                        <h2 id="settings-title">"Settings"</h2>
                    </div>
                    <button type="button" class="btn" on:click=close>
                        <Icon name="x"/>
                        "Close"
                    </button>
                </header>

                <div class="settings-body">
                    <section class="settings-section">
                        <div class="settings-head">
                            <div>
                                <h3>"Workbench"</h3>
                                <p>"The chrome follows the palette. Turn it off for a neutral canvas."</p>
                            </div>
                            <button
                                type="button"
                                class="btn toggle"
                                aria-pressed=move || theme_workbench.get().to_string()
                                on:click=toggle_theme
                            >
                                <Icon name="palette"/>
                                {move || {
                                    if theme_workbench.get() { "Following palette" } else { "Neutral chrome" }
                                }}
                            </button>
                        </div>
                    </section>

                    <section class="settings-section">
                        <div class="settings-head">
                            <div>
                                <h3>"Spacing and motion"</h3>
                                <p>"Edits apply when you leave the field. They change the palette, the previews, and exports that include foundations."</p>
                            </div>
                        </div>
                        <fieldset class="foundation-fields">
                            <legend>"Spacing ramp"</legend>
                            <div class="settings-grid">
                                {Spacing::NAMES.into_iter().enumerate().map(|(i, name)| view! {
                                    <label class="field-row">
                                        <span>{format!("{name} (px)")}</span>
                                        <input
                                            type="number" min="0" max="128" step="any" required
                                            prop:value=move || foundations.with(|f| f.spacing.steps[i].to_string())
                                            on:change:target=move |ev| {
                                                let input = ev.target();
                                                if input.report_validity() {
                                                    let value = input.value_as_number();
                                                    studio.edit_foundations(|f| f.spacing.steps[i] = value);
                                                }
                                            }
                                        />
                                    </label>
                                }).collect_view()}
                            </div>
                        </fieldset>
                        <fieldset class="foundation-fields">
                            <legend>"Motion"</legend>
                            <div class="settings-grid">
                                {[("Fast (ms)", true), ("Base (ms)", false)].into_iter().map(|(label, fast)| view! {
                                    <label class="field-row">
                                        <span>{label}</span>
                                        <input
                                            type="number" min="0" max="2000" step="1" required
                                            prop:value=move || foundations.with(|f| {
                                                if fast { f.motion.fast_ms } else { f.motion.base_ms }.to_string()
                                            })
                                            on:change:target=move |ev| {
                                                let input = ev.target();
                                                if input.report_validity() {
                                                    let value = input.value_as_number() as u16;
                                                    studio.edit_foundations(|f| {
                                                        if fast { f.motion.fast_ms = value; } else { f.motion.base_ms = value; }
                                                    });
                                                }
                                            }
                                        />
                                    </label>
                                }).collect_view()}
                                <label class="field-row">
                                    <span>"Easing"</span>
                                    <select
                                        prop:value=move || foundations.with(|f| {
                                            let easing = f.motion.easing.as_str();
                                            if EASINGS.contains(&easing) { easing.to_owned() } else { String::new() }
                                        })
                                        on:change=move |ev| {
                                            let value = event_target_value(&ev);
                                            if EASINGS.contains(&value.as_str()) {
                                                studio.edit_foundations(|f| f.motion.easing = value);
                                            }
                                        }
                                    >
                                        <option value="" disabled hidden>"Custom (from palette)"</option>
                                        {EASINGS.into_iter().map(|easing| view! { <option value=easing>{easing}</option> }).collect_view()}
                                    </select>
                                </label>
                            </div>
                        </fieldset>
                    </section>
                </div>
            </div>
        </dialog>
    }
}

#[component]
pub fn TypographyPanel(studio: Studio) -> impl IntoView {
    let typography = Memo::new(move |_| studio.history.get().present.foundations.typography);
    let foundations = Memo::new(move |_| studio.history.get().present.foundations.clone());
    let set = move |next: Typography, commit: bool| studio.set_typography(next, commit);
    let reset_type = move |_| set(Typography::default(), true);

    view! {
        <section class="settings-section type-panel">

                        <div class="settings-head">
                            <div>
                                <h3>"Typography"</h3>
                                <p>
                                    "Two typefaces, 3–4 weights, one scale. The values are
                                     stored on the palette and exported with it."
                                </p>
                            </div>
                            <button type="button" class="btn" on:click=reset_type>
                                <Icon name="undo"/>
                                "Reset type"
                            </button>
                        </div>

                        <div class="pairings" role="group" aria-label="Font pairings">
                            {PAIRINGS
                                .iter()
                                .map(|(name, sans, mono)| {
                                    let name = *name;
                                    let sans = *sans;
                                    let mono = *mono;
                                    view! {
                                        <button
                                            type="button"
                                            class="pairing"
                                            on:click=move |_| {
                                                let mut next = typography.get_untracked();
                                                next.sans = sans.to_string();
                                                next.mono = mono.to_string();
                                                set(next, true);
                                            }
                                        >
                                            <Icon name="type"/>
                                            {name}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>

                        <div class="settings-grid">
                            <label class="field-row">
                                <span>"Sans / UI"</span>
                                <input
                                    type="text"
                                    list="font-sans-options"
                                    spellcheck="false"
                                    prop:value=move || typography.get().sans
                                    on:change=move |ev| {
                                        let mut next = typography.get_untracked();
                                        next.sans = event_target_value(&ev);
                                        set(next, true);
                                    }
                                />
                            </label>
                            <label class="field-row">
                                <span>"Mono / code"</span>
                                <input
                                    type="text"
                                    list="font-mono-options"
                                    spellcheck="false"
                                    prop:value=move || typography.get().mono
                                    on:change=move |ev| {
                                        let mut next = typography.get_untracked();
                                        next.mono = event_target_value(&ev);
                                        set(next, true);
                                    }
                                />
                            </label>
                            <label class="field-row">
                                <span>"Base size"</span>
                                <span class="field-control">
                                    <input
                                        type="range" min="13" max="20" step="0.5"
                                        prop:value=move || typography.get().base_size.to_string()
                                        on:input=move |ev| {
                                            if let Ok(value) = event_target_value(&ev).parse::<f64>() {
                                                let mut next = typography.get_untracked();
                                                next.base_size = value;
                                                set(next, false);
                                            }
                                        }
                                        on:change=move |_| studio.commit_drag()
                                    />
                                    <output>{move || format!("{:.1}px", typography.get().base_size)}</output>
                                </span>
                            </label>
                            <label class="field-row">
                                <span>"Scale ratio"</span>
                                <select
                                    on:change=move |ev| {
                                        if let Ok(value) = event_target_value(&ev).parse::<f64>() {
                                            let mut next = typography.get_untracked();
                                            next.scale = value;
                                            set(next, true);
                                        }
                                    }
                                >
                                    {SCALES.iter().map(|(scale, name)| {
                                        let scale = *scale;
                                        view! {
                                            <option
                                                value=scale.to_string()
                                                prop:selected=move || typography.get().scale == scale
                                            >{format!("{scale:.3} — {name}")}</option>
                                        }
                                    }).collect_view()}
                                    {move || {
                                        let scale = typography.get().scale;
                                        (!SCALES.iter().any(|(known, _)| *known == scale)).then(|| view! {
                                            <option value=scale.to_string() prop:selected=true>
                                                {format!("{scale:.3} — from palette")}
                                            </option>
                                        })
                                    }}
                                </select>
                            </label>
                            <label class="field-row">
                                <span>"Body leading"</span>
                                <span class="field-control">
                                    <input
                                        type="range" min="1.2" max="1.9" step="0.05"
                                        prop:value=move || typography.get().leading_body.to_string()
                                        on:input=move |ev| {
                                            if let Ok(value) = event_target_value(&ev).parse::<f64>() {
                                                let mut next = typography.get_untracked();
                                                next.leading_body = value;
                                                set(next, false);
                                            }
                                        }
                                        on:change=move |_| studio.commit_drag()
                                    />
                                    <output>{move || format!("{:.2}", typography.get().leading_body)}</output>
                                </span>
                            </label>
                            <label class="field-row">
                                <span>"Measure"</span>
                                <span class="field-control">
                                    <input
                                        type="range" min="45" max="80" step="1"
                                        prop:value=move || typography.get().measure.to_string()
                                        on:input=move |ev| {
                                            if let Ok(value) = event_target_value(&ev).parse::<f64>() {
                                                let mut next = typography.get_untracked();
                                                next.measure = value;
                                                set(next, false);
                                            }
                                        }
                                        on:change=move |_| studio.commit_drag()
                                    />
                                    <output>{move || format!("{:.0}ch", typography.get().measure)}</output>
                                </span>
                            </label>
                        </div>

                        <div class="weights-row">
                            <span>"Weights"</span>
                            {(0..3)
                                .map(|i| {
                                    view! {
                                        <select
                                            aria-label=format!("Weight {}", i + 1)
                                            on:change=move |ev| {
                                                if let Ok(value) = event_target_value(&ev).parse::<u16>() {
                                                    let mut next = typography.get_untracked();
                                                    next.weights[i] = value;
                                                    set(next, true);
                                                }
                                            }
                                        >
                                            {WEIGHTS
                                                .iter()
                                                .map(|w| view! {
                                                    <option
                                                        value=w.to_string()
                                                        prop:selected=move || typography.get().weights[i] == *w
                                                    >{w.to_string()}</option>
                                                })
                                                .collect_view()}
                                            {move || {
                                                let weight = typography.get().weights[i];
                                                (!WEIGHTS.contains(&weight)).then(|| view! {
                                                    <option value=weight.to_string() prop:selected=true>
                                                        {weight.to_string()}
                                                    </option>
                                                })
                                            }}
                                        </select>
                                    }
                                })
                                .collect_view()}
                        </div>

                        <datalist id="font-sans-options">
                            {PAIRINGS.iter().map(|(_, sans, _)| view! { <option value=*sans></option> }).collect_view()}
                        </datalist>
                        <datalist id="font-mono-options">
                            {PAIRINGS.iter().map(|(_, _, mono)| view! { <option value=*mono></option> }).collect_view()}
                        </datalist>

                        <div class="settings-specimen">
                            {move || {
                                view! { <TypeSpecimen foundations=foundations.get()/> }
                            }}
                        </div>

        </section>
    }
}
