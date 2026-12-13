use leptos::prelude::*;
use themr_engine::export::base16::ansi_hex;
use themr_engine::{Palette, SemanticKey, SyntaxKey, oklch_to_hex};

use wasm_bindgen::JsCast;

use crate::components::icon::Icon;
use crate::role_help;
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
                        <tr><th>"Name"</th><th>"Status"</th><th>"Updated"</th><th><span class="visually-hidden">"Open"</span></th></tr>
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

fn editor_scene() -> AnyView {
    view! {
        <div class="editor-scene">
            <div class="editor-bar">
                <span class="ed-tab on">"palette.rs"</span>
                <span class="ed-tab">"tokens.css"</span>
                <span class="ed-tab">"theme.toml"</span>
                <span class="spacer"></span>
                <span class="ed-note">"syntax roles · treesitter"</span>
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
                    <div class="ed-files">
                        <h4>"Files"</h4>
                        <p class="on"><Icon name="code"/>"palette.rs"</p>
                        <p><Icon name="file-text"/>"tokens.css"</p>
                        <p><Icon name="file-text"/>"theme.toml"</p>
                    </div>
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
            <div class="ed-status">
                <span>"palette.rs"</span>
                <span>"Rust"</span>
                <span>"Ln 12, Col 8"</span>
                <span>"UTF-8"</span>
                <span>"Spaces: 4"</span>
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
                    <tr><td>"flexoki-port"</td><td class="dim">"base24"</td><td>"7.8:1"</td><td><span class="pill ok">"ok"</span></td><td class="dim">"5d"</td></tr>
                    <tr><td>"gruvbox-remap"</td><td class="dim">"design"</td><td>"3.9:1"</td><td><span class="pill warn">"warn"</span></td><td class="dim">"1w"</td></tr>
                    <tr><td>"everforest-ci"</td><td class="dim">"prompt"</td><td>"2.6:1"</td><td><span class="pill err">"err"</span></td><td class="dim">"1w"</td></tr>
                    <tr><td>"nord-docs"</td><td class="dim">"dtcg"</td><td>"9.1:1"</td><td><span class="pill info">"info"</span></td><td class="dim">"2w"</td></tr>
                    <tr><td>"kanagawa-cli"</td><td class="dim">"native"</td><td>"11.4:1"</td><td><span class="pill ok">"ok"</span></td><td class="dim">"3w"</td></tr>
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

fn docs_scene(studio: Studio) -> AnyView {
    let code =
        "let accent = hues.green;\nlet link = semantic.accent;\nlet keyword = syntax.keyword;";
    let copy_code = move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            if crate::app::write_clipboard(code).await {
                studio.say("code copied");
            } else {
                studio.say("clipboard blocked");
            }
        });
    };
    view! {
        <div class="docs-scene">
            <div class="docs-layout">
                <aside class="docs-toc" aria-label="Documentation sections">
                    <p class="eyebrow">"Documentation"</p>
                    <span class="on">"Getting started"</span>
                    <span>"The token model"</span>
                    <span>"Contrast"</span>
                    <span>"Examples"</span>
                    <span>"FAQ"</span>
                </aside>
                <article class="docs-article" data-token="bg">
                    <p class="eyebrow">"Guide · 12 min read"</p>
                    <h1 data-token="text">"Build a theme you can defend"</h1>
                    <p class="docs-lede" data-token="muted">
                        "A palette is not a mood board. It is a set of decisions with numbers
                         behind them. This guide walks the loop: choose a starting point, edit
                         the primitives, check the pairs, preview the result, and export a file
                         another tool can actually read."
                    </p>
                    <div class="docs-callout" data-token="accent">
                        <Icon name="info"/>
                        <p>"Every claim in this guide is measured against the palette you
                         are editing right now."</p>
                    </div>

                    <h2>"Start from a decision"</h2>
                    <p data-token="text">
                        "Pick a preset because it is close to the character you want, not
                         because it is finished. A preset is a reading of an existing scheme
                         on this token model; the numbers still have to clear the floor."
                    </p>
                    <p>
                        "Three layers keep the system portable: primitives are the colours
                         you edit, semantic tokens name their job, and syntax roles map them
                         onto code. Change a primitive once and every layer follows."
                    </p>
                    <table class="docs-table">
                        <thead><tr><th>"Layer"</th><th>"What you edit"</th><th>"What it feeds"</th></tr></thead>
                        <tbody>
                            <tr><td>"Primitives"</td><td>"Neutral, text and hue ramps"</td><td>"Every semantic and syntax role"</td></tr>
                            <tr><td>"Semantic"</td><td>"Accent, success, warning, error, info"</td><td>"UI meaning and status"</td></tr>
                            <tr><td>"Syntax"</td><td>"16 treesitter/LSP roles"</td><td>"Editor and code samples"</td></tr>
                        </tbody>
                    </table>

                    <h3>"The three layers"</h3>
                    <div class="docs-code-head">
                        <span>"palette.rs"</span>
                        <button type="button" class="btn tiny" on:click=copy_code>
                            <Icon name="copy"/>
                            "Copy"
                        </button>
                    </div>
                    <pre class="docs-code" data-token="surface"><code>
                        <div class="cline"><span class="c">"// one source, three projections"</span></div>
                        <div class="cline"><span class="kw">"let "</span><span class="var">"accent"</span><span class="op">" = "</span><span class="fn">"hues.green"</span><span class="punc">";"</span></div>
                        <div class="cline"><span class="kw">"let "</span><span class="var">"link"</span><span class="op">" = "</span><span class="fn">"semantic.accent"</span><span class="punc">";"</span></div>
                        <div class="cline"><span class="kw">"let "</span><span class="var">"keyword"</span><span class="op">" = "</span><span class="fn">"syntax.keyword"</span><span class="punc">";"</span></div>
                    </code></pre>

                    <h2>"Check the numbers"</h2>
                    <p data-token="text">
                        "Body text needs 4.5:1. Large text and UI boundaries need 3:1.
                         Anything below the floor is a bug in the mapping, not a taste
                         decision. The fix belongs in the primitive whose lightness feeds
                         the token, so the whole system moves together."
                    </p>
                    <div class="docs-callout warn" data-token="warn">
                        <Icon name="alert"/>
                        <p>"A warning must say what to do next. This one names the pair, the
                         measured ratio and the floor; the check panel adds the one-click fix."</p>
                    </div>
                    <blockquote class="docs-quote" data-token="border">
                        "If a colour cannot establish hierarchy, communicate state, or encode
                         meaning, it does not belong in the system."
                    </blockquote>

                    <h2>"Preview before you ship"</h2>
                    <p data-token="text">
                        "A theme that passes every check can still fail in a real screen:
                         dense tables, long-form copy, mobile navigation and a chart with
                         five series all stress different tokens. The preview scenes exist
                         to catch that before a user does."
                    </p>
                    <p>
                        "Export the lossless native JSON if you want to keep every mapping.
                         Use base16/base24 for terminals, CSS for a site, and DESIGN.md or
                         PROMPT.md when the next person is a designer or an agent."
                    </p>
                    <aside class="ad-slot" aria-label="Advertisement">
                        <span class="ad-label">"Advertisement"</span>
                        <p>"Sponsor slot · 468 × 60 · never mixed into article copy"</p>
                    </aside>
                    <h2 id="docs-faq">"FAQ"</h2>
                    <details class="docs-faq">
                        <summary>"Why does a preset fail a check?"</summary>
                        <p>"A preset is a reading of an upstream scheme on this model, not a guarantee. A pair fails when its measured ratio is below the floor; fix lightness, not chroma."</p>
                    </details>
                    <details class="docs-faq">
                        <summary>"What does clipped sRGB mean?"</summary>
                        <p>"The browser cannot show a colour outside the sRGB gamut, so it clamps it. The gamut row names the maximum chroma at that lightness and hue; the fix stays just inside it."</p>
                    </details>
                    <details class="docs-faq">
                        <summary>"Where is the palette stored?"</summary>
                        <p>"In this browser's localStorage. Export native JSON for a file you can keep, share, or hand to an agent."</p>
                    </details>
                    <div class="docs-footer" data-token="muted">
                        <Icon name="arrow-right"/>
                        <span>"Next: export the system and hand it off."</span>
                    </div>
                </article>
            </div>
        </div>
    }
    .into_any()
}

