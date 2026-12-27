//! Pure colour engine and token model for themr studio.
//!
//! No framework, no network, no globals. `themr-engine` is the contract every
//! surface (this app, the CLI, the MCP server) reads; keep it free of UI concerns.

pub mod checks;
pub mod color;
pub mod compare;
pub mod export;
pub mod foundations;
pub mod fusion;
pub mod history;
pub mod import;
pub mod live;
pub mod map;
pub mod model;
pub mod native;
pub mod presets;
pub mod ramp;
pub mod share;

pub use checks::{
    Audit, ChromeCheck, ContrastCheck, Fix, GamutIssue, apply_fix, audit, chrome_checks, fix_all,
    focus_color,
};
pub use color::{
    HexError, Oklch, clamp_chroma, contrast, contrast_hex, delta_e, fit_lightness, format_oklch,
    hex_to_oklch, hex_to_rgb, in_gamut, max_chroma, oklch_to_hex, oklch_to_linear, oklch_to_rgb,
    parse_hex, parse_hex_keeping_hue, parse_oklch, rgb_to_oklch, wcag_grade,
};
pub use compare::{
    CompareCell, CompareError, CompareMatrix, ComparePaletteSummary, CompareRow, compare_palettes,
};
pub use export::{TARGETS, Target, filename_for, render_target, target, targets};
pub use foundations::{Foundations, Motion, Spacing, Typography};
pub use fusion::{FusionError, FusionOutcome, FusionSource, FusionSpec, fuse};
pub use history::{HISTORY_LIMIT, History, can_redo, can_undo, commit, create_history, redo, undo};
pub use import::{
    ImportError, SlotMap, Slots, import_scheme, palette_from_slots, palette_from_slots_with_map,
    parse_scheme, parse_slot_map,
};
pub use model::{
    HueKey, LADDER_FLOOR, Mode, NeutralKey, Palette, PrimitiveKey, ResolvableKey, SemanticKey,
    SyntaxKey, SyntaxTarget, TextKey,
};
pub use native::{NativeError, from_native_json, is_native_json, to_native_json};
pub use presets::{DEFAULT_PRESET, all_presets, preset, preset_names};
pub use share::{ShareError, decode_palette, encode_palette};
