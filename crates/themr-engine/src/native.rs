//! Native palette format, schema v1: the portability backbone.
//!
//! base16 cannot carry overlay/border or the semantic/syntax mappings. This
//! format carries the whole `Palette`, versioned, so export -> import -> export
//! is byte-identical. Unknown top-level keys are preserved on read and written
//! back, which leaves room for new blocks without a v2.

use std::fmt;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::import::{hex_digits, slot_name};
use crate::map::primitive_keys;
use crate::model::Palette;

pub const SCHEMA_ID: &str = "themr.palette/1";

#[derive(Debug, Clone)]
pub struct NativeError(pub String);

impl fmt::Display for NativeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NativeError {}

#[derive(Serialize, Deserialize)]
struct Doc {
    schema: String,
    #[serde(flatten)]
    palette: Palette,
    /// Top-level keys this version does not understand. The reader moves them
    /// onto the palette and the writer emits them again, so a document from a
    /// newer version survives a load and a save.
    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}

pub fn to_native_json(p: &Palette) -> String {
    let doc = Doc {
        schema: SCHEMA_ID.into(),
        palette: p.clone(),
        extra: p.extra.clone(),
    };
    serde_json::to_string_pretty(&doc).expect("palette serialises") + "\n"
}

pub fn from_native_json(text: &str) -> Result<Palette, NativeError> {
    let doc: Doc =
        serde_json::from_str(text).map_err(|e| NativeError(format!("not a themr palette: {e}")))?;
    if doc.schema != SCHEMA_ID {
        return Err(NativeError(format!("unknown schema: {}", doc.schema)));
    }
    let mut palette = doc.palette;
    palette.extra = doc.extra;
    validate(&palette)?;
    Ok(palette)
}

/// A file, a share link and a bridge message all arrive through the reader
/// above, so values no editor could produce stop here with their name, before
/// they reach a style sheet or an export.
fn validate(p: &Palette) -> Result<(), NativeError> {
    let range = |name: &str, value: f64, min: f64, max: f64| {
        if value.is_finite() && (min..=max).contains(&value) {
            Ok(())
        } else {
            Err(NativeError(format!(
                "{name} is {value}, expected {min} to {max}"
            )))
        }
    };
    let line = |name: &str, value: &str| {
        if value.chars().count() <= 400 && !value.contains(char::is_control) {
            Ok(())
        } else {
            Err(NativeError(format!(
                "{name} must be one line of at most 400 characters"
            )))
        }
    };

    line("name", &p.name)?;
    if let Some(author) = &p.author {
        line("author", author)?;
    }
    for key in primitive_keys() {
        let c = p.primitive(key);
        let name = key.as_str();
        // White converted from hex lands a hair above 1.
        range(&format!("{name} lightness"), c.l, -1e-6, 1.0 + 1e-6)?;
        range(&format!("{name} chroma"), c.c, 0.0, 0.5)?;
        range(&format!("{name} hue"), c.h, -360.0, 360.0)?;
    }

    let t = &p.foundations.typography;
    line("sans", &t.sans)?;
    line("mono", &t.mono)?;
    range("base size", t.base_size, 1.0, 200.0)?;
    range("type scale", t.scale, 1.0, 4.0)?;
    range("tight line height", t.leading_tight, 0.5, 5.0)?;
    range("body line height", t.leading_body, 0.5, 5.0)?;
    range("loose line height", t.leading_loose, 0.5, 5.0)?;
    range("measure", t.measure, 1.0, 400.0)?;
    for weight in t.weights {
        range("font weight", f64::from(weight), 1.0, 1000.0)?;
    }
    for step in p.foundations.spacing.steps {
        range("spacing step", step, 0.0, 2000.0)?;
    }
    let m = &p.foundations.motion;
    range("fast duration", f64::from(m.fast_ms), 0.0, 10_000.0)?;
    range("base duration", f64::from(m.base_ms), 0.0, 10_000.0)?;
    line("easing", &m.easing)?;

    for (slot, hex) in &p.passthrough {
        if slot_name(slot).is_none() || hex_digits(hex).is_none() {
            return Err(NativeError(format!(
                "passthrough {slot} is not a hex colour"
            )));
        }
    }
    for (role, slot) in &p.slot_map {
        if slot_name(slot).is_none() {
            return Err(NativeError(format!("slot_map {role} names no base slot")));
        }
    }
    Ok(())
}

