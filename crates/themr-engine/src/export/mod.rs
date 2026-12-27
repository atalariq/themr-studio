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

/// `nord-dark`, but not `wana-dark-dark`: the mode is added only when the name
/// does not already say it. A name with no Latin letters still gets a stem.
fn stem(p: &Palette) -> String {
    let slug = slug(&p.name);
    let mode = p.mode.as_str();
    if slug.is_empty() {
        format!("palette-{mode}")
    } else if slug.split('-').any(|word| word == mode) {
        slug
    } else {
        format!("{slug}-{mode}")
    }
}

fn base16_name(p: &Palette) -> String {
    format!("{}.base16.yaml", stem(p))
}
fn base24_name(p: &Palette) -> String {
    format!("{}.base24.yaml", stem(p))
}
fn json_name(p: &Palette) -> String {
    format!("{}.base24.json", stem(p))
}
fn native_name(p: &Palette) -> String {
    format!("{}.themr.json", stem(p))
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
        assert_eq!(TARGETS.len(), 6);
        for t in TARGETS {
            let name = filename_for(t.id, &p).unwrap();
            assert!(
                name.ends_with(".yaml") || name.ends_with(".json") || name.ends_with(".md"),
                "{} -> {name}",
                t.id
            );
            assert!(render_target(t.id, &p, "").unwrap().len() > 20, "{}", t.id);
        }
    }

    #[test]
    fn filenames_are_slugs() {
        let p = preset("Rosé Pine Dawn").unwrap();
        assert_eq!(
            filename_for("base16", &p).unwrap(),
            "rose-pine-dawn-light.base16.yaml"
        );
        assert_eq!(filename_for("design", &p).unwrap(), "DESIGN.md");
        let wana = preset("Wana Dark").unwrap();
        assert_eq!(
            filename_for("base24", &wana).unwrap(),
            "wana-dark.base24.yaml"
        );
        let mut unnamed = wana;
        unnamed.name = "砂丘".into();
        assert_eq!(
            filename_for("native", &unnamed).unwrap(),
            "palette-dark.themr.json"
        );
    }

    #[test]
    fn unknown_targets_are_rejected() {
        let p = preset("Wana Dark").unwrap();
        assert!(render_target("nope", &p, "").is_err());
    }
}
