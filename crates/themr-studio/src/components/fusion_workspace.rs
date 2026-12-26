//! Deterministic N-way OKLCH palette fusion workspace (2..=6 sources).

use std::collections::BTreeMap;

use leptos::prelude::*;
use themr_engine::map::primitive_keys;
use themr_engine::{
    FusionSource, FusionSpec, Palette, PrimitiveKey, audit, fuse, preset, preset_names,
};

use crate::components::compare_workspace::MiniPreviewCard;
use crate::state::{Studio, Workspace};
use crate::storage;

#[derive(Clone, Copy, PartialEq, Eq)]
enum MixerLayer {
    Global,
    Neutrals,
    Text,
    Accents,
}

impl MixerLayer {
    const ALL: [(Self, &'static str); 4] = [
        (Self::Global, "Global"),
        (Self::Neutrals, "Neutrals"),
        (Self::Text, "Text"),
        (Self::Accents, "Accents"),
    ];
}

#[derive(Clone, Debug, PartialEq)]
struct SourceWeights {
    global: f64,
    neutrals: Option<f64>,
    text: Option<f64>,
    accents: Option<f64>,
}

impl Default for SourceWeights {
    fn default() -> Self {
        Self {
            global: 50.0,
            neutrals: None,
            text: None,
            accents: None,
        }
    }
}

fn sorted_presets() -> Vec<&'static str> {
    let mut names = preset_names().to_vec();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

fn resolve_source(name: &str, active: &Palette) -> Option<Palette> {
    if name == "__active__" {
        Some(active.clone())
    } else {
        storage::resolve_any(name)
    }
}

#[component]
pub fn FusionWorkspace(studio: Studio, workspace: RwSignal<Workspace>) -> impl IntoView {
    let presets = sorted_presets();
    let active = Memo::new(move |_| studio.history.get().present);

    let layer = RwSignal::new(MixerLayer::Global);
    let weights = RwSignal::new(vec![SourceWeights::default(); 6]);
    let locks = RwSignal::new(BTreeMap::<PrimitiveKey, usize>::new());
    let foundations_from = RwSignal::new(0usize);
    let mappings_from = RwSignal::new(0usize);
    let auto_fit = RwSignal::new(true);
    let fused_name = RwSignal::new(String::from("Fused Palette"));

    // Prune any deleted/unresolvable draft names instead of silently substituting Nord.
    Effect::new(move |_| {
        let _drafts = studio.drafts.get();
        let _saved = studio.saved.get();
        studio.prune_unresolved_lists();
    });

    let resolved_sources = Memo::new(move |_| {
        let cur = active.get();
        let names = studio.fusion_sources.get();
        let mut out: Vec<Palette> = names
            .into_iter()
            .take(6)
            .filter_map(|n| resolve_source(&n, &cur))
            .collect();
        if out.len() < 2 {
            if out.is_empty() {
                out.push(cur);
            }
            out.push(preset("Nord").expect("Nord preset ships"));
        }
        out
    });

    let fusion_result = Memo::new(move |_| {
        let srcs = resolved_sources.get();
        let w_all = weights.get();
        let n = srcs.len();
        let fusion_sources: Vec<FusionSource> = srcs
            .into_iter()
            .enumerate()
            .map(|(i, p)| {
                let w = w_all.get(i).cloned().unwrap_or_default();
                FusionSource {
                    palette: p,
                    weight: w.global / 100.0,
                    neutrals_weight: w.neutrals.map(|v| v / 100.0),
                    text_weight: w.text.map(|v| v / 100.0),
                    accents_weight: w.accents.map(|v| v / 100.0),
                }
            })
            .collect();

        let filtered_locks: BTreeMap<PrimitiveKey, usize> = locks
            .get()
            .into_iter()
            .filter(|(_, idx)| *idx < n)
            .collect();

        let spec = FusionSpec {
            name: fused_name.get(),
            sources: fusion_sources,
            locks: filtered_locks,
            foundations_from: foundations_from.get().min(n.saturating_sub(1)),
            mappings_from: mappings_from.get().min(n.saturating_sub(1)),
            auto_fit_contrast: auto_fit.get(),
        };
        fuse(&spec)
    });

    let add_source = move |_: leptos::ev::MouseEvent| {
        studio.fusion_sources.update(|list| {
            if list.len() >= 6 {
                return;
            }
            let candidates = [
                "Everforest Dark",
                "Gruvbox Dark",
                "Flexoki Light",
                "Catppuccin Mocha",
                "Wana Light",
                "Nord",
            ];
            let next = candidates
                .into_iter()
                .find(|c| !list.iter().any(|n| n == c))
                .unwrap_or("Nord");
            list.push(next.to_string());
        });
    };

    let remove_source = move |idx: usize| {
        studio.fusion_sources.update(|list| {
            if list.len() > 2 && idx < list.len() {
                list.remove(idx);
            }
        });
        weights.update(|w| {
            if idx < w.len() {
                w.remove(idx);
                w.push(SourceWeights::default());
            }
        });
        locks.update(|map| {
            map.retain(|_, v| *v != idx);
            for v in map.values_mut() {
                if *v > idx {
                    *v -= 1;
                }
            }
        });
        foundations_from.update(|f| {
            if *f == idx {
                *f = 0;
            } else if *f > idx {
                *f -= 1;
            }
        });
        mappings_from.update(|m| {
            if *m == idx {
                *m = 0;
            } else if *m > idx {
                *m -= 1;
            }
        });
    };

    let apply_to_wip = move |_| {
        if let Ok(outcome) = fusion_result.get_untracked() {
            let mut next = outcome.palette;
            let active_now = studio.palette_untracked();
            // Keep active WIP name if already editing a WIP, else allocate a unique WIP name.
            if studio.is_wip_name(&active_now.name) {
                next.name = active_now.name;
            } else {
                next.name = storage::unique_wip_name(&next.name);
            }
            studio.commit_edit(next);
            studio.say("applied fusion to active WIP");
        }
    };

    let save_as_wip = move |_| {
        if let Ok(outcome) = fusion_result.get_untracked() {
            studio.save_as_new_wip(outcome.palette);
        }
    };

    view! {
        <section class="workspace fusion-workspace" aria-label="OKLCH Fusion workspace">
            <div class="workspace-head">
                <div>
                    <p class="eyebrow">"Workspace · Fusion"</p>
                    <h2>"OKLCH palette fusion"</h2>
                    <p class="lede">
                        "Blend 2 to 6 palettes deterministically in OKLCH space with per-layer weights, primitive locks, gamut clamping, and optional contrast auto-fit."
                    </p>
                </div>
                <div class="workspace-actions">
                    <button
                        type="button"
                        class="btn"
                        disabled=move || { studio.fusion_sources.get().len() >= 6 }
                        on:click=add_source
                    >
                        "+ Add source"
                    </button>
                    <button
                        type="button"
                        class="btn"
                        on:click=move |_| workspace.set(Workspace::Preview)
                    >
                        "Back to preview"
                    </button>
                </div>
            </div>

            <div class="fusion-layout">
                <div class="fusion-controls">
                    <div class="fusion-meta-row">
                        <label class="field-row">
                            <span>"Fused palette name"</span>
                            <input
                                type="text"
                                prop:value=move || fused_name.get()
                                on:input=move |ev| fused_name.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="field-row">
                            <span>"Foundations from"</span>
                            <select
                                prop:value=move || foundations_from.get().to_string()
                                on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<usize>() {
                                        foundations_from.set(v);
                                    }
                                }
                            >
                                {move || resolved_sources.get().into_iter().enumerate().map(|(i, p)| view! {
                                    <option value=i.to_string()>{format!("#{}: {}", i + 1, p.name)}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field-row">
                            <span>"Mappings from"</span>
                            <select
                                prop:value=move || mappings_from.get().to_string()
                                on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<usize>() {
                                        mappings_from.set(v);
                                    }
                                }
                            >
                                {move || resolved_sources.get().into_iter().enumerate().map(|(i, p)| view! {
                                    <option value=i.to_string()>{format!("#{}: {}", i + 1, p.name)}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="fusion-check">
                            <input
                                type="checkbox"
                                prop:checked=move || auto_fit.get()
                                on:change=move |ev| auto_fit.set(event_target_checked(&ev))
                            />
                            <span>"Auto-fit contrast"</span>
                        </label>
                    </div>

                    <div class="fusion-layer-tabs" role="tablist" aria-label="Mixer layer">
                        {MixerLayer::ALL.into_iter().map(|(m, label)| view! {
                            <button
                                type="button"
                                role="tab"
                                class="btn toggle"
                                aria-selected=move || (layer.get() == m).to_string()
                                aria-pressed=move || (layer.get() == m).to_string()
                                on:click=move |_| layer.set(m)
                            >{label}</button>
                        }).collect_view()}
                    </div>

                    <div class="fusion-sources">
                        {move || {
                            let names = studio.fusion_sources.get();
                            let can_remove = names.len() > 2;
                            let drafts = studio.drafts.get();
                            let saved = studio.saved.get();
                            let presets_ref = presets.clone();
                            let active_label = format!("Active ({})", active.get().name);
                            names
                                .into_iter()
                                .enumerate()
                                .map(move |(idx, selected)| {
                                    let drafts = drafts.clone();
                                    let saved = saved.clone();
                                    let presets_inner = presets_ref.clone();
                                    let active_label = active_label.clone();

                                    let current_val = move || {
                                        let w = weights.get().get(idx).cloned().unwrap_or_default();
                                        match layer.get() {
                                            MixerLayer::Global => w.global,
                                            MixerLayer::Neutrals => w.neutrals.unwrap_or(w.global),
                                            MixerLayer::Text => w.text.unwrap_or(w.global),
                                            MixerLayer::Accents => w.accents.unwrap_or(w.global),
                                        }
                                    };
                                    let is_override = move || {
                                        let w = weights.get().get(idx).cloned().unwrap_or_default();
                                        match layer.get() {
                                            MixerLayer::Global => false,
                                            MixerLayer::Neutrals => w.neutrals.is_some(),
                                            MixerLayer::Text => w.text.is_some(),
                                            MixerLayer::Accents => w.accents.is_some(),
                                        }
                                    };

                                    view! {
                                        <div class="fusion-source-row">
                                            <div class="fusion-source-head">
                                                <span class="sub">{format!("Source {}", idx + 1)}</span>
                                                <select
                                                    aria-label=format!("Fusion source {}", idx + 1)
                                                    prop:value=selected
                                                    on:change=move |ev| {
                                                        let val = event_target_value(&ev);
                                                        studio.fusion_sources.update(|list| {
                                                            if idx < list.len() {
                                                                list[idx] = val;
                                                            }
                                                        });
                                                    }
                                                >
                                                    <option value="__active__">{active_label}</option>
                                                    {(!drafts.is_empty()).then(|| view! {
                                                        <optgroup label="WIP Drafts">
                                                            {drafts.into_iter().map(|n| {
                                                                let val = n.clone();
                                                                view! { <option value=val>{n}</option> }
                                                            }).collect_view()}
                                                        </optgroup>
                                                    })}
                                                    {(!saved.is_empty()).then(|| view! {
                                                        <optgroup label="Saved">
                                                            {saved.into_iter().map(|n| {
                                                                let val = n.clone();
                                                                view! { <option value=val>{n}</option> }
                                                            }).collect_view()}
                                                        </optgroup>
                                                    })}
                                                    <optgroup label="Built-in Presets">
                                                        {presets_inner.iter().map(|n| view! {
                                                            <option value=*n>{*n}</option>
                                                        }).collect_view()}
                                                    </optgroup>
                                                </select>
                                                <Show when=move || can_remove>
                                                    <button
                                                        type="button"
                                                        class="btn tiny"
                                                        aria-label=format!("Remove source {}", idx + 1)
                                                        on:click=move |_| remove_source(idx)
                                                    >"×"</button>
                                                </Show>
                                            </div>
                                            <label class="fusion-slider">
                                                <input
                                                    type="range"
                                                    min="0"
                                                    max="100"
                                                    step="1"
                                                    prop:value=move || format!("{:.0}", current_val())
                                                    on:input=move |ev| {
                                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                                            let cur_layer = layer.get_untracked();
                                                            weights.update(|list| {
                                                                if let Some(entry) = list.get_mut(idx) {
                                                                    match cur_layer {
                                                                        MixerLayer::Global => entry.global = v,
                                                                        MixerLayer::Neutrals => entry.neutrals = Some(v),
                                                                        MixerLayer::Text => entry.text = Some(v),
                                                                        MixerLayer::Accents => entry.accents = Some(v),
                                                                    }
                                                                }
                                                            });
                                                        }
                                                    }
                                                />
                                                <output>
                                                    {move || {
                                                        let pct = current_val();
                                                        if is_override() {
                                                            format!("{pct:.0}% (override)")
                                                        } else {
                                                            format!("{pct:.0}%")
                                                        }
                                                    }}
                                                </output>
                                            </label>
                                        </div>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>

                    <details class="fusion-locks">
                        <summary>{move || format!("Primitive locks · {} locked", locks.get().len())}</summary>
                        <div class="fusion-locks-grid">
                            {primitive_keys().into_iter().map(|key| view! {
                                <label class="fusion-lock-item">
                                    <span>{key.as_str()}</span>
                                    <select
                                        prop:value=move || {
                                            locks
                                                .get()
                                                .get(&key)
                                                .map(|i| i.to_string())
                                                .unwrap_or_else(|| "blend".to_string())
                                        }
                                        on:change=move |ev| {
                                            let v = event_target_value(&ev);
                                            locks.update(|map| {
                                                if let Ok(idx) = v.parse::<usize>() {
                                                    map.insert(key, idx);
                                                } else {
                                                    map.remove(&key);
                                                }
                                            });
                                        }
                                    >
                                        <option value="blend">"Blend"</option>
                                        {move || resolved_sources.get().into_iter().enumerate().map(|(i, p)| view! {
                                            <option value=i.to_string()>{format!("#{}: {}", i + 1, p.name)}</option>
                                        }).collect_view()}
                                    </select>
                                </label>
                            }).collect_view()}
                        </div>
                    </details>
                </div>

                <div class="fusion-output">
                    {move || match fusion_result.get() {
                        Ok(outcome) => {
                            let rep = audit(&outcome.palette);
                            let fails = rep.failures();
                            let total = rep.contrast.len();
                            let subtitle = format!(
                                "{} · {}/{} fails",
                                outcome.palette.mode.as_str(),
                                fails,
                                total
                            );
                            view! {
                                <MiniPreviewCard palette=outcome.palette.clone() subtitle=subtitle/>

                                <div class="fusion-status">
                                    <p class:fail=fails != 0>
                                        <strong>{format!("{fails} failures")}</strong>
                                        {format!(" across {total} contrast checks")}
                                    </p>
                                    {(!outcome.clamped_primitives.is_empty()).then(|| view! {
                                        <p class="sub">
                                            "Clamped into sRGB: "
                                            {outcome.clamped_primitives.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", ")}
                                        </p>
                                    })}
                                    {(!outcome.auto_fixed_checks.is_empty()).then(|| view! {
                                        <p class="sub">
                                            "Auto-fitted: "
                                            {outcome.auto_fixed_checks.join(", ")}
                                        </p>
                                    })}
                                    {outcome.warnings.into_iter().map(|w| view! {
                                        <p class="fusion-warn" role="status">{w}</p>
                                    }).collect_view()}
                                </div>

                                <div class="fusion-apply-row">
                                    <button type="button" class="btn" on:click=apply_to_wip>
                                        "Apply to Active WIP"
                                    </button>
                                    <button type="button" class="btn" on:click=save_as_wip>
                                        "Save as New WIP Draft"
                                    </button>
                                </div>
                            }.into_any()
                        }
                        Err(err) => view! {
                            <p class="fusion-warn" role="status">{err.to_string()}</p>
                        }.into_any(),
                    }}
                </div>
            </div>
        </section>
    }
}
