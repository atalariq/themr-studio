//! The in-app guide and the first-run welcome.
//!
//! Both are native `<dialog>` elements: the browser supplies the focus trap,
//! Esc handling and backdrop. The guide is static content plus the same
//! `role_help` table the token tooltips use, so the two cannot drift.

use leptos::prelude::*;
use themr_engine::targets;

use crate::components::icon::Icon;
use crate::components::lessons::Lessons;
use crate::role_help::{self, GROUPS, ROLES};
use crate::state::{Studio, Workspace};
use crate::storage;

const MCP_CONFIG: &str = r#"{"mcpServers":{"themr":{"command":"themr","args":["mcp"]}}}"#;

const EXPORT_USE: &[(&str, &str)] = &[
    (
        "base16",
        "16-slot interchange for tinted-theming and base16 builders.",
    ),
    ("base24", "24-slot scheme; Wana's canonical file format."),
    ("base24-json", "Machine-readable base24 for scripts."),
    ("design", "DESIGN.md: the palette and rules for a designer."),
    ("prompt", "PROMPT.md: a work order for an AI agent."),
    ("native", "themr.palette/1 JSON; lossless round-trip."),
];

#[component]
pub fn Guide(
    open: RwSignal<bool>,
    studio: Studio,
    workspace: RwSignal<Workspace>,
) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let query = RwSignal::new(String::new());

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
    let copy_config = move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            if crate::dom::write_clipboard(MCP_CONFIG).await {
                studio.say("MCP config copied");
            } else {
                studio.say("clipboard blocked — select the config and copy it");
            }
        });
    };

    view! {
        <dialog
            class="guide-dialog"
            node_ref=dialog
            on:close=move |_| open.set(false)
            on:click=close_backdrop
            aria-labelledby="guide-title"
        >
            <div class="guide-shell">
                <header class="guide-top">
                    <div>
                        <p class="eyebrow">"Guide · local, no account"</p>
                        <h2 id="guide-title">"Build a system, not a swatch"</h2>
                    </div>
                    <button type="button" class="btn" on:click=close>
                        <Icon name="x"/>
                        "Close"
                    </button>
                </header>

                <div class="guide-columns">
                    <nav class="guide-toc" aria-label="Guide sections">
                        <a href="#guide-start"><Icon name="book"/> "Start here"</a>
                        <a href="#guide-lessons"><Icon name="check"/> "Lessons"</a>
                        <a href="#guide-foundations"><Icon name="grid"/> "Foundations"</a>
                        <a href="#guide-dictionary"><Icon name="palette"/> "Token dictionary"</a>
                        <a href="#guide-workflow"><Icon name="arrow-right"/> "Workflow"</a>
                        <a href="#guide-together"><Icon name="columns"/> "Compare, Fusion, Live"</a>
                        <a href="#guide-exports"><Icon name="download"/> "Exports"</a>
                        <a href="#guide-ai"><Icon name="sparkles"/> "AI / MCP"</a>
                        <a href="#guide-faq"><Icon name="info"/> "FAQ"</a>
                    </nav>

                    <div class="guide-body">
                        <section id="guide-start" class="guide-section">
                            <p class="eyebrow">"Start here"</p>
                            <h3>"What problem does this solve?"</h3>
                            <p>
                                "A palette is not a system until the same decision reaches every
                                 surface. themr studio keeps one source of truth: edit a primitive,
                                 map semantic and syntax roles onto it, check the numbers, see the
                                 result, and export the files other tools read."
                            </p>
                            <div class="guide-loop">
                                <div><strong>"1. Edit"</strong><span>"Change one primitive in OKLCH or hex."</span></div>
                                <div><strong>"2. Check"</strong><span>"Contrast, gamut and dE return numbers and fixes."</span></div>
                                <div><strong>"3. Preview"</strong><span>"See the palette in real UI, not a swatch grid."</span></div>
                                <div><strong>"4. Export"</strong><span>"Ship base16, base24, a design brief or the native JSON."</span></div>
                            </div>
                            <div class="guide-callout">
                                <Icon name="info"/>
                                <p>
                                    "Everything stays in this browser. No account, no backend, and no
                                     network call unless you connect a bridge on this machine. Use the " <strong>"Guide"</strong> " button any time."
                                </p>
                            </div>
                        </section>

                        <section id="guide-lessons" class="guide-section">
                            <p class="eyebrow">"Lessons"</p>
                            <h3>"Build your own design system"</h3>
                            <p>
                                "A short course with Wana as the running project. Each lesson is a
                                 summary of a chapter in docs/guide, an exercise to tick off, and the
                                 tool it needs. The studio checks your numbers; the choices stay yours."
                            </p>
                            <Lessons open workspace/>
                        </section>

                        <section id="guide-foundations" class="guide-section">
                            <p class="eyebrow">"Foundations"</p>
                            <h3>"The decisions every component reads"</h3>
                            <p>
                                "A design system foundation is the layer below components: the
                                 styles, tokens and rules that make a button, a chart and a page
                                 feel like one product. Fewer deliberate choices mean fewer
                                 inconsistencies."
                            </p>
                            <div class="foundation-grid">
                                <div class="foundation-card">
                                    <Icon name="palette"/>
                                    <h4>"Colour"</h4>
                                    <p>"A palette plus semantic roles. Edit the primitives; semantic and syntax tokens point at them."</p>
                                </div>
                                <div class="foundation-card">
                                    <Icon name="type"/>
                                    <h4>"Typography"</h4>
                                    <p>"Two typefaces, three weights, a scale, line heights and a measure. Open Type in the header; every preview, DESIGN.md and PROMPT.md read the same values."</p>
                                </div>
                                <div class="foundation-card">
                                    <Icon name="spacing"/>
                                    <h4>"Spacing"</h4>
                                    <p>"An 8px grid with a small set of steps. Open Settings in the header to edit it."</p>
                                </div>
                                <div class="foundation-card">
                                    <Icon name="grid"/>
                                    <h4>"Design tokens"</h4>
                                    <p>"Named values stored as data. A change in one place reaches every export."</p>
                                </div>
                                <div class="foundation-card">
                                    <Icon name="shield"/>
                                    <h4>"Accessibility"</h4>
                                    <p>"Contrast floors, visible focus, keyboard paths and status that is not colour alone."</p>
                                </div>
                                <div class="foundation-card">
                                    <Icon name="motion"/>
                                    <h4>"Motion"</h4>
                                    <p>"Two durations and one easing, in Settings next to spacing."</p>
                                </div>
                            </div>
                        </section>

                        <section id="guide-dictionary" class="guide-section">
                            <p class="eyebrow">"Token dictionary"</p>
                            <h3>"What each colour is for, and where it goes"</h3>
                            <p>
                                "Every row names the job, the places it should appear, and the
                                 exports that carry it. When a token has no job, it does not
                                 belong in the system."
                            </p>
                            <label class="guide-search">
                                <Icon name="search"/>
                                <input
                                    type="search"
                                    placeholder="Filter by name, job or export…"
                                    aria-label="Filter the token dictionary"
                                    prop:value=move || query.get()
                                    on:input=move |ev| query.set(event_target_value(&ev))
                                />
                            </label>
                            <div class="dictionary">
                                {move || {
                                    let q = query.get();
                                    GROUPS
                                        .iter()
                                        .map(|group| {
                                            let rows: Vec<_> = ROLES
                                                .iter()
                                                .filter(|r| r.group == *group && role_help::matches(r, &q))
                                                .collect();
                                            if rows.is_empty() {
                                                return view! { <span></span> }.into_any();
                                            }
                                            view! {
                                                <section class="dict-group">
                                                    <h4>{*group}</h4>
                                                    {rows
                                                        .into_iter()
                                                        .map(|r| {
                                                            view! {
                                                                <article class="role">
                                                                    <div class="role-head">
                                                                        <code>{r.css_name()}</code>
                                                                        <span>{r.purpose}</span>
                                                                    </div>
                                                                    <dl>
                                                                        <dt>"Used in"</dt>
                                                                        <dd>{r.used_in}</dd>
                                                                        <dt>"Exports"</dt>
                                                                        <dd>{r.exports}</dd>
                                                                    </dl>
                                                                </article>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </section>
                                            }
                                            .into_any()
                                        })
                                        .collect_view()
                                }}
                            </div>
                        </section>

                        <section id="guide-workflow" class="guide-section">
                            <p class="eyebrow">"Workflow"</p>
                            <h3>"From preset to handoff"</h3>
                            <ol class="guide-list">
                                <li><strong>"Pick a preset."</strong> "Wana Dark is the default; the list is alphabetical."</li>
                                <li><strong>"Edit a primitive."</strong> "Drag L/C/H, or type a hex. A drag is one undo step. A preset or saved palette stays as it is: the edit starts a draft."</li>
                                <li><strong>"Read the checks."</strong> "Each failure names the pair, the ratio, the floor and a fix."</li>
                                <li><strong>"Switch scenes."</strong> "App, editor, terminal, components, landing, dashboard, mobile, docs."</li>
                                <li><strong>"Export."</strong> "Choose a target, then copy or download. Native JSON is the lossless one."</li>
                            </ol>
                            <div class="guide-callout">
                                <Icon name="check"/>
                                <p>"Ctrl+Z undoes, Ctrl+Shift+Z or Ctrl+Y redoes. The working palette survives a reload."</p>
                            </div>
                            <div class="guide-callout">
                                <Icon name="settings"/>
                                <p>"Settings (the gear) holds the workbench theme. Typography lives in the Type workspace next to the preset; type is part of the palette, so Ctrl+Z restores it."</p>
                            </div>
                        </section>

                        <section id="guide-together" class="guide-section">
                            <p class="eyebrow">"Compare, Fusion, Live"</p>
                            <h3>"More than one palette, more than one author"</h3>
                            <ul class="guide-list">
                                <li><strong>"Compare"</strong> " puts up to six palettes side by side: every primitive, the distance to yours, and the audit. Pick one colour, or a whole layer, into your draft."</li>
                                <li><strong>"Fusion"</strong> " blends up to six palettes by weight. Weights can differ per layer, and a lock takes a colour from one source unblended."</li>
                                <li><strong>"Live"</strong> " connects to "<code>"themr bridge"</code>" on this machine. An agent proposes changes; nothing moves until you apply one, and each is one undo step."</li>
                            </ul>
                        </section>

                        <section id="guide-exports" class="guide-section">
                            <p class="eyebrow">"Exports"</p>
                            <h3>"One palette, six handoffs"</h3>
                            <table class="guide-table">
                                <thead>
                                    <tr><th>"Target"</th><th>"Format"</th><th>"Use it for"</th></tr>
                                </thead>
                                <tbody>
                                    {targets()
                                        .iter()
                                        .map(|t| {
                                            let use_text = EXPORT_USE
                                                .iter()
                                                .find(|(id, _)| *id == t.id)
                                                .map(|(_, text)| *text)
                                                .unwrap_or("—");
                                            view! {
                                                <tr>
                                                    <td><code>{t.id}</code></td>
                                                    <td>{t.label}</td>
                                                    <td>{use_text}</td>
                                                </tr>
                                            }
                                        })
                                        .collect_view()}
                                </tbody>
                            </table>
                        </section>

                        <section id="guide-ai" class="guide-section">
                            <p class="eyebrow">"AI / MCP"</p>
                            <h3>"Hand the system to an agent"</h3>
                            <p>
                                "The studio is static, so the agent bridge is local: a CLI and a
                                 stdio MCP server over the same engine. It reads a preset name or
                                 native JSON, audits it, fixes it, and returns exports. No hosted
                                 endpoint, no API key."
                            </p>
                            <pre class="guide-code"><code>"cargo install --path crates/themr-cli\n"
    "themr list\n"
    "themr audit --preset \"Wana Dark\" --json\n"
    "themr mcp"</code></pre>
                            <p class="guide-label">"Claude Desktop / MCP client config"</p>
                            <div class="config-row">
                                <pre class="guide-code"><code>{MCP_CONFIG}</code></pre>
                                <button type="button" class="btn" on:click=copy_config>
                                    <Icon name="copy"/>
                                    "Copy"
                                </button>
                            </div>
                            <p class="guide-label">"Tools"</p>
                            <p class="guide-tools">
                                <code>"list_presets"</code> <code>"get_palette"</code>
                                <code>"audit_palette"</code> <code>"fix_palette"</code>
                                <code>"export_palette"</code> <code>"import_palette"</code>
                                <code>"compare_palette"</code> <code>"fuse_palettes"</code>
                            </p>
                            <p class="guide-label">"With a bridge: themr mcp --bridge URL --token TOKEN"</p>
                            <p class="guide-tools">
                                <code>"get_live_state"</code> <code>"propose_palette"</code>
                                <code>"add_live_note"</code> <code>"set_live_compare"</code>
                            </p>
                            <p class="guide-label">"Example asks"</p>
                            <ul class="guide-list">
                                <li>"Audit Wana Dark, fix the first contrast failure, and show what changed."</li>
                                <li>"Export base24 for Wana Light and compare it with Wana Dark."</li>
                                <li>"Read this native palette, list every role, and propose a calmer set of accents."</li>
                            </ul>
                        </section>

                        <section id="guide-faq" class="guide-section">
                            <p class="eyebrow">"FAQ"</p>
                            <h3>"The questions that come first"</h3>
                            <details>
                                <summary>"Why does a contrast check fail on a preset?"</summary>
                                <p>"Presets are starting points, not guarantees. A pair fails when its measured ratio is below the floor; the fix moves lightness and keeps hue, and chroma unless sRGB cannot hold it there."</p>
                            </details>
                            <details>
                                <summary>"What does outside sRGB mean?"</summary>
                                <p>"The browser clips a colour it cannot show. The gamut row names the maximum chroma at that lightness and hue; the fix clamps to it with a margin."</p>
                            </details>
                            <details>
                                <summary>"Which tokens does a base16 file lose?"</summary>
                                <p>"base16 has fewer slots than the token model. Overlay, border and purple have none; the native format keeps them. An imported scheme with its own slot map is written back the same way."</p>
                            </details>
                            <details>
                                <summary>"Where is my palette saved?"</summary>
                                <p>"In this browser's localStorage, so clearing site data deletes it. \"Back up all\" saves every palette and draft to one file, and \"Restore backup\" brings them back here or in another browser."</p>
                            </details>
                        </section>
                    </div>
                </div>
            </div>
        </dialog>
    }
}

#[component]
pub fn Welcome(open: RwSignal<bool>, guide: RwSignal<bool>) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();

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

    let dismiss = move |_| {
        storage::set_onboarded();
        open.set(false);
    };
    let open_guide = move |_| {
        storage::set_onboarded();
        open.set(false);
        guide.set(true);
    };

    view! {
        <dialog
            class="welcome-dialog"
            node_ref=dialog
            on:close=move |_| {
                storage::set_onboarded();
                open.set(false);
            }
            aria-labelledby="welcome-title"
        >
            <div class="welcome-card">
                <p class="eyebrow">"First run · 2 minutes"</p>
                <h2 id="welcome-title">"A palette is a system."</h2>
                <p class="welcome-lede">
                    "themr studio turns one set of colour decisions into UI, code,
                     a scheme and a handoff an agent can read."
                </p>
                <div class="welcome-grid">
                    <div><Icon name="palette"/><strong>"Three layers"</strong><span>"Primitives are edited; semantic and syntax tokens point at them."</span></div>
                    <div><Icon name="check"/><strong>"Numbers, not taste"</strong><span>"Contrast, gamut and dE come with a floor and a fix."</span></div>
                    <div><Icon name="layout"/><strong>"Eight scenes"</strong><span>"App, editor, terminal, components, landing, dashboard, mobile, docs."</span></div>
                </div>
                <div class="welcome-steps">
                    <strong>"Start here"</strong>
                    <span>"Pick a preset → edit a primitive → read the checks → switch a scene → export."</span>
                </div>
                <div class="welcome-actions">
                    <button type="button" class="btn primary" on:click=open_guide>
                        <Icon name="book"/>
                        "Open the guide"
                    </button>
                    <button type="button" class="btn" on:click=dismiss>
                        "Start with the studio"
                    </button>
                </div>
                <p class="welcome-note">"Local only. Saved in this browser. No account."</p>
            </div>
        </dialog>
    }
}
