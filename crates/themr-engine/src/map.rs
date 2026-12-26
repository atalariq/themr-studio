//! Geometry for the OKLCH map: where each primitive sits, how far the gamut
//! reaches at a hue, and how far a palette is from a reference.

use serde::{Deserialize, Serialize};

use crate::color::{Oklch, delta_e, max_chroma, oklch_to_hex};
use crate::model::{HueKey, NeutralKey, Palette, PrimitiveKey, TextKey};

/// Which band of the palette a point belongs to; the map styles them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    Neutral,
    Text,
    Hue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapPoint {
    pub key: PrimitiveKey,
    pub group: Group,
    pub color: Oklch,
    pub hex: String,
}

/// Every primitive in editor order: neutrals, text, then hues.
pub fn primitive_keys() -> Vec<PrimitiveKey> {
    NeutralKey::ALL
        .iter()
        .map(|k| PrimitiveKey::Neutral(*k))
        .chain(TextKey::ALL.iter().map(|k| PrimitiveKey::Text(*k)))
        .chain(HueKey::ALL.iter().map(|k| PrimitiveKey::Hue(*k)))
        .collect()
}

pub fn points(palette: &Palette) -> Vec<MapPoint> {
    primitive_keys()
        .into_iter()
        .map(|key| {
            let color = palette.primitive(key);
            let group = match key {
                PrimitiveKey::Neutral(_) => Group::Neutral,
                PrimitiveKey::Text(_) => Group::Text,
                PrimitiveKey::Hue(_) => Group::Hue,
            };
            MapPoint {
                key,
                group,
                color,
                hex: oklch_to_hex(color),
            }
        })
        .collect()
}

/// The sRGB chroma ceiling at hue `h`, sampled at `steps + 1` lightness values
/// from 0 to 1, as `(l, c)` pairs.
pub fn gamut_outline(h: f64, steps: usize) -> Vec<(f64, f64)> {
    let steps = steps.max(1);
    (0..=steps)
        .map(|i| {
            let l = i as f64 / steps as f64;
            // Black and white have no chroma; the bisection's gamut tolerance
            // would otherwise report a sliver at the two ends.
            let c = if i == 0 || i == steps {
                0.0
            } else {
                max_chroma(l, h, 1e-4)
            };
            (l, c)
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Delta {
    pub key: PrimitiveKey,
    pub d: f64,
    pub dl: f64,
    pub dc: f64,
}

/// Per-primitive distance from `palette` to `reference`, with the signed
/// lightness and chroma parts so the map can say "lighter" or "louder".
pub fn deltas(palette: &Palette, reference: &Palette) -> Vec<Delta> {
    primitive_keys()
        .into_iter()
        .map(|key| {
            let a = palette.primitive(key);
            let b = reference.primitive(key);
            Delta {
                key,
                d: delta_e(a, b),
                dl: a.l - b.l,
                dc: a.c - b.c,
            }
        })
        .collect()
}

/// Mean distance over all primitives; one number for "how close is this".
pub fn mean_delta(palette: &Palette, reference: &Palette) -> f64 {
    let ds = deltas(palette, reference);
    ds.iter().map(|d| d.d).sum::<f64>() / ds.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::preset;

    #[test]
    fn every_primitive_is_a_point_and_round_trips_through_hex() {
        let p = preset("Everforest Dark").unwrap();
        let pts = points(&p);
        assert_eq!(pts.len(), 17);
        for pt in &pts {
            assert_eq!(pt.hex, oklch_to_hex(p.primitive(pt.key)));
        }
        assert_eq!(pts.iter().filter(|p| p.group == Group::Hue).count(), 9);
    }

    #[test]
    fn the_outline_starts_and_ends_at_zero_chroma_and_peaks_between() {
        let line = gamut_outline(250.0, 20);
        assert_eq!(line.len(), 21);
        assert_eq!(line[0].1, 0.0);
        assert_eq!(line[20].1, 0.0);
        assert!(line.iter().any(|(_, c)| *c > 0.1));
    }

    #[test]
    fn a_palette_is_zero_from_itself_and_positive_from_another() {
        let a = preset("Wana Dark").unwrap();
        let b = preset("Everforest Dark").unwrap();
        assert!(mean_delta(&a, &a) < 1e-12);
        assert!(mean_delta(&a, &b) > 0.0);
        let bg = deltas(&a, &b)
            .into_iter()
            .find(|d| d.key == PrimitiveKey::Neutral(NeutralKey::Bg))
            .unwrap();
        assert!(bg.dl < 0.0, "Wana's bg is darker than Everforest's");
    }
}
