//! Export targets. One palette in, deterministic files out.

pub mod base16;
pub mod docs;
pub mod targets;

use crate::model::Palette;
use crate::native;

pub struct Target {
    pub id: &'static str,
    pub label: &'static str,
    pub language: &'static str,
    pub filename: fn(&Palette) -> String,
    pub render: fn(&Palette, &str) -> String,
}

fn slug(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut dash = false;
    for ch in s.to_lowercase().chars() {
        let ch = match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        };
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn base16_name(p: &Palette) -> String {
    format!("{}-{}.base16.yaml", slug(&p.name), p.mode.as_str())
}
fn base24_name(p: &Palette) -> String {
    format!("{}-{}.base24.yaml", slug(&p.name), p.mode.as_str())
}
fn json_name(p: &Palette) -> String {
    format!("{}-{}.base24.json", slug(&p.name), p.mode.as_str())
}
fn css_name(p: &Palette) -> String {
    format!("{}-{}.css", slug(&p.name), p.mode.as_str())
}
fn terminal_name(p: &Palette) -> String {
    format!("{}-{}.terminal.conf", slug(&p.name), p.mode.as_str())
}
fn kitty_name(p: &Palette) -> String {
    format!("{}-{}.kitty.conf", slug(&p.name), p.mode.as_str())
}
fn alacritty_name(p: &Palette) -> String {
    format!("{}-{}.alacritty.toml", slug(&p.name), p.mode.as_str())
}
fn ghostty_name(p: &Palette) -> String {
    format!("{}-{}.ghostty.conf", slug(&p.name), p.mode.as_str())
}
fn wezterm_name(p: &Palette) -> String {
    format!("{}-{}.wezterm.toml", slug(&p.name), p.mode.as_str())
}
fn nvim_name(p: &Palette) -> String {
    format!("{}-{}.nvim.lua", slug(&p.name), p.mode.as_str())
}
fn native_name(p: &Palette) -> String {
    format!("{}-{}.themr.json", slug(&p.name), p.mode.as_str())
}
fn static_shadcn(_: &Palette) -> String {
    "shadcn-theme.css".into()
}
fn static_design(_: &Palette) -> String {
    "DESIGN.md".into()
}
fn static_prompt(_: &Palette) -> String {
    "PROMPT.md".into()
}

fn render_base16(p: &Palette, _: &str) -> String {
    base16::base16_yaml(p)
}
fn render_base24(p: &Palette, _: &str) -> String {
    base16::base24_yaml(p)
}
fn render_base24_json(p: &Palette, _: &str) -> String {
    targets::base24_json(p)
}
fn render_shadcn(p: &Palette, _: &str) -> String {
    targets::shadcn_css(p)
}
fn render_css(p: &Palette, _: &str) -> String {
    targets::tokens_css(p)
}
fn render_terminal(p: &Palette, _: &str) -> String {
    targets::terminal_colors(p)
}
fn render_kitty(p: &Palette, _: &str) -> String {
    targets::kitty_conf(p)
}
fn render_alacritty(p: &Palette, _: &str) -> String {
    targets::alacritty_toml(p)
}
fn render_ghostty(p: &Palette, _: &str) -> String {
    targets::ghostty_conf(p)
}
fn render_wezterm(p: &Palette, _: &str) -> String {
    targets::wezterm_toml(p)
}
fn render_nvim(p: &Palette, _: &str) -> String {
    targets::nvim_palette(p)
}
fn render_design(p: &Palette, notes: &str) -> String {
    docs::design_md(p, notes)
}
fn render_prompt(p: &Palette, notes: &str) -> String {
    docs::prompt_md(p, notes)
}
fn render_native(p: &Palette, _: &str) -> String {
    native::to_native_json(p)
}

pub const TARGETS: &[Target] = &[
    Target {
        id: "base16",
        label: "base16 (YAML)",
        language: "yaml",
        filename: base16_name,
        render: render_base16,
    },
    Target {
        id: "base24",
        label: "base24 (YAML)",
        language: "yaml",
        filename: base24_name,
        render: render_base24,
    },
    Target {
        id: "base24-json",
        label: "base24 (JSON)",
        language: "json",
        filename: json_name,
        render: render_base24_json,
    },
    Target {
        id: "shadcn",
        label: "shadcn/ui (Tailwind v4)",
        language: "css",
        filename: static_shadcn,
        render: render_shadcn,
    },
    Target {
        id: "css",
        label: "CSS custom properties",
        language: "css",
        filename: css_name,
        render: render_css,
    },
    Target {
        id: "terminal",
        label: "Terminal ANSI 16",
        language: "txt",
        filename: terminal_name,
        render: render_terminal,
    },
    Target {
        id: "kitty",
        label: "kitty",
        language: "txt",
        filename: kitty_name,
        render: render_kitty,
    },
    Target {
        id: "alacritty",
        label: "alacritty (TOML)",
        language: "toml",
        filename: alacritty_name,
        render: render_alacritty,
    },
    Target {
        id: "ghostty",
        label: "ghostty",
        language: "txt",
        filename: ghostty_name,
        render: render_ghostty,
    },
    Target {
        id: "wezterm",
        label: "wezterm (TOML)",
        language: "toml",
        filename: wezterm_name,
        render: render_wezterm,
    },
    Target {
        id: "nvim",
        label: "Neovim palette (Lua)",
        language: "lua",
        filename: nvim_name,
        render: render_nvim,
    },
    Target {
        id: "design",
        label: "DESIGN.md",
        language: "md",
        filename: static_design,
        render: render_design,
    },
    Target {
        id: "prompt",
        label: "PROMPT.md",
        language: "md",
        filename: static_prompt,
        render: render_prompt,
    },
    Target {
        id: "native",
        label: "themr palette (JSON v1)",
        language: "json",
        filename: native_name,
        render: render_native,
    },
];

pub fn targets() -> &'static [Target] {
    TARGETS
}

pub fn target(id: &str) -> Option<&'static Target> {
    TARGETS.iter().find(|t| t.id == id)
}

pub fn filename_for(id: &str, p: &Palette) -> Option<String> {
    target(id).map(|t| (t.filename)(p))
}

pub fn render_target(id: &str, p: &Palette, notes: &str) -> Result<String, String> {
    target(id)
        .map(|t| (t.render)(p, notes))
        .ok_or_else(|| format!("unknown target: {id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::preset;

    #[test]
    fn registers_every_target_with_a_filename_and_a_render() {
        let p = preset("Wana Dark").unwrap();
        assert_eq!(TARGETS.len(), 14);
        for t in TARGETS {
            let name = filename_for(t.id, &p).unwrap();
            assert!(
                name.ends_with(".css")
                    || name.ends_with(".yaml")
                    || name.ends_with(".json")
                    || name.ends_with(".md")
                    || name.ends_with(".conf")
                    || name.ends_with(".toml")
                    || name.ends_with(".lua"),
                "{} -> {name}",
                t.id
            );
            assert!(render_target(t.id, &p, "").unwrap().len() > 20, "{}", t.id);
        }
    }

    #[test]
    fn filenames_are_slugs() {
        let p = preset("Rosé Pine Dawn").unwrap();
        assert_eq!(filename_for("css", &p).unwrap(), "rose-pine-dawn-light.css");
    }

    #[test]
    fn unknown_targets_are_rejected() {
        let p = preset("Wana Dark").unwrap();
        assert!(render_target("nope", &p, "").is_err());
    }
}
