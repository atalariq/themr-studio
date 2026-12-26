//! Deterministic N-way OKLCH palette fusion (2..=6 sources).
//!
//! Blends lightness and chroma via weighted arithmetic mean, hue via
//! chroma-weighted circular mean with an achromatic guard, clamps back into
//! sRGB gamut, and optionally applies contrast fixes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::checks::{Fix, apply_fix, audit};
use crate::color::{Oklch, in_gamut, max_chroma, oklch_to_linear};
use crate::map::primitive_keys;
use crate::model::{Hues, Mode, Neutral, Palette, PrimitiveKey, Text};

/// Chroma below this threshold is effectively grey; preserve the dominant
/// source's hue instead of spinning on numerical noise.
const ACHROMATIC_CHROMA: f64 = 0.005;

/// Bounded iteration limit for auto-fit contrast so fusion always terminates.
const MAX_AUTO_FIT_STEPS: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FusionError(pub String);

impl fmt::Display for FusionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FusionError {}

#[derive(Clone, Debug, PartialEq)]
pub struct FusionSource {
    pub palette: Palette,
    pub weight: f64,
    pub neutrals_weight: Option<f64>,
    pub text_weight: Option<f64>,
    pub accents_weight: Option<f64>,
}

impl FusionSource {
    pub fn new(palette: Palette, weight: f64) -> Self {
        Self {
            palette,
            weight,
            neutrals_weight: None,
            text_weight: None,
            accents_weight: None,
        }
    }