fn components_scene(studio: Studio) -> AnyView {
    let tab = RwSignal::new("Overview");
    let toggle = RwSignal::new(true);
    let modal = RwSignal::new(false);
    let saved = RwSignal::new(0u32);
    view! {
        <div class="components-scene">
            <div class="comp-head">
                <p class="eyebrow">"Foundations · Components"</p>
                <h2>"Components and states"</h2>
                <p class="lede">
                    "A palette is only proven when real controls use it: default, hover,
                     focus, active and disabled, with status that never relies on colour alone."
                </p>
            </div>

            <section class="comp-section" data-token="surface">
                <h3>"Buttons"</h3>
                <div class="comp-row">
                    <button class="comp-btn primary" data-token="accent" on:click=move |_| { saved.update(|n| *n += 1); studio.say("saved (demo)"); }><Icon name="sparkles"/>"Save"</button>
                    <button class="comp-btn"><Icon name="copy"/>"Secondary"</button>
                    <button class="comp-btn ghost">"Ghost"</button>
                    <button class="comp-btn danger" data-token="err"><Icon name="alert"/>"Delete"</button>
                    <button class="comp-btn" disabled>"Disabled"</button>
                    <span class="comp-count">{move || format!("{} saved", saved.get())}</span>
                </div>
                <div class="comp-states">                    <div class="comp-state"><span>"Default"</span><button class="comp-btn primary">"Save"</button></div>
                    <div class="comp-state is-hover"><span>"Hover"</span><button class="comp-btn primary">"Save"</button></div>
                    <div class="comp-state is-focus"><span>"Focus"</span><button class="comp-btn primary">"Save"</button></div>
                    <div class="comp-state is-active"><span>"Active"</span><button class="comp-btn primary">"Save"</button></div>
                    <div class="comp-state is-disabled"><span>"Disabled"</span><button class="comp-btn primary">"Save"</button></div>
                </div>
            </section>

            <section class="comp-section">
                <h3>"Inputs"</h3>
                <div class="comp-inputs">
                    <label class="comp-field">
                        <span>"Search"</span>
                        <input class="comp-input" type="search" placeholder="Search tokens…" data-token="surface"/>
                    </label>
                    <label class="comp-field">
                        <span>"Preset"</span>
                        <select class="comp-input">
                            <option>"Wana Dark"</option>
                            <option>"Nord"</option>
                            <option>"Solarized Light"</option>
                        </select>
                    </label>
                    <label class="comp-check"><input type="checkbox" checked/>"Remember this palette"</label>
                    <label class="comp-check"><input type="radio" name="mode" checked/>"Dark"</label>
                    <button class="comp-toggle" aria-pressed=move || toggle.get().to_string() on:click=move |_| toggle.update(|v| *v = !*v)><span></span>{move || if toggle.get() { "Workbench theme on" } else { "Workbench theme off" }}</button>
                </div>
            </section>

            <section class="comp-section">
                <h3>"Feedback"</h3>
                <div class="comp-feedback">
                    <div class="comp-alert ok" data-token="ok"><Icon name="check"/><span>"Saved. 14 tokens updated."</span></div>
                    <div class="comp-alert warn" data-token="warn"><Icon name="alert"/><span>"Contrast is 4.2:1, below the 4.5 floor."</span></div>
                    <div class="comp-alert err" data-token="err"><Icon name="x"/><span>"Gamut clipped. Clamp chroma to 0.118."</span></div>
                    <div class="comp-alert info" data-token="info"><Icon name="info"/><span>"Native JSON keeps every mapping."</span></div>
                </div>
                <div class="comp-row">
                    <span class="comp-pill ok" data-token="ok">"Live"</span>
                    <span class="comp-pill warn" data-token="warn">"Review"</span>
                    <span class="comp-pill err" data-token="err">"Failed"</span>
                    <span class="comp-pill info" data-token="info">"Draft"</span>
                </div>
            </section>

            <section class="comp-section">
                <h3>"Navigation and data"</h3>
                <div class="comp-tabs" role="tablist" aria-label="Example sections">
                    <button class:on=move || tab.get() == "Overview" role="tab" aria-selected=move || (tab.get() == "Overview").to_string() on:click=move |_| tab.set("Overview")>"Overview"</button>
                    <button class:on=move || tab.get() == "Checks" role="tab" aria-selected=move || (tab.get() == "Checks").to_string() on:click=move |_| tab.set("Checks")>"Checks"</button>
                    <button class:on=move || tab.get() == "Exports" role="tab" aria-selected=move || (tab.get() == "Exports").to_string() on:click=move |_| tab.set("Exports")>"Exports"</button>
                </div>
                <p class="comp-tab-panel">{move || match tab.get() { "Checks" => "12 checks, 0 failures", "Exports" => "6 targets ready", _ => "4 palettes, 0 failures" }}</p>
                <table class="comp-table">
                    <thead><tr><th>"Palette"</th><th>"Mode"</th><th>"Status"</th><th>"Updated"</th></tr></thead>
                    <tbody>
                        <tr><td>"wana"</td><td>"dark"</td><td><span class="comp-pill ok" data-token="ok">"live"</span></td><td>"2 days ago"</td></tr>
                        <tr><td>"flexoki-port"</td><td>"light"</td><td><span class="comp-pill info" data-token="info">"draft"</span></td><td>"5 days ago"</td></tr>
                        <tr><td>"gruvbox-remap"</td><td>"dark"</td><td><span class="comp-pill warn" data-token="warn">"review"</span></td><td>"1 week ago"</td></tr>
                        <tr><td>"everforest-ci"</td><td>"light"</td><td><span class="comp-pill err" data-token="err">"failed"</span></td><td>"1 week ago"</td></tr>
                    </tbody>
                </table>
            </section>

            <section class="comp-section">
                <h3>"Overlays"</h3>
                <div class="comp-overlays">
                    <button class="comp-btn danger" data-token="err" on:click=move |_| modal.set(true)><Icon name="alert"/>"Review delete"</button>
                    <Show when=move || modal.get()>
                        <div class="comp-modal" data-token="surface">
                            <h4>"Delete palette?"</h4>
                            <p>"This removes the saved copy from this browser. Export native JSON first if you need it."</p>
                            <div class="comp-row">
                                <button class="comp-btn ghost" on:click=move |_| modal.set(false)>"Cancel"</button>
                                <button class="comp-btn danger" data-token="err" on:click=move |_| { modal.set(false); studio.say("deleted (demo)"); }>"Delete"</button>
                            </div>
                        </div>
                    </Show>
                    <div class="comp-toast" data-token="ok"><Icon name="check"/><span>"base24 copied"</span></div>
                </div>
            </section>
        </div>
    }
    .into_any()
}

