//! Multi-theme side-by-side comparison workspace (2..=6 themes).
//!
//! Column 1 is always the active working palette; columns 2..=N are selectable
//! from WIP Drafts, Saved palettes, and Built-in Presets. Every pick or layer
//! transfer applies to the active WIP in a single undo step.

use leptos::prelude::*;
use themr_engine::map::primitive_keys;
use themr_engine::{
    CompareCell, HueKey, Palette, PrimitiveKey, SemanticKey, SyntaxKey, compare_palettes,
    oklch_to_hex,
};

use crate::components::icon::Icon;
use crate::components::palette_options::PaletteOptions;
use crate::state::{ACTIVE_SOURCE, Studio, Workspace};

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

#[derive(Clone, Copy)]
enum Layer {
    Neutrals,
    Text,
    Accents,
}

impl Layer {
    const ALL: [Self; 3] = [Self::Neutrals, Self::Text, Self::Accents];

    fn name(self) -> &'static str {
        match self {
            Self::Neutrals => "neutrals",
            Self::Text => "text",
            Self::Accents => "accents",
        }
    }

    fn button(self) -> &'static str {
        match self {
            Self::Neutrals => "Neutrals → WIP",
            Self::Text => "Text → WIP",
            Self::Accents => "Accents → WIP",
        }
    }

    fn holds(self, key: PrimitiveKey) -> bool {
        matches!(
            (self, key),
            (Self::Neutrals, PrimitiveKey::Neutral(_))
                | (Self::Text, PrimitiveKey::Text(_))
                | (Self::Accents, PrimitiveKey::Hue(_))
        )
    }
}

fn column_name(index: usize, name: &str) -> String {
    if index == 0 {
        format!("{name} (active)")
    } else {
        name.to_string()
    }
}

fn cell_values(cell: &CompareCell, with_distance: bool) -> impl IntoView + use<> {
    let c = cell.oklch;
    let distance = with_distance.then(|| {
        format!(
            "ΔE {:.3} ({:+.2}L {:+.3}C)",
            cell.delta_e_from_primary, cell.dl, cell.dc
        )
    });
    view! {
        <span class="map-swatch" style=format!("background:{}", cell.hex)></span>
        <div class="cmp-cell-meta">
            <code>{cell.hex.clone()}</code>
            <span class="map-val">{format!("L {:.2} C {:.3} h {:.0}", c.l, c.c, c.h)}</span>
            {distance.map(|text| view! { <span class="map-val">{text}</span> })}
        </div>
    }
}

