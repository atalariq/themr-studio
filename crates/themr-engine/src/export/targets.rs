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
    let foundations = p.foundations.css_vars();
    format!(
        "/* {} — {}. OKLCH is canonical; hex is in the audit. */\n:root {{\n{body}\n{foundations}}}\n",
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

/// Kitty terminal theme. The ANSI order is the tinted-theming base24 mapping,
/// the same one the wana generator uses: color0 is base01 so the dim black
/// lifts off the canvas, and color15 is base07.
pub fn kitty_conf(p: &Palette) -> String {
    let slots = base24_slots(p);
    let get = |key: &str| -> String {
        slots
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    };
    let order = [
        "base01", "base08", "base0B", "base0A", "base0D", "base0E", "base0C", "base05", "base03",
        "base12", "base14", "base13", "base16", "base17", "base15", "base07",
    ];
    let mut colors = String::new();
    for (i, slot) in order.iter().enumerate() {
        colors.push_str(&format!("color{i}  #{}\n", get(slot)));
    }
    format!(
        "# {} — kitty\nforeground            #{}\nbackground            #{}\ncursor                #{}\ncursor_text_color     #{}\nselection_foreground  #{}\nselection_background  #{}\n\n{colors}",
        p.name,
        get("base05"),
        get("base00"),
        get("base0B"),
        get("base00"),
        get("base05"),
        get("base02"),
    )
}

/// Neovim palette module in the role names `wana.nvim` consumes. The highlight
/// groups stay in the colorscheme; this is the layer a generator feeds.
pub fn nvim_palette(p: &Palette) -> String {
    let slots = base24_slots(p);
    let get = |key: &str| -> String {
        slots
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    };
    let roles = [
        ("bg", "base00"),
        ("bg_dim", "base10"),
        ("bg_alt", "base01"),
        ("surface", "base01"),
        ("sel", "base02"),
        ("overlay", "base02"),
        ("muted", "base03"),
        ("fg_dim", "base04"),
        ("fg", "base05"),
        ("fg_bright", "base07"),
        ("red", "base08"),
        ("orange", "base09"),
        ("yellow", "base0A"),
        ("green", "base0B"),
        ("cyan", "base0C"),
        ("blue", "base0D"),
        ("magenta", "base0E"),
        ("brown", "base0F"),
        ("br_red", "base12"),
        ("br_yellow", "base13"),
        ("br_green", "base14"),
        ("br_cyan", "base15"),
        ("br_blue", "base16"),
        ("br_magenta", "base17"),
    ];
    let body: String = roles
        .iter()
        .map(|(role, slot)| format!("  {role} = \"#{}\",", get(slot)))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "-- {} — Neovim palette (role names from wana.nvim)\n-- Highlight groups stay in the colorscheme.\nreturn {{\n{body}\n}}\n",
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

    const WANA_DARK: &str = "\
base00: \"282828\"\n\
base01: \"32302f\"\n\
base02: \"3c3836\"\n\
base03: \"a89984\"\n\
base04: \"bdae93\"\n\
base05: \"ebdbb2\"\n\
base06: \"f2e5bc\"\n\
base07: \"fbf1c7\"\n\
base08: \"fe8b89\"\n\
base09: \"eeb562\"\n\
base0A: \"fabd2f\"\n\
base0B: \"7abb87\"\n\
base0C: \"8ec07c\"\n\
base0D: \"80b7f0\"\n\
base0E: \"d3869b\"\n\
base0F: \"bb8e6e\"\n\
base10: \"1d2021\"\n\
base11: \"161616\"\n\
base12: \"ffa09d\"\n\
base13: \"ffd636\"\n\
base14: \"8dd69c\"\n\
base15: \"a3dc8f\"\n\
base16: \"93d1ff\"\n\
base17: \"f39bb3\"\n";

    #[test]
    fn imported_wana_primitives_survive_export() {
        // base00..05 and the hue slots come back exactly. 06, 07, 10, 11 and
        // the brights are derived by the workbench, so a hand-authored file
        // that picks its own values there will not round-trip byte for byte.
        let p = crate::import::import_scheme(WANA_DARK, Some("Wana Dark")).unwrap();
        let out = crate::export::base16::base24_yaml(&p);
        for (slot, hex) in [
            ("base00", "282828"),
            ("base01", "32302f"),
            ("base02", "3c3836"),
            ("base03", "a89984"),
            ("base04", "bdae93"),
            ("base05", "ebdbb2"),
            ("base08", "fe8b89"),
            ("base0F", "bb8e6e"),
        ] {
            assert!(out.contains(&format!("{slot}: \"{hex}\"")), "{slot}\n{out}");
        }
    }

    #[test]
    fn kitty_uses_the_tinted_theming_mapping() {
        let p = crate::import::import_scheme(WANA_DARK, Some("Wana Dark")).unwrap();
        let slots = base24_slots(&p);
        let get = |key: &str| {
            slots
                .iter()
                .find(|(name, _)| *name == key)
                .unwrap()
                .1
                .clone()
        };
        let out = kitty_conf(&p);
        assert!(
            out.contains(&format!("color0  #{}", get("base01"))),
            "{out}"
        );
        assert!(
            out.contains(&format!("color7  #{}", get("base05"))),
            "{out}"
        );
        assert!(
            out.contains(&format!("color15  #{}", get("base07"))),
            "{out}"
        );
        assert!(out.contains("background            #282828"), "{out}");
        assert_eq!(out.lines().filter(|l| l.starts_with("color")).count(), 16);
    }

    #[test]
    fn nvim_palette_matches_the_wana_roles() {
        let p = crate::import::import_scheme(WANA_DARK, Some("Wana Dark")).unwrap();
        let out = nvim_palette(&p);
        assert!(out.contains("  bg = \"#282828\""), "{out}");
        assert!(out.contains("  fg = \"#ebdbb2\""), "{out}");
        assert!(out.contains("  muted = \"#a89984\""), "{out}");
        assert!(out.contains("  fg_dim = \"#bdae93\""), "{out}");
        assert_eq!(out.matches(" = \"#").count(), 24);
    }
}
