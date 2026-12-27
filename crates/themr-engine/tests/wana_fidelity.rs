//! Wana is a slot-mapped scheme: its `slot_map:` block names the exact base
//! slot behind each token, so an imported Wana file must export unchanged.
//!
//! The values are a frozen third-party-style fixture, not the shipped Wana
//! presets, which are authored in OKLCH and carry no slot map.

use themr_engine::color::oklch_to_hex;
use themr_engine::export::base16::{base16_yaml, base24_slots, base24_yaml};
use themr_engine::import::import_scheme;
use themr_engine::model::{Mode, Palette};

const WANA_DARK: [(&str, &str); 24] = [
    ("base00", "282828"),
    ("base01", "32302f"),
    ("base02", "3c3836"),
    ("base03", "a89984"),
    ("base04", "bdae93"),
    ("base05", "ebdbb2"),
    ("base06", "f2e5bc"),
    ("base07", "fbf1c7"),
    ("base08", "fe8b89"),
    ("base09", "eeb562"),
    ("base0A", "fabd2f"),
    ("base0B", "7abb87"),
    ("base0C", "8ec07c"),
    ("base0D", "80b7f0"),
    ("base0E", "d3869b"),
    ("base0F", "bb8e6e"),
    ("base10", "1d2021"),
    ("base11", "161616"),
    ("base12", "ffa09d"),
    ("base13", "ffd636"),
    ("base14", "8dd69c"),
    ("base15", "a3dc8f"),
    ("base16", "93d1ff"),
    ("base17", "f39bb3"),
];

const SLOT_MAP: &str = "\
slot_map:
  bg: base00
  bg_dim: base10
  surface: base01
  overlay: base02
  text: base05
  muted: base03
  red: base08
  orange: base09
  yellow: base0A
  green: base0B
  cyan: base0C
  blue: base0D
  magenta: base0E
  brown: base0F
";

fn wana_yaml(with_map: bool) -> String {
    let mut out = String::from(
        "system: \"base24\"\nname: \"Wana Dark\"\nauthor: \"themr studio\"\nvariant: \"dark\"\n",
    );
    for (slot, hex) in WANA_DARK {
        out.push_str(&format!("{slot}: \"{hex}\"\n"));
    }
    if with_map {
        out.push_str(SLOT_MAP);
    }
    out
}

fn hex_of(p: &Palette, role: &str) -> String {
    let token = match role {
        "bg" => p.neutral.bg,
        "bg_dim" => p.neutral.bg_dim,
        "surface" => p.neutral.surface,
        "overlay" => p.neutral.overlay,
        "muted" => p.text.muted,
        "text" => p.text.text,
        other => panic!("unknown role {other}"),
    };
    oklch_to_hex(token).trim_start_matches('#').to_string()
}

fn wana() -> Palette {
    import_scheme(&wana_yaml(true), Some("Wana Dark")).expect("wana imports")
}

#[test]
fn slot_mapped_import_exports_every_slot_exactly() {
    let yaml = base24_yaml(&wana());
    let wrong: Vec<String> = WANA_DARK
        .iter()
        .filter(|(slot, hex)| !yaml.lines().any(|l| l == format!("  {slot}: \"{hex}\"")))
        .map(|(slot, hex)| {
            let got = yaml
                .lines()
                .find(|l| l.trim_start().starts_with(&format!("{slot}:")))
                .unwrap_or("<missing>");
            format!("{slot}: want {hex}, got {got}")
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} slots differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn the_map_moves_surface_and_overlay_off_the_generic_slots() {
    let p = wana();
    assert_eq!(hex_of(&p, "bg"), "282828");
    assert_eq!(hex_of(&p, "bg_dim"), "1d2021");
    assert_eq!(hex_of(&p, "surface"), "32302f");
    assert_eq!(hex_of(&p, "overlay"), "3c3836");
    assert_eq!(hex_of(&p, "muted"), "a89984");
    assert_eq!(hex_of(&p, "text"), "ebdbb2");
    assert_eq!(p.mode, Mode::Dark);
}

#[test]
fn the_unmapped_slots_ride_along_as_passthrough() {
    let p = wana();
    assert_eq!(p.passthrough.len(), 10, "{:?}", p.passthrough);
    assert_eq!(
        p.passthrough.get("base06").map(String::as_str),
        Some("f2e5bc")
    );
    assert_eq!(
        p.passthrough.get("base11").map(String::as_str),
        Some("161616")
    );
    assert!(!p.passthrough.contains_key("base00"));
}

#[test]
fn the_slot_map_survives_import() {
    let p = wana();
    assert_eq!(p.slot_map.len(), 14);
    assert_eq!(p.slot_map.get("bg_dim").map(String::as_str), Some("base10"));
    assert_eq!(
        p.slot_map.get("magenta").map(String::as_str),
        Some("base0E")
    );
    assert_eq!(p.slot_map.get("purple"), None);
}

#[test]
fn the_base24_export_carries_the_slot_map_back() {
    let first = wana();
    let yaml = base24_yaml(&first);
    assert!(yaml.contains("slot_map:\n"), "{yaml}");
    let back = import_scheme(&yaml, Some("Wana Dark")).expect("re-imports");
    assert_eq!(back.slot_map, first.slot_map);
    assert_eq!(back.passthrough, first.passthrough);
    assert_eq!(base24_slots(&back), base24_slots(&first));
    assert_eq!(base24_yaml(&back), yaml);
}

#[test]
fn base16_carries_no_slot_map() {
    let yaml = base16_yaml(&wana());
    assert!(!yaml.contains("slot_map"), "{yaml}");
    assert_eq!(yaml.lines().filter(|l| l.starts_with("  base")).count(), 16);
}

#[test]
fn a_scheme_without_a_map_keeps_the_generic_reading() {
    let p = import_scheme(&wana_yaml(false), Some("Wana Dark")).expect("imports");
    assert!(p.slot_map.is_empty());
    assert_eq!(
        p.passthrough.len(),
        10,
        "06, 07 and 10-17 keep the file's values"
    );
    assert_eq!(hex_of(&p, "bg_dim"), "32302f");
    assert_eq!(hex_of(&p, "surface"), "3c3836");
    assert_eq!(hex_of(&p, "muted"), "bdae93");
}
