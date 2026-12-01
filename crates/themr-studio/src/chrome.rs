//! Palette -> workbench CSS custom properties. Every value comes from the
//! palette; the fixed fallback lives in `style.css` and is used when theming is
//! off. No decisions here — the engine owns the colour maths.

use themr_engine::{Palette, SemanticKey, focus_color, oklch_to_hex};

pub fn chrome_vars(p: &Palette) -> String {
    // The stored `mode` can disagree with the background after a hex edit, so
    // native widgets follow what is actually on screen.
    let scheme = if p.neutral.bg.l > 0.5 {
        "light"
    } else {
        "dark"
    };
    let border = oklch_to_hex(p.neutral.border);
    let text = oklch_to_hex(p.text.text);
    format!(
        "color-scheme:{scheme};\
         --ui-bg:{};--ui-panel:{};--ui-panel-2:{};--ui-overlay:{};\
         --ui-border:{border};\
         --ui-border-strong:color-mix(in oklch, {border} 55%, {text} 45%);\
         --ui-text:{text};--ui-muted:{};--ui-focus:{};\
         --ui-accent:{};--ui-ok:{};--ui-warn:{};--ui-danger:{}",
        oklch_to_hex(p.neutral.bg),
        oklch_to_hex(p.neutral.bg_dim),
        oklch_to_hex(p.neutral.surface),
        oklch_to_hex(p.neutral.overlay),
        oklch_to_hex(p.text.muted),
        oklch_to_hex(focus_color(p)),
        oklch_to_hex(p.semantic_color(SemanticKey::Accent)),
        oklch_to_hex(p.semantic_color(SemanticKey::Success)),
        oklch_to_hex(p.semantic_color(SemanticKey::Warning)),
        oklch_to_hex(p.semantic_color(SemanticKey::Error)),
    )
}
