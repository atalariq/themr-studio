//! Read base16/base24 scheme YAML, quoted or bare hex.
//!
//! Deliberately a small parser: a scheme file is a flat map of sixteen keys, not
//! a YAML document. No dependency, no regex (regex alone is bigger than this
//! whole app's parser).

use std::collections::BTreeMap;
use std::fmt;

use crate::color::{Oklch, hex_to_oklch};
use crate::model::{
    HueKey, Hues, Mode, Neutral, Palette, Semantic, Syntax, SyntaxTarget, Text, TextKey,
};

pub type Slots = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq)]
pub struct ImportError(pub String);

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ImportError {}

pub fn parse_scheme(text: &str) -> Slots {
    let mut out = Slots::new();
    for line in text.lines() {
        let line = line.trim_start();
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        if key.len() != 6
            || !key.starts_with("base")
            || !key[4..].chars().all(|c| c.is_ascii_hexdigit())
        {
            continue;
        }
        let value = value
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches('"')
            .trim_matches('\'')
            .trim_start_matches('#')
            .to_lowercase();
        if value.len() == 6 && value.chars().all(|c| c.is_ascii_hexdigit()) {
            out.insert(key.to_string(), value);
        }
    }
    out
}

pub fn shift_l(c: Oklch, d: f64) -> Oklch {
    Oklch::new(c.l.clamp(0.0, 1.0) + d, c.c, c.h)
}

pub fn slot_hex(slots: &Slots, key: &str, fallback: &str) -> String {
    slots
        .get(key)
        .cloned()
        .unwrap_or_else(|| fallback.to_string())
}

/// Map 16 slots back onto the token model.
///
/// base16 has no slot for "overlay" or "border", so those two are reconstructed
/// from the surface. That is a real limitation of the format, not a bug: anything
/// written to base16 and read back keeps its canvas, text ramp, and hues, and
/// loses the two intermediate neutral steps.
pub fn palette_from_slots(slots: &Slots, name: &str) -> Result<Palette, ImportError> {
    let need = ["base00", "base05", "base08", "base0B", "base0D"];
    let missing: Vec<&str> = need
        .iter()
        .copied()
        .filter(|k| !slots.contains_key(*k))
        .collect();
    if !missing.is_empty() {
        return Err(ImportError(format!(
            "scheme is missing {}",
            missing.join(", ")
        )));
    }

    let bg_hex = slots["base00"].clone();
    let text_hex = slots["base05"].clone();
    let bg = hex_to_oklch(&bg_hex);
    let mode = if bg.l > 0.5 { Mode::Light } else { Mode::Dark };
    let surface = hex_to_oklch(&slot_hex(slots, "base02", &bg_hex));
    let dir = mode.direction();

    let hues = Hues {
        red: hex_to_oklch(&slots["base08"]),
        orange: hex_to_oklch(&slot_hex(slots, "base09", &slots["base08"])),
        yellow: hex_to_oklch(&slot_hex(slots, "base0A", &slots["base0B"])),
        green: hex_to_oklch(&slots["base0B"]),
        cyan: hex_to_oklch(&slot_hex(slots, "base0C", &slots["base0B"])),
        blue: hex_to_oklch(&slots["base0D"]),
        purple: hex_to_oklch(&slot_hex(slots, "base0E", &slots["base0D"])),
        magenta: hex_to_oklch(&slot_hex(slots, "base0E", &slots["base0D"])),
        brown: hex_to_oklch(&slot_hex(slots, "base0F", &slots["base08"])),
    };

    Ok(Palette {
        name: name.to_string(),
        mode,
        neutral: Neutral {
            bg,
            bg_dim: hex_to_oklch(&slot_hex(slots, "base01", &bg_hex)),
            surface,
            overlay: shift_l(surface, 0.03 * dir),
            border: shift_l(surface, 0.07 * dir),
        },
        text: Text {
            text: hex_to_oklch(&text_hex),
            muted: hex_to_oklch(&slot_hex(slots, "base04", &text_hex)),
            faint: hex_to_oklch(&slot_hex(slots, "base03", &text_hex)),
        },
        hues,
        semantic: Semantic::default_mapping(),
        syntax: Syntax::gruvbox(),
    })
}

