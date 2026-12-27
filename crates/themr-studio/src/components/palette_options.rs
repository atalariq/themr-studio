//! The options every palette picker offers: drafts, saved palettes, presets.
//! One list, so a palette never shows up in one picker and not in another.

use leptos::prelude::*;
use themr_engine::preset_names;

use crate::state::Studio;

fn sorted_presets() -> Vec<String> {
    let mut names: Vec<String> = preset_names().iter().map(|n| n.to_string()).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

fn group(
    label: &'static str,
    names: Signal<Vec<String>>,
    selected: Signal<String>,
) -> impl IntoView {
    move || {
        let names = names.get();
        (!names.is_empty()).then(|| {
            view! {
                <optgroup label=label>
                    {names
                        .into_iter()
                        .map(|name| {
                            let own = name.clone();
                            view! {
                                <option
                                    value=name.clone()
                                    prop:selected=move || selected.with(|s| *s == own)
                                >{name.clone()}</option>
                            }
                        })
                        .collect_view()}
                </optgroup>
            }
        })
    }
}

/// `<optgroup>`s for a `<select>`. Each option marks itself selected, so the
/// select stays right when the lists change under it.
#[component]
pub fn PaletteOptions(studio: Studio, #[prop(into)] selected: Signal<String>) -> impl IntoView {
    view! {
        {group("WIP Drafts", studio.drafts.into(), selected)}
        {group("Saved", studio.saved.into(), selected)}
        {group("Built-in Presets", Signal::stored(sorted_presets()), selected)}
    }
}
