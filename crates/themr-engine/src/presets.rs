//! Curated starter palettes.
//!
//! Each is one reading of an existing scheme mapped onto this token model, not a
//! byte-for-byte extraction: the hue names are ours, the hex values are theirs.
//! Six are hand-tuned and predate the catalogue, two are Wana (project-original
//! base24 slot tables), and the rest are built from upstream base16 slots pinned
//! in `presets_data.rs` and documented in `LICENSES.md`. Treat them as a place to
//! start, then edit.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::color::{Oklch, hex_to_oklch};
use crate::foundations::Foundations;
use crate::import::{SlotMap, Slots, palette_from_slots_with_map, shift_l};
use crate::model::{Hues, Mode, Neutral, Palette, Semantic, Syntax, Text};

mod data {
    include!("presets_data.rs");
}

pub const DEFAULT_PRESET: &str = "Wana Dark";

/// The slots Wana's own generator reads each token from. `faint` and `border`
/// are derived, and `purple` is unmapped: `base0E` belongs to `magenta` alone, so
/// editing magenta moves the slot.
const WANA_SLOT_MAP: &[(&str, &str)] = &[
    ("bg", "base00"),
    ("bg_dim", "base10"),
    ("surface", "base01"),
    ("overlay", "base02"),
    ("text", "base05"),
    ("muted", "base03"),
    ("red", "base08"),
    ("orange", "base09"),
    ("yellow", "base0A"),
    ("green", "base0B"),
    ("cyan", "base0C"),
    ("blue", "base0D"),
    ("magenta", "base0E"),
    ("brown", "base0F"),
];

/// The exact 24 base24 slots, in slot order: base00..base0F then base10..base17.
const WANA: &[(&str, [&str; 24])] = &[
    (
        "Wana Dark",
        [
            "282828", "32302f", "3c3836", "a89984", "bdae93", "ebdbb2", "f2e5bc", "fbf1c7",
            "fe8b89", "eeb562", "fabd2f", "7abb87", "8ec07c", "80b7f0", "d3869b", "bb8e6e",
            "1d2021", "161616", "ffa09d", "ffd636", "8dd69c", "a3dc8f", "93d1ff", "f39bb3",
        ],
    ),
    (
        "Wana Light",
        [
            "fffcf0", "f2f0e5", "e6e4d9", "6e6d68", "878580", "100f0f", "1c1b1a", "282726",
            "bc4039", "9a5f00", "956c00", "2d6e3f", "218078", "1c6aae", "a02f6f", "8a6240",
            "e1ddc9", "d4cfb8", "a61619", "805300", "015826", "006a62", "00529b", "8a0059",
        ],
    ),
];

