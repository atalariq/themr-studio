//! The Lessons section of the Guide: the course in `docs/guide/` as short
//! summaries, each with the exercise checklist and a button that opens the tool
//! it needs. Progress stays in this browser.

use leptos::prelude::*;

use crate::components::icon::Icon;
use crate::state::Workspace;
use crate::storage;

/// Where the full chapters live; the app ships summaries, the repo the course.
pub const DOCS_URL: &str = "https://github.com/atalariq/themr-studio/blob/main/docs/guide/";

pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub file: &'static str,
    pub summary: &'static str,
    pub exercise: &'static str,
    pub tool: Option<(Workspace, &'static str)>,
}

pub const LESSONS: &[Lesson] = &[
    Lesson {
        id: "intro",
        title: "0. What a design system is",
        file: "00-introduction.md",
        summary: "Decisions written down so they can be reused: principles, foundations, tokens, components, patterns, guidelines. Product design picks the destination, UX draws the route, UI paints the road; the system is the road-building kit.",
        exercise: "Write Wana's brief: a metaphor, three ranked adjectives, where it lives.",
        tool: None,
    },
    Lesson {
        id: "slop",
        title: "0b. Design systems against AI slop",
        file: "00b-ai-slop.md",
        summary: "Unconstrained generators fill every open choice with the average one. A fixed token set, one opinionated choice per foundation, role names and a written \"don't\" list remove those choices before an agent sees the request.",
        exercise: "Spot the defaults in a generated portfolio, then write three things Wana never does.",
        tool: None,
    },
    Lesson {
        id: "colour",
        title: "1. Colour theory",
        file: "01-color-theory.md",
        summary: "Read every colour as L (weight), C (loudness) and h (name). Decide L first, then C, then h. Gamut limits chroma by lightness and hue; contrast ratios gate legibility; ΔE says whether two colours look different.",
        exercise: "Load Everforest Dark, open Map, add Wana Dark and Gruvbox Dark as references, and pick your neutral base.",
        tool: Some((Workspace::Map, "Open Map")),
    },
    Lesson {
        id: "grading",
        title: "2. Colour grading",
        file: "02-color-grading.md",
        summary: "Lift, gamma and gain map to the room, the surfaces and the text. A small neutral tint sets temperature; warm text on a cool room gives depth; one chroma ceiling keeps every colour at the same loudness.",
        exercise: "Save two temperature splits as presets and compare them in Editor and Docs, with night shift on.",
        tool: Some((Workspace::Map, "Open Map")),
    },
    Lesson {
        id: "palette",
        title: "3. Building a palette",
        file: "03-building-a-palette.md",
        summary: "Neutrals as an even ladder with one tint, accents under one chroma budget in one lightness band, semantic roles that point at hues, and light mode built by moving down each ramp rather than inverting.",
        exercise: "Set the accent budget, borrow one property each from Gruvbox, Flexoki, Material and Catppuccin, then write your ramp rule.",
        tool: Some((Workspace::Ramp, "Open Ramp")),
    },
    Lesson {
        id: "type",
        title: "4. Typography",
        file: "04-typography.md",
        summary: "Pair for contrast in structure and harmony in proportion, at most two families plus a mono. One modular scale, body leading near 1.5, a measure of 45 to 75 characters.",
        exercise: "Choose body, heading and mono faces and set the scale, leading and measure.",
        tool: Some((Workspace::Type, "Open Type")),
    },
    Lesson {
        id: "space",
        title: "5. Spacing and motion",
        file: "05-spacing-motion.md",
        summary: "A short spacing ramp that grows faster at the top, with space inside a group smaller than between groups. Two durations and one easing; reduced motion is part of the system.",
        exercise: "Write which spacing step each context uses: list rows, card padding, section gap.",
        tool: None,
    },
    Lesson {
        id: "components",
        title: "6. Components",
        file: "06-components.md",
        summary: "Tokens become components through anatomy and a full state matrix: default, hover, focus-visible, active, selected, disabled, loading, error, empty. Never signal state by colour alone.",
        exercise: "Inspect the Components scene and write a token and a non-colour cue for every state.",
        tool: None,
    },
    Lesson {
        id: "apply",
        title: "7. Applying it",
        file: "07-applying-it.md",
        summary: "The native file is the source and base24 feeds the dotfiles; DESIGN.md and PROMPT.md go to the portfolio and blog, and the logo is recoloured from the final tokens. The test is recognition across every surface.",
        exercise: "Export, regenerate, recolour the logo, and put DESIGN.md in each site repo.",
        tool: None,
    },
];

// Each summary must have a chapter behind it; a missing file fails the build.
// The strings are never read, so they do not reach the wasm bundle.
#[allow(dead_code)]
const CHAPTERS_EXIST: [&str; 9] = [
    include_str!("../../../../docs/guide/00-introduction.md"),
    include_str!("../../../../docs/guide/00b-ai-slop.md"),
    include_str!("../../../../docs/guide/01-color-theory.md"),
    include_str!("../../../../docs/guide/02-color-grading.md"),
    include_str!("../../../../docs/guide/03-building-a-palette.md"),
    include_str!("../../../../docs/guide/04-typography.md"),
    include_str!("../../../../docs/guide/05-spacing-motion.md"),
    include_str!("../../../../docs/guide/06-components.md"),
    include_str!("../../../../docs/guide/07-applying-it.md"),
];

#[component]
pub fn Lessons(open: RwSignal<bool>, workspace: RwSignal<Workspace>) -> impl IntoView {
    let done = RwSignal::new(storage::lessons_done());
    let toggle = move |id: &'static str| {
        done.update(|set| {
            if !set.remove(id) {
                set.insert(id.to_string());
            }
            storage::set_lessons_done(set);
        });
    };

    view! {
        <p class="lessons-progress" role="status">
            {move || format!("{} of {} exercises done", done.get().len(), LESSONS.len())}
        </p>
        <ol class="lessons">
            {LESSONS.iter().map(|lesson| {
                let id = lesson.id;
                let check_id = format!("lesson-{id}");
                view! {
                    <li class="lesson">
                        <h4>{lesson.title}</h4>
                        <p>{lesson.summary}</p>
                        <label class="lesson-do">
                            <input type="checkbox" id=check_id
                                prop:checked=move || done.get().contains(id)
                                on:change=move |_| toggle(id)/>
                            <span>{lesson.exercise}</span>
                        </label>
                        <div class="lesson-links">
                            {lesson.tool.map(|(ws, label)| view! {
                                <button type="button" class="btn tiny"
                                    on:click=move |_| { workspace.set(ws); open.set(false); }>
                                    {label}
                                </button>
                            })}
                            <a href=format!("{DOCS_URL}{}", lesson.file) target="_blank" rel="noopener">
                                "Read the chapter" <Icon name="external"/>
                            </a>
                        </div>
                    </li>
                }
            }).collect_view()}
        </ol>
    }
}