#[component]
pub fn CompareWorkspace(studio: Studio, workspace: RwSignal<Workspace>) -> impl IntoView {
    let active = Memo::new(move |_| studio.history.get().present);

    // Resolve all compared palettes: [active, col2, col3, ...].
    let compared_palettes = Memo::new(move |_| {
        let cur = active.get();
        let names = studio.compare_names.get();
        let mut out = Vec::with_capacity(1 + names.len());
        out.push(cur);
        for name in names {
            out.extend(studio.resolve(&name));
        }
        out
    });

    let matrix = Memo::new(move |_| compare_palettes(&compared_palettes.get()).ok());

    let columns = Memo::new(move |_| studio.compare_names.with(Vec::len));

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
        let mut sources = vec![ACTIVE_SOURCE.to_string()];
        sources.extend(studio.compare_names.get_untracked().into_iter().take(5));
        studio.fusion_sources.set(sources);
        workspace.set(Workspace::Fusion);
    };

    let take_layer = move |col_idx: usize, layer: Layer| {
        let list = compared_palettes.get_untracked();
        let Some(src) = list.get(col_idx) else {
            return;
        };
        studio.commit_drag();
        let mut next = studio.palette_untracked();
        // One key at a time, so the mode follows a new background.
        for key in primitive_keys().into_iter().filter(|key| layer.holds(*key)) {
            next.set_primitive(key, src.primitive(key));
        }
        studio.commit_edit(next);
        studio.say(format!("copied {} from {} → WIP", layer.name(), src.name));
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
                // Rows are keyed by position, so changing a column keeps focus in
                // its select.
                {move || (0..columns.get()).map(|idx| {
                    let number = idx + 2;
                    let selected = Signal::derive(move || {
                        studio.compare_names.with(|n| n.get(idx).cloned().unwrap_or_default())
                    });
                    view! {
                        <div class="compare-col-ctrl">
                            <div class="compare-col-top">
                                <label for=format!("cmp-col-{idx}")>{format!("Column {number}")}</label>
                                <Show when=move || { columns.get() > 1 }>
                                    <button
                                        type="button"
                                        class="btn tiny"
                                        aria-label=format!("Remove column {number}")
                                        on:click=move |_| remove_column(idx)
                                    >"× Remove"</button>
                                </Show>
                            </div>
                            <select
                                id=format!("cmp-col-{idx}")
                                on:change=move |ev| set_column(idx, event_target_value(&ev))
                            >
                                <PaletteOptions studio selected/>
                            </select>
                            <div class="compare-layer-btns">
                                {Layer::ALL.into_iter().map(|layer| view! {
                                    <button
                                        type="button"
                                        class="btn tiny"
                                        aria-label=move || format!("{} from {}", layer.button(), selected.get())
                                        on:click=move |_| take_layer(idx + 1, layer)
                                    >{layer.button()}</button>
                                }).collect_view()}
                            </div>
                        </div>
                    }
                }).collect_view()}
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
                    return view! { <p class="sub">"None of the chosen palettes can be read."</p> }.into_any();
                };
                view! {
                    <div class="compare-scoreboard">
                        <h3>"Audit scoreboard"</h3>
                        <div class="table-wrap">
                            <table class="map-table compare-table">
                                <thead>
                                    <tr>
                                        <th scope="col">"Metric"</th>
                                        {m.palettes.iter().enumerate().map(|(i, p)| view! {
                                            <th scope="col">{column_name(i, &p.name)}</th>
                                        }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr>
                                        <th scope="row">"Audit fails"</th>
                                        {m.palettes.iter().map(|p| view! {
                                            <td class:fail=p.fail_count != 0>
                                                {format!("{}/{} fails", p.fail_count, p.total_checks)}
                                            </td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <th scope="row">"text / bg"</th>
                                        {m.palettes.iter().map(|p| view! {
                                            <td>{format!("{:.2}:1", p.text_bg_ratio)}</td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <th scope="row">"accent / bg"</th>
                                        {m.palettes.iter().map(|p| view! {
                                            <td>{format!("{:.2}:1", p.accent_bg_ratio)}</td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <th scope="row">"Worst ratio"</th>
                                        {m.palettes.iter().map(|p| view! {
                                            <td>{format!("{:.2}:1", p.worst_ratio)}</td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <th scope="row">"Neutral ladder"</th>
                                        {m.palettes.iter().map(|p| view! {
                                            <td class:fail=!p.ladder_pass>
                                                {if p.ladder_pass { "pass" } else { "flat step" }}
                                            </td>
                                        }).collect_view()}
                                    </tr>
                                    <tr>
                                        <th scope="row">"Mean ΔE vs active"</th>
                                        {m.palettes.iter().enumerate().map(|(i, p)| view! {
                                            <td>{if i == 0 { "—".to_string() } else { format!("{:.3}", p.mean_delta_from_primary) }}</td>
                                        }).collect_view()}
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                    </div>
                }.into_any()
            }}

            <div class="compare-matrix">
                <h3>"17 primitives · OKLCH, hex and ΔE"</h3>
                <div class="table-wrap">
                    <table class="map-table compare-table">
                        <thead>
                            <tr>
                                <th scope="col">"Primitive"</th>
                                {move || compared_palettes.with(|list| {
                                    list.iter().enumerate().map(|(i, p)| view! {
                                        <th scope="col">{column_name(i, &p.name)}</th>
                                    }).collect_view()
                                })}
                            </tr>
                        </thead>
                        <tbody>
                            {primitive_keys().into_iter().enumerate().map(|(row, key)| view! {
                                <tr>
                                    <th scope="row" class="map-key">{key.as_str()}</th>
                                    // Only the values are reactive: a pick must
                                    // not replace the button that has focus.
                                    {move || (0..=columns.get()).map(|col| {
                                        let cell = Memo::new(move |_| matrix.with(|m| {
                                            m.as_ref()?.rows.get(row)?.cells.get(col).cloned()
                                        }));
                                        view! {
                                            <td>
                                                <div class="cmp-cell">
                                                    {move || cell.get().map(|c| cell_values(&c, col > 0))}
                                                    {(col > 0).then(|| view! {
                                                        <button
                                                            type="button"
                                                            class="btn tiny"
                                                            aria-label=format!("Pick → WIP: {} from column {}", key.as_str(), col + 1)
                                                            on:click=move |_| {
                                                                if let Some(c) = cell.get_untracked() {
                                                                    studio.set_primitive_commit(key, c.oklch);
                                                                    studio.say(format!("picked {} → WIP", key.as_str()));
                                                                }
                                                            }
                                                        >"Pick → WIP"</button>
                                                    })}
                                                </div>
                                            </td>
                                        }
                                    }).collect_view()}
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            </div>
        </section>
    }
}
