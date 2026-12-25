//! The typography foundation gets its own space. It is not a preview scene:
//! the previewer answers "how does the palette look", this workspace answers
//! "which type system is this".

use leptos::prelude::*;

use crate::components::icon::Icon;
use crate::components::settings::TypographyPanel;
use crate::state::{Studio, Workspace};

#[component]
pub fn TypeWorkspace(studio: Studio, workspace: RwSignal<Workspace>) -> impl IntoView {
    view! {
        <section class="workspace type-workspace" aria-label="Typography workspace">
            <div class="workspace-head">
                <div>
                    <p class="eyebrow">"Foundation · Typography"</p>
                    <h2>"The type system"</h2>
                    <p class="lede">
                        "Two typefaces, three weights, one scale. These values live on the
                         palette, so every preview reads them; scheme exports carry the
                         colours alone, while DESIGN.md and PROMPT.md carry the type."
                    </p>
                </div>
                <button type="button" class="btn" on:click=move |_| workspace.set(Workspace::Preview)>
                    <Icon name="x"/>
                    "Back to preview"
                </button>
            </div>
            <TypographyPanel studio/>
        </section>
    }
}
