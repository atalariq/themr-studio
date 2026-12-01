use leptos::prelude::*;
use themr_engine::export::base16::ansi_hex;
use themr_engine::{Palette, SemanticKey, SyntaxKey, oklch_to_hex};

use crate::state::{Scene, Studio};

fn scene_vars(p: &Palette) -> String {
    format!(
        "--bg:{};--bg-dim:{};--surface:{};--overlay:{};--border:{};\
         --text:{};--muted:{};--faint:{};\
         --accent:{};--ok:{};--warn:{};--err:{};--info:{};\
         --kw:{};--str:{};--num:{};--con:{};--cmt:{};\
         --fn:{};--mth:{};--typ:{};--cls:{};--nsp:{};\
         --var:{};--prm:{};--prop:{};--op:{};--punc:{};--mac:{}",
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
            }}
        </div>
    }
}
