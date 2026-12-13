//! A live typography specimen. The same component is used by the Type scene and
//! the settings sheet, so the two can never disagree about the scale.

use leptos::prelude::*;
use themr_engine::Foundations;

#[component]
pub fn TypeSpecimen(foundations: Foundations) -> impl IntoView {
    let style = foundations.css_vars();
    let sans = foundations.typography.sans.clone();
    let mono = foundations.typography.mono.clone();
    let weights = foundations.typography.weights;
    let steps: Vec<(i8, f64)> = (-1..=4)
        .map(|step| (step, foundations.typography.step_px(step)))
        .collect();

    view! {
        <div class="type-specimen" style=style>
            <div class="type-meta">
                <span title="Sans / UI face">{sans}</span>
                <span title="Mono / code face">{mono}</span>
            </div>
            <p class="type-display">"Foundations"</p>
            <p class="type-h1">"A system, not a swatch"</p>
            <p class="type-h2">"Typography is a decision, not a setting"</p>
            <p class="type-body">
                "A palette is only half a system. Type carries the hierarchy, spacing
                 carries the rhythm, and motion carries the response. Set the scale once,
                 then use it everywhere instead of inventing a size per screen."
            </p>
            <p class="type-small">
                "Secondary text, metadata and captions still need to be read. This line
                 uses the small step."
            </p>
            <pre class="type-code"><code>"let scale = 1.25;\nlet step = 16.0 * scale.powi(2); // 25px"</code></pre>
            <div class="type-weights">
                <span style=format!("font-weight: {}", weights[0])>"Regular"</span>
                <span style=format!("font-weight: {}", weights[1])>"Medium"</span>
                <span style=format!("font-weight: {}", weights[2])>"Bold"</span>
            </div>
            <div class="type-scale">
                {steps
                    .into_iter()
                    .map(|(step, px)| {
                        view! {
                            <div class="type-scale-row">
                                <code>{format!("{step:+}")}</code>
                                <span>{format!("{px:.1}px")}</span>
                                <span
                                    class="type-aa"
                                    style=format!("font-size: var(--step-{step});")
                                >"Aa"</span>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
            <p class="type-measure">
                "Measure: 65ch keeps a line comfortable without a ruler. The body sample
                 above is capped at the measure stored on the palette."
            </p>
        </div>
    }
}