    fn weight_for(&self, key: PrimitiveKey) -> f64 {
        match key {
            PrimitiveKey::Neutral(_) => self.neutrals_weight.unwrap_or(self.weight),
            PrimitiveKey::Text(_) => self.text_weight.unwrap_or(self.weight),
            PrimitiveKey::Hue(_) => self.accents_weight.unwrap_or(self.weight),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FusionSpec {
    pub name: String,
    pub sources: Vec<FusionSource>,
    pub locks: BTreeMap<PrimitiveKey, usize>,
    pub foundations_from: usize,
    pub mappings_from: usize,
    pub auto_fit_contrast: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FusionOutcome {
    pub palette: Palette,
    pub warnings: Vec<String>,
    pub clamped_primitives: Vec<PrimitiveKey>,
    pub auto_fixed_checks: Vec<String>,
}

fn validate_weight(label: &str, w: f64) -> Result<(), FusionError> {
    if !w.is_finite() || w < 0.0 {
        return Err(FusionError(format!(
            "invalid weight for {label}: must be finite and >= 0"
        )));
    }
    Ok(())
}

fn clamp_gamut(c: Oklch) -> (Oklch, bool) {
    if in_gamut(oklch_to_linear(c), 1e-6) {
        return (c, false);
    }
    let max_c = max_chroma(c.l, c.h, 1e-4);
    let clamped = (max_c - 1e-4).max(0.0);
    (Oklch::new(c.l, clamped, c.h), true)
}

fn blend_oklch(samples: &[(Oklch, f64)]) -> Oklch {
    let total_w: f64 = samples.iter().map(|(_, w)| *w).sum();
    let l = samples.iter().map(|(c, w)| c.l * w).sum::<f64>() / total_w;
    let c = samples.iter().map(|(c, w)| c.c * w).sum::<f64>() / total_w;

    // Dominant source by weight (deterministic tie-break: first index).
    let dominant_hue = samples
        .iter()
        .enumerate()
        .max_by(|(ia, (_, wa)), (ib, (_, wb))| wa.total_cmp(wb).then_with(|| ib.cmp(ia)))
        .map(|(_, (col, _))| col.h)
        .unwrap_or(0.0);

    let h = if c < ACHROMATIC_CHROMA {
        dominant_hue
    } else {
        // Weight angles by source weight * chroma so near-grey inputs do not
        // pull the hue of chromatic inputs.
        let mut sin_sum = 0.0;
        let mut cos_sum = 0.0;
        for &(col, w) in samples {
            let rad = col.h.to_radians();
            let cw = w * col.c;
            sin_sum += cw * rad.sin();
            cos_sum += cw * rad.cos();
        }
        if sin_sum.hypot(cos_sum) > 1e-9 {
            sin_sum.atan2(cos_sum).to_degrees().rem_euclid(360.0)
        } else {
            // Antipodal hues cancel out; fall back to weight-only circular mean,
            // then dominant source hue.
            let mut s2 = 0.0;
            let mut c2 = 0.0;
            for &(col, w) in samples {
                let rad = col.h.to_radians();
                s2 += w * rad.sin();
                c2 += w * rad.cos();
            }
            if s2.hypot(c2) > 1e-9 {
                s2.atan2(c2).to_degrees().rem_euclid(360.0)
            } else {
                dominant_hue
            }
        }
    };

    Oklch::new(l.clamp(0.0, 1.0), c.max(0.0), h.rem_euclid(360.0))
}

/// Fuse 2..=6 source palettes in OKLCH space according to `spec`.
pub fn fuse(spec: &FusionSpec) -> Result<FusionOutcome, FusionError> {
    let n = spec.sources.len();
    if !(2..=6).contains(&n) {
        return Err(FusionError(format!(
            "fusion requires between 2 and 6 sources, got {n}"
        )));
    }
    if spec.foundations_from >= n {
        return Err(FusionError(format!(
            "foundations_from index {} out of range (0..{n})",
            spec.foundations_from
        )));
    }
    if spec.mappings_from >= n {
        return Err(FusionError(format!(
            "mappings_from index {} out of range (0..{n})",
            spec.mappings_from
        )));
    }
    for (key, &idx) in &spec.locks {
        if idx >= n {
            return Err(FusionError(format!(
                "lock for {} points to source index {idx}, out of range (0..{n})",
                key.as_str()
            )));
        }
    }
    for (i, src) in spec.sources.iter().enumerate() {
        validate_weight(&format!("source {i}"), src.weight)?;
        if let Some(w) = src.neutrals_weight {
            validate_weight(&format!("source {i} neutrals"), w)?;
        }
        if let Some(w) = src.text_weight {
            validate_weight(&format!("source {i} text"), w)?;
        }
        if let Some(w) = src.accents_weight {
            validate_weight(&format!("source {i} accents"), w)?;
        }
    }

    let mut warnings = Vec::new();
    let mut clamped_set = BTreeSet::new();

    // Warn when dark and light neutrals are both contributing non-zero weight.
    let mut has_dark_neutral = false;
    let mut has_light_neutral = false;
    for src in &spec.sources {
        let nw = src.neutrals_weight.unwrap_or(src.weight);
        if nw > 0.0 {
            if src.palette.neutral.bg.l < 0.5 {
                has_dark_neutral = true;
            } else {
                has_light_neutral = true;
            }
        }
    }
    if has_dark_neutral && has_light_neutral {
        warnings.push(
            "Mixing dark and light neutrals can produce mid-tone backgrounds with weak contrast."
                .to_string(),
        );
    }

    // Start from an initialized neutral/text/hue shell and populate every key.
    let zero = Oklch::new(0.0, 0.0, 0.0);
    let mut palette = Palette {
        name: if spec.name.trim().is_empty() {
            spec.sources
                .iter()
                .map(|s| s.palette.name.as_str())
                .collect::<Vec<_>>()
                .join(" + ")
        } else {
            spec.name.trim().to_string()
        },
        mode: Mode::Dark,
        neutral: Neutral {
            bg: zero,
            bg_dim: zero,
            surface: zero,
            overlay: zero,
            border: zero,
        },
        text: Text {
            text: zero,
            muted: zero,
            faint: zero,
        },
        hues: Hues {
            red: zero,
            orange: zero,
            yellow: zero,
            green: zero,
            cyan: zero,
            blue: zero,
            purple: zero,
            magenta: zero,
            brown: zero,
        },
        semantic: spec.sources[spec.mappings_from].palette.semantic.clone(),
        syntax: spec.sources[spec.mappings_from].palette.syntax.clone(),
        // Clear stale slot maps / passthrough so base16/base24 export reflects fused colours.
        slot_map: BTreeMap::new(),
        passthrough: BTreeMap::new(),
        foundations: spec.sources[spec.foundations_from]
            .palette
            .foundations
            .clone(),
        extra: BTreeMap::new(),
    };

    for key in primitive_keys() {
        let raw = if let Some(&locked_idx) = spec.locks.get(&key) {
            spec.sources[locked_idx].palette.primitive(key)
        } else {
            let samples: Vec<(Oklch, f64)> = spec
                .sources
                .iter()
                .map(|s| (s.palette.primitive(key), s.weight_for(key)))
                .filter(|(_, w)| *w > 0.0)
                .collect();
            if samples.is_empty() {
                return Err(FusionError(format!(
                    "total weight for {} is zero; at least one source must have weight > 0",
                    key.as_str()
                )));
            }
            blend_oklch(&samples)
        };
        let (clamped, was_clamped) = clamp_gamut(raw);
        if was_clamped {
            clamped_set.insert(key);
        }
        palette.set_primitive(key, clamped);
    }

    palette.mode = if palette.neutral.bg.l < 0.5 {
        Mode::Dark
    } else {
        Mode::Light
    };

    let mut auto_fixed_checks = Vec::new();
    let mut fixed_seen = BTreeSet::new();

    if spec.auto_fit_contrast {
        let mut applied_moves: BTreeSet<(String, i64)> = BTreeSet::new();
        for _ in 0..MAX_AUTO_FIT_STEPS {
            let report = audit(&palette);
            if report.failures() == 0 {
                break;
            }
            let mut progressed = false;

            // Gamut issues first so lightness fits operate inside sRGB.
            if let Some(issue) = report.gamut.first() {
                apply_fix(&mut palette, issue.fix);
                clamped_set.insert(issue.key);
                progressed = true;
            } else {
                for check in &report.contrast {
                    if check.pass() {
                        continue;
                    }
                    let Some(fix) = check.fix else {
                        continue;
                    };
                    let (Fix::MoveLightness { key, to, .. } | Fix::ClampChroma { key, to }) = fix;
                    if spec.locks.contains_key(&key) {
                        continue;
                    }
                    let bucket = (to * 100_000.0).round() as i64;
                    if !applied_moves.insert((check.name.clone(), bucket)) {
                        continue;
                    }
                    apply_fix(&mut palette, fix);
                    let moved = palette.primitive(key);
                    let (clamped, was_clamped) = clamp_gamut(moved);
                    if was_clamped {
                        palette.set_primitive(key, clamped);
                        clamped_set.insert(key);
                    }
                    if fixed_seen.insert(check.name.clone()) {
                        auto_fixed_checks.push(check.name.clone());
                    }
                    progressed = true;
                    break;
                }
            }

            if !progressed {
                break;
            }
        }

        let after = audit(&palette);
        if after.failures() > 0 {
            warnings.push(format!(
                "Auto-fit could not resolve {} remaining check(s) (unreachable contrast floor or locked primitive).",
                after.failures()
            ));
        }
    }

    Ok(FusionOutcome {
        palette,
        warnings,
        clamped_primitives: clamped_set.into_iter().collect(),
        auto_fixed_checks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::delta_e;
    use crate::model::{HueKey, NeutralKey, TextKey};
    use crate::presets::preset;

    #[test]
    fn rejects_invalid_source_counts_and_indices() {
        let a = preset("Wana Dark").unwrap();
        let err = fuse(&FusionSpec {
            name: "Bad".into(),
            sources: vec![FusionSource::new(a.clone(), 1.0)],
            locks: BTreeMap::new(),
            foundations_from: 0,
            mappings_from: 0,
            auto_fit_contrast: false,
        });
        assert!(err.is_err());

        let seven: Vec<_> = (0..7).map(|_| FusionSource::new(a.clone(), 1.0)).collect();
        assert!(
            fuse(&FusionSpec {
                name: "TooMany".into(),
                sources: seven,
                locks: BTreeMap::new(),
                foundations_from: 0,
                mappings_from: 0,
                auto_fit_contrast: false,
            })
            .is_err()
        );
    }

    #[test]
    fn fusion_is_deterministic_and_clears_slot_map() {
        let mut a = preset("Wana Dark").unwrap();
        a.slot_map.insert("bg".into(), "base00".into());
        a.passthrough.insert("base11".into(), "161616".into());
        let b = preset("Nord").unwrap();
        assert!(!a.slot_map.is_empty());
        let spec = FusionSpec {
            name: "Wana Nord".into(),
            sources: vec![FusionSource::new(a, 0.6), FusionSource::new(b, 0.4)],
            locks: BTreeMap::new(),
            foundations_from: 0,
            mappings_from: 1,
            auto_fit_contrast: false,
        };
        let r1 = fuse(&spec).unwrap();
        let r2 = fuse(&spec).unwrap();
        assert_eq!(r1, r2);
        assert!(r1.palette.slot_map.is_empty());
        assert!(r1.palette.passthrough.is_empty());
        assert_eq!(r1.palette.name, "Wana Nord");
        assert_eq!(r1.palette.mode, Mode::Dark);
    }

    #[test]
    fn blends_three_and_four_sources_with_per_layer_weights_and_locks() {
        let a = preset("Wana Dark").unwrap();
        let b = preset("Nord").unwrap();
        let c = preset("Everforest Dark").unwrap();
        let d = preset("Gruvbox Dark").unwrap();

        let mut s0 = FusionSource::new(a.clone(), 1.0);
        s0.neutrals_weight = Some(1.0);
        s0.text_weight = Some(0.0);
        s0.accents_weight = Some(0.25);

        let mut s1 = FusionSource::new(b.clone(), 1.0);
        s1.neutrals_weight = Some(0.0);
        s1.text_weight = Some(1.0);
        s1.accents_weight = Some(0.25);

        let mut s2 = FusionSource::new(c.clone(), 1.0);
        s2.neutrals_weight = Some(0.0);
        s2.text_weight = Some(0.0);
        s2.accents_weight = Some(0.25);

        let mut s3 = FusionSource::new(d.clone(), 1.0);
        s3.neutrals_weight = Some(0.0);
        s3.text_weight = Some(0.0);
        s3.accents_weight = Some(0.25);

        let mut locks = BTreeMap::new();
        locks.insert(PrimitiveKey::Hue(HueKey::Red), 3);

        let out = fuse(&FusionSpec {
            name: "Four Way".into(),
            sources: vec![s0, s1, s2, s3],
            locks,
            foundations_from: 0,
            mappings_from: 2,
            auto_fit_contrast: false,
        })
        .unwrap();

        // Neutrals come 100% from source 0, text 100% from source 1, red locked to source 3.
        assert!(delta_e(out.palette.neutral.bg, a.neutral.bg) < 1e-6);
        assert!(delta_e(out.palette.text.text, b.text.text) < 1e-6);
        assert!(delta_e(out.palette.hues.red, d.hues.red) < 1e-6);
        assert_eq!(out.palette.semantic, c.semantic);
        assert_eq!(out.palette.syntax, c.syntax);
    }

    #[test]
    fn circular_hue_mean_takes_shortest_arc_across_zero() {
        let a = Oklch::new(0.65, 0.12, 350.0);
        let b = Oklch::new(0.65, 0.12, 10.0);
        let blended = blend_oklch(&[(a, 0.5), (b, 0.5)]);
        let dist_to_zero = blended.h.min(360.0 - blended.h);
        assert!(dist_to_zero < 1e-6, "expected hue ~0, got {}", blended.h);
    }

    #[test]
    fn achromatic_guard_preserves_dominant_hue_for_greys() {
        let a = Oklch::new(0.25, 0.001, 220.0);
        let b = Oklch::new(0.30, 0.002, 40.0);
        let blended = blend_oklch(&[(a, 0.7), (b, 0.3)]);
        assert!((blended.h - 220.0).abs() < 1e-6, "got {}", blended.h);
    }

    #[test]
    fn clamps_out_of_gamut_blends_into_srgb() {
        let mut a = preset("Wana Dark").unwrap();
        let mut b = preset("Nord").unwrap();
        a.hues.orange = Oklch::new(0.54, 0.25, 68.5);
        b.hues.orange = Oklch::new(0.54, 0.25, 68.5);
        let out = fuse(&FusionSpec {
            name: "Clamped".into(),
            sources: vec![FusionSource::new(a, 0.5), FusionSource::new(b, 0.5)],
            locks: BTreeMap::new(),
            foundations_from: 0,
            mappings_from: 0,
            auto_fit_contrast: false,
        })
        .unwrap();
        assert!(
            out.clamped_primitives
                .contains(&PrimitiveKey::Hue(HueKey::Orange))
        );
        assert!(audit(&out.palette).gamut.is_empty());
    }

    #[test]
    fn warns_when_mixing_dark_and_light_neutrals() {
        let dark = preset("Wana Dark").unwrap();
        let light = preset("Wana Light").unwrap();
        let out = fuse(&FusionSpec {
            name: "Twilight".into(),
            sources: vec![FusionSource::new(dark, 0.5), FusionSource::new(light, 0.5)],
            locks: BTreeMap::new(),
            foundations_from: 0,
            mappings_from: 0,
            auto_fit_contrast: false,
        })
        .unwrap();
        assert!(
            out.warnings
                .iter()
                .any(|w| w.contains("dark and light neutrals")),
            "{:?}",
            out.warnings
        );
    }

    #[test]
    fn auto_fit_contrast_fixes_failing_checks_deterministically() {
        let mut a = preset("Wana Dark").unwrap();
        let mut b = preset("Everforest Dark").unwrap();
        // Flatten text and green onto dark background so contrast fails before auto-fit.
        a.text.text = Oklch::new(0.32, 0.01, 80.0);
        b.text.text = Oklch::new(0.34, 0.01, 80.0);
        a.hues.green = Oklch::new(0.35, 0.09, 145.0);
        b.hues.green = Oklch::new(0.35, 0.09, 145.0);

        let spec = FusionSpec {
            name: "AutoFit".into(),
            sources: vec![FusionSource::new(a, 0.5), FusionSource::new(b, 0.5)],
            locks: BTreeMap::new(),
            foundations_from: 0,
            mappings_from: 0,
            auto_fit_contrast: true,
        };
        let r1 = fuse(&spec).unwrap();
        let r2 = fuse(&spec).unwrap();
        assert_eq!(r1, r2);
        assert!(!r1.auto_fixed_checks.is_empty());
        assert_eq!(audit(&r1.palette).failures(), 0);
        assert_eq!(r1.palette.mode, Mode::Dark);
        assert!(r1.palette.text.get(TextKey::Text).l > 0.7);
        assert!(r1.palette.neutral.get(NeutralKey::Bg).l < 0.5);
    }
}