#[component]
pub fn Preview(studio: Studio, scene: RwSignal<Scene>, inspect: RwSignal<bool>) -> impl IntoView {
    let vars = Memo::new(move |_| scene_vars(&studio.history.get().present));
    let ansi = Memo::new(move |_| ansi_hex(&studio.history.get().present));
    let hover = RwSignal::new(None::<String>);
    let on_over = move |ev: leptos::ev::MouseEvent| {
        if !inspect.get_untracked() {
            return;
        }
        let Some(target) = ev.target() else {
            return;
        };
        let Ok(element) = target.dyn_into::<web_sys::Element>() else {
            return;
        };
        if let Ok(Some(found)) = element.closest("[data-token]")
            && let Some(token) = found.get_attribute("data-token")
        {
            hover.set(Some(token));
        }
    };
    let on_out = move |_| hover.set(None);

    view! {
        <div
            class="scene"
            class:inspecting=move || inspect.get()
            style=move || vars.get()
            on:mouseover=on_over
            on:mouseout=on_out
        >
            {move || match scene.get() {
                Scene::App => app_scene(),
                Scene::Editor => editor_scene(),
                Scene::Terminal => terminal_scene(ansi),
                Scene::Components => components_scene(studio),
                Scene::Landing => landing_scene(),
                Scene::Dashboard => dashboard_scene(ansi),
                Scene::Mobile => mobile_scene(),
                Scene::Docs => docs_scene(studio),
            }}
            <Show when=move || inspect.get() && hover.get().is_some()>
                {move || {
                    let token = hover.get().unwrap_or_default();
                    let palette = studio.history.get().present;
                    let hex = token_hex(&palette, &token).unwrap_or_default();
                    let help = role_help::find(&role_name(&token));
                    view! {
                        <div class="token-badge">
                            <code>{format!("--{token}")}</code>
                            <span>{hex}</span>
                            {help.map(|h| view! { <p>{h.purpose}</p> })}
                        </div>
                    }
                }}
            </Show>
        </div>
    }
}

