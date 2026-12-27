//! Local AI multiplayer drawer/dialog backed by `themr bridge`.
//!
//! Offline by default: zero network calls until the user connects. Proposal-first
//! by default: Allow Direct Co-Edit starts unchecked.

use leptos::prelude::*;
use themr_engine::live::{changed_tokens, palette_from_value};
use themr_engine::{HueKey, Palette, SemanticKey, audit, oklch_to_hex};

use crate::components::compare_workspace::MiniPreviewCard;
use crate::components::icon::Icon;
use crate::live::{LiveClient, proposal_result};
use crate::state::Studio;

fn swatch_strip(p: &Palette) -> Vec<(&'static str, String)> {
    vec![
        ("bg", oklch_to_hex(p.neutral.bg)),
        ("surface", oklch_to_hex(p.neutral.surface)),
        ("text", oklch_to_hex(p.text.text)),
        ("muted", oklch_to_hex(p.text.muted)),
        (
            "accent",
            oklch_to_hex(p.semantic_color(SemanticKey::Accent)),
        ),
        ("red", oklch_to_hex(p.hues.get(HueKey::Red))),
        ("green", oklch_to_hex(p.hues.get(HueKey::Green))),
        ("blue", oklch_to_hex(p.hues.get(HueKey::Blue))),
    ]
}

