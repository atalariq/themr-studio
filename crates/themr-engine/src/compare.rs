//! N-way palette comparison (2..=6 palettes) over all 17 OKLCH primitives plus
//! per-palette audit summaries.

use std::fmt;

use crate::checks::audit;
use crate::color::{Oklch, contrast, delta_e, oklch_to_hex};
use crate::map::{Group, mean_delta, primitive_keys};
use crate::model::{Mode, Palette, PrimitiveKey, SemanticKey};

/// The ladder threshold shared with the audit checks.
const LADDER_FLOOR: f64 = 0.012;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareError(pub String);

impl fmt::Display for CompareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CompareError {}

#[derive(Clone, Debug, PartialEq)]
pub struct ComparePaletteSummary {
    pub name: String,
    pub mode: Mode,
    pub fail_count: usize,
    pub total_checks: usize,
    pub text_bg_ratio: f64,
    pub accent_bg_ratio: f64,
    pub worst_ratio: f64,
    pub ladder_pass: bool,
    pub mean_delta_from_primary: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompareCell {
    pub oklch: Oklch,
    pub hex: String,
    pub delta_e_from_primary: f64,
    pub dl: f64,
    pub dc: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompareRow {
    pub key: PrimitiveKey,
    pub group: Group,
    pub cells: Vec<CompareCell>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompareMatrix {
    pub palettes: Vec<ComparePaletteSummary>,
    pub rows: Vec<CompareRow>,
}

fn group_of(key: PrimitiveKey) -> Group {
    match key {
        PrimitiveKey::Neutral(_) => Group::Neutral,
        PrimitiveKey::Text(_) => Group::Text,
        PrimitiveKey::Hue(_) => Group::Hue,
    }
}

/// Compare between 2 and 6 palettes side-by-side. Index 0 is the primary
/// palette from which per-cell ΔE, ΔL, ΔC and mean ΔE are measured.
pub fn compare_palettes(palettes: &[Palette]) -> Result<CompareMatrix, CompareError> {
    if !(2..=6).contains(&palettes.len()) {
        return Err(CompareError(format!(
            "compare requires between 2 and 6 palettes, got {}",
            palettes.len()
        )));
    }

    let primary = &palettes[0];

    let summaries = palettes
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            let report = audit(p);
            let total_checks = report.contrast.len();
            let fail_count = report.failures();
            let text_bg_ratio = contrast(p.text.text, p.neutral.bg);
            let accent_bg_ratio = contrast(p.semantic_color(SemanticKey::Accent), p.neutral.bg);
            let worst_ratio = report
                .contrast
                .iter()
                .map(|c| c.ratio)
                .fold(f64::INFINITY, f64::min);
            let ladder_pass = report.ladder.iter().all(|s| s.d >= LADDER_FLOOR);
            let mean_delta_from_primary = if idx == 0 {
                0.0
            } else {
                mean_delta(p, primary)
            };

            ComparePaletteSummary {
                name: p.name.clone(),
                mode: p.mode,
                fail_count,
                total_checks,
                text_bg_ratio,
                accent_bg_ratio,
                worst_ratio: if worst_ratio.is_finite() {
                    worst_ratio
                } else {
                    0.0
                },
                ladder_pass,
                mean_delta_from_primary,
            }
        })
        .collect();

    let rows = primitive_keys()
        .into_iter()
        .map(|key| {
            let primary_color = primary.primitive(key);
            let cells = palettes
                .iter()
                .enumerate()
                .map(|(idx, p)| {
                    let c = p.primitive(key);
                    let (de, dl, dc) = if idx == 0 {
                        (0.0, 0.0, 0.0)
                    } else {
                        (
                            delta_e(c, primary_color),
                            c.l - primary_color.l,
                            c.c - primary_color.c,
                        )
                    };
                    CompareCell {
                        oklch: c,
                        hex: oklch_to_hex(c),
                        delta_e_from_primary: de,
                        dl,
                        dc,
                    }
                })
                .collect();
            CompareRow {
                key,
                group: group_of(key),
                cells,
            }
        })
        .collect();

    Ok(CompareMatrix {
        palettes: summaries,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::preset;

    #[test]
    fn rejects_fewer_than_two_or_more_than_six_palettes() {
        let p = preset("Wana Dark").unwrap();
        assert!(compare_palettes(&[]).is_err());
        assert!(compare_palettes(std::slice::from_ref(&p)).is_err());
        let seven = vec![p; 7];
        assert!(compare_palettes(&seven).is_err());
    }

    #[test]
    fn compares_two_to_six_palettes_over_all_seventeen_primitives() {
        let names = [
            "Wana Dark",
            "Wana Light",
            "Nord",
            "Gruvbox Dark",
            "Everforest Dark",
            "Catppuccin Mocha",
        ];
        let palettes: Vec<Palette> = names.iter().map(|n| preset(n).unwrap()).collect();
        let matrix = compare_palettes(&palettes).unwrap();

        assert_eq!(matrix.palettes.len(), 6);
        assert_eq!(matrix.rows.len(), 17);
        assert_eq!(matrix.palettes[0].mean_delta_from_primary, 0.0);
        assert!(matrix.palettes[1].mean_delta_from_primary > 0.2);

        for row in &matrix.rows {
            assert_eq!(row.cells.len(), 6);
            assert_eq!(row.cells[0].delta_e_from_primary, 0.0);
            assert_eq!(row.cells[0].dl, 0.0);
            assert_eq!(row.cells[0].dc, 0.0);
            for cell in &row.cells {
                assert!(cell.hex.starts_with('#'));
            }
        }
    }

    #[test]
    fn comparison_is_deterministic_and_preserves_primitive_order() {
        let a = preset("Wana Dark").unwrap();
        let b = preset("Nord").unwrap();
        let m1 = compare_palettes(&[a.clone(), b.clone()]).unwrap();
        let m2 = compare_palettes(&[a, b]).unwrap();
        assert_eq!(m1, m2);
        let keys: Vec<PrimitiveKey> = m1.rows.iter().map(|r| r.key).collect();
        assert_eq!(keys, primitive_keys());
    }

    #[test]
    fn summary_carries_audit_metrics() {
        let a = preset("Wana Dark").unwrap();
        let b = preset("Wana Light").unwrap();
        let matrix = compare_palettes(&[a, b]).unwrap();
        assert_eq!(matrix.palettes[0].total_checks, 26);
        assert_eq!(matrix.palettes[0].fail_count, 0);
        assert!(matrix.palettes[0].text_bg_ratio >= 7.0);
        assert!(matrix.palettes[0].accent_bg_ratio >= 4.5);
        assert!(matrix.palettes[0].worst_ratio >= 3.0);
        assert!(matrix.palettes[0].ladder_pass);
    }
}
