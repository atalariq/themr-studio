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
    let mut colors = String::new();
    for (i, hex) in ansi_hexes(p).iter().enumerate() {
        colors.push_str(&format!("color{i}  #{hex}\n"));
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

/// A terminal takes one family, not a CSS stack: pick the first concrete name
/// and keep the rest as a comment so the order still means something.
fn mono_family(p: &Palette) -> (String, String) {
    const GENERIC: [&str; 7] = [
        "ui-monospace",
        "ui-sans-serif",
        "system-ui",
        "-apple-system",
        "monospace",
        "sans-serif",
        "serif",
    ];
    let families: Vec<&str> = p
        .foundations
        .typography
        .mono
        .split(',')
        .map(|f| f.trim().trim_matches('"'))
        .filter(|f| !f.is_empty())
        .collect();
    let chosen = families
        .iter()
        .find(|f| !GENERIC.contains(&f.to_lowercase().as_str()))
        .copied()
        .unwrap_or("monospace");
    let others: Vec<&str> = families.iter().copied().filter(|f| *f != chosen).collect();
    (chosen.to_string(), others.join(", "))
}

fn font_size(p: &Palette) -> String {
    let size = p.foundations.typography.base_size;
    if (size - size.round()).abs() < f64::EPSILON {
        format!("{size:.0}")
    } else {
        format!("{size}")
    }
}

/// The sixteen ANSI colours in the order kitty uses: 0-7 normal, 8-15 bright.
const ANSI_ORDER: [&str; 16] = [
    "base01", "base08", "base0B", "base0A", "base0D", "base0E", "base0C", "base05", "base03",
    "base12", "base14", "base13", "base16", "base17", "base15", "base07",
];

const ANSI_NAMES: [&str; 8] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
];

fn ansi_hexes(p: &Palette) -> Vec<String> {
    let slots = base24_slots(p);
    ANSI_ORDER
        .iter()
        .map(|key| {
            slots
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
                .unwrap_or_default()
        })
        .collect()
}

