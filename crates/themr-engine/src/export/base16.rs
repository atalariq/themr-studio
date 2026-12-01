//! base16 and base24, the terminal-side interchange formats.

use crate::color::{Oklch, oklch_to_hex};
use crate::import::shift_l;
use crate::model::Palette;

fn hex(o: Oklch) -> String {
    oklch_to_hex(o).trim_start_matches('#').to_string()
}

/// base16 slots. The spec names colours by role, not by hue, so this mapping is
/// a decision: 00-07 is the neutral ramp, 08-0F the hue ring.
///
/// base06 and base07 have no first-class token (they are "light foreground" and
/// "lightest"), so they are derived from body text. overlay and border have no
/// slot at all; base16 simply cannot carry a five-step neutral ramp.
pub fn base16_slots(p: &Palette) -> Vec<(&'static str, String)> {
    let dir = p.mode.direction();
    vec![
        ("base00", hex(p.neutral.bg)),
        ("base01", hex(p.neutral.bg_dim)),
        ("base02", hex(p.neutral.surface)),
        ("base03", hex(p.text.faint)),
        ("base04", hex(p.text.muted)),
        ("base05", hex(p.text.text)),
        ("base06", hex(shift_l(p.text.text, 0.04 * dir))),
        ("base07", hex(shift_l(p.text.text, 0.08 * dir))),
        ("base08", hex(p.hues.red)),
        ("base09", hex(p.hues.orange)),
        ("base0A", hex(p.hues.yellow)),
        ("base0B", hex(p.hues.green)),
        ("base0C", hex(p.hues.cyan)),
        ("base0D", hex(p.hues.blue)),
        ("base0E", hex(p.hues.magenta)),
        ("base0F", hex(p.hues.brown)),
    ]
}

/// base24 adds a darker pair for the canvas and six bright ANSI colours.
pub fn base24_slots(p: &Palette) -> Vec<(&'static str, String)> {
    let dir = p.mode.direction();
    let mut slots = base16_slots(p);
    slots.push(("base10", hex(shift_l(p.neutral.bg, -0.04 * dir))));
    slots.push(("base11", hex(shift_l(p.neutral.bg, -0.08 * dir))));
    slots.push(("base12", hex(shift_l(p.hues.red, 0.06 * dir))));
    slots.push(("base13", hex(shift_l(p.hues.yellow, 0.06 * dir))));
    slots.push(("base14", hex(shift_l(p.hues.green, 0.06 * dir))));
    slots.push(("base15", hex(shift_l(p.hues.cyan, 0.06 * dir))));
    slots.push(("base16", hex(shift_l(p.hues.blue, 0.06 * dir))));
    slots.push(("base17", hex(shift_l(p.hues.magenta, 0.06 * dir))));
    slots
}

fn scheme_yaml(system: &str, p: &Palette, slots: &[(&'static str, String)]) -> String {
    let mut out = String::new();
    out.push_str(&format!("system: \"{system}\"\n"));
    out.push_str(&format!("name: \"{}\"\n", p.name));
    out.push_str("author: \"themr studio\"\n");
    out.push_str(&format!("variant: \"{}\"\n", p.mode.as_str()));
    for (key, value) in slots {
        out.push_str(&format!("{key}: \"{value}\"\n"));
    }
    out
}

pub fn base16_yaml(p: &Palette) -> String {
    let slots = base16_slots(p);
    scheme_yaml("base16", p, &slots)
}

pub fn base24_yaml(p: &Palette) -> String {
    let slots = base24_slots(p);
    scheme_yaml("base24", p, &slots)
}

/// ANSI 16 as a flat hex list: black, six hues, white, then the brights.
pub fn ansi_hex(p: &Palette) -> Vec<String> {
    let dir = p.mode.direction();
    let normal = [
        p.neutral.bg_dim,
        p.hues.red,
        p.hues.green,
        p.hues.yellow,
        p.hues.blue,
        p.hues.magenta,
        p.hues.cyan,
        p.text.muted,
    ];
    let bright_bases = [
        p.hues.red,
        p.hues.green,
        p.hues.yellow,
        p.hues.blue,
        p.hues.magenta,
        p.hues.cyan,
    ];
    let mut out: Vec<String> = normal.iter().map(|c| oklch_to_hex(*c)).collect();
    out.push(oklch_to_hex(p.text.faint));
    out.extend(
        bright_bases
            .iter()
            .map(|c| oklch_to_hex(shift_l(*c, 0.06 * dir))),
    );
    out.push(oklch_to_hex(p.text.text));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::hex_to_oklch;
    use crate::presets::preset;

    fn is_hex(s: &str) -> bool {
        s.len() == 6 && s.chars().all(|c| c.is_ascii_hexdigit())
    }

    #[test]
    fn base16_fills_every_slot_with_a_valid_hex() {
        let p = preset("Wana Dark").unwrap();
        let slots = base16_slots(&p);
        assert_eq!(slots.len(), 16);
        assert!(slots.iter().all(|(_, v)| is_hex(v)));
    }

    #[test]
    fn puts_the_canvas_in_base00_and_body_text_in_base05() {
        let p = preset("Wana Dark").unwrap();
        let slots = base16_slots(&p);
        assert_eq!(slots[0].1, hex(p.neutral.bg));
        assert_eq!(slots[5].1, hex(p.text.text));
        assert_eq!(slots[3].1, hex(p.text.faint));
    }

    #[test]
    fn emits_a_scheme_header() {
        let p = preset("Wana Dark").unwrap();
        let yaml = base16_yaml(&p);
        assert!(yaml.contains("system: \"base16\""));
        assert!(yaml.contains("variant: \"dark\""));
        assert_eq!(yaml.lines().filter(|l| l.starts_with("base")).count(), 16);
    }

    #[test]
    fn base24_adds_eight_slots() {
        let p = preset("Wana Dark").unwrap();
        let slots = base24_slots(&p);
        assert_eq!(slots.len(), 24);
        assert!(is_hex(&slots[16].1));
        assert!(is_hex(&slots[23].1));
    }

    #[test]
    fn keeps_brights_lighter_than_normal_in_dark_mode() {
        let p = preset("Wana Dark").unwrap();
        let slots = base24_slots(&p);
        let find = |key: &str| slots.iter().find(|(k, _)| *k == key).unwrap().1.clone();
        let normal = hex_to_oklch(&find("base08")).l;
        let bright = hex_to_oklch(&find("base12")).l;
        assert!(bright > normal);
    }

    #[test]
    fn base24_yaml_has_twenty_four_slots() {
        let p = preset("Wana Dark").unwrap();
        assert_eq!(
            base24_yaml(&p)
                .lines()
                .filter(|l| l.starts_with("base"))
                .count(),
            24
        );
    }

    #[test]
    fn ansi_list_has_sixteen_entries() {
        let p = preset("Wana Dark").unwrap();
        let ansi = ansi_hex(&p);
        assert_eq!(ansi.len(), 16);
        assert!(ansi.iter().all(|h| h.starts_with('#')));
    }
}
