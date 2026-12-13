//! Pure tool logic shared by the CLI and the MCP server.
//!
//! Nothing here reads a file, writes stdout, or knows about a transport: every
//! function takes strings and returns a serialisable report, so the MCP tools
//! are unit tested without an MCP client and the CLI `--json` output is the
//! same document the tools return.

use clap::ValueEnum;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use themr_engine::export::base16::base24_slots;
use themr_engine::{
    Fix, Palette, apply_fix, audit, filename_for, format_oklch, from_native_json, import_scheme,
    is_native_json, oklch_to_hex, preset, preset_names, render_target, to_native_json,
};

/// A failure the caller can report as-is: a bad palette reference, an unknown
/// target, a check that has nothing to fix.
#[derive(Debug)]
pub struct ToolError(String);

impl ToolError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    pub fn message(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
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

/// The engine's ladder threshold: below this two neutral steps read as one.
const LADDER_FLOOR: f64 = 0.012;

/// Resolve a palette reference: a preset name or an inline native document.
pub fn resolve_palette(input: &str) -> Result<Palette, ToolError> {
    let input = input.trim();
    if is_native_json(input) {
        return from_native_json(input).map_err(|e| ToolError::new(e.to_string()));
    }
    preset(input).ok_or_else(|| {
        ToolError::new(format!(
            "unknown palette: {input}; pass a preset name or a native JSON document"
        ))
    })
}

/// The native v1 document as a JSON value, so a tool result carries a schema
/// and not just the bare palette.
pub fn native_value(palette: &Palette) -> Result<Value, ToolError> {
    serde_json::from_str(&to_native_json(palette))
        .map_err(|e| ToolError::new(format!("could not serialise the palette: {e}")))
}

fn fix_report(fix: Fix) -> FixReport {
    match fix {
        Fix::ClampChroma { key, to } => FixReport {
            kind: "clampChroma".into(),
            primitive: key.as_str().into(),
            to,
            ratio: None,
        },
        Fix::MoveLightness { key, to, ratio } => FixReport {
            kind: "moveLightness".into(),
            primitive: key.as_str().into(),
            to,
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
    native_value(&resolve_palette(input)?)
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
                pass: s.d >= LADDER_FLOOR,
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
        (None, None) if contrast.is_some() => {
            return Err(ToolError::new(format!(
                "{check} already passes; there is no fix to apply"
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
        palette: native_value(&palette)?,
        change: fix_report(fix),
        failures_before: before.failures(),
        failures_after: after.failures(),
        resolved,
    })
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
    native_value(&palette)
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(report.filename, "wana-dark-dark.base24.yaml");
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
}
