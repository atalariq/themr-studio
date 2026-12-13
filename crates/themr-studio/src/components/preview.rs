use leptos::prelude::*;
use themr_engine::export::base16::ansi_hex;
use themr_engine::{Palette, SemanticKey, SyntaxKey, oklch_to_hex};

use crate::components::typography::TypeSpecimen;
use crate::state::{Scene, Studio};

fn scene_vars(p: &Palette) -> String {
    let foundations = p.foundations.css_vars();
    format!(
        "--bg:{};--bg-dim:{};--surface:{};--overlay:{};--border:{};\
         --text:{};--muted:{};--faint:{};\
         --accent:{};--ok:{};--warn:{};--err:{};--info:{};\
         --kw:{};--str:{};--num:{};--con:{};--cmt:{};\
         --fn:{};--mth:{};--typ:{};--cls:{};--nsp:{};\
         --var:{};--prm:{};--prop:{};--op:{};--punc:{};--mac:{};\
         --sans:{};--mono:{};\n{foundations}",
        oklch_to_hex(p.neutral.bg),
        oklch_to_hex(p.neutral.bg_dim),
        oklch_to_hex(p.neutral.surface),
        oklch_to_hex(p.neutral.overlay),
        oklch_to_hex(p.neutral.border),
        oklch_to_hex(p.text.text),
        oklch_to_hex(p.text.muted),
        oklch_to_hex(p.text.faint),
        oklch_to_hex(p.semantic_color(SemanticKey::Accent)),
        oklch_to_hex(p.semantic_color(SemanticKey::Success)),
        oklch_to_hex(p.semantic_color(SemanticKey::Warning)),
        oklch_to_hex(p.semantic_color(SemanticKey::Error)),
        oklch_to_hex(p.semantic_color(SemanticKey::Info)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Keyword)),
        oklch_to_hex(p.syntax_color(SyntaxKey::String)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Number)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Constant)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Comment)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Function)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Method)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Type)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Class)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Namespace)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Variable)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Parameter)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Property)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Operator)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Punctuation)),
        oklch_to_hex(p.syntax_color(SyntaxKey::Macro)),
        p.foundations.typography.sans,
        p.foundations.typography.mono,
    )
}

