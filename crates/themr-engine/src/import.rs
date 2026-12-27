//! Read base16/base24 schemes: YAML with quoted or bare hex, nested under
//! `palette:` (spec 0.11) or flat (older files), and the workbench's own JSON.
//!
//! Deliberately a small parser: a scheme file is a short map, not a YAML
//! document. No dependency, no regex (regex alone is bigger than this whole
//! app's parser).
//!
//! A scheme may also carry a `slot_map:` block naming the base slot behind each
//! token. It is optional: without it the generic base16 reading applies.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::color::{Oklch, clamp_chroma, hex_to_oklch};
use crate::foundations::Foundations;
use crate::model::{Hues, Mode, Neutral, Palette, Semantic, Syntax, Text};

pub type Slots = BTreeMap<String, String>;

/// Token role -> base slot, from a scheme's `slot_map:` block.
pub type SlotMap = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq)]
pub struct ImportError(pub String);

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ImportError {}

/// `base0a` and `base0A` name the same slot; the upper-case digit is canonical.
pub(crate) fn slot_name(key: &str) -> Option<String> {
    let digits = key.strip_prefix("base")?;
    (digits.len() == 2 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("base{}", digits.to_ascii_uppercase()))
}

/// One `key: value` scalar: quotes and their escapes removed, a trailing
/// comment dropped. A `#` starts a comment only after a space, so a bare
/// `#282828` is still a value.
fn scalar(raw: &str) -> String {
    let raw = raw.trim();
    let mut chars = raw.chars();
    match chars.next() {
        Some('"') => {
            let mut out = String::new();
            while let Some(ch) = chars.next() {
                match ch {
                    '"' => break,
                    '\\' => out.extend(chars.next()),
                    other => out.push(other),
                }
            }
            out
        }
        Some('\'') => {
            let mut out = String::new();
            let mut rest = chars.peekable();
            while let Some(ch) = rest.next() {
                if ch == '\'' && rest.next_if_eq(&'\'').is_none() {
                    break;
                }
                out.push(ch);
            }
            out
        }
        _ => raw.split(" #").next().unwrap_or("").trim().to_string(),
    }
}

fn entry(line: &str) -> Option<(String, &str)> {
    let (key, value) = line.trim().split_once(':')?;
    Some((scalar(key), value))
}

