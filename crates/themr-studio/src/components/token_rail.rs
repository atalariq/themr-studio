//! The primitive rail. Each token can collapse on its own; the two buttons at
//! the top set every token at once. The state lives in this component because
//! it is a view preference, not palette data.

use leptos::prelude::*;
use themr_engine::{
    HueKey, NeutralKey, PrimitiveKey, TextKey,
    model::{hue_role, neutral_role, text_role},
};

use crate::components::icon::Icon;
use crate::components::token_editor::TokenEditor;
use crate::state::Studio;

#[component]
pub fn TokenRail(studio: Studio) -> impl IntoView {
    let neutral_open: Vec<RwSignal<bool>> = NeutralKey::ALL
        .iter()
        .map(|_| RwSignal::new(true))
        .collect();
    let text_open: Vec<RwSignal<bool>> = TextKey::ALL.iter().map(|_| RwSignal::new(true)).collect();
    let hue_open: Vec<RwSignal<bool>> = HueKey::ALL.iter().map(|_| RwSignal::new(true)).collect();
    let count = NeutralKey::ALL.len() + TextKey::ALL.len() + HueKey::ALL.len();

    let expand_all = {
        let neutral = neutral_open.clone();
        let text = text_open.clone();
        let hues = hue_open.clone();
        move |_| {
            for signal in &neutral {
                signal.set(true);
            }
            for signal in &text {
                signal.set(true);
            }
            for signal in &hues {
                signal.set(true);
            }
        }
    };
    let collapse_all = {
        let neutral = neutral_open.clone();
        let text = text_open.clone();
        let hues = hue_open.clone();
        move |_| {
            for signal in &neutral {
                signal.set(false);
            }
            for signal in &text {
                signal.set(false);
            }
            for signal in &hues {
                signal.set(false);
            }
        }
    };

    view! {
        <aside class="rail" aria-label="Token rail">
            <h2 class="visually-hidden">"Editable primitives"</h2>
            <div class="rail-tools">
                <span class="sub">{format!("{count} primitives")}</span>
                <button type="button" class="btn tiny" title="Expand every token" on:click=expand_all>
                    <Icon name="chevron-down"/>
                    "Expand"
                </button>
                <button type="button" class="btn tiny" title="Collapse every token" on:click=collapse_all>
                    <Icon name="chevron-up"/>
                    "Collapse"
                </button>
            </div>

            <section>
                <h3>"Neutral"</h3>
                {NeutralKey::ALL
                    .iter()
                    .enumerate()
                    .map(|(slot, key)| {
                        view! {
                            <TokenEditor
                                studio
                                key=PrimitiveKey::Neutral(*key)
                                label=key.as_str()
                                role=neutral_role(*key)
                                open=neutral_open[slot]
                            />
                        }
                    })
                    .collect_view()}
            </section>
            <section>
                <h3>"Text"</h3>
                {TextKey::ALL
                    .iter()
                    .enumerate()
                    .map(|(slot, key)| {
                        view! {
                            <TokenEditor
                                studio
                                key=PrimitiveKey::Text(*key)
                                label=key.as_str()
                                role=text_role(*key)
                                open=text_open[slot]
                            />
                        }
                    })
                    .collect_view()}
            </section>
            <section>
                <h3>"Hues"</h3>
                {HueKey::ALL
                    .iter()
                    .enumerate()
                    .map(|(slot, key)| {
                        view! {
                            <TokenEditor
                                studio
                                key=PrimitiveKey::Hue(*key)
                                label=key.as_str()
                                role=hue_role(*key)
                                open=hue_open[slot]
                            />
                        }
                    })
                    .collect_view()}
            </section>
        </aside>
    }
}
