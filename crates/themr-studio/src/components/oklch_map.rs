//! The palette drawn in OKLCH: lightness against chroma, the hue wheel, and the
//! neutral ladder, with up to three presets as ghost layers. It answers "why
//! does this palette feel the way it does", which a list of swatches cannot.

use leptos::prelude::*;
use themr_engine::map::{Group, MapPoint, deltas, gamut_outline, mean_delta, points};
use themr_engine::model::ladder_steps;
use themr_engine::{HueKey, NeutralKey, Palette, PrimitiveKey, preset, preset_names};

use crate::components::icon::Icon;
use crate::state::{Studio, Workspace};
use crate::storage;

/// Chroma at the plot's right edge and the wheel's rim; sRGB tops out near 0.32.
const C_MAX: f64 = 0.34;
const REF_SLOTS: usize = 3;
/// Dash patterns tell the references apart without relying on colour alone.
const REF_DASH: [&str; REF_SLOTS] = ["3 2", "1 2", "6 3"];
const REF_MARK: [&str; REF_SLOTS] = ["dashed", "dotted", "long dash"];

fn reference(name: &str) -> Option<Palette> {
    preset(name).or_else(|| storage::load(name))
}

fn key_label(key: PrimitiveKey) -> String {
    key.as_str().to_string()
}

fn scatter_xy(l: f64, c: f64) -> (f64, f64) {
    let x = 30.0 + (c / C_MAX).clamp(0.0, 1.0) * 310.0;
    let y = 10.0 + (1.0 - l.clamp(0.0, 1.0)) * 270.0;
    (x, y)
}

fn wheel_xy(c: f64, h: f64) -> (f64, f64) {
    let r = (c / C_MAX).clamp(0.0, 1.0) * 130.0;
    let a = h.to_radians();
    (150.0 + r * a.cos(), 150.0 - r * a.sin())
}

fn fmt3(v: f64) -> String {
    format!("{v:.3}")
}

