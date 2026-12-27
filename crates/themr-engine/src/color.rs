//! OKLab / OKLCH (Björn Ottosson), zero dependencies.
//!
//! `l` is perceptual lightness in 0..1, `c` chroma (sRGB tops out near 0.32),
//! `h` hue in degrees. Hex is a rendering target, never the source.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

impl Oklch {
    pub const fn new(l: f64, c: f64, h: f64) -> Self {
        Self { l, c, h }
    }
}

pub type Rgb = [f64; 3];

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// OKLCH -> linear sRGB, unclamped. Out-of-range channels mean out of gamut.
pub fn oklch_to_linear(o: Oklch) -> Rgb {
    let rad = (o.h * std::f64::consts::PI) / 180.0;
    let a = o.c * rad.cos();
    let b = o.c * rad.sin();
    let l_ = o.l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m_ = o.l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s_ = o.l - 0.089_484_177_5 * a - 1.291_485_548 * b;
    let l3 = l_.powi(3);
    let m3 = m_.powi(3);
    let s3 = s_.powi(3);
    [
        4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3,
        -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3,
        -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701 * s3,
    ]
}

pub fn in_gamut(linear: Rgb, eps: f64) -> bool {
    linear.iter().all(|v| *v >= -eps && *v <= 1.0 + eps)
}

/// OKLCH -> sRGB in 0..1, clamped the way a browser clips an out-of-gamut colour.
pub fn oklch_to_rgb(o: Oklch) -> Rgb {
    let lin = oklch_to_linear(o);
    [
        linear_to_srgb(lin[0]).clamp(0.0, 1.0),
        linear_to_srgb(lin[1]).clamp(0.0, 1.0),
        linear_to_srgb(lin[2]).clamp(0.0, 1.0),
    ]
}

pub fn rgb_to_oklch(rgb: Rgb) -> Oklch {
    let r = srgb_to_linear(rgb[0]);
    let g = srgb_to_linear(rgb[1]);
    let b = srgb_to_linear(rgb[2]);
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let big_l = 0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s;
    let big_a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
    let big_b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;
    let h = big_b.atan2(big_a).to_degrees();
    Oklch {
        l: big_l,
        c: big_a.hypot(big_b),
        h: if h < 0.0 { h + 360.0 } else { h },
    }
}

fn hex2(v: f64) -> String {
    format!("{:02x}", (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub fn oklch_to_hex(o: Oklch) -> String {
    let rgb = oklch_to_rgb(o);
    format!("#{}{}{}", hex2(rgb[0]), hex2(rgb[1]), hex2(rgb[2]))
}

pub fn hex_to_rgb(hex: &str) -> Rgb {
    let h = hex.trim().trim_start_matches('#');
    // Callers that show a message use `parse_hex`; this stays total so a stray
    // string can never panic the wasm module.
    if !h.is_ascii() || (h.len() != 3 && h.len() != 6) {
        return [0.0; 3];
    }
    if h.len() == 3 {
        let mut out = [0.0; 3];
        for (i, ch) in h.chars().enumerate() {
            let d = ch.to_digit(16).unwrap_or(0) as f64;
            out[i] = (d * 16.0 + d) / 255.0;
        }
        return out;
    }
    let mut out = [0.0; 3];
    for i in 0..3 {
        let s = &h[i * 2..i * 2 + 2];
        out[i] = u8::from_str_radix(s, 16).unwrap_or(0) as f64 / 255.0;
    }
    out
}

pub fn hex_to_oklch(hex: &str) -> Oklch {
    rgb_to_oklch(hex_to_rgb(hex))
}

/// Why a typed hex cannot become a token colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HexError {
    Shape,
    Alpha,
}

impl HexError {
    pub const fn message(self) -> &'static str {
        match self {
            HexError::Shape => "use #rrggbb or #rgb",
            HexError::Alpha => "the model has no alpha",
        }
    }
}

/// Strict hex input for the editor: optional `#`, 3 or 6 digits, any case.
/// `hex_to_oklch` stays lenient for trusted import data; a person typing gets a
/// reason instead of a silent black.
pub fn parse_hex(input: &str) -> Result<Oklch, HexError> {
    let h = input.trim();
    let h = h.strip_prefix('#').unwrap_or(h);
    if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(HexError::Shape);
    }
    match h.len() {
        3 | 6 => Ok(hex_to_oklch(h)),
        4 | 8 => Err(HexError::Alpha),
        _ => Err(HexError::Shape),
    }
}

