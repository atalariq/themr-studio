//! Which primitive each semantic and syntax token points at.

use leptos::prelude::*;
use themr_engine::model::{semantic_role, syntax_role};
use themr_engine::{HueKey, SemanticKey, SyntaxKey, SyntaxTarget, TextKey};

use crate::state::Studio;

fn target_from(name: &str) -> Option<SyntaxTarget> {
    let hue = HueKey::ALL.iter().find(|h| h.as_str() == name);
    let text = TextKey::ALL.iter().find(|t| t.as_str() == name);
    hue.copied()
        .map(SyntaxTarget::Hue)
        .or(text.copied().map(SyntaxTarget::Text))
}

#[component]
pub fn Mapping(studio: Studio) -> impl IntoView {
    let semantic = Memo::new(move |_| studio.history.with(|h| h.present.semantic.clone()));
    let syntax = Memo::new(move |_| studio.history.with(|h| h.present.syntax.clone()));
    view! {
        <h3>"Mapping"</h3>
        {SemanticKey::ALL
            .iter()
            .map(|key| {
                let key = *key;
                view! {
                    <label class="map">
                        <span>{key.as_str()}</span>
                        <select
                            prop:value=move || semantic.get().get(key).as_str()
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                if let Some(h) = HueKey::ALL.iter().find(|h| h.as_str() == v) {
                                    studio.set_semantic(key, *h);
                                }
                            }
                        >
                            {HueKey::ALL
                                .iter()
                                .map(|h| view! { <option value=h.as_str()>{h.as_str()}</option> })
                                .collect_view()}
                        </select>
                        <span class="hint">{semantic_role(key)}</span>
                    </label>
                }
            })
            .collect_view()}

        <details class="syntax">
            <summary>{format!("Syntax roles · {}", SyntaxKey::ALL.len())}</summary>
            {SyntaxKey::ALL
                .iter()
                .map(|key| {
                    let key = *key;
                    view! {
                        <label class="map">
                            <span>{format!("syntax-{}", key.as_str())}</span>
                            <select
                                prop:value=move || syntax.get().get(key).as_str()
                                on:change=move |ev| {
                                    if let Some(target) = target_from(&event_target_value(&ev)) {
                                        studio.set_syntax(key, target);
                                    }
                                }
                            >
                                {HueKey::ALL
                                    .iter()
                                    .map(|h| h.as_str())
                                    .chain(TextKey::ALL.iter().map(|t| t.as_str()))
                                    .map(|name| view! { <option value=name>{name}</option> })
                                    .collect_view()}
                            </select>
                            <span class="hint">{syntax_role(key)}</span>
                        </label>
                    }
                })
                .collect_view()}
        </details>
    }
}