#[component]
pub fn LivePanel(open: RwSignal<bool>, studio: Studio, live: LiveClient) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let active = Memo::new(move |_| studio.history.get().present);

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

    view! {
        <dialog
            class="settings-dialog live-dialog"
            node_ref=dialog
            on:close=move |_| open.set(false)
            on:click=close_backdrop
            aria-labelledby="live-title"
        >
            <div class="settings-shell">
                <header class="settings-top">
                    <div>
                        <p class="eyebrow">"Live · localhost bridge"</p>
                        <h2 id="live-title">"Local AI collaboration"</h2>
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
                                <h3>"Bridge connection"</h3>
                                <p>"Connect to a local `themr bridge` process on 127.0.0.1. Studio stays completely offline until you connect."</p>
                            </div>
                            <span class="live-pill" role="status" class:on=move || live.connected.get() && !live.retrying.get()>
                                {move || live.status()}
                            </span>
                        </div>

                        <div class="live-connect-grid">
                            <label class="field-row">
                                <span>"Bridge URL"</span>
                                <input
                                    type="text"
                                    placeholder="http://127.0.0.1:4321"
                                    prop:value=move || live.bridge_url.get()
                                    on:input=move |ev| live.bridge_url.set(event_target_value(&ev))
                                />
                            </label>
                            <label class="field-row">
                                <span>"Owner token"</span>
                                <input
                                    type="password"
                                    placeholder="paste owner token from `themr bridge`"
                                    prop:value=move || live.token.get()
                                    on:input=move |ev| live.token.set(event_target_value(&ev))
                                />
                            </label>
                        </div>

                        <div class="live-actions-row">
                            <Show
                                when=move || live.connected.get()
                                fallback=move || view! {
                                    <button
                                        type="button"
                                        class="btn"
                                        disabled=move || live.connecting.get()
                                        on:click=move |_| live.connect(studio)
                                    >"Connect"</button>
                                }
                            >
                                <button
                                    type="button"
                                    class="btn"
                                    on:click=move |_| {
                                        live.disconnect();
                                        studio.say("disconnected from local bridge");
                                    }
                                >"Disconnect"</button>
                            </Show>

                            <label class="fusion-check">
                                <input
                                    type="checkbox"
                                    prop:checked=move || live.allow_direct_edit.get()
                                    on:change=move |ev| {
                                        live.set_allow_direct(event_target_checked(&ev), studio);
                                    }
                                />
                                <span>"Let agents edit directly (off: they propose, you apply)"</span>
                            </label>
                        </div>

                        <Show when=move || !live.error.get().is_empty()>
                            <p class="fusion-warn" role="status">{move || live.error.get()}</p>
                        </Show>
                    </section>

                    <section class="settings-section">
                        <h3>"Connected agents"</h3>
                        {move || {
                            let agents = live.agents.get();
                            if agents.is_empty() {
                                view! { <p class="sub">"No agents connected yet. Run `themr mcp --bridge <url> --token <token> --agent claude`."</p> }.into_any()
                            } else {
                                view! {
                                    <div class="agent-badges">
                                        {agents.into_iter().map(|a| view! {
                                            <span class="agent-badge">
                                                <strong>{a.name}</strong>
                                                <span>{a.role}</span>
                                            </span>
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </section>

                    <section class="settings-section">
                        <h3>"Incoming proposals"</h3>
                        {move || {
                            let props: Vec<_> = live
                                .proposals
                                .get()
                                .into_iter()
                                .filter(|p| p.status == "pending")
                                .collect();
                            if props.is_empty() {
                                view! { <p class="sub">"No pending proposals."</p> }.into_any()
                            } else {
                                let ours = active.get();
                                let before_strip = swatch_strip(&ours);
                                view! {
                                    <div class="proposal-list">
                                        {props.into_iter().map(|prop| {
                                            let id_preview = prop.id.clone();
                                            let id_preview_check = prop.id.clone();
                                            let id_preview_card = prop.id.clone();
                                            let id_apply = prop.id.clone();
                                            let id_dismiss = prop.id.clone();
                                            // What pressing Apply gives now, not the palette the agent
                                            // sent: edits made since then stay.
                                            let after_pal = proposal_result(&prop, &ours);
                                            let after_for_preview = after_pal.clone();
                                            let before = before_strip.clone();
                                            let fails_after = after_pal.as_ref().map_or(prop.failures_after, |p| audit(p).failures());
                                            let fails_before = audit(&ours).failures();
                                            let overlap = palette_from_value(&prop.base_palette)
                                                .map(|base| changed_tokens(&base, &ours))
                                                .unwrap_or_default()
                                                .into_iter()
                                                .filter(|token| prop.changes.contains(token))
                                                .collect::<Vec<_>>();
                                            view! {
                                                <article class="proposal-card">
                                                    <div class="proposal-head">
                                                        <span class="agent-badge"><strong>{prop.agent.clone()}</strong></span>
                                                        <h4>{prop.title.clone()}</h4>
                                                        <span class="proposal-delta">
                                                            {format!("fails: {fails_before} → {fails_after}")}
                                                        </span>
                                                    </div>
                                                    {(!prop.rationale.is_empty()).then(|| view! {
                                                        <p class="sub">{prop.rationale.clone()}</p>
                                                    })}
                                                    {(!prop.changes.is_empty()).then(|| view! {
                                                        <p class="sub">{format!("Changes {}", prop.changes.join(", "))}</p>
                                                    })}
                                                    {(!overlap.is_empty()).then(|| view! {
                                                        <p class="fusion-warn">
                                                            {format!("Replaces your newer edit of {}", overlap.join(", "))}
                                                        </p>
                                                    })}
                                                    {after_pal.map(|after| {
                                                        let after_strip = swatch_strip(&after);
                                                        view! {
                                                            <div class="proposal-swatches">
                                                                <div class="swatch-row">
                                                                    <span class="sub">"Before"</span>
                                                                    {before.into_iter().map(|(label, hex)| view! {
                                                                        <span class="map-swatch" style=format!("background:{hex}") title=format!("{label}: {hex}")></span>
                                                                    }).collect_view()}
                                                                </div>
                                                                <div class="swatch-row">
                                                                    <span class="sub">"After"</span>
                                                                    {after_strip.into_iter().map(|(label, hex)| view! {
                                                                        <span class="map-swatch" style=format!("background:{hex}") title=format!("{label}: {hex}")></span>
                                                                    }).collect_view()}
                                                                </div>
                                                            </div>
                                                        }
                                                    })}
                                                    <div class="proposal-actions">
                                                        <button
                                                            type="button"
                                                            class="btn tiny toggle"
                                                            aria-pressed=move || (live.preview_proposal_id.get().as_deref() == Some(id_preview_check.as_str())).to_string()
                                                            on:click=move |_| {
                                                                let target = id_preview.clone();
                                                                live.preview_proposal_id.update(|cur| {
                                                                    if cur.as_deref() == Some(target.as_str()) {
                                                                        *cur = None;
                                                                    } else {
                                                                        *cur = Some(target);
                                                                    }
                                                                });
                                                            }
                                                        >"Preview"</button>
                                                        <button
                                                            type="button"
                                                            class="btn tiny"
                                                            on:click=move |_| {
                                                                live.accept(&id_apply, studio);
                                                            }
                                                        >"Apply (1 undo step)"</button>
                                                        <button
                                                            type="button"
                                                            class="btn tiny"
                                                            on:click=move |_| {
                                                                live.dismiss(&id_dismiss);
                                                            }
                                                        >"Dismiss"</button>
                                                    </div>
                                                    {after_for_preview.map(|pal| {
                                                        let id_match = id_preview_card.clone();
                                                        let sub = format!("{} · {} fails", pal.mode.as_str(), fails_after);
                                                        view! {
                                                            <Show when=move || live.preview_proposal_id.get().as_deref() == Some(id_match.as_str())>
                                                                <div class="proposal-preview">
                                                                    <MiniPreviewCard palette=pal.clone() subtitle=sub.clone()/>
                                                                </div>
                                                            </Show>
                                                        }
                                                    })}
                                                </article>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </section>

                    <section class="settings-section">
                        <h3>"Token notes"</h3>
                        {move || {
                            let notes = live.notes.get();
                            if notes.is_empty() {
                                view! { <p class="sub">"No agent notes yet."</p> }.into_any()
                            } else {
                                view! {
                                    <ul class="live-notes">
                                        {notes.into_iter().map(|n| view! {
                                            <li>
                                                <code class="note-prim">{n.primitive}</code>
                                                <strong>{n.agent}</strong>
                                                <span>{n.note}</span>
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }
                        }}
                    </section>
                </div>
            </div>
        </dialog>
    }
}
