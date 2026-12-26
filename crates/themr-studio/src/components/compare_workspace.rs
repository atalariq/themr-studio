//! Multi-theme side-by-side comparison workspace (2..=6 themes).
//!
//! Column 1 is always the active working palette; columns 2..=N are selectable
//! from WIP Drafts, Saved palettes, and Built-in Presets. Every pick or layer
//! transfer applies to the active WIP in a single undo step.

use leptos::prelude::*;
use themr_engine::{
    HueKey, NeutralKey, Palette, SemanticKey, SyntaxKey, TextKey, compare_palettes, oklch_to_hex,
    preset, preset_names,
};

use crate::components::icon::Icon;
use crate::state::{Studio, Workspace};
use crate::storage;

fn sorted_presets() -> Vec<&'static str> {
    let mut names = preset_names().to_vec();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

fn mini_card_style(p: &Palette) -> String {
    let bg = oklch_to_hex(p.neutral.bg);
    let dim = oklch_to_hex(p.neutral.bg_dim);
    let surf = oklch_to_hex(p.neutral.surface);
    let border = oklch_to_hex(p.neutral.border);
    let text = oklch_to_hex(p.text.text);
    let muted = oklch_to_hex(p.text.muted);
    let accent = oklch_to_hex(p.semantic_color(SemanticKey::Accent));
    let kw = oklch_to_hex(p.syntax_color(SyntaxKey::Keyword));
    let fn_c = oklch_to_hex(p.syntax_color(SyntaxKey::Function));
    let str_c = oklch_to_hex(p.syntax_color(SyntaxKey::String));
    let cmt = oklch_to_hex(p.syntax_color(SyntaxKey::Comment));
    format!(
        "--mc-bg:{bg};--mc-dim:{dim};--mc-surf:{surf};--mc-border:{border};\
         --mc-text:{text};--mc-muted:{muted};--mc-accent:{accent};\
         --mc-kw:{kw};--mc-fn:{fn_c};--mc-str:{str_c};--mc-cmt:{cmt};"
    )
}

#[component]
pub fn MiniPreviewCard(palette: Palette, subtitle: String) -> impl IntoView {
    let style = mini_card_style(&palette);
    let ansi_hexes: Vec<String> = [
        HueKey::Red,
        HueKey::Orange,
        HueKey::Yellow,
        HueKey::Green,
        HueKey::Cyan,
        HueKey::Blue,
        HueKey::Purple,
        HueKey::Magenta,
    ]
    .into_iter()
    .map(|h| oklch_to_hex(palette.hues.get(h)))
    .collect();

    view! {
        <div class="mini-card" style=style>
            <div class="mini-card-head">
                <strong>{palette.name.clone()}</strong>
                <span>{subtitle}</span>
            </div>
            <div class="mini-ui">
                <div class="mini-ui-surface">
                    <span class="mini-ui-title">"Surface card"</span>
                    <span class="mini-ui-muted">"Secondary label"</span>
                </div>
                <span class="mini-ui-btn">"Action"</span>
            </div>
            <pre class="mini-code">
                <span class="mc-kw">"fn "</span>
                <span class="mc-fn">"theme"</span>
                <span>"() -> "</span>
                <span class="mc-str">"\"oklch\""</span>
                <span>"\n"</span>
                <span class="mc-cmt">"// readable on bg"</span>
            </pre>
            <div class="mini-ansi" aria-label="Accent swatches">
                {ansi_hexes
                    .into_iter()
                    .map(|hex| view! { <span style=format!("background:{hex}") title=hex></span> })
                    .collect_view()}
            </div>
        </div>
    }
}