pub(crate) fn hex_digits(value: &str) -> Option<String> {
    let hex = value.strip_prefix('#').unwrap_or(value);
    (hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

/// Slots as written, before their values are checked.
fn raw_slots(text: &str) -> Slots {
    let mut out = Slots::new();
    for (key, value) in text.lines().filter_map(entry) {
        if let Some(slot) = slot_name(&key) {
            out.insert(slot, scalar(value));
        }
    }
    out
}

pub fn parse_scheme(text: &str) -> Slots {
    raw_slots(text)
        .into_iter()
        .filter_map(|(slot, value)| Some((slot, hex_digits(&value)?)))
        .collect()
}

/// Read the optional `slot_map:` block: a top-level key, then indented
/// `role: baseXX` lines. Anything outside that indented block is ignored.
pub fn parse_slot_map(text: &str) -> SlotMap {
    let mut out = SlotMap::new();
    let mut inside = false;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with([' ', '\t']) {
            inside = line.trim_end() == "slot_map:";
            continue;
        }
        let Some((role, slot)) = entry(line).filter(|_| inside) else {
            continue;
        };
        if let Some(slot) = slot_name(&scalar(slot)).filter(|_| !role.is_empty()) {
            out.insert(role, slot);
        }
    }
    out
}

/// May pass white or black: a derived export slot then clips to it.
pub fn shift_l(c: Oklch, d: f64) -> Oklch {
    Oklch::new(c.l.clamp(0.0, 1.0) + d, c.c, c.h)
}

/// The same step for a value that is stored as a token, so it stays in range.
fn step_l(c: Oklch, d: f64) -> Oklch {
    let shifted = shift_l(c, d);
    clamp_chroma(Oklch::new(shifted.l.clamp(0.0, 1.0), shifted.c, shifted.h))
}

pub fn slot_hex(slots: &Slots, key: &str, fallback: &str) -> String {
    slots
        .get(key)
        .cloned()
        .unwrap_or_else(|| fallback.to_string())
}

/// The slots a palette without a slot map reads; every other slot is derived
/// on export, so the file's own value has to be kept beside the tokens.
const GENERIC_SLOTS: [&str; 14] = [
    "base00", "base01", "base02", "base03", "base04", "base05", "base08", "base09", "base0A",
    "base0B", "base0C", "base0D", "base0E", "base0F",
];

/// Slots no token consumes, in name order.
fn unconsumed(slots: &Slots, slot_map: &SlotMap) -> Slots {
    let used: BTreeSet<&str> = if slot_map.is_empty() {
        GENERIC_SLOTS.into_iter().collect()
    } else {
        slot_map.values().map(String::as_str).collect()
    };
    slots
        .iter()
        .filter(|(slot, _)| !used.contains(slot.as_str()))
        .map(|(slot, hex)| (slot.clone(), hex.clone()))
        .collect()
}

/// Map 16 slots back onto the token model.
///
/// base16 has no slot for "overlay" or "border", so those two are reconstructed
/// from the surface. That is a real limitation of the format, not a bug: anything
/// written to base16 and read back keeps its canvas, text ramp, and hues, and
/// loses the two intermediate neutral steps.
pub fn palette_from_slots(slots: &Slots, name: &str) -> Result<Palette, ImportError> {
    palette_from_slots_with_map(slots, &SlotMap::new(), name)
}

/// Map 16+ slots back onto the token model, guided by the scheme's slot map.
///
/// A named role reads its own slot instead of the slot base16 would give it, so
/// a Wana file keeps `base01` as the surface and `base02` as the overlay. Slots
/// no role names are kept in `passthrough`, which is what makes the round trip
/// back out byte-identical. `border` stays derived, and a mapped `muted` makes
/// `faint` step off it rather than share base03.
pub fn palette_from_slots_with_map(
    slots: &Slots,
    slot_map: &SlotMap,
    name: &str,
) -> Result<Palette, ImportError> {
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

    // A mapped role reads the slot the scheme names, otherwise the slot base16
    // gives that token. `fallback` covers schemes with holes in their ramp.
    let value = |role: &str, default: &str, fallback: &str| -> String {
        let slot = slot_map.get(role).map(String::as_str).unwrap_or(default);
        slot_hex(slots, slot, fallback)
    };
    let mapped = |role: &str, unmapped: Oklch| -> Oklch {
        match slot_map.get(role).and_then(|slot| slots.get(slot)) {
            Some(hex) => hex_to_oklch(hex),
            None => unmapped,
        }
    };

    let bg_hex = value("bg", "base00", &slots["base00"]);
    let bg = hex_to_oklch(&bg_hex);
    // The canvas decides, not the file's `variant:`: every derived step depends
    // on which way text has to move from this background.
    let mode = Mode::of_canvas(bg);
    let dir = mode.direction();
    let surface = mapped(
        "surface",
        hex_to_oklch(&value("surface", "base02", &bg_hex)),
    );
    let text_hex = value("text", "base05", &slots["base05"]);
    let red = value("red", "base08", &slots["base08"]);
    let green = value("green", "base0B", &slots["base0B"]);
    let blue = value("blue", "base0D", &slots["base0D"]);
    let hue = |role: &str, default: &str, fallback: &str| -> Oklch {
        mapped(role, hex_to_oklch(&value(role, default, fallback)))
    };
    let muted = mapped("muted", hex_to_oklch(&value("muted", "base04", &text_hex)));
    // A mapped `muted` owns base03, so faint steps one perceptible step away
    // from the canvas instead of repeating it.
    let faint = mapped(
        "faint",
        if slot_map.contains_key("muted") {
            step_l(muted, -0.10 * dir)
        } else {
            hex_to_oklch(&value("faint", "base03", &text_hex))
        },
    );

    Ok(Palette {
        name: name.to_string(),
        mode,
        author: None,
        neutral: Neutral {
            bg,
            bg_dim: mapped("bg_dim", hex_to_oklch(&value("bg_dim", "base01", &bg_hex))),
            surface,
            overlay: mapped("overlay", step_l(surface, 0.03 * dir)),
            border: mapped("border", step_l(surface, 0.07 * dir)),
        },
        text: Text {
            text: hex_to_oklch(&text_hex),
            muted,
            faint,
        },
        hues: Hues {
            red: hex_to_oklch(&red),
            orange: hue("orange", "base09", &red),
            yellow: hue("yellow", "base0A", &green),
            green: hex_to_oklch(&green),
            cyan: hue("cyan", "base0C", &green),
            blue: hex_to_oklch(&blue),
            purple: hue("purple", "base0E", &blue),
            magenta: hue("magenta", "base0E", &blue),
            brown: hue("brown", "base0F", &red),
        },
        semantic: Semantic::default_mapping(),
        syntax: Syntax::gruvbox(),
        passthrough: unconsumed(slots, slot_map),
        slot_map: slot_map.clone(),
        foundations: Foundations::default(),
        extra: BTreeMap::new(),
    })
}

/// A header value such as `name:` or `author:`, so an imported file arrives
/// under the name and credit somebody gave it.
fn header(text: &str, key: &str) -> Option<String> {
    text.lines()
        .filter(|line| !line.starts_with([' ', '\t']))
        .filter_map(entry)
        .find(|(k, _)| k == key)
        .map(|(_, value)| scalar(value))
        .filter(|value| !value.is_empty())
}

struct Scheme {
    slots: Slots,
    slot_map: SlotMap,
    name: Option<String>,
    author: Option<String>,
}

/// The JSON the `base24-json` target writes: slots at the top level, or under
/// `palette` as spec 0.11 nests them.
fn scheme_from_json(text: &str) -> Result<Scheme, ImportError> {
    let doc: serde_json::Value = serde_json::from_str(text)
        .map_err(|e| ImportError(format!("not readable as JSON: {e}")))?;
    let strings = |value: &serde_json::Value| -> Vec<(String, String)> {
        value
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect()
    };
    let field = |key: &str| {
        doc[key]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    };
    let named = |(key, value): (String, String)| Some((slot_name(&key)?, value));
    Ok(Scheme {
        slots: strings(&doc)
            .into_iter()
            .chain(strings(&doc["palette"]))
            .filter_map(named)
            .collect(),
        slot_map: strings(&doc["slot_map"])
            .into_iter()
            .filter_map(|(role, slot)| Some((role, slot_name(&slot)?)))
            .collect(),
        name: field("name"),
        author: field("author"),
    })
}

pub fn import_scheme(text: &str, name: Option<&str>) -> Result<Palette, ImportError> {
    let scheme = if text.trim_start().starts_with('{') {
        scheme_from_json(text)?
    } else {
        // `scheme:` is what `name:` was called before spec 0.11.
        Scheme {
            slots: raw_slots(text),
            slot_map: parse_slot_map(text),
            name: header(text, "name").or_else(|| header(text, "scheme")),
            author: header(text, "author"),
        }
    };
    if scheme.slots.is_empty() {
        return Err(ImportError("no base00..base0F keys found".into()));
    }
    let mut slots = Slots::new();
    for (slot, value) in &scheme.slots {
        let hex = hex_digits(value).ok_or_else(|| {
            ImportError(format!("{slot} is not a six-digit hex colour: \"{value}\""))
        })?;
        slots.insert(slot.clone(), hex);
    }
    let name = name
        .map(str::to_string)
        .or(scheme.name)
        .unwrap_or_else(|| "Imported scheme".into());
    let mut palette = palette_from_slots_with_map(&slots, &scheme.slot_map, &name)?;
    palette.author = scheme.author;
    Ok(palette)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMED_SCHEME: &str = "\n\
system: \"base16\"\n\
name: \"Wana Light\"\n\
variant: \"light\"\n\
base00: \"f2e5bc\"\n\
base01: \"ebdbb2\"\n\
base02: \"d5c4a1\"\n\
base03: \"bdae93\"\n\
base04: \"a89984\"\n\
base05: \"665c54\"\n\
base08: \"9d0006\"\n\
base0B: \"79740e\"\n\
base0D: \"076678\"\n";

    #[test]
    fn an_imported_scheme_keeps_its_own_name() {
        let p = import_scheme(NAMED_SCHEME, None).unwrap();
        assert_eq!(p.name, "Wana Light");
        let named = import_scheme(NAMED_SCHEME, Some("Mine")).unwrap();
        assert_eq!(named.name, "Mine", "an explicit name wins");
    }

    #[test]
    fn a_trailing_comment_does_not_eat_a_slot_name() {
        let text = "slot_map:\n  bg: base00  # page background\n  text: base05\n";
        let map = parse_slot_map(text);
        assert_eq!(map.get("bg"), Some(&"base00".to_string()));
        assert_eq!(map.get("text"), Some(&"base05".to_string()));
    }

    #[test]
    fn quoted_slot_map_keys_parse_back() {
        let text = "slot_map:\n  \"bg\": \"base00\"\n";
        assert_eq!(parse_slot_map(text).get("bg"), Some(&"base00".to_string()));
    }
    #[test]
    fn header_scalars_lose_quotes_escapes_and_comments() {
        let text = "name: \"A \\\"b\\\" # c\"  # note\nauthor: 'O''Neil'\nscheme: Plain # x\n";
        assert_eq!(header(text, "name").as_deref(), Some("A \"b\" # c"));
        assert_eq!(header(text, "author").as_deref(), Some("O'Neil"));
        assert_eq!(header(text, "scheme").as_deref(), Some("Plain"));
    }

    #[test]
    fn slot_names_are_case_insensitive() {
        let p = import_scheme(&NAMED_SCHEME.replace("base0B", "base0b"), None).unwrap();
        assert_eq!(crate::color::oklch_to_hex(p.hues.green), "#79740e");
    }

    #[test]
    fn a_broken_hex_is_named_instead_of_called_missing() {
        let err = import_scheme(&NAMED_SCHEME.replace("9d0006", "red"), None).unwrap_err();
        assert!(err.0.contains("base08") && err.0.contains("red"), "{err}");
    }

    #[test]
    fn every_scheme_export_comes_back_byte_identical() {
        for p in crate::presets::all_presets() {
            for id in ["base16", "base24", "base24-json"] {
                let first = crate::export::render_target(id, &p, "").unwrap();
                let back = import_scheme(&first, None).unwrap();
                let again = crate::export::render_target(id, &back, "").unwrap();
                assert_eq!(again, first, "{} / {id}", p.name);
            }
        }
    }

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
        // A generic preset: a base16 file has no room for a slot map, so a
        // mapped palette read back out of one falls to the generic reading.
        let p = preset("Gruvbox Dark").unwrap();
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
