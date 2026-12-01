//! Curated starter palettes.
//!
//! Each is one reading of an existing scheme mapped onto this token model, not a
//! byte-for-byte extraction: the hue names are ours, the hex values are theirs.
//! Seven are hand-tuned and predate the catalogue; the rest are built from
//! upstream base16 slots pinned in `presets_data.rs` and documented in
//! `LICENSES.md`. Treat them as a place to start, then edit.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::color::{Oklch, hex_to_oklch};
use crate::import::shift_l;
use crate::model::{Hues, Mode, Neutral, Palette, Semantic, Syntax, Text};

mod data {
    include!("presets_data.rs");
}

pub const DEFAULT_PRESET: &str = "Wana Dark";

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
        name: "Wana Dark",
        mode: Mode::Dark,
        neutral: ["282828", "161310", "32302f", "3c3836", "4b4644"],
        text: ["ebdbb2", "a89984", "7d7167"],
        hues: [
            "fe8b89", "eeb562", "fabd2f", "7abb87", "8ec07c", "80b7f0", "d3869b", "d3869b",
            "bb8e6e",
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
    }
}

fn names() -> &'static [&'static str] {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        HAND_TUNED
            .iter()
            .map(|p| p.name)
            .chain(data::SCHEMES.iter().map(|(name, _, _, _)| *name))
            .collect()
    })
}

pub fn preset_names() -> &'static [&'static str] {
    names()
}

pub fn preset(name: &str) -> Option<Palette> {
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

    #[test]
    fn ships_twenty_five_distinct_presets() {
        let names = preset_names();
        assert_eq!(names.len(), 25);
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
