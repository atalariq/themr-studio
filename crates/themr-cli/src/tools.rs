//! Pure tool logic shared by the CLI and the MCP server.
//!
//! Nothing here reads a file, writes stdout, or knows about a transport: every
//! function takes strings and returns a serialisable report, so the MCP tools
//! are unit tested without an MCP client and the CLI `--json` output is the
//! same document the tools return.

use std::collections::BTreeMap;

use clap::ValueEnum;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use themr_engine::export::base16::base24_slots;
use themr_engine::live::palette_value;
use themr_engine::{
    Fix, FusionSource, FusionSpec, Palette, PrimitiveKey, apply_fix, audit, compare_palettes,
    filename_for, fix_all, format_oklch, from_native_json, fuse, import_scheme, is_native_json,
    oklch_to_hex, preset, preset_names, render_target,
};

/// Whether a tool failure comes from bad caller input or a runtime/bridge error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolErrorKind {
    InvalidParams,
    Internal,
}

/// A failure the caller can report as-is: a bad palette reference, an unknown
/// target, a check that has nothing to fix, or a local bridge runtime failure.
#[derive(Debug)]
pub struct ToolError {
    kind: ToolErrorKind,
    message: String,
}

impl ToolError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            kind: ToolErrorKind::InvalidParams,
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            kind: ToolErrorKind::Internal,
            message: message.into(),
        }
    }

    pub fn kind(&self) -> ToolErrorKind {
        self.kind
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ToolError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ImportFormat {
    Base16,
    Base24,
    Native,
}

impl ImportFormat {
    #[cfg(test)]
    fn as_str(self) -> &'static str {
        match self {
            ImportFormat::Base16 => "base16",
            ImportFormat::Base24 => "base24",
            ImportFormat::Native => "native",
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PresetEntry {
    pub name: String,
    pub mode: String,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PresetList {
    pub count: usize,
    pub presets: Vec<PresetEntry>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FixReport {
    /// `clampChroma` or `moveLightness`.
    pub kind: String,
    /// The primitive the fix writes to.
    pub primitive: String,
    /// The target value: chroma for a clamp, OKLCH lightness for a move.
    pub to: f64,
    /// The chroma that goes with a lightness move; lower than before only when
    /// sRGB cannot hold the old one at the new lightness.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chroma: Option<f64>,
    /// The contrast ratio the move reaches, when the fix is a lightness move.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio: Option<f64>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CheckReport {
    pub name: String,
    pub layer: String,
    pub role: String,
    pub fg: String,
    pub fg_oklch: String,
    pub bg: String,
    pub bg_oklch: String,
    pub background: String,
    pub floor: f64,
    pub ratio: f64,
    pub grade: String,
    pub pass: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<FixReport>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LadderReport {
    pub from: String,
    pub to: String,
    pub delta_e: f64,
    pub pass: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GamutReport {
    pub primitive: String,
    pub current: String,
    pub max_chroma: f64,
    pub fix: FixReport,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AuditReport {
    pub palette: String,
    pub mode: String,
    pub failures: usize,
    pub warnings: bool,
    pub checks: Vec<CheckReport>,
    pub ladder: Vec<LadderReport>,
    pub gamut: Vec<GamutReport>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FixOutcome {
    pub check: String,
    pub palette: Value,
    pub change: FixReport,
    pub failures_before: usize,
    pub failures_after: usize,
    pub resolved: bool,
}

#[derive(Debug)]
pub struct FixAllReport {
    pub cleared: Vec<String>,
    pub failures_before: usize,
    pub failures_after: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExportReport {
    pub target: String,
    pub filename: String,
    pub content: String,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SlotDiff {
    pub slot: String,
    pub left: String,
    pub right: String,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CompareReport {
    pub left: String,
    pub right: String,
    pub slots: usize,
    pub changed: usize,
    pub diffs: Vec<SlotDiff>,
}

fn default_weight() -> f64 {
    1.0
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FuseSourceInput {
    /// Preset name or inline native JSON document.
    pub palette: String,
    #[serde(default = "default_weight")]
    pub weight: f64,
    #[serde(default)]
    pub neutrals_weight: Option<f64>,
    #[serde(default)]
    pub text_weight: Option<f64>,
    #[serde(default)]
    pub accents_weight: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FuseOptions {
    #[serde(default)]
    pub name: String,
    pub sources: Vec<FuseSourceInput>,
    #[serde(default)]
    pub locks: BTreeMap<String, usize>,
    #[serde(default)]
    pub foundations_from: usize,
    #[serde(default)]
    pub mappings_from: usize,
    #[serde(default)]
    pub auto_fit_contrast: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FuseReport {
    pub palette: Value,
    pub warnings: Vec<String>,
    pub clamped_primitives: Vec<String>,
    pub auto_fixed_checks: Vec<String>,
    pub failures_after: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MultiCompareSummary {
    pub name: String,
    pub mode: String,
    pub fail_count: usize,
    pub total_checks: usize,
    pub text_bg_ratio: f64,
    pub accent_bg_ratio: f64,
    pub worst_ratio: f64,
    pub ladder_pass: bool,
    pub mean_delta_from_primary: f64,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MultiCompareCell {
    pub hex: String,
    pub oklch: String,
    pub delta_e_from_primary: f64,
    pub dl: f64,
    pub dc: f64,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MultiCompareRow {
    pub key: String,
    pub group: String,
    pub cells: Vec<MultiCompareCell>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MultiCompareReport {
    pub palettes: Vec<MultiCompareSummary>,
    pub rows: Vec<MultiCompareRow>,
}

/// Resolve a palette reference: a preset name or an inline native document.
pub fn resolve_palette(input: &str) -> Result<Palette, ToolError> {
    let input = input.trim();
    if is_native_json(input) {
        return from_native_json(input).map_err(|e| ToolError::new(e.to_string()));
    }
    let known = preset(input).or_else(|| {
        preset_names()
            .iter()
            .find(|name| name.to_lowercase() == input.to_lowercase())
            .and_then(|name| preset(name))
    });
    known.ok_or_else(|| {
        let hint = match similar_presets(input).join(", ") {
            near if near.is_empty() => "see `themr list` for the names".to_string(),
            near => format!("did you mean {near}?"),
        };
        ToolError::new(format!(
            "unknown palette: {input}; pass a preset name or a native JSON document ({hint})"
        ))
    })
}

/// Presets that share a word with what was typed, `nor` and `gruvbox` included.
fn similar_presets(input: &str) -> Vec<&'static str> {
    let wanted = input.to_lowercase();
    let words: Vec<&str> = wanted.split_whitespace().filter(|w| w.len() > 2).collect();
    preset_names()
        .iter()
        .copied()
        .filter(|name| {
            let name = name.to_lowercase();
            words
                .iter()
                .any(|w| !matches!(*w, "dark" | "light") && name.contains(w))
        })
        .take(4)
        .collect()
}

fn fix_report(fix: Fix) -> FixReport {
    match fix {
        Fix::ClampChroma { key, to } => FixReport {
            kind: "clampChroma".into(),
            primitive: key.as_str().into(),
            to,
            chroma: None,
            ratio: None,
        },
        Fix::MoveLightness {
            key,
            to,
            chroma,
            ratio,
        } => FixReport {
            kind: "moveLightness".into(),
            primitive: key.as_str().into(),
            to,
            chroma: Some(chroma),
            ratio: Some(ratio),
        },
    }
}

pub fn list_presets() -> PresetList {
    let presets: Vec<PresetEntry> = preset_names()
        .iter()
        .filter_map(|name| preset(name))
        .map(|p| PresetEntry {
            name: p.name,
            mode: p.mode.as_str().to_string(),
        })
        .collect();
    PresetList {
        count: presets.len(),
        presets,
    }
}

pub fn get_palette(input: &str) -> Result<Value, ToolError> {
    Ok(palette_value(&resolve_palette(input)?))
}

pub fn audit_report(palette: &Palette) -> AuditReport {
    let audit = audit(palette);
    AuditReport {
        palette: palette.name.clone(),
        mode: palette.mode.as_str().to_string(),
        failures: audit.failures(),
        warnings: audit.has_warnings(),
        checks: audit
            .contrast
            .iter()
            .map(|c| CheckReport {
                name: c.name.clone(),
                layer: c.layer.to_string(),
                role: c.role.to_string(),
                fg: oklch_to_hex(c.fg),
                fg_oklch: format_oklch(c.fg),
                bg: oklch_to_hex(c.bg),
                bg_oklch: format_oklch(c.bg),
                background: c.bg_name.to_string(),
                floor: c.floor,
                ratio: c.ratio,
                grade: c.grade.to_string(),
                pass: c.pass(),
                fix: c.fix.map(fix_report),
            })
            .collect(),
        ladder: audit
            .ladder
            .iter()
            .map(|s| LadderReport {
                from: s.from.as_str().to_string(),
                to: s.to.as_str().to_string(),
                delta_e: s.d,
                pass: s.pass(),
            })
            .collect(),
        gamut: audit
            .gamut
            .iter()
            .map(|i| GamutReport {
                primitive: i.key.as_str().to_string(),
                current: oklch_to_hex(i.current),
                max_chroma: i.max_chroma,
                fix: fix_report(i.fix),
            })
            .collect(),
    }
}

/// Apply the fix attached to the named failing check (a contrast row name such
/// as `text/bg`, or a primitive name such as `red` for a gamut issue).
pub fn fix_palette(input: &str, check: &str) -> Result<FixOutcome, ToolError> {
    fix_outcome(&resolve_palette(input)?, check)
}

pub fn fix_outcome(palette: &Palette, check: &str) -> Result<FixOutcome, ToolError> {
    let mut palette = palette.clone();
    let before = audit(&palette);

    let contrast = before.contrast.iter().find(|c| c.name == check);
    let gamut = before.gamut.iter().find(|i| i.key.as_str() == check);
    let fix = match (contrast.and_then(|c| c.fix), gamut.map(|i| i.fix)) {
        (Some(fix), _) => fix,
        (None, Some(fix)) => fix,
        (None, None) if contrast.is_some_and(|c| c.pass()) => {
            return Err(ToolError::new(format!(
                "{check} already passes; there is no fix to apply"
            )));
        }
        (None, None) if let Some(row) = contrast => {
            return Err(ToolError::new(format!(
                "{check} is {:.2}:1 and both colours are mid-tones, so no single move reaches {}:1; move {} away from the middle first",
                row.ratio, row.floor, row.bg_name
            )));
        }
        (None, None) => {
            let mut failing: Vec<&str> = before
                .contrast
                .iter()
                .filter(|c| !c.pass())
                .map(|c| c.name.as_str())
                .collect();
            failing.extend(before.gamut.iter().map(|i| i.key.as_str()));
            return Err(ToolError::new(format!(
                "no failing check named {check}; failing checks: {}",
                failing.join(", ")
            )));
        }
    };

    apply_fix(&mut palette, fix);
    let after = audit(&palette);
    let resolved = match contrast {
        Some(c) => after
            .contrast
            .iter()
            .find(|row| row.name == c.name)
            .is_some_and(|row| row.pass()),
        None => !after.gamut.iter().any(|i| i.key.as_str() == check),
    };

    Ok(FixOutcome {
        check: check.to_string(),
        palette: palette_value(&palette),
        change: fix_report(fix),
        failures_before: before.failures(),
        failures_after: after.failures(),
        resolved,
    })
}

/// Apply every fix that can be applied, and say which checks it cleared.
pub fn fix_everything(palette: &Palette) -> (Palette, FixAllReport) {
    let mut fixed = palette.clone();
    let cleared = fix_all(&mut fixed, |_| false);
    let report = FixAllReport {
        cleared,
        failures_before: audit(palette).failures(),
        failures_after: audit(&fixed).failures(),
    };
    (fixed, report)
}

pub fn audit_palette(input: &str) -> Result<AuditReport, ToolError> {
    Ok(audit_report(&resolve_palette(input)?))
}

pub fn export_report(
    palette: &Palette,
    target: &str,
    notes: &str,
) -> Result<ExportReport, ToolError> {
    let content = render_target(target, palette, notes).map_err(ToolError::new)?;
    let filename = filename_for(target, palette)
        .ok_or_else(|| ToolError::new(format!("unknown target: {target}")))?;
    Ok(ExportReport {
        target: target.to_string(),
        filename,
        content,
    })
}

pub fn export_palette(input: &str, target: &str, notes: &str) -> Result<ExportReport, ToolError> {
    export_report(&resolve_palette(input)?, target, notes)
}

pub fn import_palette(format: ImportFormat, content: &str) -> Result<Value, ToolError> {
    let palette = match format {
        ImportFormat::Native => {
            from_native_json(content).map_err(|e| ToolError::new(e.to_string()))?
        }
        ImportFormat::Base16 | ImportFormat::Base24 => {
            import_scheme(content, None).map_err(|e| ToolError::new(e.to_string()))?
        }
    };
    Ok(palette_value(&palette))
}

/// base24 slots are the widest portable view of a palette, so they are what a
/// side-by-side comparison reports.
pub fn compare_report(left: &Palette, right: &Palette) -> CompareReport {
    let left_slots = base24_slots(left);
    let right_slots = base24_slots(right);
    let diffs: Vec<SlotDiff> = left_slots
        .iter()
        .zip(right_slots.iter())
        .filter(|((_, l), (_, r))| l != r)
        .map(|((slot, l), (_, r))| SlotDiff {
            slot: slot.to_string(),
            left: l.clone(),
            right: r.clone(),
        })
        .collect();
    CompareReport {
        left: left.name.clone(),
        right: right.name.clone(),
        slots: left_slots.len(),
        changed: diffs.len(),
        diffs,
    }
}

pub fn compare_palette(left: &str, right: &str) -> Result<CompareReport, ToolError> {
    Ok(compare_report(
        &resolve_palette(left)?,
        &resolve_palette(right)?,
    ))
}

/// Three or more palettes: all 17 primitives, measured from the first one.
pub fn compare_report_multi(palettes: &[Palette]) -> Result<MultiCompareReport, ToolError> {
    let matrix = compare_palettes(palettes).map_err(|e| ToolError::new(e.to_string()))?;
    Ok(MultiCompareReport {
        palettes: matrix
            .palettes
            .into_iter()
            .map(|p| MultiCompareSummary {
                name: p.name,
                mode: p.mode.as_str().to_string(),
                fail_count: p.fail_count,
                total_checks: p.total_checks,
                text_bg_ratio: p.text_bg_ratio,
                accent_bg_ratio: p.accent_bg_ratio,
                worst_ratio: p.worst_ratio,
                ladder_pass: p.ladder_pass,
                mean_delta_from_primary: p.mean_delta_from_primary,
            })
            .collect(),
        rows: matrix
            .rows
            .into_iter()
            .map(|r| MultiCompareRow {
                key: r.key.as_str().to_string(),
                group: match r.group {
                    themr_engine::map::Group::Neutral => "neutral",
                    themr_engine::map::Group::Text => "text",
                    themr_engine::map::Group::Hue => "hue",
                }
                .to_string(),
                cells: r
                    .cells
                    .into_iter()
                    .map(|c| MultiCompareCell {
                        hex: c.hex,
                        oklch: format_oklch(c.oklch),
                        delta_e_from_primary: c.delta_e_from_primary,
                        dl: c.dl,
                        dc: c.dc,
                    })
                    .collect(),
            })
            .collect(),
    })
}

pub fn fuse_palettes_resolved(
    name: String,
    sources: Vec<FusionSource>,
    raw_locks: &BTreeMap<String, usize>,
    foundations_from: usize,
    mappings_from: usize,
    auto_fit_contrast: bool,
) -> Result<FuseReport, ToolError> {
    let mut locks = BTreeMap::new();
    for (k, &idx) in raw_locks {
        let key = PrimitiveKey::from_name(k)
            .ok_or_else(|| ToolError::new(format!("unknown primitive lock key: {k}")))?;
        locks.insert(key, idx);
    }
    let spec = FusionSpec {
        name,
        sources,
        locks,
        foundations_from,
        mappings_from,
        auto_fit_contrast,
    };
    let outcome = fuse(&spec).map_err(|e| ToolError::new(e.to_string()))?;
    let failures_after = audit(&outcome.palette).failures();
    Ok(FuseReport {
        palette: palette_value(&outcome.palette),
        warnings: outcome.warnings,
        clamped_primitives: outcome
            .clamped_primitives
            .into_iter()
            .map(|k| k.as_str().to_string())
            .collect(),
        auto_fixed_checks: outcome.auto_fixed_checks,
        failures_after,
    })
}

pub fn fuse_palettes(options: &FuseOptions) -> Result<FuseReport, ToolError> {
    let mut sources = Vec::with_capacity(options.sources.len());
    for s in &options.sources {
        let palette = resolve_palette(&s.palette)?;
        sources.push(FusionSource {
            palette,
            weight: s.weight,
            neutrals_weight: s.neutrals_weight,
            text_weight: s.text_weight,
            accents_weight: s.accents_weight,
        });
    }
    fuse_palettes_resolved(
        options.name.clone(),
        sources,
        &options.locks,
        options.foundations_from,
        options.mappings_from,
        options.auto_fit_contrast,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use themr_engine::to_native_json;

    #[test]
    fn import_formats_are_named_like_the_cli_flags() {
        assert_eq!(ImportFormat::Base16.as_str(), "base16");
        assert_eq!(ImportFormat::Base24.as_str(), "base24");
        assert_eq!(ImportFormat::Native.as_str(), "native");
    }

    #[test]
    fn list_contains_the_default_preset_and_both_modes() {
        let list = list_presets();
        assert_eq!(list.count, preset_names().len());
        assert!(list.presets.iter().any(|p| p.name == "Wana Dark"));
        assert!(list.presets.iter().any(|p| p.mode == "light"));
        assert!(list.presets.iter().any(|p| p.mode == "dark"));
    }

    #[test]
    fn get_palette_accepts_a_preset_name() {
        let value = get_palette("Wana Dark").unwrap();
        assert_eq!(value["schema"], "themr.palette/1");
        assert_eq!(value["name"], "Wana Dark");
    }

    #[test]
    fn get_palette_accepts_inline_native_json() {
        let native = get_palette("Nord").unwrap();
        let again = get_palette(&native.to_string()).unwrap();
        assert_eq!(again, native);
    }

    #[test]
    fn preset_names_ignore_case_and_near_misses_get_a_hint() {
        assert_eq!(resolve_palette("wana dark").unwrap().name, "Wana Dark");
        assert_eq!(resolve_palette("ROSÉ PINE").unwrap().name, "Rosé Pine");
        let err = resolve_palette("gruvbox").unwrap_err();
        assert!(err.message().contains("Gruvbox Dark"), "{err}");
    }

    #[test]
    fn a_check_no_single_move_can_clear_says_so() {
        let grey = themr_engine::hex_to_oklch("#777777");
        let mut p = preset("Wana Dark").unwrap();
        p.neutral.bg = grey;
        p.text.text = grey;
        let err = fix_outcome(&p, "text/bg").unwrap_err();
        assert!(err.message().contains("mid-tones"), "{err}");
    }

    #[test]
    fn unknown_palettes_are_errors() {
        let err = get_palette("No Such Palette").unwrap_err();
        assert!(err.message().contains("No Such Palette"), "{err}");
    }

    #[test]
    fn audit_reports_numbers_and_fixes() {
        let report = audit_palette("Wana Dark").unwrap();
        assert_eq!(report.checks.len(), 26);
        assert_eq!(report.failures, 0);
        let row = report.checks.iter().find(|c| c.name == "text/bg").unwrap();
        assert!(row.pass);
        assert!(row.ratio >= row.floor);
        assert!(row.fg.starts_with('#'));
        assert!(row.fix.is_none());
    }

    #[test]
    fn audit_flags_a_flattened_palette_with_a_fix() {
        let mut flat = preset("Wana Dark").unwrap();
        flat.text.text = flat.neutral.bg;
        let report = audit_palette(&to_native_json(&flat)).unwrap();
        let row = report.checks.iter().find(|c| c.name == "text/bg").unwrap();
        assert!(!row.pass);
        let fix = row.fix.as_ref().expect("a fix with numbers");
        assert_eq!(fix.kind, "moveLightness");
        assert_eq!(fix.primitive, "text");
        assert!(fix.ratio.expect("ratio") >= row.floor);
    }

    #[test]
    fn fix_applies_a_contrast_fix_and_clears_the_row() {
        let mut flat = preset("Wana Dark").unwrap();
        flat.text.text = flat.neutral.bg;
        let outcome = fix_palette(&to_native_json(&flat), "text/bg").unwrap();
        assert_eq!(outcome.check, "text/bg");
        assert!(outcome.resolved);
        assert!(outcome.failures_after <= outcome.failures_before);
        let fixed = from_native_json(&outcome.palette.to_string()).unwrap();
        assert!(fixed.text.text.l > flat.text.text.l);
    }

    #[test]
    fn fix_applies_a_gamut_fix_by_primitive_name() {
        let mut hot = preset("Wana Dark").unwrap();
        hot.hues.orange = themr_engine::Oklch::new(0.54, 0.2, 68.5);
        let outcome = fix_palette(&to_native_json(&hot), "orange").unwrap();
        assert_eq!(outcome.change.kind, "clampChroma");
        assert_eq!(outcome.change.primitive, "orange");
        assert!(outcome.resolved);
    }

    #[test]
    fn fix_refuses_a_passing_check() {
        let err = fix_palette("Wana Dark", "text/bg").unwrap_err();
        assert!(err.message().contains("already passes"), "{err}");
    }

    #[test]
    fn fix_names_the_failing_checks_it_does_know() {
        let err = fix_palette("Wana Dark", "nope").unwrap_err();
        assert!(
            err.message().contains("no failing check named nope"),
            "{err}"
        );
    }

    #[test]
    fn export_returns_the_rendered_target_and_its_filename() {
        let report = export_palette("Wana Dark", "base24", "").unwrap();
        assert!(report.content.starts_with("system: \"base24\""));
        assert_eq!(report.filename, "wana-dark.base24.yaml");
    }

    #[test]
    fn export_rejects_an_unknown_target() {
        let err = export_palette("Wana Dark", "nope", "").unwrap_err();
        assert!(err.message().contains("unknown target"), "{err}");
    }

    #[test]
    fn import_reads_base24_slots_into_a_native_document() {
        let scheme = "base00: \"282828\"\nbase02: \"3c3836\"\nbase05: \"ebdbb2\"\nbase08: \"fb4934\"\nbase0B: \"b8bb26\"\nbase0D: \"83a598\"\n";
        let value = import_palette(ImportFormat::Base24, scheme).unwrap();
        assert_eq!(value["schema"], "themr.palette/1");
        assert_eq!(value["mode"], "dark");
    }

    #[test]
    fn import_native_round_trips() {
        let native = get_palette("Wana Dark").unwrap();
        let value = import_palette(ImportFormat::Native, &native.to_string()).unwrap();
        assert_eq!(value, native);
    }

    #[test]
    fn import_reports_a_scheme_without_slots() {
        let err = import_palette(ImportFormat::Base16, "not a scheme").unwrap_err();
        assert!(err.message().contains("no base00"), "{err}");
    }

    #[test]
    fn compare_reports_every_base24_slot_and_only_real_differences() {
        let report = compare_palette("Wana Dark", "Nord").unwrap();
        assert_eq!(report.slots, 24);
        assert!(!report.diffs.is_empty());
        assert_eq!(report.changed, report.diffs.len());
        assert!(report.diffs.iter().all(|d| d.left != d.right));
    }

    #[test]
    fn a_palette_compared_with_itself_has_no_diffs() {
        let report = compare_palette("Wana Dark", "Wana Dark").unwrap();
        assert_eq!(report.changed, 0);
        assert_eq!(report.slots, 24);
    }

    #[test]
    fn fuse_palettes_blends_and_returns_native_json() {
        let report = fuse_palettes(&FuseOptions {
            name: "Wana + Nord".into(),
            sources: vec![
                FuseSourceInput {
                    palette: "Wana Dark".into(),
                    weight: 0.6,
                    neutrals_weight: None,
                    text_weight: None,
                    accents_weight: None,
                },
                FuseSourceInput {
                    palette: "Nord".into(),
                    weight: 0.4,
                    neutrals_weight: None,
                    text_weight: None,
                    accents_weight: None,
                },
            ],
            locks: BTreeMap::new(),
            foundations_from: 0,
            mappings_from: 0,
            auto_fit_contrast: true,
        })
        .unwrap();
        assert_eq!(report.palette["schema"], "themr.palette/1");
        assert_eq!(report.palette["name"], "Wana + Nord");
        assert_eq!(report.failures_after, 0);
    }

    #[test]
    fn multi_compare_returns_all_seventeen_rows() {
        let palettes: Vec<Palette> = ["Wana Dark", "Nord", "Everforest Dark"]
            .iter()
            .map(|name| preset(name).unwrap())
            .collect();
        let report = compare_report_multi(&palettes).unwrap();
        assert_eq!(report.palettes.len(), 3);
        assert_eq!(report.rows.len(), 17);
        assert_eq!(report.rows[0].key, "bg");
    }
}