fn token_hex(p: &Palette, token: &str) -> Option<String> {
    let color = match token {
        "bg" => p.neutral.bg,
        "bg-dim" => p.neutral.bg_dim,
        "surface" => p.neutral.surface,
        "overlay" => p.neutral.overlay,
        "border" => p.neutral.border,
        "text" => p.text.text,
        "muted" => p.text.muted,
        "faint" => p.text.faint,
        "accent" => p.semantic_color(SemanticKey::Accent),
        "ok" => p.semantic_color(SemanticKey::Success),
        "warn" => p.semantic_color(SemanticKey::Warning),
        "err" => p.semantic_color(SemanticKey::Error),
        "info" => p.semantic_color(SemanticKey::Info),
        "kw" => p.syntax_color(SyntaxKey::Keyword),
        "str" => p.syntax_color(SyntaxKey::String),
        "num" => p.syntax_color(SyntaxKey::Number),
        "con" => p.syntax_color(SyntaxKey::Constant),
        "cmt" => p.syntax_color(SyntaxKey::Comment),
        "fn" => p.syntax_color(SyntaxKey::Function),
        "mth" => p.syntax_color(SyntaxKey::Method),
        "typ" => p.syntax_color(SyntaxKey::Type),
        "cls" => p.syntax_color(SyntaxKey::Class),
        "nsp" => p.syntax_color(SyntaxKey::Namespace),
        "var" => p.syntax_color(SyntaxKey::Variable),
        "prm" => p.syntax_color(SyntaxKey::Parameter),
        "prop" => p.syntax_color(SyntaxKey::Property),
        "op" => p.syntax_color(SyntaxKey::Operator),
        "punc" => p.syntax_color(SyntaxKey::Punctuation),
        "mac" => p.syntax_color(SyntaxKey::Macro),
        _ => return None,
    };
    Some(oklch_to_hex(color))
}

fn role_name(token: &str) -> String {
    match token {
        "bg-dim" => "bg_dim",
        "ok" => "success",
        "warn" => "warning",
        "err" => "error",
        "kw" => "keyword",
        "str" => "string",
        "num" => "number",
        "con" => "constant",
        "cmt" => "comment",
        "fn" => "function",
        "mth" => "method",
        "typ" => "type",
        "cls" => "class",
        "nsp" => "namespace",
        "var" => "variable",
        "prm" => "parameter",
        "prop" => "property",
        "op" => "operator",
        "punc" => "punctuation",
        "mac" => "macro",
        other => other,
    }
    .to_string()
}