struct HexPreset {
    name: &'static str,
    mode: Mode,
    neutral: [&'static str; 5],
    text: [&'static str; 3],
    hues: [&'static str; 9],
    syntax: Syntax,
}

const HAND_TUNED: &[HexPreset] = &[
    HexPreset {
        name: "Gruvbox Dark",
        mode: Mode::Dark,
        neutral: ["282828", "1d2021", "3c3836", "504945", "665c54"],
        text: ["ebdbb2", "a89984", "928374"],
        hues: [
            "fb4934", "fe8019", "fabd2f", "b8bb26", "8ec07c", "83a598", "d3869b", "d3869b",
            "bb8e6e",
        ],
        syntax: Syntax::gruvbox(),
    },
    HexPreset {
        name: "Everforest Dark",
        mode: Mode::Dark,
        neutral: ["2d353b", "232a2e", "343f44", "3d484d", "4f585e"],
        text: ["d3c6aa", "9da9a0", "859289"],
        hues: [
            "e67e80", "e69875", "dbbc7f", "a7c080", "83c092", "7fbbb3", "d699b6", "d699b6",
            "b8a48a",
        ],
        syntax: Syntax::gruvbox(),
    },
    HexPreset {
        name: "Catppuccin Mocha",
        mode: Mode::Dark,
        neutral: ["1e1e2e", "181825", "313244", "45475a", "585b70"],
        text: ["cdd6f4", "a6adc8", "6c7086"],
        hues: [
            "f38ba8", "fab387", "f9e2af", "a6e3a1", "94e2d5", "89b4fa", "cba6f7", "f5c2e7",
            "eba0ac",
        ],
        syntax: Syntax::gruvbox(),
    },
    HexPreset {
        name: "Dracula",
        mode: Mode::Dark,
        neutral: ["282a36", "21222c", "44475a", "4d5066", "6272a4"],
        text: ["f8f8f2", "bfbfbf", "6272a4"],
        hues: [
            "ff5555", "ffb86c", "f1fa8c", "50fa7b", "8be9fd", "8be9fd", "bd93f9", "ff79c6",
            "c9a37a",
        ],
        syntax: Syntax::classic(),
    },
    HexPreset {
        name: "Flexoki Dark",
        mode: Mode::Dark,
        neutral: ["100f0f", "070606", "1c1b1a", "282726", "403e3c"],
        text: ["cecdc3", "878580", "575653"],
        hues: [
            "d14d41", "da702c", "d0a215", "879a39", "3aa99f", "4385be", "8b7ec8", "ce5d97",
            "a8875f",
        ],
        syntax: Syntax::gruvbox(),
    },
    HexPreset {
        name: "Flexoki Light",
        mode: Mode::Light,
        neutral: ["fffcf0", "f2f0e5", "f2f0e5", "e6e4d9", "d8d6cc"],
        text: ["100f0f", "6e6d68", "8f8e86"],
        hues: [
            "bc4039", "9b5f00", "8b7300", "5f7a0a", "24837b", "1c6aae", "5e409d", "a02f6f",
            "8a6b4f",
        ],
        syntax: Syntax::gruvbox(),
    },
];

fn wana(name: &str, slots: &[&str; 24]) -> Palette {
    let slots: Slots = slots
        .iter()
        .enumerate()
        .map(|(i, hex)| (format!("base{i:02X}"), (*hex).to_string()))
        .collect();
    let slot_map: SlotMap = WANA_SLOT_MAP
        .iter()
        .map(|(role, slot)| ((*role).to_string(), (*slot).to_string()))
        .collect();
    let mut palette =
        palette_from_slots_with_map(&slots, &slot_map, name).expect("wana ships all 24 slots");
    palette.foundations = Foundations::wana();
    palette
}

fn oklch(hex: &str) -> Oklch {
    hex_to_oklch(hex)
}

fn build(
    name: &str,
    mode: Mode,
    neutral: [&str; 5],
    text: [&str; 3],
    hues: [&str; 9],
    syntax: Syntax,
) -> Palette {
    Palette {
        name: name.to_string(),
        mode,
        neutral: Neutral {
            bg: oklch(neutral[0]),
            bg_dim: oklch(neutral[1]),
            surface: oklch(neutral[2]),
            overlay: oklch(neutral[3]),
            border: oklch(neutral[4]),
        },
        text: Text {
            text: oklch(text[0]),
            muted: oklch(text[1]),
            faint: oklch(text[2]),
        },
        hues: Hues {
            red: oklch(hues[0]),
            orange: oklch(hues[1]),
            yellow: oklch(hues[2]),
            green: oklch(hues[3]),
            cyan: oklch(hues[4]),
            blue: oklch(hues[5]),
            purple: oklch(hues[6]),
            magenta: oklch(hues[7]),
            brown: oklch(hues[8]),
        },
        semantic: Semantic::default_mapping(),
        syntax,
        slot_map: BTreeMap::new(),
        passthrough: BTreeMap::new(),
        foundations: Foundations::default(),
        extra: BTreeMap::new(),
    }
}

fn from_scheme(name: &str, mode: Mode, slots: &[(&str, &str); 16], hue_slots: &[u8; 9]) -> Palette {
    let map: BTreeMap<&str, &str> = slots.iter().copied().collect();
    let get = |key: &str| -> &str { map.get(key).copied().unwrap_or("000000") };
    let surface = oklch(get("base02"));
    let dir = mode.direction();
    let hue = |slot: u8| -> String {
        let key = format!("base{slot:02X}");
        get(&key).to_string()
    };
    let hues = [
        hue(hue_slots[0]),
        hue(hue_slots[1]),
        hue(hue_slots[2]),
        hue(hue_slots[3]),
        hue(hue_slots[4]),
        hue(hue_slots[5]),
        hue(hue_slots[6]),
        hue(hue_slots[7]),
        hue(hue_slots[8]),
    ];
    Palette {
        name: name.to_string(),
        mode,
        neutral: Neutral {
            bg: oklch(get("base00")),
            bg_dim: oklch(get("base01")),
            surface,
            overlay: shift_l(surface, 0.03 * dir),
            border: shift_l(surface, 0.07 * dir),
        },
        text: Text {
            text: oklch(get("base05")),
            muted: oklch(get("base04")),
            faint: oklch(get("base03")),
        },
        hues: Hues {
            red: oklch(&hues[0]),
            orange: oklch(&hues[1]),
            yellow: oklch(&hues[2]),
            green: oklch(&hues[3]),
            cyan: oklch(&hues[4]),
            blue: oklch(&hues[5]),
            purple: oklch(&hues[6]),
            magenta: oklch(&hues[7]),
            brown: oklch(&hues[8]),
        },
        semantic: Semantic::default_mapping(),
        syntax: Syntax::gruvbox(),
        slot_map: BTreeMap::new(),
        passthrough: BTreeMap::new(),
        foundations: Foundations::default(),
        extra: BTreeMap::new(),
    }
}

fn names() -> &'static [&'static str] {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        HAND_TUNED
            .iter()
            .map(|p| p.name)
            .chain(WANA.iter().map(|(name, _)| *name))
            .chain(data::SCHEMES.iter().map(|(name, _, _, _)| *name))
            .collect()
    })
}

