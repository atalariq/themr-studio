//! Deterministic N-way OKLCH palette fusion workspace (2..=6 sources).

use std::collections::BTreeMap;

use leptos::prelude::*;
use themr_engine::map::primitive_keys;
use themr_engine::{FusionSource, FusionSpec, Palette, PrimitiveKey, audit, fuse};

use crate::components::compare_workspace::MiniPreviewCard;
use crate::components::palette_options::PaletteOptions;
use crate::state::{ACTIVE_SOURCE, Studio, Workspace, same_content};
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

impl SourceWeights {
    /// The layer's own weight; `None` when it follows the global one.
    fn layer(&self, layer: MixerLayer) -> Option<f64> {
        match layer {
            MixerLayer::Global => Some(self.global),
            MixerLayer::Neutrals => self.neutrals,
            MixerLayer::Text => self.text,
            MixerLayer::Accents => self.accents,
        }
    }

    fn set_layer(&mut self, layer: MixerLayer, weight: Option<f64>) {
        match layer {
            MixerLayer::Global => self.global = weight.unwrap_or(self.global),
            MixerLayer::Neutrals => self.neutrals = weight,
            MixerLayer::Text => self.text = weight,
            MixerLayer::Accents => self.accents = weight,
        }
    }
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

/// The mix, held by the app so it survives a visit to another workspace.
#[derive(Clone, Copy)]
pub struct FusionMix {
    layer: RwSignal<MixerLayer>,
    weights: RwSignal<Vec<SourceWeights>>,
    locks: RwSignal<BTreeMap<PrimitiveKey, usize>>,
    foundations_from: RwSignal<usize>,
    mappings_from: RwSignal<usize>,
    auto_fit: RwSignal<bool>,
    name: RwSignal<String>,
    /// The active palette before a fusion was applied, and what it became.
    applied: RwSignal<Option<(Palette, Palette)>>,
}

impl FusionMix {
    pub fn new() -> Self {
        Self {
            layer: RwSignal::new(MixerLayer::Global),
            weights: RwSignal::new(vec![SourceWeights::default(); 6]),
            locks: RwSignal::new(BTreeMap::new()),
            foundations_from: RwSignal::new(0),
            mappings_from: RwSignal::new(0),
            auto_fit: RwSignal::new(true),
            name: RwSignal::new("Fused Palette".to_string()),
            applied: RwSignal::new(None),
        }
    }