/// Hex carries no reliable hue near grey, so keep the token's hue there instead
/// of adopting numerical noise from the conversion.
pub fn parse_hex_keeping_hue(input: &str, previous: Oklch) -> Result<Oklch, HexError> {
    const NOISE: f64 = 0.002;
    let parsed = parse_hex(input)?;
    Ok(if parsed.c < NOISE {
        Oklch::new(parsed.l, parsed.c, previous.h)
    } else {
        parsed
    })
}

pub fn luminance(rgb: Rgb) -> f64 {
    0.2126 * srgb_to_linear(rgb[0])
        + 0.7152 * srgb_to_linear(rgb[1])
        + 0.0722 * srgb_to_linear(rgb[2])
}

/// Snap to the 8-bit channels a hex export holds.
fn quantize(rgb: Rgb) -> Rgb {
    rgb.map(|v| (v * 255.0).round() / 255.0)
}

/// WCAG 2.x contrast ratio for two OKLCH colours, measured on the hex they
/// export as: a pair that passes here cannot miss its floor in a file.
pub fn contrast(a: Oklch, b: Oklch) -> f64 {
    let la = luminance(quantize(oklch_to_rgb(a)));
    let lb = luminance(quantize(oklch_to_rgb(b)));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn contrast_hex(a: &str, b: &str) -> f64 {
    contrast(hex_to_oklch(a), hex_to_oklch(b))
}

/// WCAG grade. A pair can pass the 3:1 large-text floor without being AA text.
pub fn wcag_grade(ratio: f64) -> &'static str {
    if ratio >= 7.0 {
        "AAA"
    } else if ratio >= 4.5 {
        "AA"
    } else if ratio >= 3.0 {
        "AA-large"
    } else {
        "fail"
    }
}

pub fn oklab_of(o: Oklch) -> Rgb {
    let rad = (o.h * std::f64::consts::PI) / 180.0;
    [o.l, o.c * rad.cos(), o.c * rad.sin()]
}

/// Euclidean distance in OKLab. ~0.02 is about one just-noticeable difference.
pub fn delta_e(a: Oklch, b: Oklch) -> f64 {
    let p = oklab_of(a);
    let q = oklab_of(b);
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
}

