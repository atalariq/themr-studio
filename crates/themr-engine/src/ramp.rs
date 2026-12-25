//! Tonal ramps: one hue at many lightness steps, the way Material 3 builds its
//! tonal palettes and Flexoki its 50–950 scales. Deterministic maths the owner
//! picks from; it never edits a palette on its own.
//!
//! Tone here is OKLCH lightness × 100. M3's tone is CIE L*, so the same number
//! is close but not identical; the ramp keeps one colour space throughout.

use crate::color::{Oklch, contrast, max_chroma, oklch_to_hex};

/// The stops Material 3 names, plus the two Flexoki-style near-ends.
pub const TONES: [u8; 15] = [0, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 98, 99, 100];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChromaPolicy {
    /// The same chroma at every tone, clamped where the gamut is narrower.
    Fixed(f64),
    /// A share of the widest chroma the gamut allows at each tone (0 to 1).
    ShareOfMax(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RampStop {
    pub tone: u8,
    pub color: Oklch,
    pub hex: String,
    /// True when the policy asked for more chroma than the gamut has here.
    pub clamped: bool,
}

pub fn ramp(h: f64, policy: ChromaPolicy, tones: &[u8]) -> Vec<RampStop> {
    tones
        .iter()
        .map(|&tone| {
            let l = f64::from(tone.min(100)) / 100.0;
            let ceiling = if tone == 0 || tone >= 100 {
                0.0
            } else {
                max_chroma(l, h, 1e-4)
            };
            let (want, clamped) = match policy {
                ChromaPolicy::Fixed(c) => {
                    let c = c.max(0.0);
                    (c.min(ceiling), c > ceiling + 1e-9)
                }
                ChromaPolicy::ShareOfMax(share) => (ceiling * share.clamp(0.0, 1.0), false),
            };
            let color = Oklch::new(l, want, h);
            RampStop {
                tone,
                color,
                hex: oklch_to_hex(color),
                clamped,
            }
        })
        .collect()
}

/// WCAG ratio of each stop against a background, for "which tone reads on bg".
pub fn contrasts(stops: &[RampStop], bg: Oklch) -> Vec<f64> {
    stops.iter().map(|s| contrast(s.color, bg)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{in_gamut, oklch_to_linear};

    #[test]
    fn every_stop_is_displayable_and_keeps_the_hue() {
        for policy in [ChromaPolicy::Fixed(0.2), ChromaPolicy::ShareOfMax(1.0)] {
            for stop in ramp(145.0, policy, &TONES) {
                assert!(in_gamut(oklch_to_linear(stop.color), 1e-6), "{stop:?}");
                assert_eq!(stop.color.h, 145.0);
                assert!((stop.color.l * 100.0 - f64::from(stop.tone)).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn fixed_chroma_reports_where_the_gamut_cuts_it() {
        let stops = ramp(250.0, ChromaPolicy::Fixed(0.12), &TONES);
        let mid = stops.iter().find(|s| s.tone == 50).unwrap();
        assert!(!mid.clamped);
        assert!((mid.color.c - 0.12).abs() < 1e-9);
        let light = stops.iter().find(|s| s.tone == 98).unwrap();
        assert!(light.clamped);
        assert!(light.color.c < 0.12);
    }

    #[test]
    fn the_ends_are_black_and_white() {
        let stops = ramp(30.0, ChromaPolicy::ShareOfMax(1.0), &[0, 100]);
        assert_eq!(stops[0].hex, "#000000");
        assert_eq!(stops[1].hex, "#ffffff");
    }

    #[test]
    fn lighter_tones_contrast_more_against_a_dark_bg() {
        let stops = ramp(90.0, ChromaPolicy::ShareOfMax(0.6), &[40, 80]);
        let r = contrasts(&stops, Oklch::new(0.25, 0.0, 0.0));
        assert!(r[1] > r[0]);
    }
}
