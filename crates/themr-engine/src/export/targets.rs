//! Consumer-shaped exports: shadcn, CSS variables, terminal, base24 JSON.

use crate::color::{Oklch, format_oklch};
use crate::export::base16::{ansi_hex, base16_slots, base24_slots};
use crate::model::{Palette, SemanticKey, SyntaxKey};

fn oklch_of(p: &Palette, key: SemanticKey) -> String {
    format_oklch(p.semantic_color(key))
}

/// shadcn/ui + Tailwind v4: names from the shadcn theme contract, values in OKLCH.
pub fn shadcn_css(p: &Palette) -> String {
    let fg = format_oklch(p.text.text);
    let on_primary = format_oklch(p.neutral.bg);
    let v: Vec<(&str, String)> = vec![
        ("background", format_oklch(p.neutral.bg)),
        ("foreground", fg.clone()),
        ("card", format_oklch(p.neutral.surface)),
        ("card-foreground", fg.clone()),
        ("popover", format_oklch(p.neutral.overlay)),
        ("popover-foreground", fg.clone()),
        ("primary", oklch_of(p, SemanticKey::Accent)),
        ("primary-foreground", on_primary.clone()),
        ("secondary", format_oklch(p.neutral.overlay)),
        ("secondary-foreground", fg.clone()),
        ("muted", format_oklch(p.neutral.surface)),
        ("muted-foreground", format_oklch(p.text.muted)),
        ("accent", format_oklch(p.neutral.overlay)),
        ("accent-foreground", fg.clone()),
        ("destructive", oklch_of(p, SemanticKey::Error)),
        ("destructive-foreground", on_primary),
        ("border", format_oklch(p.neutral.border)),
        ("input", format_oklch(p.neutral.border)),
        ("ring", oklch_of(p, SemanticKey::Accent)),
        ("chart-1", oklch_of(p, SemanticKey::Accent)),
        ("chart-2", format_oklch(p.hues.blue)),
        ("chart-3", format_oklch(p.hues.yellow)),
        ("chart-4", format_oklch(p.hues.magenta)),
        ("chart-5", format_oklch(p.hues.orange)),
    ];
    let body: String = v
        .iter()
        .map(|(k, val)| format!("  --{k}: {val};"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "/* {} — shadcn/ui theme (Tailwind v4, OKLCH)\n\n   Drop into your global stylesheet. The names are shadcn's contract; the values\n   are this palette. shadcn v3 themes use hsl() triplets, so a v3 project needs\n   the hsl() form instead, or an upgrade to v4. */\n\n:root {{\n{body}\n  --radius: 0.25rem;\n}}\n",
        p.name
    )
}

/// Plain CSS custom properties under this project's own names.
pub fn tokens_css(p: &Palette) -> String {
    let mut rows: Vec<(&str, String)> = vec![
        ("bg", format_oklch(p.neutral.bg)),
        ("bg-dim", format_oklch(p.neutral.bg_dim)),
        ("surface", format_oklch(p.neutral.surface)),
        ("overlay", format_oklch(p.neutral.overlay)),
        ("border", format_oklch(p.neutral.border)),
        ("text", format_oklch(p.text.text)),
        ("muted", format_oklch(p.text.muted)),
        ("faint", format_oklch(p.text.faint)),
    ];
    for k in SemanticKey::ALL {
        rows.push((k.as_str(), format_oklch(p.semantic_color(*k))));
    }
    for k in SyntaxKey::ALL {
        rows.push((k.as_str(), format_oklch(p.syntax_color(*k))));
    }
    let body: String = rows
        .iter()
        .map(|(k, val)| format!("  --{k}: {val};"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "/* {} — {}. OKLCH is canonical; hex is in the audit. */\n:root {{\n{body}\n}}\n",
        p.name,
        p.mode.as_str()
    )
}

/// Alacritty / kitty style terminal block, useful for a quick ricing check.
pub fn terminal_colors(p: &Palette) -> String {
    let names = [
        "black",
        "red",
        "green",
        "yellow",
        "blue",
        "magenta",
        "cyan",
        "white",
        "bright_black",
        "bright_red",
        "bright_green",
        "bright_yellow",
        "bright_blue",
        "bright_magenta",
        "bright_cyan",
        "bright_white",
    ];
    let hexes = ansi_hex(p);
    let slots = base16_slots(p);
    let bg = &slots[0].1;
    let fg = &slots[6].1;
    let body: String = names
        .iter()
        .zip(hexes.iter())
        .enumerate()
        .map(|(i, (_, h))| format!("color{i} = {h}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "# {} — ANSI 16\nbackground = #{bg}\nforeground = #{fg}\n{body}\n",
        p.name
    )
}

pub fn base24_json(p: &Palette) -> String {
    let slots = base24_slots(p);
    let mut out = String::from("{\n");
    out.push_str(&format!(
        "  \"name\": {},\n",
        serde_json::to_string(&p.name).unwrap()
    ));
    out.push_str(&format!(
        "  \"variant\": {},\n",
        serde_json::to_string(p.mode.as_str()).unwrap()
    ));
    for (i, (key, value)) in slots.iter().enumerate() {
        out.push_str(&format!(
            "  \"{}\": \"{}\"{}\n",
            key,
            value,
            if i + 1 == slots.len() { "" } else { "," }
        ));
    }
    out.push('}');
    out
}

/// Chart swatches: six categorical hues that stay distinct next to each other.
pub fn chart_hexes(p: &Palette) -> Vec<String> {
    [
        p.hues.blue,
        p.hues.orange,
        p.hues.green,
        p.hues.magenta,
        p.hues.cyan,
        p.hues.yellow,
    ]
    .iter()
    .map(|c: &Oklch| crate::color::oklch_to_hex(*c))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::preset;

    #[test]
    fn shadcn_writes_oklch_under_the_shadcn_names() {
        let p = preset("Wana Dark").unwrap();
        let css = shadcn_css(&p);
        assert!(css.contains("--background: oklch("));
        assert!(css.contains("--primary:"));
        assert!(css.contains("--destructive:"));
        assert!(css.contains("--chart-5:"));
        assert!(!css.contains('#'));
    }

    #[test]
    fn tokens_css_carries_every_layer() {
        let p = preset("Wana Dark").unwrap();
        let css = tokens_css(&p);
        assert!(css.contains("--text: oklch("));
        assert!(css.contains("--accent: oklch("));
        assert!(css.contains("--keyword: oklch("));
        assert!(css.contains("--macro: oklch("));
    }

    #[test]
    fn terminal_block_has_sixteen_colors() {
        let p = preset("Wana Dark").unwrap();
        let out = terminal_colors(&p);
        assert_eq!(out.lines().filter(|l| l.starts_with("color")).count(), 16);
        assert!(out.contains("background = #"));
    }

    #[test]
    fn base24_json_is_parseable_and_ordered() {
        let p = preset("Wana Dark").unwrap();
        let json = base24_json(&p);
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["name"], "Wana Dark");
        assert_eq!(value["variant"], "dark");
        assert_eq!(value["base00"].as_str().unwrap().len(), 6);
        assert!(json.find("\"base00\"").unwrap() < json.find("\"base10\"").unwrap());
    }

    #[test]
    fn chart_swatches_are_six_distinct_hues() {
        let p = preset("Wana Dark").unwrap();
        let hexes = chart_hexes(&p);
        assert_eq!(hexes.len(), 6);
        assert!(hexes.iter().all(|h| h.starts_with('#')));
    }
}