#[component]
pub fn OklchMap(studio: Studio, workspace: RwSignal<Workspace>) -> impl IntoView {
    let refs: [RwSignal<String>; REF_SLOTS] = std::array::from_fn(|_| RwSignal::new(String::new()));
    let focus = RwSignal::new(PrimitiveKey::Hue(HueKey::Green));

    let current = Memo::new(move |_| studio.history.get().present);
    let pts = Memo::new(move |_| points(&current.get()));
    let ref_palettes = Memo::new(move |_| {
        refs.iter()
            .map(|r| {
                let name = r.get();
                (!name.is_empty()).then(|| reference(&name)).flatten()
            })
            .collect::<Vec<Option<Palette>>>()
    });
    let outline = Memo::new(move |_| {
        let h = current.get().primitive(focus.get()).h;
        gamut_outline(h, 48)
            .into_iter()
            .map(|(l, c)| {
                let (x, y) = scatter_xy(l, c);
                format!("{x:.1},{y:.1}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    });

    let reference_options = move || {
        let mut names: Vec<String> = preset_names().iter().map(|s| s.to_string()).collect();
        names.extend(storage::saved_names());
        names.sort_unstable_by_key(|n| n.to_lowercase());
        names.dedup();
        names
    };

    let summary = move || {
        let p = pts.get();
        let hues: Vec<&MapPoint> = p.iter().filter(|m| m.group == Group::Hue).collect();
        let lo = hues.iter().map(|m| m.color.l).fold(f64::MAX, f64::min);
        let hi = hues.iter().map(|m| m.color.l).fold(f64::MIN, f64::max);
        let mean_c = hues.iter().map(|m| m.color.c).sum::<f64>() / hues.len().max(1) as f64;
        let bg = current.get().neutral.bg;
        format!(
            "Accents span L {lo:.3} to {hi:.3} (spread {:.3}), mean chroma {mean_c:.3}. Background L {:.3}, C {:.3}, h {:.0}.",
            hi - lo,
            bg.l,
            bg.c,
            bg.h
        )
    };

    let scatter = move || {
        let p = pts.get();
        let refs_now = ref_palettes.get();
        let ghosts = refs_now
            .iter()
            .enumerate()
            .filter_map(|(slot, r)| r.as_ref().map(|r| (slot, points(r))))
            .flat_map(|(slot, rp)| {
                rp.into_iter().zip(p.clone()).map(move |(g, m)| {
                    let (gx, gy) = scatter_xy(g.color.l, g.color.c);
                    let (mx, my) = scatter_xy(m.color.l, m.color.c);
                    view! {
                        <g class="map-ghost">
                            <line x1=gx y1=gy x2=mx y2=my class="map-trail"></line>
                            <circle cx=gx cy=gy r="4.5" fill="none" stroke=g.hex.clone()
                                stroke-dasharray=REF_DASH[slot] stroke-width="1.6">
                                <title>{format!("{} in reference {}: {}", key_label(g.key), slot + 1, g.hex)}</title>
                            </circle>
                        </g>
                    }
                })
            })
            .collect_view();
        let dots = p
            .into_iter()
            .map(|m| {
                let (x, y) = scatter_xy(m.color.l, m.color.c);
                let key = m.key;
                let r = if m.group == Group::Hue { "6" } else { "4.5" };
                view! {
                    <circle cx=x cy=y r=r fill=m.hex.clone()
                        class="map-dot" class:focus=move || focus.get() == key>
                        <title>{format!("{}: {} (L {:.3}, C {:.3}, h {:.0})", key_label(key), m.hex, m.color.l, m.color.c, m.color.h)}</title>
                    </circle>
                }
            })
            .collect_view();
        view! { {ghosts}{dots} }
    };

    let wheel = move || {
        let p = pts.get();
        let refs_now = ref_palettes.get();
        let ghosts = refs_now
            .iter()
            .enumerate()
            .filter_map(|(slot, r)| r.as_ref().map(|r| (slot, points(r))))
            .flat_map(|(slot, rp)| {
                rp.into_iter()
                    .filter(|g| g.group == Group::Hue)
                    .map(move |g| {
                        let (x, y) = wheel_xy(g.color.c, g.color.h);
                        view! {
                            <circle cx=x cy=y r="4.5" fill="none" stroke=g.hex.clone()
                                stroke-dasharray=REF_DASH[slot] stroke-width="1.6"></circle>
                        }
                    })
            })
            .collect_view();
        let dots = p
            .into_iter()
            .filter(|m| m.group != Group::Text)
            .map(|m| {
                let (x, y) = wheel_xy(m.color.c, m.color.h);
                let key = m.key;
                let r = if m.group == Group::Hue { "6" } else { "4" };
                view! {
                    <circle cx=x cy=y r=r fill=m.hex.clone()
                        class="map-dot" class:focus=move || focus.get() == key>
                        <title>{format!("{}: h {:.0}, C {:.3}", key_label(key), m.color.h, m.color.c)}</title>
                    </circle>
                }
            })
            .collect_view();
        view! { {ghosts}{dots} }
    };

    let ladder = move || {
        let p = current.get();
        let steps = ladder_steps(&p);
        NeutralKey::ALL
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let c = p.neutral.get(*k);
                let hex = themr_engine::oklch_to_hex(c);
                let step = steps.get(i).map(|s| s.d);
                let thin = step.is_some_and(|d| d < 0.02);
                view! {
                    <li>
                        <span class="map-swatch" style=format!("background:{hex}")></span>
                        <span class="map-key">{k.as_str()}</span>
                        <span class="map-val">"L "{fmt3(c.l)}</span>
                        {step.map(|d| view! {
                            <span class="map-val" class:fail=thin>
                                "ΔE→next "{fmt3(d)}{if thin { " (too close)" } else { "" }}
                            </span>
                        })}
                    </li>
                }
            })
            .collect_view()
    };

    let table = move || {
        let p = current.get();
        let first_ref = ref_palettes.get().into_iter().flatten().next();
        let ds = first_ref.as_ref().map(|r| deltas(&p, r));
        pts.get()
            .into_iter()
            .enumerate()
            .map(|(i, m)| {
                let key = m.key;
                let delta = ds.as_ref().map(|d| d[i].clone());
                view! {
                    <tr class:focus=move || focus.get() == key>
                        <th scope="row">
                            <button type="button" class="map-pick"
                                aria-pressed=move || (focus.get() == key).to_string()
                                on:click=move |_| focus.set(key)>
                                <span class="map-swatch" style=format!("background:{}", m.hex)></span>
                                {key_label(key)}
                            </button>
                        </th>
                        <td>{fmt3(m.color.l)}</td>
                        <td>{fmt3(m.color.c)}</td>
                        <td>{format!("{:.1}", m.color.h)}</td>
                        <td>{delta.map(|d| format!("{:.3} (L {:+.3}, C {:+.3})", d.d, d.dl, d.dc)).unwrap_or_else(|| "—".into())}</td>
                    </tr>
                }
            })
            .collect_view()
    };

    let ref_means = move || {
        let p = current.get();
        ref_palettes
            .get()
            .into_iter()
            .enumerate()
            .filter_map(|(slot, r)| {
                r.map(|r| {
                    view! {
                        <li>
                            {format!("Reference {} ({}): {}, mean ΔE {:.3}", slot + 1, REF_MARK[slot], r.name, mean_delta(&p, &r))}
                        </li>
                    }
                })
            })
            .collect_view()
    };

    view! {
        <section class="workspace map-workspace" aria-label="OKLCH map">
            <div class="workspace-head">
                <div>
                    <p class="eyebrow">"Foundation · Colour"</p>
                    <h2>"The palette in OKLCH"</h2>
                    <p class="lede">
                        "Each primitive as a point: lightness against chroma, then hue around
                         a wheel. Add references to see what a touch of another palette means
                         in numbers. Pick a row to draw the gamut ceiling at its hue."
                    </p>
                </div>
                <button type="button" class="btn" on:click=move |_| workspace.set(Workspace::Preview)>
                    <Icon name="x"/>
                    "Back to preview"
                </button>
            </div>

            <div class="map-refs">
                {(0..REF_SLOTS).map(|slot| {
                    let sig = refs[slot];
                    view! {
                        <label>
                            {format!("Reference {} ({})", slot + 1, REF_MARK[slot])}
                            <select prop:value=move || sig.get()
                                on:change=move |ev| sig.set(event_target_value(&ev))>
                                <option value="">"None"</option>
                                {reference_options().into_iter().map(|n| view! {
                                    <option value=n.clone()>{n.clone()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                    }
                }).collect_view()}
            </div>
            <p class="map-summary" role="status">{summary}</p>
            <ul class="map-means">{ref_means}</ul>

            <div class="map-plots">
                <figure>
                    <svg viewBox="0 0 350 300" role="img"
                        aria-label="Lightness against chroma for every primitive">
                        <polygon class="map-gamut" points=move || format!("30,280 {} 30,10", outline.get())></polygon>
                        <line class="map-axis" x1="30" y1="280" x2="340" y2="280"></line>
                        <line class="map-axis" x1="30" y1="10" x2="30" y2="280"></line>
                        {[0.25, 0.5, 0.75].into_iter().map(|l| {
                            let (_, y) = scatter_xy(l, 0.0);
                            view! {
                                <line class="map-grid" x1="30" y1=y x2="340" y2=y></line>
                                <text class="map-tick" x="4" y=y + 3.0>{format!("{l:.2}")}</text>
                            }
                        }).collect_view()}
                        {[0.1, 0.2, 0.3].into_iter().map(|c| {
                            let (x, _) = scatter_xy(0.0, c);
                            view! {
                                <line class="map-grid" x1=x y1="10" x2=x y2="280"></line>
                                <text class="map-tick" x=x - 8.0 y="294">{format!("{c:.1}")}</text>
                            }
                        }).collect_view()}
                        {scatter}
                    </svg>
                    <figcaption>"L (up) × C (right). Shaded: the sRGB ceiling at the picked hue."</figcaption>
                </figure>
                <figure>
                    <svg viewBox="0 0 300 300" role="img"
                        aria-label="Hue wheel: angle is hue, distance from the centre is chroma">
                        {[0.1, 0.2, 0.3].into_iter().map(|c| {
                            let r = c / C_MAX * 130.0;
                            view! { <circle class="map-ring" cx="150" cy="150" r=r></circle> }
                        }).collect_view()}
                        {[(0.0, "0"), (90.0, "90"), (180.0, "180"), (270.0, "270")].into_iter().map(|(h, t)| {
                            let (x, y) = wheel_xy(C_MAX * 1.08, h);
                            view! { <text class="map-tick" x=x - 8.0 y=y + 3.0>{t}</text> }
                        }).collect_view()}
                        {wheel}
                    </svg>
                    <figcaption>"Hue wheel. Gaps are hues the palette lacks."</figcaption>
                </figure>
                <figure class="map-ladder">
                    <ul>{ladder}</ul>
                    <figcaption>"Neutral ladder: even steps feel calm; ΔE under 0.02 reads as one colour."</figcaption>
                </figure>
            </div>

            <table class="map-table">
                <caption class="visually-hidden">"Primitives in OKLCH and their distance from reference 1"</caption>
                <thead>
                    <tr><th scope="col">"Primitive"</th><th scope="col">"L"</th><th scope="col">"C"</th><th scope="col">"h"</th><th scope="col">"ΔE to reference 1"</th></tr>
                </thead>
                <tbody>{table}</tbody>
            </table>
        </section>
    }
}