#[component]
pub fn CompareWorkspace(studio: Studio, workspace: RwSignal<Workspace>) -> impl IntoView {
    let presets = sorted_presets();
    let active = Memo::new(move |_| studio.history.get().present);

    // Prune any unresolvable/deleted draft names instead of silently substituting Nord.
    Effect::new(move |_| {
        let _drafts = studio.drafts.get();
        let _saved = studio.saved.get();
        studio.prune_unresolved_lists();
    });

    // Resolve all compared palettes: [active, col2, col3, ...].
    let compared_palettes = Memo::new(move |_| {
        let cur = active.get();
        let names = studio.compare_names.get();
        let mut out = Vec::with_capacity(1 + names.len());
        out.push(cur);
        for name in names {
            if let Some(resolved) = storage::resolve_any(&name) {
                out.push(resolved);
            }
        }
        if out.len() < 2 {
            out.push(preset("Nord").expect("Nord preset ships"));
        }
        out
    });

    let matrix = Memo::new(move |_| compare_palettes(&compared_palettes.get()).ok());

    let add_column = move |_: leptos::ev::MouseEvent| {
        let mut names = studio.compare_names.get_untracked();
        if names.len() >= 5 {
            return;
        }
        let active_name = studio.palette_untracked().name;
        let candidates = [
            "Wana Light",
            "Flexoki Light",
            "Everforest Dark",
            "Gruvbox Dark",
            "Catppuccin Mocha",
            "Nord",
        ];
        let next = candidates
            .into_iter()
            .find(|c| *c != active_name && !names.iter().any(|n| n == c))
            .unwrap_or("Nord");
        names.push(next.to_string());
        studio.set_compare_names(names);
    };

    let remove_column = move |slot_idx: usize| {
        let mut names = studio.compare_names.get_untracked();
        if names.len() <= 1 || slot_idx >= names.len() {
            return;
        }
        names.remove(slot_idx);
        studio.set_compare_names(names);
    };

    let set_column = move |slot_idx: usize, value: String| {
        let mut names = studio.compare_names.get_untracked();
        if slot_idx < names.len() {
            names[slot_idx] = value;
            studio.set_compare_names(names);
        }
    };

    let send_to_fusion = move |_| {
        let mut sources = vec!["__active__".to_string()];
        sources.extend(studio.compare_names.get_untracked().into_iter().take(5));
        studio.fusion_sources.set(sources);
        workspace.set(Workspace::Fusion);
    };

    let take_layer = move |col_idx: usize, layer: &'static str| {
        let list = compared_palettes.get_untracked();
        let Some(src) = list.get(col_idx) else {
            return;
        };
        let mut next = studio.palette_untracked();
        match layer {
            "neutrals" => {
                for k in NeutralKey::ALL {
                    next.neutral.set(*k, src.neutral.get(*k));
                }
            }
            "text" => {
                for k in TextKey::ALL {
                    next.text.set(*k, src.text.get(*k));
                }
            }
            "accents" => {
                for k in HueKey::ALL {
                    next.hues.set(*k, src.hues.get(*k));
                }
            }
            _ => return,
        }
        studio.commit_edit(next);
        studio.say(format!("copied {layer} from {} → WIP", src.name));
    };

    view! {
        <section class="workspace compare-workspace" aria-label="Compare themes workspace">
            <div class="workspace-head">
                <div>
                    <p class="eyebrow">"Workspace · Compare"</p>
                    <h2>"Compare themes"</h2>
                    <p class="lede">
                        "Inspect 2 to 6 palettes side-by-side over every OKLCH primitive and audit score, then pull individual colours or whole layers into your active WIP in one undo step."
                    </p>
                </div>
                <div class="workspace-actions">
                    <button
                        type="button"
                        class="btn"
                        disabled=move || { studio.compare_names.get().len() >= 5 }
                        on:click=add_column
                    >
                        "+ Add theme"
                    </button>
                    <button type="button" class="btn" on:click=send_to_fusion>
                        <Icon name="blend"/>
                        "Fuse these →"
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

            <div class="compare-selectors">
                <div class="compare-col-ctrl active-col">
                    <span class="sub">"Column 1 · Active"</span>
                    <strong>{move || active.get().name}</strong>
                </div>
                {move || {
                    let names = studio.compare_names.get();
                    let can_remove = names.len() > 1;
                    let drafts = studio.drafts.get();
                    let saved = studio.saved.get();
                    let presets_ref = presets.clone();
                    names
                        .into_iter()
                        .enumerate()
                        .map(move |(idx, selected)| {
                            let drafts = drafts.clone();
                            let saved = saved.clone();
                            let presets_inner = presets_ref.clone();
                            let col_num = idx + 2;
                            view! {
                                <div class="compare-col-ctrl">
                                    <div class="compare-col-top">
                                        <label for=format!("cmp-col-{idx}")>{format!("Column {col_num}")}</label>
                                        <Show when=move || can_remove>
                                            <button
                                                type="button"
                                                class="btn tiny"
                                                aria-label=format!("Remove column {col_num}")
                                                on:click=move |_| remove_column(idx)
                                            >"× Remove"</button>
                                        </Show>
                                    </div>
                                    <select
                                        id=format!("cmp-col-{idx}")
                                        prop:value=selected
                                        on:change=move |ev| set_column(idx, event_target_value(&ev))
                                    >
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
                                    <div class="compare-layer-btns">
                                        <button
                                            type="button"
                                            class="btn tiny"
                                            on:click=move |_| take_layer(idx + 1, "neutrals")
                                        >"Neutrals → WIP"</button>
                                        <button
                                            type="button"
                                            class="btn tiny"
                                            on:click=move |_| take_layer(idx + 1, "text")
                                        >"Text → WIP"</button>
                                        <button
                                            type="button"
                                            class="btn tiny"
                                            on:click=move |_| take_layer(idx + 1, "accents")
                                        >"Accents → WIP"</button>
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>

            <div class="compare-cards">
                {move || {
                    compared_palettes
                        .get()
                        .into_iter()
                        .enumerate()
                        .map(|(i, p)| {
                            let sub = if i == 0 {
                                format!("{} · active", p.mode.as_str())
                            } else {
                                p.mode.as_str().to_string()
                            };
                            view! { <MiniPreviewCard palette=p subtitle=sub/> }
                        })
                        .collect_view()
                }}
            </div>

            {move || {
                let Some(m) = matrix.get() else {
                    return view! { <p class="sub">"Add at least two palettes to compare."</p> }.into_any();
                };
                view! {
                    <div class="compare-scoreboard">
                        <h3>"Audit scoreboard"</h3>
                        <div class="table-wrap">
                            <table class="map-table compare-table">
                                <thead>
                                    <tr>
                                        <th>"Metric"</th>
                                        {m.palettes.iter().enumerate().map(|(i, p)| view! {
                                            <th>{if i == 0 { format!("{} (active)", p.name) } else { p.name.clone() }}</th>
                                        }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr>
                                        <td>"Audit fails"</td>
                                        {m.palettes.iter().map(|p| view! {
                                            <td class:fail=p.fail_count != 0>
                                                {format!("{}/{} fails", p.fail_count, p.total_checks)}
                                            </td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <td>"text / bg"</td>
                                        {m.palettes.iter().map(|p| view! {
                                            <td>{format!("{:.2}:1", p.text_bg_ratio)}</td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <td>"accent / bg"</td>
                                        {m.palettes.iter().map(|p| view! {
                                            <td>{format!("{:.2}:1", p.accent_bg_ratio)}</td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <td>"Worst ratio"</td>
                                        {m.palettes.iter().map(|p| view! {
                                            <td>{format!("{:.2}:1", p.worst_ratio)}</td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <td>"Neutral ladder"</td>
                                        {m.palettes.iter().map(|p| view! {
                                            <td class:fail=!p.ladder_pass>
                                                {if p.ladder_pass { "pass" } else { "flat step" }}
                                            </td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <td>"Mean ΔE vs active"</td>
                                        {m.palettes.iter().enumerate().map(|(i, p)| view! {
                                            <td>{if i == 0 { "—".to_string() } else { format!("{:.3}", p.mean_delta_from_primary) }}</td>
                                        }).collect_view()}
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                    </div>

                    <div class="compare-matrix">
                        <h3>"17 Primitives · OKLCH, Hex & ΔE"</h3>
                        <div class="table-wrap">
                            <table class="map-table compare-table">
                                <thead>
                                    <tr>
                                        <th>"Primitive"</th>
                                        {m.palettes.iter().enumerate().map(|(i, p)| view! {
                                            <th>{if i == 0 { format!("{} (active)", p.name) } else { p.name.clone() }}</th>
                                        }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    {m.rows.into_iter().map(|row| {
                                        let key = row.key;
                                        view! {
                                            <tr>
                                                <td class="map-key">{key.as_str()}</td>
                                                {row.cells.into_iter().enumerate().map(|(col_idx, cell)| {
                                                    let c = cell.oklch;
                                                    let hex = cell.hex.clone();
                                                    view! {
                                                        <td>
                                                            <div class="cmp-cell">
                                                                <span class="map-swatch" style=format!("background:{hex}")></span>
                                                                <div class="cmp-cell-meta">
                                                                    <code>{hex}</code>
                                                                    <span class="map-val">
                                                                        {format!("L {:.2} C {:.3} h {:.0}", c.l, c.c, c.h)}
                                                                    </span>
                                                                    {if col_idx > 0 {
                                                                        Some(view! {
                                                                            <span class="map-val">
                                                                                {format!("ΔE {:.3} ({:+.2}L {:+.3}C)", cell.delta_e_from_primary, cell.dl, cell.dc)}
                                                                            </span>
                                                                        })
                                                                    } else {
                                                                        None
                                                                    }}
                                                                </div>
                                                                {if col_idx > 0 {
                                                                    Some(view! {
                                                                        <button
                                                                            type="button"
                                                                            class="btn tiny"
                                                                            title=format!("Pick {} into active WIP", key.as_str())
                                                                            on:click=move |_| {
                                                                                studio.set_primitive_commit(key, c);
                                                                                studio.say(format!("picked {} → WIP", key.as_str()));
                                                                            }
                                                                        >"Pick → WIP"</button>
                                                                    })
                                                                } else {
                                                                    None
                                                                }}
                                                            </div>
                                                        </td>
                                                    }
                                                }).collect_view()}
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </div>
                }.into_any()
            }}
        </section>
    }
}
