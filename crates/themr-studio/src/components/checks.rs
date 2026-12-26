use leptos::prelude::*;
use themr_engine::{ContrastCheck, Fix, Palette, apply_fix, audit};

use crate::state::Studio;

fn badge_class(grade: &str) -> &'static str {
    match grade {
        "AAA" => "b-aaa",
        "AA" => "b-aa",
        "AA-large" => "b-large",
        _ => "b-fail",
    }
}

fn fix_label(fix: Fix) -> String {
    match fix {
        Fix::ClampChroma { to, .. } => format!("fix C → {to:.3}"),
        Fix::MoveLightness { to, ratio, .. } => {
            format!("fix L → {:.0}% ({ratio:.2}:1)", to * 100.0)
        }
    }
}

fn contrast_row(
    c: ContrastCheck,
    apply: impl Fn(Fix) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let pass = c.pass();
    let badge = badge_class(c.grade).to_string();
    let ratio_class = if pass { "val" } else { "val fail" };
    let bar_bg = if !pass {
        "var(--ui-danger)"
    } else if c.ratio >= 7.0 {
        "var(--ui-ok)"
    } else {
        "var(--ui-warn)"
    };
    let width = format!("{:.1}%", (c.ratio / 21.0 * 100.0).clamp(0.0, 100.0));
    let fraction = format!("{:.2}", c.ratio);
    let grade = c.grade.to_string();
    let fix = c.fix;
    view! {
        <li class=if pass { "check" } else { "check failed" }>
            <span class="pair">{c.name}" / "{c.bg_name}</span>
            <span class=ratio_class>{fraction}" "<b class=badge>{grade}</b></span>
            <span class="bar"><i style=format!("width:{width};background:{bar_bg}")></i></span>
            <Show when=move || fix.is_some()>
                <button
                    class="fix"
                    on:click=move |_| {
                        if let Some(f) = fix {
                            apply(f);
                        }
                    }
                >
                    {format!("fix · {}", fix.map(fix_label).unwrap_or_default())}
                </button>
            </Show>
        </li>
    }
}

#[component]
pub fn Checks(studio: Studio) -> impl IntoView {
    let report = Signal::derive(move || audit(&studio.history.get().present));

    let apply = move |fix: Fix| {
        let mut p = studio.palette_untracked();
        apply_fix(&mut p, fix);
        studio.commit_edit(p);
        studio.say("fix applied");
    };

    view! {
        <div class="checks">
            <div class="checks-head">
                <h3>"Contrast"</h3>
                <span class="sub">
                    {move || {
                        let a = report.get();
                        let failed = a.contrast.iter().filter(|c| !c.pass()).count();
                        format!("{failed} failing / {} pairs", a.contrast.len())
                    }}
                </span>
            </div>
            <ul>
                {move || {
                    let (failed, _): (Vec<_>, Vec<_>) =
                        report.get().contrast.into_iter().partition(|c| !c.pass());
                    failed
                        .into_iter()
                        .map(|c| contrast_row(c, apply))
                        .collect_view()
                }}
            </ul>
            {move || {
                let passed: Vec<_> = report
                    .get()
                    .contrast
                    .into_iter()
                    .filter(|c| c.pass())
                    .collect();
                let count = passed.len();
                if count == 0 {
                    return ().into_any();
                }
                view! {
                    <details class="passed">
                        <summary>{format!("Passing pairs · {count}")}</summary>
                        <ul>
                            {passed.into_iter().map(|c| contrast_row(c, apply)).collect_view()}
                        </ul>
                    </details>
                }
                .into_any()
            }}

            <h3>"Neutral ladder"</h3>
            {move || {
                let a = report.get();
                let warnings: Vec<_> = a
                    .ladder
                    .iter()
                    .filter(|s| s.d < 0.012)
                    .map(|s| {
                        format!("{} → {}: dE {:.3} — not distinguishable", s.from.as_str(), s.to.as_str(), s.d)
                    })
                    .collect();
                if warnings.is_empty() {
                    view! { <p class="ok">"Every neutral step is perceptibly distinct."</p> }.into_any()
                } else {
                    view! {
                        <ul>
                            {warnings.into_iter().map(|w| view! { <li class="warn">{w}</li> }).collect_view()}
                        </ul>
                    }
                    .into_any()
                }
            }}

            <h3>"Gamut"</h3>
            {move || {
                let a = report.get();
                if a.gamut.is_empty() {
                    view! { <p class="ok">"Every token sits inside sRGB."</p> }.into_any()
                } else {
                    let issues = a.gamut.clone();
                    view! {
                        <ul>
                            {issues.into_iter().map(|issue| {
                                let fix = issue.fix;
                                view! {
                                    <li class="check failed">
                                        <span class="pair">{issue.key.as_str()}" outside sRGB"</span>
                                        <span class="val">{format!("C {:.3} > Cmax {:.3}", issue.current.c, issue.max_chroma)}</span>
                                        <button class="fix" on:click=move |_| apply(fix)>
                                            {format!("fix · {}", fix_label(fix))}
                                        </button>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    }
                    .into_any()
                }
            }}

            <h3>"Canvas"</h3>
            <p class="mono">{move || {
                let p: Palette = studio.history.get().present;
                format!("{} → {}", themr_engine::format_oklch(p.neutral.bg), themr_engine::oklch_to_hex(p.neutral.bg))
            }}</p>
        </div>
    }
}