pub fn is_native_json(text: &str) -> bool {
    text.trim_start().starts_with('{')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::render_target;
    use crate::presets::{all_presets, preset};

    #[test]
    fn round_trips_every_preset_byte_identically() {
        for p in all_presets() {
            let first = to_native_json(&p);
            let back = from_native_json(&first).unwrap();
            assert_eq!(back, p, "{}", p.name);
            assert_eq!(to_native_json(&back), first, "{}", p.name);
        }
    }

    #[test]
    fn round_trip_keeps_every_target_byte_identical() {
        let targets = crate::export::targets();
        for p in all_presets() {
            let back = from_native_json(&to_native_json(&p)).unwrap();
            for t in targets {
                let a = render_target(t.id, &p, "note").unwrap();
                let b = render_target(t.id, &back, "note").unwrap();
                assert_eq!(a, b, "{} / {}", p.name, t.id);
            }
        }
    }

    #[test]
    fn round_trip_keeps_the_mappings() {
        let mut p = preset("Wana Dark").unwrap();
        p.semantic.accent = crate::model::HueKey::Cyan;
        p.syntax.set(
            crate::model::SyntaxKey::Comment,
            crate::model::SyntaxTarget::Text(crate::model::TextKey::Faint),
        );
        let back = from_native_json(&to_native_json(&p)).unwrap();
        assert_eq!(back.semantic.accent, crate::model::HueKey::Cyan);
        assert_eq!(back.syntax.comment.as_str(), "faint");
    }

    #[test]
    fn round_trip_keeps_the_slot_map_and_passthrough() {
        let mut p = preset("Wana Dark").unwrap();
        p.slot_map.insert("bg".into(), "base00".into());
        p.slot_map.insert("surface".into(), "base01".into());
        p.passthrough.insert("base11".into(), "161616".into());
        assert!(!p.slot_map.is_empty() && !p.passthrough.is_empty());
        let back = from_native_json(&to_native_json(&p)).unwrap();
        assert_eq!(back.slot_map, p.slot_map);
        assert_eq!(back.passthrough, p.passthrough);
        assert_eq!(back, p);
    }

    #[test]
    fn a_generic_palette_writes_neither_slot_key() {
        let text = to_native_json(&preset("Nord").unwrap());
        assert!(!text.contains("slot_map"), "{text}");
        assert!(!text.contains("passthrough"), "{text}");
    }

    #[test]
    fn rejects_a_foreign_schema() {
        let text = r#"{"schema":"other/1","name":"x","mode":"dark"}"#;
        assert!(from_native_json(text).is_err());
    }

    #[test]
    fn keeps_unknown_top_level_keys_through_a_rewrite() {
        let mut p = crate::presets::preset("Wana Dark").unwrap();
        p.extra.insert(
            "pair".into(),
            serde_json::json!({ "light": "base07", "dark": "base00" }),
        );
        let once = to_native_json(&p);
        let back = from_native_json(&once).unwrap();
        assert_eq!(back.extra.get("pair"), p.extra.get("pair"));
        assert_eq!(
            to_native_json(&back),
            once,
            "second write is byte-identical"
        );
    }

    #[test]
    fn preserves_unknown_keys_for_forward_compatibility() {
        let mut p = preset("Wana Dark").unwrap();
        p.name = "Forward".into();
        let mut text = to_native_json(&p);
        text = text.replacen("{\n", "{\n  \"future_pair\": {\"mode\": \"light\"},\n", 1);
        let back = from_native_json(&text).unwrap();
        assert!(back.extra.contains_key("future_pair"), "unknown key kept");
        let mut stripped = back;
        stripped.extra.clear();
        assert_eq!(stripped, p, "everything else is unchanged");
    }

    #[test]
    fn impossible_values_are_refused_by_name() {
        let good = preset("Wana Dark").unwrap();
        let refused = |edit: fn(&mut Palette)| {
            let mut p = good.clone();
            edit(&mut p);
            from_native_json(&to_native_json(&p)).unwrap_err().0
        };
        assert!(refused(|p| p.neutral.bg.l = 5.0).contains("bg lightness"));
        assert!(refused(|p| p.hues.red.c = -3.0).contains("red chroma"));
        assert!(refused(|p| p.foundations.typography.base_size = -5.0).contains("base size"));
        assert!(refused(|p| p.foundations.typography.weights[0] = 65535).contains("weight"));
        assert!(refused(|p| p.name = "two\nlines".into()).contains("name"));
        assert!(
            refused(|p| {
                p.passthrough.insert("base11".into(), "\"; evil".into());
            })
            .contains("base11")
        );
    }

    #[test]
    fn detects_json_by_leading_brace() {
        assert!(is_native_json("  {\"schema\":"));
        assert!(!is_native_json("base00: \"282828\""));
    }
}