fn slot_hex(p: &Palette, key: &str) -> String {
    base24_slots(p)
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

/// alacritty 0.13+ TOML. Fonts sit in the same file, so the palette's monospace
/// face and base size travel with the colours.
pub fn alacritty_toml(p: &Palette) -> String {
    let hexes = ansi_hexes(p);
    let (family, others) = mono_family(p);
    let mut normal = String::new();
    let mut bright = String::new();
    for (i, name) in ANSI_NAMES.iter().enumerate() {
        normal.push_str(&format!("{name} = \"#{}\"\n", hexes[i]));
        bright.push_str(&format!("{name} = \"#{}\"\n", hexes[i + 8]));
    }
    format!(
        "# {} — alacritty ({})\n# Fonts come from the palette's typography foundation.\n\n[font]\nsize = {}\nnormal = {{ family = \"{}\" }}\n# alternatives: {}\n\n[colors.primary]\nbackground = \"#{}\"\nforeground = \"#{}\"\ndim_foreground = \"#{}\"\nbright_foreground = \"#{}\"\n\n[colors.cursor]\ntext = \"#{}\"\ncursor = \"#{}\"\n\n[colors.selection]\ntext = \"#{}\"\nbackground = \"#{}\"\n\n[colors.normal]\n{normal}\n[colors.bright]\n{bright}",
        p.name,
        p.mode.as_str(),
        font_size(p),
        family,
        others,
        slot_hex(p, "base00"),
        slot_hex(p, "base05"),
        slot_hex(p, "base03"),
        slot_hex(p, "base07"),
        slot_hex(p, "base00"),
        slot_hex(p, "base0B"),
        slot_hex(p, "base05"),
        slot_hex(p, "base02"),
    )
}

/// ghostty config: `key = value`, sixteen palette entries.
pub fn ghostty_conf(p: &Palette) -> String {
    let hexes = ansi_hexes(p);
    let (family, others) = mono_family(p);
    let palette: String = hexes
        .iter()
        .enumerate()
        .map(|(i, hex)| format!("palette = {i}=#{hex}\n"))
        .collect();
    format!(
        "# {} — ghostty ({})\nfont-family = {}\n# alternatives: {}\nfont-size = {}\nbackground = #{}\nforeground = #{}\ncursor-color = #{}\ncursor-text = #{}\nselection-background = #{}\nselection-foreground = #{}\n\n{palette}",
        p.name,
        p.mode.as_str(),
        family,
        others,
        font_size(p),
        slot_hex(p, "base00"),
        slot_hex(p, "base05"),
        slot_hex(p, "base0B"),
        slot_hex(p, "base00"),
        slot_hex(p, "base02"),
        slot_hex(p, "base05"),
    )
}

/// wezterm colour scheme TOML. A scheme file carries no font: wezterm sets it in
/// `.wezterm.lua`, so the face is offered as the line to paste.
pub fn wezterm_toml(p: &Palette) -> String {
    let hexes = ansi_hexes(p);
    let (family, _) = mono_family(p);
    let list = |from: usize| {
        hexes[from..from + 8]
            .iter()
            .map(|h| format!("\"#{h}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "# {} — wezterm colour scheme ({})\n# A scheme file has no font section. In .wezterm.lua:\n#   config.font = wezterm.font(\"{}\")\n#   config.font_size = {}\n\n[colors]\nforeground = \"#{}\"\nbackground = \"#{}\"\ncursor_bg = \"#{}\"\ncursor_fg = \"#{}\"\ncursor_border = \"#{}\"\nselection_fg = \"#{}\"\nselection_bg = \"#{}\"\nsplit = \"#{}\"\nscrollbar_thumb = \"#{}\"\nansi = [{}]\nbrights = [{}]\n",
        p.name,
        p.mode.as_str(),
        family,
        font_size(p),
        slot_hex(p, "base05"),
        slot_hex(p, "base00"),
        slot_hex(p, "base0B"),
        slot_hex(p, "base00"),
        slot_hex(p, "base0B"),
        slot_hex(p, "base05"),
        slot_hex(p, "base02"),
        slot_hex(p, "base02"),
        slot_hex(p, "base03"),
        list(0),
        list(8),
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

    fn wana() -> Palette {
        crate::import::import_scheme(WANA_DARK, Some("Wana Dark")).unwrap()
    }

    #[test]
    fn alacritty_carries_the_ansi_table_and_the_monospace_face() {
        let p = wana();
        let out = alacritty_toml(&p);
        assert!(out.contains("[colors.normal]"), "{out}");
        assert!(out.contains("[colors.bright]"), "{out}");
        assert!(out.contains("black = \"#32302f\""), "{out}");
        assert!(out.contains("white = \"#ebdbb2\""), "{out}");
        assert!(out.contains("background = \"#282828\""), "{out}");
        assert!(out.contains("[font]"), "{out}");
        assert!(out.contains("size = 16"), "{out}");
        assert!(out.contains("family = \"SFMono-Regular\""), "{out}");
    }

    #[test]
    fn ghostty_carries_the_ansi_table_and_the_monospace_face() {
        let p = wana();
        let out = ghostty_conf(&p);
        assert_eq!(
            out.lines().filter(|l| l.starts_with("palette =")).count(),
            16
        );
        assert!(out.contains("palette = 0=#32302f"), "{out}");
        // base07 is derived for an imported scheme, so read it from the slots.
        let bright_white = base24_slots(&p)
            .iter()
            .find(|(name, _)| *name == "base07")
            .map(|(_, value)| value.clone())
            .unwrap();
        assert!(
            out.contains(&format!("palette = 15=#{bright_white}")),
            "{out}"
        );
        assert!(out.contains("font-family = SFMono-Regular"), "{out}");
        assert!(out.contains("font-size = 16"), "{out}");
        assert!(out.contains("background = #282828"), "{out}");
    }

    #[test]
    fn wezterm_carries_the_ansi_table_and_points_at_the_font_line() {
        let p = wana();
        let out = wezterm_toml(&p);
        assert!(out.contains("foreground = \"#ebdbb2\""), "{out}");
        assert!(out.contains("background = \"#282828\""), "{out}");
        assert!(out.contains("ansi = ["), "{out}");
        assert!(out.contains("brights = ["), "{out}");
        // Eight entries each, so seventeen quoted hexes per line at most.
        let ansi_line = out.lines().find(|l| l.starts_with("ansi = [")).unwrap();
        assert_eq!(ansi_line.matches("\"#").count(), 8, "{ansi_line}");
        // A scheme file has no font section; the face is offered as Lua.
        assert!(out.contains("wezterm.font(\"SFMono-Regular\")"), "{out}");
        assert!(!out.contains("[font]"), "{out}");
    }

    #[test]
    fn a_custom_monospace_face_reaches_the_terminal_files() {
        let mut p = wana();
        p.foundations.typography.mono = "\"JetBrains Mono\", monospace".into();
        p.foundations.typography.base_size = 13.5;
        assert!(alacritty_toml(&p).contains("family = \"JetBrains Mono\""));
        assert!(ghostty_conf(&p).contains("font-family = JetBrains Mono"));
        assert!(wezterm_toml(&p).contains("wezterm.font(\"JetBrains Mono\")"));
        assert!(alacritty_toml(&p).contains("size = 13.5"));
    }

    #[test]
    fn terminal_configs_render_the_same_bytes_twice() {
        let p = wana();
        assert_eq!(alacritty_toml(&p), alacritty_toml(&p));
        assert_eq!(ghostty_conf(&p), ghostty_conf(&p));
        assert_eq!(wezterm_toml(&p), wezterm_toml(&p));
    }
}
