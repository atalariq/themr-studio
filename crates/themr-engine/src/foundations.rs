//! The foundations below colour: type, spacing and motion.
//!
//! They live on the palette so a design system decision travels with the
//! colours through the native format, DESIGN.md and PROMPT.md. Terminal
//! formats ignore them; base16 has no place for a typeface.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Foundations {
    #[serde(default, skip_serializing_if = "Typography::is_default")]
    pub typography: Typography,
    #[serde(default, skip_serializing_if = "Spacing::is_default")]
    pub spacing: Spacing,
    #[serde(default, skip_serializing_if = "Motion::is_default")]
    pub motion: Motion,
}

impl Foundations {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// Wana's ratified foundations: Inter + Fira Code, a 1.25 scale and the
    /// 4/8/12/16/24/40/64 spacing ramp.
    pub fn wana() -> Self {
        Self {
            typography: Typography {
                sans: "Inter, ui-sans-serif, system-ui, -apple-system, \"Segoe UI\", sans-serif"
                    .into(),
                mono: "Fira Code, ui-monospace, \"SFMono-Regular\", Menlo, Consolas, monospace"
                    .into(),
                base_size: 16.0,
                scale: 1.25,
                leading_tight: 1.25,
                leading_body: 1.6,
                leading_loose: 1.8,
                measure: 65.0,
                weights: [400, 500, 700],
            },
            spacing: Spacing {
                steps: [4.0, 8.0, 12.0, 16.0, 24.0, 40.0, 64.0],
            },
            motion: Motion {
                fast_ms: 150,
                base_ms: 250,
                easing: "ease".into(),
            },
        }
    }

    /// CSS custom properties the studio applies to its own chrome.
    ///
    /// Font names and easings arrive from imported or shared palettes, so they
    /// are filtered to the characters their syntax needs before they reach a
    /// declaration: a value that could close the declaration and open another
    /// one is a stylesheet injection, not a font.
    pub fn css_vars(&self) -> String {
        let t = &self.typography;
        let s = &self.spacing;
        let m = &self.motion;
        let mut out = String::new();
        out.push_str(&format!("  --font-sans: {};\n", css_family(&t.sans)));
        out.push_str(&format!("  --font-mono: {};\n", css_family(&t.mono)));
        out.push_str(&format!("  --type-base: {}px;\n", num(t.base_size)));
        out.push_str(&format!("  --type-scale: {};\n", num(t.scale)));
        for step in -1..=4 {
            out.push_str(&format!("  --step-{}: {}px;\n", step, num(t.step_px(step))));
        }
        out.push_str(&format!(
            "  --weight-regular: {};\n  --weight-medium: {};\n  --weight-bold: {};\n",
            t.weights[0], t.weights[1], t.weights[2]
        ));
        out.push_str(&format!(
            "  --leading-tight: {};\n  --leading-body: {};\n  --leading-loose: {};\n",
            num(t.leading_tight),
            num(t.leading_body),
            num(t.leading_loose)
        ));
        out.push_str(&format!("  --measure: {}ch;\n", num(t.measure)));
        for (name, value) in Spacing::NAMES.iter().zip(s.steps.iter()) {
            out.push_str(&format!("  --space-{name}: {}px;\n", num(*value)));
        }
        out.push_str(&format!(
            "  --duration-fast: {}ms;\n  --duration-base: {}ms;\n  --easing: {};\n",
            m.fast_ms,
            m.base_ms,
            css_timing(&m.easing)
        ));
        out
    }
}

/// A font stack that cannot end its declaration, for callers that write a
/// `font-family` themselves.
pub fn css_family(value: &str) -> String {
    value
        .chars()
        .filter(|c| {
            c.is_ascii_alphanumeric() || matches!(c, ' ' | ',' | '-' | '_' | '.' | '\'' | '"')
        })
        .collect::<String>()
        .trim()
        .to_string()
}

fn css_timing(value: &str) -> String {
    value
        .chars()
        .filter(|c| {
            c.is_ascii_alphanumeric() || matches!(c, ' ' | ',' | '-' | '_' | '.' | '(' | ')')
        })
        .collect::<String>()
        .trim()
        .to_string()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Typography {
    #[serde(default = "default_sans")]
    pub sans: String,
    #[serde(default = "default_mono")]
    pub mono: String,
    #[serde(default = "default_base")]
    pub base_size: f64,
    #[serde(default = "default_scale")]
    pub scale: f64,
    #[serde(default = "default_leading_tight")]
    pub leading_tight: f64,
    #[serde(default = "default_leading_body")]
    pub leading_body: f64,
    #[serde(default = "default_leading_loose")]
    pub leading_loose: f64,
    #[serde(default = "default_measure")]
    pub measure: f64,
    #[serde(default = "default_weights")]
    pub weights: [u16; 3],
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            sans: default_sans(),
            mono: default_mono(),
            base_size: default_base(),
            scale: default_scale(),
            leading_tight: default_leading_tight(),
            leading_body: default_leading_body(),
            leading_loose: default_leading_loose(),
            measure: default_measure(),
            weights: default_weights(),
        }
    }
}