/// Largest in-gamut chroma for a lightness and hue, by bisection.
pub fn max_chroma(l: f64, h: f64, eps: f64) -> f64 {
    let mut lo = 0.0;
    let mut hi = 0.5;
    while hi - lo > eps {
        let mid = (lo + hi) / 2.0;
        if in_gamut(oklch_to_linear(Oklch::new(l, mid, h)), 1e-6) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// The colour kept inside sRGB by chroma alone; lightness and hue stay put.
pub fn clamp_chroma(o: Oklch) -> Oklch {
    if in_gamut(oklch_to_linear(o), 1e-6) {
        return o;
    }
    let ceiling = (max_chroma(o.l, o.h, 1e-4) - 1e-4).max(0.0);
    Oklch::new(o.l, ceiling.min(o.c), o.h)
}

/// Move lightness until `fg` reaches `target` against `bg`, keeping hue, and
/// chroma as far as sRGB allows at the new lightness.
///
/// The search heads away from the background first (lighter on dark, darker on
/// light) and turns round when that end cannot reach the target. `None` means
/// neither end can.
pub fn fit_lightness(fg: Oklch, bg: Oklch, target: f64) -> Option<Oklch> {
    let at = |l: f64| clamp_chroma(Oklch::new(l, fg.c, fg.h));
    let search = |lighter: bool| {
        // `near` fails or is the background itself, `far` is black or white.
        let (mut near, mut far) = (bg.l, if lighter { 1.0 } else { 0.0 });
        if contrast(at(far), bg) < target {
            return None;
        }
        for _ in 0..30 {
            let mid = (near + far) / 2.0;
            if contrast(at(mid), bg) >= target {
                far = mid;
            } else {
                near = mid;
            }
        }
        Some(at(far))
    };
    let lighter = bg.l < 0.5;
    search(lighter).or_else(|| search(!lighter))
}

fn trim_zeros(s: String) -> String {
    if !s.contains('.') {
        return s;
    }
    let t = s.trim_end_matches('0').trim_end_matches('.');
    if t.is_empty() || t == "-" {
        "0".into()
    } else {
        t.to_string()
    }
}

pub fn format_oklch(o: Oklch) -> String {
    let l = format!("{:.1}", o.l * 100.0);
    let c = trim_zeros(format!("{:.3}", o.c));
    let h = format!("{:.1}", o.h);
    format!("oklch({l}% {c} {h})")
}

/// Parse the same shape `format_oklch` writes, plus the unitless lightness form.
pub fn parse_oklch(input: &str) -> Option<Oklch> {
    let s = input.trim().to_lowercase();
    let inner = s.strip_prefix("oklch(")?.strip_suffix(')')?;
    let parts: Vec<&str> = inner.split_whitespace().collect();
    if parts.len() != 3 {
        return None;
    }
    let (l, is_percent) = match parts[0].strip_suffix('%') {
        Some(p) => (p.parse::<f64>().ok()?, true),
        None => (parts[0].parse::<f64>().ok()?, false),
    };
    let l = if is_percent || l > 1.0 { l / 100.0 } else { l };
    let c = parts[1].parse::<f64>().ok()?;
    let h = parts[2]
        .strip_suffix("deg")
        .unwrap_or(parts[2])
        .parse::<f64>()
        .ok()?;
    if ![l, c, h].iter().all(|v| v.is_finite()) {
        return None;
    }
    Some(Oklch::new(l, c, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(n: f64, d: i32) -> f64 {
        let p = 10f64.powi(d);
        (n * p).round() / p
    }

    #[test]
    fn maps_the_srgb_corners() {
        assert_eq!(round(hex_to_oklch("#000000").l, 3), 0.0);
        assert_eq!(round(hex_to_oklch("#ffffff").l, 2), 1.0);
        assert_eq!(round(hex_to_oklch("#ffffff").c, 4), 0.0);
    }

    #[test]
    fn round_trips_every_channel_of_real_colors() {
        for hex in [
            "#282828", "#ebdbb2", "#7abb87", "#fb4934", "#83a598", "#fffcf0", "#100f0f", "#1e1e2e",
            "#bd93f9", "#a7c080",
        ] {
            assert_eq!(oklch_to_hex(hex_to_oklch(hex)), hex);
        }
    }

    #[test]
    fn parses_the_hex_shapes_people_type() {
        for (input, want) in [
            ("#7abb87", "#7abb87"),
            ("7abb87", "#7abb87"),
            ("#7ABB87", "#7abb87"),
            ("  7ABb87  ", "#7abb87"),
            ("#7ab", "#77aabb"),
            ("7AB", "#77aabb"),
            ("#fff", "#ffffff"),
        ] {
            let got = parse_hex(input).unwrap_or_else(|_| panic!("{input}"));
            assert_eq!(oklch_to_hex(got), want, "{input}");
        }
    }

    #[test]
    fn rejects_alpha_and_malformed_hex_with_a_reason() {
        for (input, want) in [
            ("#abcd", HexError::Alpha),
            ("#aabbccdd", HexError::Alpha),
            ("", HexError::Shape),
            ("#", HexError::Shape),
            ("##fff", HexError::Shape),
            ("#ggg", HexError::Shape),
            ("#gggg", HexError::Shape),
            ("#abcde", HexError::Shape),
            ("#abcdefa", HexError::Shape),
            ("red", HexError::Shape),
        ] {
            assert_eq!(parse_hex(input), Err(want), "{input:?}");
        }
    }

    #[test]
    fn keeps_the_hue_of_a_grey() {
        let previous = Oklch::new(0.5, 0.1, 210.0);
        let grey = parse_hex_keeping_hue("#808080", previous).unwrap();
        assert!(grey.c < 0.002);
        assert_eq!(grey.h, 210.0);

        let green = parse_hex_keeping_hue("#7abb87", previous).unwrap();
        assert!((green.h - 210.0).abs() > 1.0);
    }

    #[test]
    fn malformed_hex_never_panics_the_converter() {
        for input in ["", "#", "abcde", "#abcdefa", "éé", "#gggggg"] {
            assert_eq!(hex_to_rgb(input), [0.0, 0.0, 0.0], "{input:?}");
        }
    }

    #[test]
    fn round_trips_a_sampled_rgb_lattice() {
        for r in (0..=255u8).step_by(17) {
            for g in (0..=255u8).step_by(17) {
                for b in (0..=255u8).step_by(17) {
                    let hex = format!("#{r:02x}{g:02x}{b:02x}");
                    assert_eq!(oklch_to_hex(hex_to_oklch(&hex)), hex);
                }
            }
        }
    }

    #[test]
    #[ignore = "16.7M conversions; run with -- --ignored"]
    fn round_trips_every_8_bit_colour() {
        for r in 0..=255u8 {
            for g in 0..=255u8 {
                for b in 0..=255u8 {
                    let hex = format!("#{r:02x}{g:02x}{b:02x}");
                    assert_eq!(oklch_to_hex(hex_to_oklch(&hex)), hex);
                }
            }
        }
    }

    #[test]
    fn keeps_white_and_black_free_of_chroma() {
        assert!(hex_to_oklch("#000000").c < 1e-6);
        assert!(hex_to_oklch("#ffffff").c < 1e-6);
    }

    #[test]
    fn accepts_every_shipped_wana_token() {
        for hex in ["#282828", "#ebdbb2", "#7abb87", "#9b5f00", "#1c6aae"] {
            assert!(in_gamut(oklch_to_linear(hex_to_oklch(hex)), 1e-6));
        }
    }

    #[test]
    fn rejects_a_chroma_srgb_cannot_hold() {
        let hot = Oklch::new(0.54, 0.2, 68.5);
        assert!(!in_gamut(oklch_to_linear(hot), 1e-6));
        assert!(max_chroma(0.54, 68.5, 1e-4) < 0.2);
    }

    #[test]
    fn finds_the_boundary_chroma_at_a_known_lightness() {
        let m = max_chroma(0.54, 68.5, 1e-4);
        assert!(m < 0.121);
        assert!(m > 0.11);
    }

    #[test]
    fn matches_the_wcag_extremes() {
        assert_eq!(round(contrast_hex("#000000", "#ffffff"), 3), 21.0);
        assert!((contrast_hex("#282828", "#282828") - 1.0).abs() < 1e-6);
    }

    #[test]
    fn agrees_with_the_published_wana_pair() {
        assert_eq!(round(contrast_hex("#ebdbb2", "#282828"), 2), 10.75);
    }

    #[test]
    fn grades_a_ratio() {
        assert_eq!(wcag_grade(21.0), "AAA");
        assert_eq!(wcag_grade(7.0), "AAA");
        assert_eq!(wcag_grade(4.5), "AA");
        assert_eq!(wcag_grade(3.0), "AA-large");
        assert_eq!(wcag_grade(2.9), "fail");
    }

    #[test]
    fn computes_relative_luminance_of_white_as_one() {
        assert_eq!(round(luminance([1.0, 1.0, 1.0]), 6), 1.0);
    }

    #[test]
    fn fit_lightness_lands_on_the_requested_target() {
        let bg = hex_to_oklch("#282828");
        let fit = fit_lightness(Oklch::new(0.3, 0.1, 150.0), bg, 4.5).unwrap();
        let (l, ratio) = (fit.l, contrast(fit, bg));
        assert!(ratio >= 4.5);
        assert!(contrast(Oklch::new(l - 0.02, 0.1, 150.0), bg) < 4.5);
    }

    #[test]
    fn fit_lightness_returns_the_lightest_passing_value() {
        let bg = hex_to_oklch("#fffcf0");
        let fit = fit_lightness(Oklch::new(0.9, 0.1, 150.0), bg, 4.5).unwrap();
        let (l, ratio) = (fit.l, contrast(fit, bg));
        assert!(ratio >= 4.5);
        assert!(contrast(Oklch::new(l + 0.02, 0.1, 150.0), bg) < 4.5);
    }

    #[test]
    fn delta_e_is_zero_for_the_same_color() {
        let o = hex_to_oklch("#7abb87");
        assert_eq!(delta_e(o, o), 0.0);
    }

    #[test]
    fn delta_e_measures_the_neutral_chroma_ladder() {
        let a = Oklch::new(0.25, 0.0, 80.0);
        let b = Oklch::new(0.25, 0.015, 80.0);
        assert_eq!(round(delta_e(a, b), 4), 0.015);
    }

    #[test]
    fn round_trips_format_oklch() {
        let o = Oklch::new(0.25, 0.015, 80.0);
        assert_eq!(parse_oklch(&format_oklch(o)), Some(o));
    }

    #[test]
    fn accepts_a_unitless_lightness() {
        assert_eq!(
            parse_oklch("oklch(0.25 0.015 80)"),
            Some(Oklch::new(0.25, 0.015, 80.0))
        );
    }

    #[test]
    fn rejects_nonsense() {
        assert_eq!(parse_oklch("#282828"), None);
        assert_eq!(parse_oklch("oklch(1 2)"), None);
    }
}