pub fn preset_names() -> &'static [&'static str] {
    names()
}

pub fn preset(name: &str) -> Option<Palette> {
    if let Some((wana_name, slots)) = WANA.iter().find(|(n, _)| *n == name) {
        return Some(wana(wana_name, slots));
    }
    if let Some(p) = HAND_TUNED.iter().find(|p| p.name == name) {
        return Some(build(
            p.name,
            p.mode,
            p.neutral,
            p.text,
            p.hues,
            p.syntax.clone(),
        ));
    }
    data::SCHEMES
        .iter()
        .find(|(n, _, _, _)| *n == name)
        .map(|(n, mode, slots, hue_slots)| {
            let mode = if *mode == "light" {
                Mode::Light
            } else {
                Mode::Dark
            };
            from_scheme(n, mode, slots, hue_slots)
        })
}

pub fn all_presets() -> Vec<Palette> {
    preset_names().iter().filter_map(|n| preset(n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{in_gamut, oklch_to_linear};
    use crate::export::base16::{base24_slots, base24_yaml};

    /// Nord is not slot-mapped, so this is the derived export it has always had.
    const NORD_BASE24: &str = "\
system: \"base24\"
name: \"Nord\"
author: \"themr studio\"
variant: \"dark\"
base00: \"2e3440\"
base01: \"3b4252\"
base02: \"434c5e\"
base03: \"4c566a\"
base04: \"d8dee9\"
base05: \"e5e9f0\"
base06: \"f2f6fd\"
base07: \"ffffff\"
base08: \"bf616a\"
base09: \"d08770\"
base0A: \"ebcb8b\"
base0B: \"a3be8c\"
base0C: \"88c0d0\"
base0D: \"81a1c1\"
base0E: \"b48ead\"
base0F: \"d08770\"
base10: \"242a36\"
base11: \"1b202b\"
base12: \"d3737c\"
base13: \"ffdf9e\"
base14: \"b6d19f\"
base15: \"9bd3e4\"
base16: \"93b4d4\"
base17: \"c7a0c0\"
";

    #[test]
    fn ships_twenty_six_distinct_presets() {
        let names = preset_names();
        assert_eq!(names.len(), 26);
        let mut sorted = names.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), names.len());
    }

    #[test]
    fn default_preset_exists() {
        assert!(preset(DEFAULT_PRESET).is_some());
    }

    #[test]
    fn the_default_preset_is_wana_dark() {
        let p = preset(DEFAULT_PRESET).unwrap();
        assert_eq!(p.name, "Wana Dark");
        assert_eq!(p.mode, Mode::Dark);
    }

    #[test]
    fn wana_presets_export_all_twenty_four_slots() {
        for (name, table) in WANA {
            let slots = crate::export::base16::base24_slots(&preset(name).unwrap());
            assert_eq!(slots.len(), 24, "{name}");
            for (i, hex) in table.iter().enumerate() {
                let slot = format!("base{i:02X}");
                assert_eq!(slots[i].0, slot.as_str(), "{name}");
                assert_eq!(&slots[i].1, hex, "{name} {slot}");
            }
        }
    }

    #[test]
    fn a_generic_preset_keeps_its_derived_export() {
        let p = preset("Nord").unwrap();
        assert!(p.slot_map.is_empty());
        assert!(p.passthrough.is_empty());
        assert_eq!(base24_yaml(&p), NORD_BASE24);
    }

    fn slot_hex_of(c: Oklch) -> String {
        crate::color::oklch_to_hex(c)
            .trim_start_matches('#')
            .to_string()
    }

    #[test]
    fn faint_stands_off_muted_in_the_wana_presets() {
        for (name, _) in WANA {
            let p = preset(name).unwrap();
            assert_ne!(p.text.faint, p.text.muted, "{name}");
            assert!(in_gamut(oklch_to_linear(p.text.faint), 1e-6), "{name}");
            match p.mode {
                Mode::Dark => assert!(p.text.faint.l < p.text.muted.l, "{name}"),
                Mode::Light => assert!(p.text.faint.l > p.text.muted.l, "{name}"),
            }
        }
    }

    #[test]
    fn magenta_owns_base0e_in_the_shipped_map() {
        let mut p = preset("Wana Dark").unwrap();
        assert_eq!(
            p.slot_map.get("magenta").map(String::as_str),
            Some("base0E")
        );
        assert_eq!(p.slot_map.get("purple"), None);

        p.hues.magenta = Oklch::new(0.62, 0.12, 350.0);
        assert_eq!(base24_slots(&p)[14].1, slot_hex_of(p.hues.magenta));

        p.hues.purple = Oklch::new(0.55, 0.18, 300.0);
        assert_eq!(base24_slots(&p)[14].1, slot_hex_of(p.hues.magenta));
    }

    #[test]
    fn every_preset_token_is_inside_srgb() {
        for p in all_presets() {
            for token in crate::model::flatten(&p) {
                assert!(
                    in_gamut(oklch_to_linear(token.value), 1e-6),
                    "{} {}",
                    p.name,
                    token.key
                );
            }
        }
    }

    #[test]
    fn mode_matches_the_canvas() {
        for p in all_presets() {
            match p.mode {
                Mode::Dark => assert!(p.neutral.bg.l < 0.5, "{}", p.name),
                Mode::Light => assert!(p.neutral.bg.l > 0.5, "{}", p.name),
            }
        }
    }

    #[test]
    fn light_and_dark_both_present() {
        let modes: Vec<Mode> = all_presets().into_iter().map(|p| p.mode).collect();
        assert!(modes.contains(&Mode::Dark));
        assert!(modes.contains(&Mode::Light));
    }
}
