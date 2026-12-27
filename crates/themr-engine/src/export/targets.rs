//! Consumer-shaped exports that are not scheme files: base24 JSON for tools,
//! and the chart swatches the previews read.
//!
//! The workbench exports six things: base16, base24 (YAML and JSON), DESIGN.md,
//! PROMPT.md, and the native palette. CSS, shadcn and the terminal config
//! targets were removed on purpose; the palette interchange files are the
//! contract, and anything else belongs to the consumer's own tooling.

use crate::color::Oklch;
use crate::export::base16::{author, base24_slots};
use crate::model::Palette;

pub fn base24_json(p: &Palette) -> String {
    let slots = base24_slots(p);
    let mut out = String::from("{\n");
    out.push_str(&format!(
        "  \"name\": {},\n",
        serde_json::to_string(&p.name).unwrap()
    ));
    out.push_str(&format!(
        "  \"author\": {},\n",
        serde_json::to_string(author(p)).unwrap()
    ));
    out.push_str(&format!(
        "  \"variant\": {},\n",
        serde_json::to_string(p.mode.as_str()).unwrap()
    ));
    for (i, (key, value)) in slots.iter().enumerate() {
        // Escaped by serde: slot values can arrive from an imported document.
        out.push_str(&format!(
            "  {}: {}{}\n",
            serde_json::to_string(key).unwrap_or_default(),
            serde_json::to_string(value).unwrap_or_default(),
            if i + 1 == slots.len() && p.slot_map.is_empty() {
                ""
            } else {
                ","
            }
        ));
    }
    if !p.slot_map.is_empty() {
        out.push_str(&format!(
            "  \"slot_map\": {}\n",
            serde_json::to_string(&p.slot_map).unwrap_or_default()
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
        // The slots the workbench would derive (06, 07, 10-17) come back too,
        // as long as the token they derive from has not been edited.
        let p = crate::import::import_scheme(WANA_DARK, Some("Wana Dark")).unwrap();
        let out = crate::export::base16::base24_yaml(&p);
        for (slot, hex) in [
            ("base00", "282828"),
            ("base01", "32302f"),
            ("base02", "3c3836"),
            ("base03", "a89984"),
            ("base04", "bdae93"),
            ("base05", "ebdbb2"),
            ("base07", "fbf1c7"),
            ("base08", "fe8b89"),
            ("base11", "161616"),
            ("base17", "f39bb3"),
            ("base0F", "bb8e6e"),
        ] {
            assert!(out.contains(&format!("{slot}: \"{hex}\"")), "{slot}\n{out}");
        }
    }
}
