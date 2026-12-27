//! Checks with numbers attached. Every failing row can produce a concrete fix,
//! which is the difference between an audit and a warning.

use crate::color::{
    Oklch, contrast, fit_lightness, in_gamut, max_chroma, oklch_to_linear, wcag_grade,
};
use crate::map::primitive_keys;
use crate::model::{
    LadderStep, NeutralKey, Palette, PrimitiveKey, SemanticKey, SyntaxKey, TextKey, ladder_steps,
    semantic_role, syntax_role, text_role,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fix {
    /// The colour is outside sRGB; pull chroma down to this value.
    ClampChroma { key: PrimitiveKey, to: f64 },
    /// Contrast misses its floor; move this primitive's lightness to `to`.
    /// `chroma` only drops when sRGB cannot hold the current one there.
    MoveLightness {
        key: PrimitiveKey,
        to: f64,
        chroma: f64,
        ratio: f64,
    },
}

impl Fix {
    pub const fn key(self) -> PrimitiveKey {
        match self {
            Fix::ClampChroma { key, .. } | Fix::MoveLightness { key, .. } => key,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ContrastCheck {
    pub name: String,
    pub layer: &'static str,
    pub role: &'static str,
    pub fg: Oklch,
    pub bg: Oklch,
    pub bg_name: &'static str,
    pub floor: f64,
    pub ratio: f64,
    pub grade: &'static str,
    pub fix: Option<Fix>,
}

impl ContrastCheck {
    pub fn pass(&self) -> bool {
        self.ratio >= self.floor
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GamutIssue {
    pub key: PrimitiveKey,
    pub current: Oklch,
    pub max_chroma: f64,
    pub fix: Fix,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Audit {
    pub contrast: Vec<ContrastCheck>,
    pub ladder: Vec<LadderStep>,
    pub gamut: Vec<GamutIssue>,
}

impl Audit {
    pub fn failures(&self) -> usize {
        self.contrast.iter().filter(|c| !c.pass()).count() + self.gamut.len()
    }

    pub fn has_warnings(&self) -> bool {
        self.failures() > 0 || self.ladder.iter().any(|s| !s.pass())
    }
}

/// The one move that clears a failing pair.
///
/// Lightness of the foreground first. When no lightness of it can reach the
/// floor, the background is the problem, so the background moves instead.
/// `None` only when both are mid-tones and neither move is enough on its own.
fn contrast_fix(
    fg_key: PrimitiveKey,
    fg: Oklch,
    bg_key: PrimitiveKey,
    bg: Oklch,
    floor: f64,
) -> Option<Fix> {
    let (key, to, against) = match fit_lightness(fg, bg, floor) {
        Some(to) => (fg_key, to, bg),
        None => (bg_key, fit_lightness(bg, fg, floor)?, fg),
    };
    Some(Fix::MoveLightness {
        key,
        to: to.l,
        chroma: to.c,
        ratio: contrast(to, against),
    })
}

#[allow(clippy::too_many_arguments)]
fn check(
    out: &mut Vec<ContrastCheck>,
    name: String,
    layer: &'static str,
    role: &'static str,
    fg: Oklch,
    bg_key: NeutralKey,
    bg: Oklch,
    floor: f64,
    fix_key: PrimitiveKey,
) {
    let ratio = contrast(fg, bg);
    let grade = if ratio < floor {
        "fail"
    } else {
        wcag_grade(ratio)
    };
    let fix = if ratio < floor {
        contrast_fix(fix_key, fg, PrimitiveKey::Neutral(bg_key), bg, floor)
    } else {
        None
    };
    out.push(ContrastCheck {
        name,
        layer,
        role,
        fg,
        bg,
        bg_name: bg_key.as_str(),
        floor,
        ratio,
        grade,
        fix,
    });
}

pub fn audit(p: &Palette) -> Audit {
    let mut contrast_checks = Vec::with_capacity(26);
    let bg = p.neutral.bg;
    let surface = p.neutral.surface;

    for key in TextKey::ALL {
        let floor = match key {
            TextKey::Text => 7.0,
            TextKey::Muted => 4.5,
            TextKey::Faint => 3.0,
        };
        check(
            &mut contrast_checks,
            format!("{}/bg", key.as_str()),
            "text",
            text_role(*key),
            p.text.get(*key),
            NeutralKey::Bg,
            bg,
            floor,
            PrimitiveKey::Text(*key),
        );
    }
    for key in [TextKey::Text, TextKey::Muted] {
        let floor = if key == TextKey::Text { 7.0 } else { 4.5 };
        check(
            &mut contrast_checks,
            format!("{}/surface", key.as_str()),
            "text",
            text_role(key),
            p.text.get(key),
            NeutralKey::Surface,
            surface,
            floor,
            PrimitiveKey::Text(key),
        );
    }

    for key in SemanticKey::ALL {
        check(
            &mut contrast_checks,
            key.as_str().to_string(),
            "semantic",
            semantic_role(*key),
            p.semantic_color(*key),
            NeutralKey::Bg,
            bg,
            4.5,
            PrimitiveKey::Hue(p.semantic.get(*key)),
        );
    }

    for key in SyntaxKey::ALL {
        check(
            &mut contrast_checks,
            format!("syntax-{}", key.as_str()),
            "syntax",
            syntax_role(*key),
            p.syntax_color(*key),
            NeutralKey::Bg,
            bg,
            3.0,
            p.syntax_primitive(*key),
        );
    }

    let mut gamut = Vec::new();
    for key in primitive_keys() {
        let c = p.primitive(key);
        if !in_gamut(oklch_to_linear(c), 1e-6) {
            let max = max_chroma(c.l, c.h, 1e-4);
            let to = (max - 1e-4).max(0.0);
            gamut.push(GamutIssue {
                key,
                current: c,
                max_chroma: max,
                fix: Fix::ClampChroma { key, to },
            });
        }
    }

    Audit {
        contrast: contrast_checks,
        ladder: ladder_steps(p),
        gamut,
    }
}

/// A contrast pair the workbench chrome itself depends on. Unlike a palette
/// check there is no single-primitive fix: the escape is the neutral chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChromeCheck {
    pub name: &'static str,
    pub ratio: f64,
    pub floor: f64,
}

impl ChromeCheck {
    pub fn pass(&self) -> bool {
        self.ratio >= self.floor
    }
}

/// Operability, not compliance: the palette's own audit already reports every
/// AA miss. These three pairs are the ones that make the chrome unusable, so
/// only these raise the neutral-chrome warning. `faint` and `accent` are left
/// out on purpose: faint is decorative, and accent has a documented fallback.
pub fn chrome_checks(p: &Palette) -> Vec<ChromeCheck> {
    [
        ("text/bg", p.text.text, p.neutral.bg, 4.5),
        ("muted/panel", p.text.muted, p.neutral.bg_dim, 3.0),
        ("text/panel-2", p.text.text, p.neutral.surface, 4.5),
    ]
    .into_iter()
    .map(|(name, fg, bg, floor)| ChromeCheck {
        name,
        ratio: contrast(fg, bg),
        floor,
    })
    .collect()
}

/// The focus ring is accent only while accent is visible on the surface it
/// outlines; the text colour is always a readable ring.
pub fn focus_color(p: &Palette) -> Oklch {
    let accent = p.semantic_color(SemanticKey::Accent);
    if contrast(accent, p.neutral.surface) >= 3.0 {
        accent
    } else {
        p.text.text
    }
}

/// The fix a check would apply, for tests and for the UI's "apply" button.
pub fn apply_fix(p: &mut Palette, fix: Fix) {
    match fix {
        Fix::ClampChroma { key, to } => {
            let mut c = p.primitive(key);
            c.c = to;
            p.set_primitive(key, c);
        }
        Fix::MoveLightness {
            key, to, chroma, ..
        } => {
            let mut c = p.primitive(key);
            c.l = to;
            c.c = chroma;
            p.set_primitive(key, c);
        }
    }
}

/// Apply fixes until nothing failing can still be fixed, and name the checks
/// that were cleared. `locked` keeps primitives the caller wants untouched.
pub fn fix_all(p: &mut Palette, locked: impl Fn(PrimitiveKey) -> bool) -> Vec<String> {
    let mut fixed = Vec::new();
    // Two rows can pull one shared primitive in opposite directions, so the
    // number of moves is bounded rather than trusted to settle.
    for _ in 0..64 {
        let report = audit(p);
        let gamut = report
            .gamut
            .iter()
            .map(|g| (format!("{} gamut", g.key.as_str()), g.fix));
        let contrast = report
            .contrast
            .iter()
            .filter(|c| !c.pass())
            .filter_map(|c| c.fix.map(|fix| (c.name.clone(), fix)));
        let Some((name, fix)) = gamut.chain(contrast).find(|(_, fix)| !locked(fix.key())) else {
            break;
        };
        apply_fix(p, fix);
        if !fixed.contains(&name) {
            fixed.push(name);
        }
    }
    let still = audit(p);
    fixed.retain(|name| !still.contrast.iter().any(|c| c.name == *name && !c.pass()));
    fixed
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::color::{contrast_hex, hex_to_oklch, oklch_to_hex};
    use crate::model::HueKey;

    const RED: PrimitiveKey = PrimitiveKey::Hue(HueKey::Red);
    const CANVAS: PrimitiveKey = PrimitiveKey::Neutral(NeutralKey::Bg);

    #[test]
    fn an_unreachable_floor_moves_the_background_instead() {
        let grey = hex_to_oklch("#777777");
        let black = hex_to_oklch("#000000");
        // Neither black nor white reaches 7:1 on mid grey, so the grey moves.
        let fix = contrast_fix(RED, black, CANVAS, grey, 7.0).unwrap();
        assert_eq!(fix.key(), CANVAS);
        // 4.5:1 is reachable, so the token moves.
        let fix = contrast_fix(RED, grey, CANVAS, grey, 4.5).unwrap();
        assert_eq!(fix.key(), RED);
        // Two mid greys: no single move reaches 7:1.
        assert!(contrast_fix(RED, grey, CANVAS, grey, 7.0).is_none());
    }

    #[test]
    fn every_offered_fix_holds_in_hex_and_in_gamut() {
        for p in all_presets() {
            for row in audit(&p).contrast.iter().filter(|c| !c.pass()) {
                let Some(fix) = row.fix else { continue };
                let mut fixed = p.clone();
                apply_fix(&mut fixed, fix);
                let after = audit(&fixed);
                let same = after.contrast.iter().find(|c| c.name == row.name).unwrap();
                let hex = contrast_hex(&oklch_to_hex(same.fg), &oklch_to_hex(same.bg));
                assert!(hex >= row.floor, "{} {}: {hex}", p.name, row.name);
                assert!(
                    in_gamut(oklch_to_linear(fixed.primitive(fix.key())), 1e-6),
                    "{} {}",
                    p.name,
                    row.name
                );
            }
        }
    }

    #[test]
    fn fix_all_clears_every_preset_without_burying_the_text() {
        for mut p in all_presets() {
            fix_all(&mut p, |_| false);
            let after = audit(&p);
            assert_eq!(after.failures(), 0, "{}", p.name);
            let (text, muted) = (
                contrast(p.text.text, p.neutral.bg),
                contrast(p.text.muted, p.neutral.bg),
            );
            assert!(text >= muted, "{}: {text:.2} < {muted:.2}", p.name);
        }
    }

    #[test]
    fn fix_all_leaves_locked_primitives_alone() {
        let mut p = preset("Wana Dark").unwrap();
        p.text.text = p.neutral.bg;
        let before = p.text.text;
        let fixed = fix_all(&mut p, |k| k == PrimitiveKey::Text(TextKey::Text));
        assert_eq!(p.text.text, before);
        assert!(!fixed.contains(&"text/bg".to_string()));
    }

    use crate::presets::{all_presets, preset};

    #[test]
    fn wana_dark_passes_its_text_pairs() {
        let p = preset("Wana Dark").unwrap();
        let audit = audit(&p);
        for c in audit.contrast.iter().filter(|c| c.layer == "text") {
            assert!(c.pass(), "{} -> {} at {:.2}", c.name, c.bg_name, c.ratio);
        }
    }

    #[test]
    fn wana_dark_keeps_the_chrome_operable() {
        let p = preset("Wana Dark").unwrap();
        for c in chrome_checks(&p) {
            assert!(c.pass(), "{} at {:.2} < {:.1}", c.name, c.ratio, c.floor);
        }
    }

    #[test]
    fn chrome_warnings_are_limited_to_known_presets() {
        // These schemes ship a surface or muted token that cannot carry
        // workbench text at an operable ratio; the header offers the neutral
        // chrome for them. A new name here is a preset worth checking by hand.
        let known = [
            "Ayu Light",
            "Catppuccin Latte",
            "Everforest Light",
            "Material Palenight",
            "One Dark",
            "Solarized Dark",
            "Solarized Light",
        ];
        let mut failing: Vec<String> = all_presets()
            .into_iter()
            .filter(|p| chrome_checks(p).iter().any(|c| !c.pass()))
            .map(|p| p.name)
            .collect();
        failing.sort();
        let mut known: Vec<String> = known.iter().map(|s| s.to_string()).collect();
        known.sort();
        assert_eq!(failing, known);
    }

    #[test]
    fn a_flattened_palette_fails_the_chrome_text_pair() {
        let mut p = preset("Wana Dark").unwrap();
        p.neutral.bg = p.text.text;
        let failed: Vec<&str> = chrome_checks(&p)
            .into_iter()
            .filter(|c| !c.pass())
            .map(|c| c.name)
            .collect();
        assert!(failed.contains(&"text/bg"), "{failed:?}");
    }

    #[test]
    fn focus_falls_back_when_accent_disappears() {
        let mut p = preset("Wana Dark").unwrap();
        let surface = p.neutral.surface;
        let accent_hue = p.semantic.get(SemanticKey::Accent);
        p.hues.set(accent_hue, surface);
        assert_eq!(focus_color(&p), p.text.text);
    }

    #[test]
    fn focus_uses_accent_when_it_is_readable() {
        let p = preset("Wana Dark").unwrap();
        assert_eq!(focus_color(&p), p.semantic_color(SemanticKey::Accent));
    }

    #[test]
    fn a_readable_palette_has_no_gamut_issues() {
        let p = preset("Wana Dark").unwrap();
        assert!(audit(&p).gamut.is_empty());
    }

    #[test]
    fn a_flat_canvas_produces_a_contrast_fix_with_numbers() {
        let mut p = preset("Wana Dark").unwrap();
        p.text.text = p.neutral.bg;
        let audit = audit(&p);
        let fail = audit
            .contrast
            .iter()
            .find(|c| c.name == "text/bg")
            .expect("text/bg row");
        assert!(!fail.pass());
        match fail.fix {
            Some(Fix::MoveLightness { key, to, ratio, .. }) => {
                assert_eq!(key, PrimitiveKey::Text(TextKey::Text));
                assert!(to > 0.5);
                assert!(ratio >= fail.floor);
            }
            other => panic!("expected a lightness fix, got {other:?}"),
        }
    }

    #[test]
    fn applying_a_contrast_fix_clears_the_check() {
        let mut p = preset("Wana Dark").unwrap();
        p.text.text = p.neutral.bg;
        let fix = audit(&p)
            .contrast
            .iter()
            .find(|c| c.name == "text/bg")
            .unwrap()
            .fix
            .unwrap();
        apply_fix(&mut p, fix);
        let after = audit(&p);
        let row = after.contrast.iter().find(|c| c.name == "text/bg").unwrap();
        assert!(row.pass(), "{:.2} < {:.1}", row.ratio, row.floor);
    }

    #[test]
    fn out_of_gamut_chroma_gets_a_clamp_fix() {
        let mut p = preset("Wana Dark").unwrap();
        let hot = Oklch::new(0.54, 0.2, 68.5);
        p.hues.orange = hot;
        let audit = audit(&p);
        let issue = audit
            .gamut
            .iter()
            .find(|i| i.key == PrimitiveKey::Hue(HueKey::Orange))
            .expect("orange gamut issue");
        assert!(issue.max_chroma < 0.2);
        match issue.fix {
            Fix::ClampChroma { to, .. } => assert!(to < 0.2 && to > 0.11),
            other => panic!("expected clamp, got {other:?}"),
        }
    }

    #[test]
    fn applying_a_gamut_fix_brings_the_token_back() {
        let mut p = preset("Wana Dark").unwrap();
        p.hues.orange = Oklch::new(0.54, 0.2, 68.5);
        let fix = audit(&p).gamut[0].fix;
        apply_fix(&mut p, fix);
        assert!(audit(&p).gamut.is_empty());
        assert!(in_gamut(oklch_to_linear(p.hues.orange), 1e-6));
        assert!(oklch_to_hex(p.hues.orange).starts_with('#'));
    }

    #[test]
    fn audit_is_deterministic() {
        let p = preset("Nord").unwrap();
        let a = audit(&p);
        let b = audit(&p);
        assert_eq!(a.contrast.len(), b.contrast.len());
        assert_eq!(a.failures(), b.failures());
    }

    #[test]
    fn every_preset_produces_twenty_six_contrast_rows() {
        for p in crate::presets::all_presets() {
            assert_eq!(audit(&p).contrast.len(), 3 + 2 + 5 + 16, "{}", p.name);
        }
    }
}