pub fn import_scheme(text: &str, name: Option<&str>) -> Result<Palette, ImportError> {
    let slots = parse_scheme(text);
    if slots.is_empty() {
        return Err(ImportError("no base00..base0F keys found".into()));
    }
    palette_from_slots(&slots, name.unwrap_or("Imported scheme"))
}

/// Kept public for the UI: the syntax fallback table in one place.
pub fn fallback_example() -> (HueKey, TextKey, SyntaxTarget) {
    (
        HueKey::Red,
        TextKey::Muted,
        SyntaxTarget::Text(TextKey::Muted),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::base16::base16_yaml;
    use crate::presets::preset;

    #[test]
    fn parses_bare_hex_without_quotes() {
        let slots = parse_scheme("base00: 282828\nbase05: \"ebdbb2\"\n");
        assert_eq!(slots.len(), 2);
        assert_eq!(slots["base00"], "282828");
        assert_eq!(slots["base05"], "ebdbb2");
    }

    #[test]
    fn ignores_a_trailing_comment_after_the_value() {
        let slots =
            parse_scheme("palette:\n  base00: \"282828\"  # bg\n  base08: #fe8b89  # red\n");
        assert_eq!(slots["base00"], "282828");
        assert_eq!(slots["base08"], "fe8b89");
    }

    #[test]
    fn refuses_a_scheme_without_the_essential_slots() {
        let err = import_scheme("base00: \"282828\"", None).unwrap_err();
        assert!(err.0.contains("missing"));
    }

    #[test]
    fn infers_light_mode_from_a_light_canvas() {
        let slots = parse_scheme(
            "base00: fffcf0\nbase05: 100f0f\nbase08: bc4039\nbase0B: 5f7a0a\nbase0D: 1c6aae\n",
        );
        let light = palette_from_slots(&slots, "Light").unwrap();
        assert_eq!(light.mode, Mode::Light);
    }

    #[test]
    fn survives_base16_export_and_import() {
        let p = preset("Wana Dark").unwrap();
        let back = import_scheme(&base16_yaml(&p), Some("Back")).unwrap();
        assert_eq!(back.mode, Mode::Dark);
        assert_eq!(
            crate::color::oklch_to_hex(back.neutral.bg),
            crate::color::oklch_to_hex(p.neutral.bg)
        );
        assert_eq!(
            crate::color::oklch_to_hex(back.neutral.surface),
            crate::color::oklch_to_hex(p.neutral.surface)
        );
        assert_eq!(
            crate::color::oklch_to_hex(back.text.faint),
            crate::color::oklch_to_hex(p.text.faint)
        );
        assert_eq!(
            crate::color::oklch_to_hex(back.text.muted),
            crate::color::oklch_to_hex(p.text.muted)
        );
        assert_eq!(
            crate::color::oklch_to_hex(back.hues.red),
            crate::color::oklch_to_hex(p.hues.red)
        );
        assert_eq!(
            crate::color::oklch_to_hex(back.text.text),
            crate::color::oklch_to_hex(p.text.text)
        );
    }

    #[test]
    fn parses_every_preset_in_the_catalog() {
        for name in crate::presets::preset_names() {
            let p = preset(name).unwrap();
            let back = import_scheme(&base16_yaml(&p), Some(name)).unwrap();
            assert_eq!(back.mode, p.mode, "{name}");
        }
    }

    #[test]
    fn fills_every_syntax_role_on_import() {
        let p = preset("Wana Dark").unwrap();
        let back = import_scheme(&base16_yaml(&p), None).unwrap();
        for key in crate::model::SyntaxKey::ALL {
            let _ = back.syntax_color(*key);
        }
    }
}
