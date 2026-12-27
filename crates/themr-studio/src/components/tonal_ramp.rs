//! A tonal ramp for one hue. Start from a primitive, read every tone with its
//! contrast against the page, and assign the tone you choose back to a
//! primitive as one undo step.

use leptos::prelude::*;
use themr_engine::map::primitive_keys;
use themr_engine::ramp::{ChromaPolicy, TONES, contrasts, ramp};
use themr_engine::{HueKey, PrimitiveKey, wcag_grade};

use crate::components::icon::Icon;
use crate::components::token_editor::C_SLIDER_MAX;
use crate::state::{Studio, Workspace};

fn key_from(name: &str) -> Option<PrimitiveKey> {
    primitive_keys().into_iter().find(|k| k.as_str() == name)
}

#[component]
pub fn TonalRamp(studio: Studio, workspace: RwSignal<Workspace>) -> impl IntoView {
    let start = PrimitiveKey::Hue(HueKey::Green);
    let seed = studio.palette_untracked().primitive(start);
    let target = RwSignal::new(start);
    let hue = RwSignal::new(seed.h);
    let fixed = RwSignal::new(true);
    let chroma = RwSignal::new(seed.c);
    let share = RwSignal::new(0.6);

    let current = Memo::new(move |_| studio.history.get().present);
    let stops = Memo::new(move |_| {
        let policy = if fixed.get() {
            ChromaPolicy::Fixed(chroma.get())
        } else {
            ChromaPolicy::ShareOfMax(share.get())
        };
        ramp(hue.get(), policy, &TONES)
    });

    let start_from = move |name: String| {
        if let Some(key) = key_from(&name) {
            let c = current.get_untracked().primitive(key);
            target.set(key);
            hue.set(c.h);
            chroma.set(c.c);
        }
    };

    let assign = move |tone: u8| {
        if let Some(stop) = stops.get_untracked().into_iter().find(|s| s.tone == tone) {
            let key = target.get_untracked();
            studio.set_primitive_commit(key, stop.color);
            studio.say(format!("tone {tone} → {}", key.as_str()));
        }
    };

    let swatches = move || {
        let p = current.get();
        let s = stops.get();
        let on_bg = contrasts(&s, p.neutral.bg);
        let now = p.primitive(target.get());
        let nearest = s
            .iter()
            .map(|st| st.tone)
            .min_by(|a, b| {
                let da = (now.l * 100.0 - f64::from(*a)).abs();
                let db = (now.l * 100.0 - f64::from(*b)).abs();
                da.total_cmp(&db)
            })
            .unwrap_or(0);
        s.into_iter()
            .zip(on_bg)
            .map(|(stop, ratio)| {
                let tone = stop.tone;
                let grade = wcag_grade(ratio);
                let ink = if stop.color.l > 0.6 { "#000" } else { "#fff" };
                let near = tone == nearest;
                view! {
                    <li class="ramp-stop" class:near=near>
                        <span class="ramp-chip" style=format!("background:{};color:{ink}", stop.hex)>
                            {tone}
                        </span>
                        <span class="ramp-meta">
                            <code>{stop.hex.clone()}</code>
                            <span>{format!("C {:.3}{}", stop.color.c, if stop.clamped { " (gamut)" } else { "" })}</span>
                            <span>{format!("{ratio:.2}:1 on bg · {grade}")}</span>
                        </span>
                        <button type="button" class="btn tiny"
                            title=move || format!("Assign tone {tone} to {}", target.get().as_str())
                            on:click=move |_| assign(tone)>
                            {move || format!("Use for {}", target.get().as_str())}
                        </button>
                    </li>
                }
            })
            .collect_view()
    };

    view! {
        <section class="workspace ramp-workspace" aria-label="Tonal ramp">
            <div class="workspace-head">
                <div>
                    <p class="eyebrow">"Foundation · Colour"</p>
                    <h2>"Tonal ramp"</h2>
                    <p class="lede">
                        "One hue at every tone from black to white, chroma kept inside sRGB.
                         Write your rule (for example tone 80 on dark, 40 on light), then
                         assign the stop to a primitive. Tone is OKLCH lightness × 100."
                    </p>
                </div>
                <button type="button" class="btn" on:click=move |_| workspace.set(Workspace::Preview)>
                    <Icon name="x"/>
                    "Back to preview"
                </button>
            </div>

            <div class="ramp-controls">
                <label>
                    "Primitive"
                    <select prop:value=move || target.get().as_str().to_string()
                        on:change=move |ev| start_from(event_target_value(&ev))>
                        {primitive_keys().into_iter().map(|k| view! {
                            <option value=k.as_str()>{k.as_str()}</option>
                        }).collect_view()}
                    </select>
                </label>
                <label>
                    {move || format!("Hue {:.0}°", hue.get())}
                    <input type="range" min="0" max="359" step="1"
                        prop:value=move || hue.get().to_string()
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<f64>() { hue.set(v) }
                        }/>
                </label>
                <label>
                    "Chroma"
                    <select prop:value=move || if fixed.get() { "fixed" } else { "share" }
                        on:change=move |ev| fixed.set(event_target_value(&ev) == "fixed")>
                        <option value="fixed">"Fixed, clamped to gamut"</option>
                        <option value="share">"Share of the gamut maximum"</option>
                    </select>
                </label>
                <Show
                    when=move || fixed.get()
                    fallback=move || view! {
                        <label>
                            {move || format!("Share {:.0}%", share.get() * 100.0)}
                            <input type="range" min="0" max="1" step="0.01"
                                prop:value=move || share.get().to_string()
                                on:input=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<f64>() { share.set(v) }
                                }/>
                        </label>
                    }
                >
                    <label>
                        {move || format!("C {:.3}", chroma.get())}
                        <input type="range" min="0" max=C_SLIDER_MAX step="0.001"
                            prop:value=move || chroma.get().to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<f64>() { chroma.set(v) }
                            }/>
                    </label>
                </Show>
            </div>
            <p class="ramp-note">
                {move || {
                    let now = current.get().primitive(target.get());
                    format!(
                        "{} is now L {:.3}, C {:.3}, h {:.0}. The highlighted stop is nearest its current tone.",
                        target.get().as_str(), now.l, now.c, now.h
                    )
                }}
            </p>
            <ol class="ramp-stops">{swatches}</ol>
        </section>
    }
}