fn app_scene() -> AnyView {
    view! {
        <div class="app-scene">
            <aside class="app-nav">
                <div class="brand">"themr"</div>
                <a class="on" href="#/">"Overview"</a>
                <a href="#/">"Palettes"</a>
                <a href="#/">"Exports"</a>
                <a href="#/">"Settings"</a>
            </aside>
            <div class="app-main">
                <h2>"Palettes"</h2>
                <p class="lede">"A canvas, a ramp, and one identity hue. Secondary text looks like this."</p>
                <div class="toolbar">
                    <input class="field" placeholder="Search palettes…" />
                    <button class="ghost">"Filter"</button>
                    <button class="cta">"New"</button>
                </div>
                <table>
                    <thead>
                        <tr><th>"Name"</th><th>"Status"</th><th>"Updated"</th><th></th></tr>
                    </thead>
                    <tbody>
                        <tr><td>"wana"</td><td><span class="pill ok">"live"</span></td><td class="dim">"2 days ago"</td><td><a class="link" href="#/">"open"</a></td></tr>
                        <tr><td>"flexoki-port"</td><td><span class="pill info">"draft"</span></td><td class="dim">"5 days ago"</td><td><a class="link" href="#/">"open"</a></td></tr>
                        <tr><td>"gruvbox-remap"</td><td><span class="pill warn">"review"</span></td><td class="dim">"1 week ago"</td><td><a class="link" href="#/">"open"</a></td></tr>
                        <tr><td>"everforest-ci"</td><td><span class="pill err">"failed"</span></td><td class="dim">"1 week ago"</td><td><a class="link" href="#/">"open"</a></td></tr>
                    </tbody>
                </table>
                <div class="actions">
                    <button class="ghost">"Export"</button>
                    <button class="ghost">"Delete"</button>
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn editor_scene(flavor: RwSignal<&'static str>) -> AnyView {
    view! {
        <div class="editor-scene">
            <div class="editor-bar">
                <button class="ed-tab" class:on=move || flavor.get() == "treesitter" on:click=move |_| flavor.set("treesitter")>"Neovim"</button>
                <button class="ed-tab" class:on=move || flavor.get() == "lsp" on:click=move |_| flavor.set("lsp")>"VS Code"</button>
                <button class="ed-tab" class:on=move || flavor.get() == "zed" on:click=move |_| flavor.set("zed")>"Zed"</button>
                <span class="spacer"></span>
                <span class="ed-note">
                    {move || match flavor.get() {
                        "lsp" => "LSP semantic: type, method, property, parameter",
                        "zed" => "treesitter + LSP, fallback chain",
                        _ => "treesitter: macro, keyword, type, method",
                    }}
                </span>
            </div>
            <div class="editor-body">
                <pre><code>
                    <div class="cline"><span class="c">"// palette.rs — token coverage"</span></div>
                    <div class="cline"><span class="mac">"#[derive(Debug)]"</span></div>
                    <div class="cline"><span class="kw">"struct "</span><span class="typ">"Ramp "</span><span class="punc">"{"</span></div>
                    <div class="cline">"    "<span class="prop">"steps"</span><span class="punc">": "</span><span class="cls">"Vec"</span><span class="punc">"<"</span><span class="typ">"f64"</span><span class="punc">{">"}</span><span class="punc">","</span></div>
                    <div class="cline"><span class="punc">"}"</span></div>
                    <div class="cline">""</div>
                    <div class="cline"><span class="kw">"impl "</span><span class="typ">"Ramp "</span><span class="punc">"{"</span></div>
                    <div class="cline">"    "<span class="kw">"fn "</span><span class="fn">"sample"</span><span class="punc">"(&"</span><span class="prm">"self"</span><span class="punc">", "</span><span class="prm">"i"</span><span class="punc">": "</span><span class="typ">"usize"</span><span class="punc">") -> "</span><span class="typ">"f64 "</span><span class="punc">"{"</span></div>
                    <div class="cline">"        "<span class="var">"self"</span><span class="punc">"."</span><span class="prop">"steps"</span><span class="punc">"."</span><span class="mth">"get"</span><span class="punc">"("</span><span class="var">"i"</span><span class="punc">")"</span><span class="punc">"."</span><span class="mth">"copied"</span><span class="punc">"()"</span></div>
                    <div class="cline">"            "<span class="punc">"."</span><span class="mth">"unwrap_or"</span><span class="punc">"("</span><span class="num">"0.0"</span><span class="punc">")"</span></div>
                    <div class="cline">"    "<span class="punc">"}"</span></div>
                    <div class="cline"><span class="punc">"}"</span></div>
                    <div class="cline">""</div>
                    <div class="cline"><span class="kw">"const "</span><span class="con">"TARGET"</span><span class="punc">": "</span><span class="typ">"f64 "</span><span class="op">"= "</span><span class="num">"7.0"</span><span class="punc">";"</span></div>
                    <div class="cline"><span class="kw">"let "</span><span class="var">"ratio"</span><span class="op">" = "</span><span class="fn">"contrast"</span><span class="punc">"("</span><span class="var">"fg"</span><span class="punc">", "</span><span class="var">"bg"</span><span class="punc">");"</span></div>
                    <div class="cline"><span class="kw">"if "</span><span class="var">"ratio"</span><span class="op">" < "</span><span class="con">"TARGET "</span><span class="punc">"{"</span></div>
                    <div class="cline">"    "<span class="cmt">"// fix lightness, not chroma"</span></div>
                    <div class="cline">"    "<span class="fn">"fix_lightness"</span><span class="punc">"(&"</span><span class="kw">"mut "</span><span class="var">"ramp"</span><span class="punc">");"</span></div>
                    <div class="cline"><span class="punc">"}"</span></div>
                    <div class="cline"><span class="str">"\"oklch is canonical\""</span></div>
                </code></pre>
                <div class="gutter">
                    <h4>"Diagnostics"</h4>
                    <p>"1 warning, 0 errors"</p>
                    <h4>"Git"</h4>
                    <p class="add">"+ palette.rs"</p>
                    <p class="del">"- old.rs"</p>
                    <h4>"Token roles"</h4>
                    <p>"16 mapped"</p>
                    <p>"fallback: method→function"</p>
                    <h4>"Cursor"</h4>
                    <p class="cursor">"▍ accent"</p>
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn terminal_scene(ansi: Memo<Vec<String>>) -> AnyView {
    view! {
        <div class="term-scene">
            <div><span class="muted">"$"</span> " git status"</div>
            <div><span class="accent">"On branch"</span> " main"</div>
            <div><span class="str">"Changes to be committed:"</span></div>
            <div class="add">"  modified: src/palette.css"</div>
            <div><span class="muted">"Untracked files:"</span></div>
            <div><span class="kw">"  exports/base16.yaml"</span></div>
            <div class="ansi">
                {move || {
                    ansi.get()
                        .into_iter()
                        .enumerate()
                        .map(|(i, c)| {
                            view! {
                                <div class="ansi-cell">
                                    <span class="ansi-chip" style=format!("background: {c}")></span>
                                    <small>{i}</small>
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>
        </div>
    }
    .into_any()
}

fn landing_scene() -> AnyView {
    view! {
        <div class="landing-scene">
            <div class="landing-nav">
                <span class="brand">"themr"</span>
                <span class="spacer"></span>
                <a class="link" href="#/">"Docs"</a>
                <a class="link" href="#/">"Changelog"</a>
                <button class="ghost">"Sign in"</button>
            </div>
            <div class="landing-body">
                <span class="eyebrow">"colour systems"</span>
                <h1>"Ship one palette everywhere"</h1>
                <p class="landing-lede">
                    "Edit OKLCH primitives once, map semantics and syntax on top, then export what your editor, terminal and site already read. Contrast and gamut stay measured numbers."
                </p>
                <div class="landing-cta">
                    <button class="cta">"Open the workbench"</button>
                    <button class="ghost">"Read the docs"</button>
                </div>
                <p class="landing-note">
                    "No account, no network calls, no telemetry. The palette stays in this tab."
                </p>
                <ul class="scale">
                    <li>
                        <span class="t-display">"Display 22"</span>
                        <span class="scale-meta">"accent · hero"</span>
                    </li>
                    <li>
                        <span class="t-heading">"Heading 17"</span>
                        <span class="scale-meta">"text · section"</span>
                    </li>
                    <li>
                        <span class="t-subhead">"Subhead 14"</span>
                        <span class="scale-meta">"text · card"</span>
                    </li>
                    <li>
                        <span class="t-body">"Body 12.5 — muted copy sits at this weight."</span>
                        <span class="scale-meta">"muted · prose"</span>
                    </li>
                    <li>
                        <span class="t-caption">"Caption 11 — metadata and labels."</span>
                        <span class="scale-meta">"faint · meta"</span>
                    </li>
                </ul>
            </div>
        </div>
    }
    .into_any()
}

fn dashboard_scene(ansi: Memo<Vec<String>>) -> AnyView {
    // Series colours are the palette's own ANSI slots 1-6, so the chart reads
    // as categorical even when a scheme maps several syntax roles to one hue.
    let rows = [
        ("Editor", 84u32),
        ("Terminal", 61),
        ("Docs site", 47),
        ("Mobile", 33),
        ("Exports", 21),
    ];
    view! {
        <div class="dash-scene">
            <div class="dash-head">
                <div>
                    <h2>"Usage"</h2>
                    <p class="lede">"Last 30 days · every project"</p>
                </div>
                <div class="kpis">
                    <span class="kpi">"18.4k"<small>"requests"</small></span>
                    <span class="kpi">"2.1%"<small>"errors"</small></span>
                    <span class="kpi">"412ms"<small>"p95"</small></span>
                </div>
            </div>
            <div class="chart">
                {move || {
                    let colours = ansi.get();
                    rows.iter()
                        .enumerate()
                        .map(|(i, (label, value))| {
                            let colour = colours.get(i + 1).cloned().unwrap_or_default();
                            view! {
                                <div class="chart-row">
                                    <span class="chart-label">{*label}</span>
                                    <i style=format!("width: {value}%; background: {colour}")></i>
                                    <b>{*value}</b>
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>
            <div class="pill-row">
                <span class="pill ok">"ok — synced"</span>
                <span class="pill warn">"warn — 2 failing"</span>
                <span class="pill err">"error — blocked"</span>
                <span class="pill info">"info — draft"</span>
            </div>
            <table class="dense">
                <thead>
                    <tr>
                        <th>"Project"</th>
                        <th>"Target"</th>
                        <th>"Contrast"</th>
                        <th>"Status"</th>
                        <th>"Updated"</th>
                    </tr>
                </thead>
                <tbody>
                    <tr><td>"wana"</td><td class="dim">"base16"</td><td>"14.2:1"</td><td><span class="pill ok">"ok"</span></td><td class="dim">"2d"</td></tr>
                    <tr><td>"flexoki-port"</td><td class="dim">"kitty"</td><td>"7.8:1"</td><td><span class="pill ok">"ok"</span></td><td class="dim">"5d"</td></tr>
                    <tr><td>"gruvbox-remap"</td><td class="dim">"nvim"</td><td>"3.9:1"</td><td><span class="pill warn">"warn"</span></td><td class="dim">"1w"</td></tr>
                    <tr><td>"everforest-ci"</td><td class="dim">"css"</td><td>"2.6:1"</td><td><span class="pill err">"err"</span></td><td class="dim">"1w"</td></tr>
                    <tr><td>"nord-docs"</td><td class="dim">"dtcg"</td><td>"9.1:1"</td><td><span class="pill info">"info"</span></td><td class="dim">"2w"</td></tr>
                    <tr><td>"kanagawa-cli"</td><td class="dim">"alacritty"</td><td>"11.4:1"</td><td><span class="pill ok">"ok"</span></td><td class="dim">"3w"</td></tr>
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

fn mobile_scene() -> AnyView {
    view! {
        <div class="mobile-scene">
            <div class="phone">
                <div class="phone-bar">
                    <span>"9:41"</span>
                    <span class="spacer"></span>
                    <span class="phone-signal">"▮▮▮"</span>
                </div>
                <div class="phone-head">
                    <h3>"Today"</h3>
                    <p class="lede">"3 palettes synced"</p>
                </div>
                <div class="phone-cards">
                    <div class="phone-card">
                        <div>
                            <h4>"Wana Dark"</h4>
                            <p>"24 tokens · AA on all pairs"</p>
                        </div>
                        <button class="ghost">"Open"</button>
                    </div>
                    <div class="phone-card">
                        <div>
                            <h4>"Flexoki Port"</h4>
                            <p>"18 tokens · 1 warning"</p>
                        </div>
                        <button class="ghost">"Open"</button>
                    </div>
                    <div class="phone-card">
                        <div>
                            <h4>"Gruvbox Remap"</h4>
                            <p>"12 tokens · draft"</p>
                        </div>
                        <button class="ghost">"Open"</button>
                    </div>
                </div>
                <nav class="phone-nav" aria-label="App sections">
                    <button class="on" aria-current="page">"Home"</button>
                    <button>"Search"</button>
                    <button>"Checks"</button>
                    <button>"You"</button>
                </nav>
            </div>
        </div>
    }
    .into_any()
}

fn docs_scene() -> AnyView {
    view! {
        <div class="docs-scene">
            <article class="docs-article">
                <p class="eyebrow">"Guide · 6 min read"</p>
                <h1>"Contrast without guesswork"</h1>
                <p class="docs-lede">
                    "Every pair in a theme is a number you can check before you ship it. This page is long-form body copy at reading weight, with a code block and one clearly marked ad slot."
                </p>
                <p>
                    "A palette is only portable when the same semantic token resolves to a colour that still reads on the surfaces it lands on. Measure the ratio, keep the hue, and move lightness until the pair clears its floor."
                </p>
                <h2>"The floor is a number"</h2>
                <p>
                    "Body text needs 4.5:1. Large text needs 3:1. Anything below that is a bug in the mapping, not a taste decision, and the fix belongs in the primitive whose lightness feeds the token."
                </p>
                <pre class="docs-code"><code>
                    <div class="cline"><span class="c">"// fit lightness, keep chroma and hue"</span></div>
                    <div class="cline"><span class="kw">"let "</span><span class="var">"fixed"</span><span class="op">" = "</span><span class="fn">"fit_lightness"</span><span class="punc">"("</span><span class="var">"fg"</span><span class="punc">", "</span><span class="var">"bg"</span><span class="punc">", "</span><span class="num">"4.5"</span><span class="punc">");"</span></div>
                </code></pre>
                <aside class="ad-slot" aria-label="Advertisement">
                    <span class="ad-label">"Advertisement"</span>
                    <p>"Sponsor slot · 468 × 60 · never mixed into article copy"</p>
                </aside>
                <p class="docs-muted">
                    "Muted copy like this carries the caveats: measured against the page background, re-checked after every preset load, and reported as a ratio with a one-click fix."
                </p>
            </article>
        </div>
    }
    .into_any()
}

fn type_scene(studio: Studio) -> AnyView {
    view! {
        <div class="type-scene">
            <div class="type-scene-head">
                <p class="eyebrow">"Foundations · Typography"</p>
                <h2>"The type system"</h2>
                <p class="lede">
                    "Two typefaces, one scale. Change the pairing or the ratio in Settings;
                     every preview and every export reads the same values."
                </p>
            </div>
            {move || {
                view! { <TypeSpecimen foundations=studio.history.get().present.foundations.clone()/> }
            }}
        </div>
    }
    .into_any()
}

#[component]
pub fn Preview(studio: Studio, scene: RwSignal<Scene>) -> impl IntoView {
    let vars = Memo::new(move |_| scene_vars(&studio.history.get().present));
    let ansi = Memo::new(move |_| ansi_hex(&studio.history.get().present));
    let flavor = RwSignal::new("treesitter");

    view! {
        <div class="scene" style=move || vars.get()>
            {move || match scene.get() {
                Scene::App => app_scene(),
                Scene::Editor => editor_scene(flavor),
                Scene::Terminal => terminal_scene(ansi),
                Scene::Type => type_scene(studio),
                Scene::Landing => landing_scene(),
                Scene::Dashboard => dashboard_scene(ansi),
                Scene::Mobile => mobile_scene(),
                Scene::Docs => docs_scene(),
            }}
        </div>
    }
}