impl Typography {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// The size at a scale step: step 0 is the base, negative steps are smaller.
    pub fn step_px(&self, step: i8) -> f64 {
        self.base_size * self.scale.powi(step as i32)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spacing {
    #[serde(default = "default_spacing")]
    pub steps: [f64; 7],
}

impl Spacing {
    pub const NAMES: [&'static str; 7] = ["2xs", "xs", "s", "m", "l", "xl", "2xl"];

    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

impl Default for Spacing {
    fn default() -> Self {
        Self {
            steps: default_spacing(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Motion {
    #[serde(default = "default_fast")]
    pub fast_ms: u16,
    #[serde(default = "default_base_ms")]
    pub base_ms: u16,
    #[serde(default = "default_easing")]
    pub easing: String,
}

impl Motion {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            fast_ms: default_fast(),
            base_ms: default_base_ms(),
            easing: default_easing(),
        }
    }
}

fn default_sans() -> String {
    "ui-sans-serif, system-ui, -apple-system, \"Segoe UI\", Roboto, sans-serif".into()
}

fn default_mono() -> String {
    "ui-monospace, \"SFMono-Regular\", Menlo, Consolas, monospace".into()
}

fn default_base() -> f64 {
    16.0
}

fn default_scale() -> f64 {
    1.25
}

fn default_leading_tight() -> f64 {
    1.25
}

fn default_leading_body() -> f64 {
    1.6
}

fn default_leading_loose() -> f64 {
    1.8
}

fn default_measure() -> f64 {
    65.0
}

fn default_weights() -> [u16; 3] {
    [400, 500, 700]
}

fn default_spacing() -> [f64; 7] {
    [4.0, 8.0, 12.0, 16.0, 24.0, 40.0, 64.0]
}

fn default_fast() -> u16 {
    150
}

fn default_base_ms() -> u16 {
    250
}

fn default_easing() -> String {
    "ease".into()
}

fn num(value: f64) -> String {
    let mut s = format!("{value:.3}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s.is_empty() { "0".into() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_default() {
        assert!(Foundations::default().is_default());
        assert!(!Foundations::wana().is_default());
        let mut custom = Foundations::default();
        custom.typography.base_size = 18.0;
        assert!(!custom.is_default());
    }

    #[test]
    fn wana_uses_the_ratified_scale() {
        let f = Foundations::wana();
        assert!(f.typography.sans.starts_with("Inter, "));
        assert!(f.typography.sans.contains("ui-sans-serif"));
        assert!(f.typography.mono.starts_with("Fira Code, "));
        assert_eq!(f.typography.step_px(0), 16.0);
        assert_eq!(f.typography.step_px(1), 20.0);
        assert_eq!(f.spacing.steps[3], 16.0);
        assert_eq!(f.motion.fast_ms, 150);
    }

    #[test]
    fn css_vars_cannot_carry_a_second_declaration() {
        let mut f = Foundations::wana();
        f.typography.sans = "Inter; background-image: url(http://evil/x.png)".into();
        f.typography.mono = "Mono } body { color: red".into();
        f.motion.easing = "ease; color: red".into();
        let css = f.css_vars();
        assert!(!css.contains("url("), "{css}");
        assert!(
            !css.contains(';') || css.matches(';').count() == css.lines().count(),
            "{css}"
        );
        assert!(!css.contains('{') && !css.contains('}'), "{css}");
        assert!(css.contains("--font-sans: Inter background-image"), "{css}");
        assert!(css.contains("--easing: ease color red"), "{css}");
    }

    #[test]
    fn css_vars_are_deterministic() {
        let css = Foundations::wana().css_vars();
        assert!(css.contains("--font-sans: Inter, ui-sans-serif"));
        assert!(css.contains("--font-mono: Fira Code, ui-monospace"));
        assert!(css.contains("--step-0: 16px;"));
        assert!(css.contains("--space-m: 16px;"));
        assert!(css.contains("--duration-fast: 150ms;"));
        assert!(css.contains("--easing: ease;"));
    }
}
