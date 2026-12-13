//! Foundations travel with the palette: native round-trip, CSS and the docs.
//! Terminal formats deliberately ignore them.

use themr_engine::{from_native_json, preset, render_target, to_native_json};

fn wana() -> themr_engine::Palette {
    preset("Wana Dark").expect("default preset ships")
}

#[test]
fn wana_ships_the_ratified_foundations() {
    let p = wana();
    let t = &p.foundations.typography;
    assert!(t.sans.contains("ui-sans-serif"));
    assert_eq!(t.step_px(0), 16.0);
    assert_eq!(t.step_px(1), 20.0);
    assert_eq!(p.foundations.spacing.steps[3], 16.0);
    assert_eq!(p.foundations.motion.fast_ms, 150);
}

#[test]
fn native_round_trip_keeps_edited_foundations() {
    let mut p = wana();
    p.foundations.typography.base_size = 18.0;
    p.foundations.typography.weights = [400, 600, 800];
    p.foundations.spacing.steps[0] = 6.0;
    p.foundations.motion.easing = "ease-out".into();

    let json = to_native_json(&p);
    assert!(json.contains("foundations"));
    let back = from_native_json(&json).expect("native round-trip");
    assert_eq!(back.foundations, p.foundations);
    assert_eq!(to_native_json(&back), json);
}

#[test]
fn css_export_carries_foundations() {
    let css = render_target("css", &wana(), "").expect("css target");
    for needle in [
        "--font-sans",
        "--step--1",
        "--step-0",
        "--space-m",
        "--duration-fast",
        "--easing",
        "--measure",
    ] {
        assert!(css.contains(needle), "missing {needle}");
    }
}

#[test]
fn design_and_prompt_include_the_foundations() {
    let design = render_target("design", &wana(), "").expect("design target");
    let prompt = render_target("prompt", &wana(), "").expect("prompt target");
    for doc in [design, prompt] {
        assert!(doc.contains("## Foundations"));
        assert!(doc.contains("Typefaces"));
        assert!(doc.contains("Spacing"));
        assert!(doc.contains("Motion"));
    }
}

#[test]
fn design_and_prompt_keep_fractional_spacing() {
    let mut palette = wana();
    palette.foundations.spacing.steps[3] = 20.5;
    for target in ["design", "prompt"] {
        let doc = render_target(target, &palette, "").expect("docs target");
        assert!(
            doc.contains("| Spacing | 4 / 8 / 12 / 20.5 / 24 / 40 / 64 px |"),
            "{target}"
        );
    }
}

#[test]
fn terminal_formats_ignore_foundations() {
    let base16 = render_target("base16", &wana(), "").expect("base16 target");
    let kitty = render_target("kitty", &wana(), "").expect("kitty target");
    assert!(!base16.contains("--font"));
    assert!(!kitty.contains("--font"));
}
