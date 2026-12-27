use leptos::prelude::*;
use themr_engine::{ContrastCheck, Fix, LADDER_FLOOR, apply_fix, audit, fix_all};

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
    let key = fix.key().as_str();
    match fix {
        Fix::ClampChroma { to, .. } => format!("fix · {key} C → {to:.3}"),
        Fix::MoveLightness { to, ratio, .. } => {
            format!("fix · {key} L → {:.0}% ({ratio:.2}:1)", to * 100.0)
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
    let remedy = (!pass).then(|| match c.fix {
        Some(fix) => view! {
            <button type="button" class="fix" on:click=move |_| apply(fix)>{fix_label(fix)}</button>
        }
        .into_any(),
        None => view! {
            <p class="hint">
                {format!(
                    "Needs {:.1}:1. Both colours are mid-tones, so no lightness for one of them \
                     reaches it: move one towards black or white first.",
                    c.floor,
                )}
            </p>
        }
        .into_any(),
    });
    // Text pairs already name their background; the rest are all read on `bg`.
    let pair = if c.name.contains('/') {
        c.name
    } else {
        format!("{}/{}", c.name, c.bg_name)
    };
    view! {
        <li class=if pass { "check" } else { "check failed" }>
            <span class="pair">{pair}</span>
            <span class=ratio_class>{format!("{:.2} ", c.ratio)}<b class=badge>{c.grade}</b></span>
            <span class="bar"><i style=format!("width:{width};background:{bar_bg}")></i></span>
            {remedy}
        </li>
    }
}

#[component]
pub fn Checks(studio: Studio) -> impl IntoView {
    let report = Memo::new(move |_| studio.history.with(|h| audit(&h.present)));
    let summary = NodeRef::<leptos::html::P>::new();

    // The pressed button goes away with its row, so focus moves to the result
    // instead of falling back to the top of the page.
    let settle = move || {
        if let Some(el) = summary.get_untracked() {
            let _ = el.focus();
        }
    };
    let apply = move |fix: Fix| {
        studio.commit_drag();
        let mut p = studio.palette_untracked();
        apply_fix(&mut p, fix);
        studio.commit_edit(p);
        studio.say("fix applied");
        settle();
    };
    let apply_all = move |_| {
        studio.commit_drag();
        let mut p = studio.palette_untracked();
        fix_all(&mut p, |_| false);
        studio.commit_edit(p);
        let left = studio
            .history
            .with_untracked(|h| audit(&h.present))
            .failures();
        studio.say(if left == 0 {
            "every check passes; one undo reverts it".to_string()
        } else {
            format!("{left} still failing; one undo reverts it")
        });
        settle();
    };
    let fixable = Memo::new(move |_| {
        report.with(|r| {
            r.gamut.len()
                + r.contrast
                    .iter()
                    .filter(|c| !c.pass() && c.fix.is_some())
                    .count()
        })
    });

    view! {
        <div class="checks">
            <div class="checks-head">
                <h3>"Contrast"</h3>
                <p class="sub" tabindex="-1" node_ref=summary>
                    {move || report.with(|r| {
                        let failed = r.contrast.iter().filter(|c| !c.pass()).count();
                        format!("{failed} failing / {} pairs", r.contrast.len())
                    })}
                </p>
            </div>
            <Show when=move || { fixable.get() > 1 }>
                <button
                    type="button"
                    class="btn tiny"
                    title="Move lightness and chroma until nothing fixable is left, as one undo step"
                    on:click=apply_all
                >{move || format!("Fix all {}", fixable.get())}</button>
            </Show>
            <ul>
                {move || {
                    report
                        .get()
                        .contrast
                        .into_iter()
                        .filter(|c| !c.pass())
                        .map(|c| contrast_row(c, apply))
                        .collect_view()
                }}
            </ul>
            {move || {
                let passed: Vec<_> = report
                    .get()
                    .contrast
                    .into_iter()
                    .filter(ContrastCheck::pass)
                    .collect();
                let count = passed.len();
                (count > 0).then(|| view! {
                    <details class="passed">
                        <summary>{format!("Passing pairs · {count}")}</summary>
                        <ul>
                            {passed.into_iter().map(|c| contrast_row(c, apply)).collect_view()}
                        </ul>
                    </details>
                })
            }}

            <h3>"Neutral ladder"</h3>
            {move || {
                let warnings: Vec<_> = report
                    .get()
                    .ladder
                    .iter()
                    .filter(|s| !s.pass())
                    .map(|s| {
                        format!(
                            "{} → {}: dE {:.3} — not distinguishable; at least {:.3} is",
                            s.from.as_str(), s.to.as_str(), s.d, LADDER_FLOOR,
                        )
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
                let issues = report.get().gamut;
                if issues.is_empty() {
                    view! { <p class="ok">"Every token sits inside sRGB."</p> }.into_any()
                } else {
                    view! {
                        <ul>
                            {issues.into_iter().map(|issue| {
                                let fix = issue.fix;
                                view! {
                                    <li class="check failed">
                                        <span class="pair">{issue.key.as_str()}" outside sRGB"</span>
                                        <span class="val">{format!("C {:.3} > Cmax {:.3}", issue.current.c, issue.max_chroma)}</span>
                                        <button type="button" class="fix" on:click=move |_| apply(fix)>
                                            {fix_label(fix)}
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
            <p class="mono">{move || studio.history.with(|h| {
                let bg = h.present.neutral.bg;
                format!("{} → {}", themr_engine::format_oklch(bg), themr_engine::oklch_to_hex(bg))
            })}</p>
        </div>
    }
}