    /// The palette behind the "active" source. While the active palette is the
    /// result of this mix, the source stays what it was before: otherwise a
    /// second Apply would blend the result into itself.
    fn active_source(&self, active: Palette) -> Palette {
        self.applied.with(|applied| match applied {
            Some((before, after)) if same_content(after, &active) => before.clone(),
            _ => active,
        })
    }
}

#[component]
pub fn FusionWorkspace(
    studio: Studio,
    workspace: RwSignal<Workspace>,
    mix: FusionMix,
) -> impl IntoView {
    let FusionMix {
        layer,
        weights,
        locks,
        foundations_from,
        mappings_from,
        auto_fit,
        name: fused_name,
        applied,
    } = mix;
    let active = Memo::new(move |_| mix.active_source(studio.history.get().present));
    let active_label = Memo::new(move |_| format!("Active ({})", active.with(|p| p.name.clone())));
    let rows = Memo::new(move |_| studio.fusion_sources.with(Vec::len));

    let resolved_sources = Memo::new(move |_| {
        studio
            .fusion_sources
            .get()
            .into_iter()
            .filter_map(|name| {
                if name == ACTIVE_SOURCE {
                    Some(active.get())
                } else {
                    studio.resolve(&name)
                }
            })
            .collect::<Vec<Palette>>()
    });

    let source_names = Memo::new(move |_| {
        resolved_sources.with(|list| {
            list.iter()
                .enumerate()
                .map(|(i, p)| format!("#{}: {}", i + 1, p.name))
                .collect::<Vec<_>>()
        })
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
        studio.commit_drag();
        if let Ok(outcome) = fusion_result.get_untracked() {
            let before = active.get_untracked();
            let mut next = outcome.palette;
            let current = studio.palette_untracked().name;
            // An open draft keeps its name; anything else forks one named
            // after the mix.
            if studio.drafts.get_untracked().contains(&current) {
                next.name = current;
            } else {
                next.name = storage::unique_wip_name(&next.name);
            }
            studio.commit_edit(next);
            applied.set(Some((before, studio.palette_untracked())));
            studio.say("applied the fusion to the active draft; one undo reverts it");
        }
    };

    let save_as_wip = move |_| {
        if let Ok(outcome) = fusion_result.get_untracked() {
            let before = active.get_untracked();
            studio.save_as_new_wip(outcome.palette);
            applied.set(Some((before, studio.palette_untracked())));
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
                                on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<usize>() {
                                        foundations_from.set(v);
                                    }
                                }
                            >
                                {move || source_names.get().into_iter().enumerate().map(|(i, name)| view! {
                                    <option value=i.to_string() prop:selected=move || foundations_from.get() == i>{name}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field-row">
                            <span>"Mappings from"</span>
                            <select
                                on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<usize>() {
                                        mappings_from.set(v);
                                    }
                                }
                            >
                                {move || source_names.get().into_iter().enumerate().map(|(i, name)| view! {
                                    <option value=i.to_string() prop:selected=move || mappings_from.get() == i>{name}</option>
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

                    <div class="fusion-layer-tabs" role="group" aria-label="Weights for">
                        {MixerLayer::ALL.into_iter().map(|(m, label)| view! {
                            <button
                                type="button"
                                class="btn toggle"
                                aria-pressed=move || (layer.get() == m).to_string()
                                on:click=move |_| layer.set(m)
                            >{label}</button>
                        }).collect_view()}
                    </div>

                    <div class="fusion-sources">
                        // Rows are keyed by position, so changing a source keeps
                        // focus in its select.
                        {move || (0..rows.get()).map(|idx| {
                            let number = idx + 1;
                            let selected = Signal::derive(move || {
                                studio.fusion_sources.with(|s| s.get(idx).cloned().unwrap_or_default())
                            });
                            let own = move || weights.with(|w| {
                                w.get(idx).and_then(|w| w.layer(layer.get()))
                            });
                            let percent = move || {
                                let global = weights.with(|w| w.get(idx).map_or(0.0, |w| w.global));
                                format!("{:.0}", own().unwrap_or(global))
                            };
                            let overrides = move || layer.get() != MixerLayer::Global && own().is_some();
                            let set_weight = move |weight: Option<f64>| {
                                let layer = layer.get_untracked();
                                weights.update(|list| {
                                    if let Some(entry) = list.get_mut(idx) {
                                        entry.set_layer(layer, weight);
                                    }
                                });
                            };
                            view! {
                                <div class="fusion-source-row">
                                    <div class="fusion-source-head">
                                        <span class="sub">{format!("Source {number}")}</span>
                                        <select
                                            aria-label=format!("Fusion source {number}")
                                            on:change=move |ev| {
                                                let val = event_target_value(&ev);
                                                studio.fusion_sources.update(|list| {
                                                    if idx < list.len() {
                                                        list[idx] = val;
                                                    }
                                                });
                                            }
                                        >
                                            <option
                                                value=ACTIVE_SOURCE
                                                prop:selected=move || selected.with(|s| s == ACTIVE_SOURCE)
                                            >{active_label}</option>
                                            <PaletteOptions studio selected/>
                                        </select>
                                        <Show when=move || { rows.get() > 2 }>
                                            <button
                                                type="button"
                                                class="btn tiny"
                                                aria-label=format!("Remove source {number}")
                                                on:click=move |_| remove_source(idx)
                                            >"×"</button>
                                        </Show>
                                    </div>
                                    <div class="fusion-slider">
                                        <input
                                            type="range"
                                            min="0"
                                            max="100"
                                            step="1"
                                            aria-label=format!("Weight of source {number}")
                                            aria-valuetext=move || format!("{} percent", percent())
                                            prop:value=percent
                                            on:input=move |ev| {
                                                if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                                    set_weight(Some(v));
                                                }
                                            }
                                        />
                                        <output>{move || format!("{}%", percent())}</output>
                                        <Show when=overrides>
                                            <button
                                                type="button"
                                                class="btn tiny"
                                                aria-label=format!("Use the global weight for source {number}")
                                                on:click=move |_| set_weight(None)
                                            >"Use global"</button>
                                        </Show>
                                    </div>
                                </div>
                            }
                        }).collect_view()}
                    </div>

                    <details class="fusion-locks">
                        <summary>{move || format!("Primitive locks · {} locked", locks.with(BTreeMap::len))}</summary>
                        <div class="fusion-locks-grid">
                            {primitive_keys().into_iter().map(|key| view! {
                                <label class="fusion-lock-item">
                                    <span>{key.as_str()}</span>
                                    <select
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
                                        <option
                                            value="blend"
                                            prop:selected=move || locks.with(|l| !l.contains_key(&key))
                                        >"Blend"</option>
                                        {move || source_names.get().into_iter().enumerate().map(|(i, name)| view! {
                                            <option
                                                value=i.to_string()
                                                prop:selected=move || locks.with(|l| l.get(&key) == Some(&i))
                                            >{name}</option>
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
                                        "Apply to active palette"
                                    </button>
                                    <button type="button" class="btn" on:click=save_as_wip>
                                        "Save as a new draft"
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
