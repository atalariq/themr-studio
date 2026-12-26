//! A small inline icon set. No icon font, no runtime dependency; every glyph is
//! a Lucide-style 24px outline drawn with `currentColor`, so it follows the
//! palette like text does.

use leptos::prelude::*;

fn paths(name: &str) -> &'static [&'static str] {
    match name {
        "book" => &[
            "M4 19.5A2.5 2.5 0 0 1 6.5 17H20",
            "M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z",
        ],
        "x" => &["M18 6 6 18", "m6 6 12 12"],
        "copy" => &["M8 8h12v12H8z", "M4 16V4h12"],
        "check" => &["M20 6 9 17l-5-5"],
        "alert" => &[
            "M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z",
            "M12 9v4",
            "M12 17h.01",
        ],
        "info" => &[
            "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z",
            "M12 16v-4",
            "M12 8h.01",
        ],
        "arrow-right" => &["M5 12h14", "m12 5 7 7-7 7"],
        "palette" => &[
            "M12 22a10 10 0 1 1 10-10c0 2.2-1.8 4-4 4h-2a3 3 0 0 0-3 3 3 3 0 0 0 3 3z",
            "M7.5 11.5h.01",
            "M10.5 7.5h.01",
            "M15.5 7.5h.01",
            "M18.5 11.5h.01",
        ],
        "type" => &["M4 7V4h16v3", "M9 20h6", "M12 4v16"],
        "ramp" => &["M4 20h3V9H4z", "M10.5 20h3V6h-3z", "M17 20h3V3h-3z"],
        "map" => &[
            "M3 3v18h18",
            "M8 15h.01",
            "M12 9h.01",
            "M16 13h.01",
            "M19 6h.01",
        ],
        "spacing" => &[
            "M4 4h16v16H4z",
            "M8 8h8v8H8z",
            "M4 12h4",
            "M16 12h4",
            "M12 4v4",
            "M12 16v4",
        ],
        "motion" => &["M3 12h18", "m15 6 6 6-6 6", "M3 6h6", "M3 18h6"],
        "undo" => &["M9 14 4 9l5-5", "M4 9h11a5 5 0 0 1 0 10h-3"],
        "redo" => &["m15 14 5-5-5-5", "M20 9H9a5 5 0 0 0 0 10h3"],
        "download" => &["M12 3v12", "m7 10 5 5 5-5", "M5 21h14"],
        "upload" => &["M12 21V9", "m7 14 5-5 5 5", "M5 3h14"],
        "search" => &["M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16z", "m21 21-4.3-4.3"],
        "sliders" => &[
            "M4 21v-7",
            "M4 10V3",
            "M12 21v-9",
            "M12 8V3",
            "M20 21v-5",
            "M20 12V3",
            "M1 14h6",
            "M9 8h6",
            "M17 16h6",
        ],
        "external" => &[
            "M15 3h6v6",
            "M10 14 21 3",
            "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6",
        ],
        "keyboard" => &[
            "M4 6h16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z",
            "M6 10h.01",
            "M10 10h.01",
            "M14 10h.01",
            "M18 10h.01",
            "M8 14h8",
        ],
        "sparkles" => &[
            "m12 3 1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9z",
            "M5 3v2",
            "M4 4h2",
            "M19 17v2",
            "M18 18h2",
        ],
        "shield" => &[
            "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z",
            "m9 12 2 2 4-4",
        ],
        "grid" => &[
            "M3 3h7v7H3z",
            "M14 3h7v7h-7z",
            "M3 14h7v7H3z",
            "M14 14h7v7h-7z",
        ],
        "code" => &["m16 18 6-6-6-6", "m8 6-6 6 6 6"],
        "terminal" => &["m4 17 6-6-6-6", "M12 19h8"],
        "layout" => &["M3 3h18v18H3z", "M3 9h18", "M9 21V9"],
        "chart" => &["M3 3v18h18", "M7 16v-5", "M12 16V7", "M17 16v-9"],
        "mobile" => &[
            "M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z",
            "M11 18h2",
        ],
        "file-text" => &[
            "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z",
            "M14 2v6h6",
            "M8 13h8",
            "M8 17h6",
        ],
        "settings" => &[
            "M12 15.5a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z",
            "M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V22a2 2 0 1 1-4 0v-.2a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H2a2 2 0 1 1 0-4h.2a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3H8a1.7 1.7 0 0 0 1-1.5V2a2 2 0 1 1 4 0v.2a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9V8a1.7 1.7 0 0 0 1.5 1H22a2 2 0 1 1 0 4h-.2a1.7 1.7 0 0 0-1.5 1z",
        ],
        "sun" => &[
            "M12 17a5 5 0 1 0 0-10 5 5 0 0 0 0 10z",
            "M12 1v2",
            "M12 21v2",
            "M4.2 4.2l1.4 1.4",
            "M18.4 18.4l1.4 1.4",
            "M1 12h2",
            "M21 12h2",
            "M4.2 19.8l1.4-1.4",
            "M18.4 5.6l1.4-1.4",
        ],
        "moon" => &["M21 12.8A9 9 0 1 1 11.2 3 7 7 0 0 0 21 12.8z"],
        "chevron-down" => &["m6 9 6 6 6-6"],
        "chevron-up" => &["m18 15-6-6-6 6"],
        "chevron-right" => &["m9 18 6-6-6-6"],
        "eye" => &[
            "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z",
            "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
        ],
        "columns" => &["M3 3h18v18H3z", "M9 3v18", "M15 3v18"],
        "blend" => &[
            "M9 12a6 6 0 1 0 0-0.01z",
            "M15 12a6 6 0 1 0 0-0.01z",
            "M9 6a6 6 0 1 1 0 12a6 6 0 1 1 0-12z",
            "M15 6a6 6 0 1 1 0 12a6 6 0 1 1 0-12z",
        ],
        "radio" => &[
            "M12 12m-2 0a2 2 0 1 0 4 0a2 2 0 1 0 -4 0",
            "M16.2 7.8a6 6 0 0 1 0 8.4",
            "M7.8 16.2a6 6 0 0 1 0-8.4",
            "M19.1 4.9a10 10 0 0 1 0 14.2",
            "M4.9 19.1a10 10 0 0 1 0-14.2",
        ],
        "corner-up-left" => &["M9 14 4 9l5-5", "M20 20v-7a4 4 0 0 0-4-4H4"],
        _ => &[
            "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z",
            "M12 8v5",
            "M12 16h.01",
        ],
    }
}

#[component]
pub fn Icon(name: &'static str, #[prop(optional)] label: Option<&'static str>) -> impl IntoView {
    let hidden = label.is_none().to_string();
    let aria = label.unwrap_or_default();
    view! {
        <svg
            class="icon"
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.7"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden=hidden
            aria-label=aria
        >
            {paths(name).iter().map(|d| view! { <path d=*d></path> }).collect_view()}
        </svg>
    }
}
