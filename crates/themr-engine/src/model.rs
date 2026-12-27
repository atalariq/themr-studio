//! The token model. Three layers, kept apart on purpose:
//!
//!   primitives  the colours you actually edit (neutral ramp, text ramp, hues)
//!   semantic    names that mean something in a UI, mapped onto a hue
//!   syntax      code roles, mapped onto a hue or a text ramp
//!
//! A semantic token has no colour of its own. It points at a hue. That is what
//! makes a palette portable: swap the mapping, keep the geometry.
//!
//! A palette that came from a slot-mapped scheme also carries a `slot_map`:
//! editing a mapped token rewrites its base slot. `passthrough` slots are kept
//! exactly as imported until the token they derive from changes.

use std::collections::BTreeMap;

use crate::foundations::Foundations;
use serde::{Deserialize, Serialize};

use crate::color::{Oklch, delta_e};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Dark,
    Light,
}

impl Mode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Mode::Dark => "dark",
            Mode::Light => "light",
        }
    }

    /// The mode a canvas implies. Editing the canvas past the middle flips it,
    /// so derived slots and generated docs never describe the other variant.
    pub fn of_canvas(bg: Oklch) -> Self {
        if bg.l > 0.5 { Mode::Light } else { Mode::Dark }
    }

    /// +1 when text needs to get lighter to stand out, -1 when it needs to get darker.
    pub fn direction(self) -> f64 {
        match self {
            Mode::Dark => 1.0,
            Mode::Light => -1.0,
        }
    }
}

macro_rules! key_enum {
    ($name:ident, $($variant:ident => $text:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            pub const fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }
        }
    };
}

key_enum!(
    NeutralKey,
    Bg => "bg",
    BgDim => "bgDim",
    Surface => "surface",
    Overlay => "overlay",
    Border => "border"
);

key_enum!(
    TextKey,
    Text => "text",
    Muted => "muted",
    Faint => "faint"
);

key_enum!(
    HueKey,
    Red => "red",
    Orange => "orange",
    Yellow => "yellow",
    Green => "green",
    Cyan => "cyan",
    Blue => "blue",
    Purple => "purple",
    Magenta => "magenta",
    Brown => "brown"
);

key_enum!(
    SemanticKey,
    Accent => "accent",
    Success => "success",
    Warning => "warning",
    Error => "error",
    Info => "info"
);

// Sixteen roles cover treesitter's highlight groups and LSP semantic tokens.
// Granularity that has no field here degrades through `fallback`:
// method->function, class->type, namespace->type, parameter->variable,
// property->variable, punctuation->faint text, macro->keyword, regexp->string.
key_enum!(
    SyntaxKey,
    Keyword => "keyword",
    String => "string",
    Number => "number",
    Constant => "constant",
    Comment => "comment",
    Function => "function",
    Method => "method",
    Type => "type",
    Class => "class",
    Namespace => "namespace",
    Variable => "variable",
    Parameter => "parameter",
    Property => "property",
    Operator => "operator",
    Punctuation => "punctuation",
    Macro => "macro"
);

/// A syntax role points at a hue, or at one of the text ramps (comments,
/// punctuation). Stored as a bare string in the native format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SyntaxTarget {
    Hue(HueKey),
    Text(TextKey),
}

impl SyntaxTarget {
    pub const fn as_str(self) -> &'static str {
        match self {
            SyntaxTarget::Hue(h) => h.as_str(),
            SyntaxTarget::Text(t) => t.as_str(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Neutral {
    pub bg: Oklch,
    pub bg_dim: Oklch,
    pub surface: Oklch,
    pub overlay: Oklch,
    pub border: Oklch,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Text {
    pub text: Oklch,
    pub muted: Oklch,
    pub faint: Oklch,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hues {
    pub red: Oklch,
    pub orange: Oklch,
    pub yellow: Oklch,
    pub green: Oklch,
    pub cyan: Oklch,
    pub blue: Oklch,
    pub purple: Oklch,
    pub magenta: Oklch,
    pub brown: Oklch,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Semantic {
    pub accent: HueKey,
    pub success: HueKey,
    pub warning: HueKey,
    pub error: HueKey,
    pub info: HueKey,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Syntax {
    pub keyword: SyntaxTarget,
    pub string: SyntaxTarget,
    pub number: SyntaxTarget,
    pub constant: SyntaxTarget,
    pub comment: SyntaxTarget,
    pub function: SyntaxTarget,
    pub method: SyntaxTarget,
    #[serde(rename = "type")]
    pub type_: SyntaxTarget,
    pub class: SyntaxTarget,
    pub namespace: SyntaxTarget,
    pub variable: SyntaxTarget,
    pub parameter: SyntaxTarget,
    pub property: SyntaxTarget,
    pub operator: SyntaxTarget,
    pub punctuation: SyntaxTarget,
    #[serde(rename = "macro")]
    pub macro_: SyntaxTarget,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub mode: Mode,
    /// Credit for the scheme, from an imported file or an upstream preset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    pub neutral: Neutral,
    pub text: Text,
    pub hues: Hues,
    pub semantic: Semantic,
    pub syntax: Syntax,
    /// Token role -> base slot, for schemes that say which slot carries which
    /// token. Empty for generic palettes, which derive their slots instead.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slot_map: BTreeMap<String, String>,
    /// Imported slots no token consumes, kept so export returns them as they
    /// arrived.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub passthrough: BTreeMap<String, String>,
    /// Typography, spacing and motion: the foundations below colour.
    #[serde(default, skip_serializing_if = "Foundations::is_default")]
    pub foundations: Foundations,
    /// Top-level keys this version does not understand, kept so a document
    /// written by a newer reader returns unchanged. A future `pair` block
    /// lands here until the model grows a field for it.
    ///
    /// Skipped by serde: a document owns these keys, and the native reader and
    /// writer move them across. Flattening the map here as well would leave two
    /// collectors competing for the same keys.
    #[serde(skip)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Neutral {
    pub fn get(&self, key: NeutralKey) -> Oklch {
        match key {
            NeutralKey::Bg => self.bg,
            NeutralKey::BgDim => self.bg_dim,
            NeutralKey::Surface => self.surface,
            NeutralKey::Overlay => self.overlay,
            NeutralKey::Border => self.border,
        }
    }

    pub fn set(&mut self, key: NeutralKey, value: Oklch) {
        match key {
            NeutralKey::Bg => self.bg = value,
            NeutralKey::BgDim => self.bg_dim = value,
            NeutralKey::Surface => self.surface = value,
            NeutralKey::Overlay => self.overlay = value,
            NeutralKey::Border => self.border = value,
        }
    }
}

impl Text {
    pub fn get(&self, key: TextKey) -> Oklch {
        match key {
            TextKey::Text => self.text,
            TextKey::Muted => self.muted,
            TextKey::Faint => self.faint,
        }
    }

    pub fn set(&mut self, key: TextKey, value: Oklch) {
        match key {
            TextKey::Text => self.text = value,
            TextKey::Muted => self.muted = value,
            TextKey::Faint => self.faint = value,
        }
    }
}

impl Hues {
    pub fn get(&self, key: HueKey) -> Oklch {
        match key {
            HueKey::Red => self.red,
            HueKey::Orange => self.orange,
            HueKey::Yellow => self.yellow,
            HueKey::Green => self.green,
            HueKey::Cyan => self.cyan,
            HueKey::Blue => self.blue,
            HueKey::Purple => self.purple,
            HueKey::Magenta => self.magenta,
            HueKey::Brown => self.brown,
        }
    }

    pub fn set(&mut self, key: HueKey, value: Oklch) {
        match key {
            HueKey::Red => self.red = value,
            HueKey::Orange => self.orange = value,
            HueKey::Yellow => self.yellow = value,
            HueKey::Green => self.green = value,
            HueKey::Cyan => self.cyan = value,
            HueKey::Blue => self.blue = value,
            HueKey::Purple => self.purple = value,
            HueKey::Magenta => self.magenta = value,
            HueKey::Brown => self.brown = value,
        }
    }
}

impl Semantic {
    pub fn default_mapping() -> Self {
        Self {
            accent: HueKey::Green,
            success: HueKey::Green,
            warning: HueKey::Orange,
            error: HueKey::Red,
            info: HueKey::Blue,
        }
    }

    pub const fn wana() -> Self {
        Self {
            accent: HueKey::Orange,
            success: HueKey::Green,
            warning: HueKey::Yellow,
            error: HueKey::Red,
            info: HueKey::Blue,
        }
    }

    pub fn get(&self, key: SemanticKey) -> HueKey {
        match key {
            SemanticKey::Accent => self.accent,
            SemanticKey::Success => self.success,
            SemanticKey::Warning => self.warning,
            SemanticKey::Error => self.error,
            SemanticKey::Info => self.info,
        }
    }

    pub fn set(&mut self, key: SemanticKey, hue: HueKey) {
        match key {
            SemanticKey::Accent => self.accent = hue,
            SemanticKey::Success => self.success = hue,
            SemanticKey::Warning => self.warning = hue,
            SemanticKey::Error => self.error = hue,
            SemanticKey::Info => self.info = hue,
        }
    }
}

impl Syntax {
    pub fn get(&self, key: SyntaxKey) -> SyntaxTarget {
        match key {
            SyntaxKey::Keyword => self.keyword,
            SyntaxKey::String => self.string,
            SyntaxKey::Number => self.number,
            SyntaxKey::Constant => self.constant,
            SyntaxKey::Comment => self.comment,
            SyntaxKey::Function => self.function,
            SyntaxKey::Method => self.method,
            SyntaxKey::Type => self.type_,
            SyntaxKey::Class => self.class,
            SyntaxKey::Namespace => self.namespace,
            SyntaxKey::Variable => self.variable,
            SyntaxKey::Parameter => self.parameter,
            SyntaxKey::Property => self.property,
            SyntaxKey::Operator => self.operator,
            SyntaxKey::Punctuation => self.punctuation,
            SyntaxKey::Macro => self.macro_,
        }
    }

    pub fn set(&mut self, key: SyntaxKey, target: SyntaxTarget) {
        match key {
            SyntaxKey::Keyword => self.keyword = target,
            SyntaxKey::String => self.string = target,
            SyntaxKey::Number => self.number = target,
            SyntaxKey::Constant => self.constant = target,
            SyntaxKey::Comment => self.comment = target,
            SyntaxKey::Function => self.function = target,
            SyntaxKey::Method => self.method = target,
            SyntaxKey::Type => self.type_ = target,
            SyntaxKey::Class => self.class = target,
            SyntaxKey::Namespace => self.namespace = target,
            SyntaxKey::Variable => self.variable = target,
            SyntaxKey::Parameter => self.parameter = target,
            SyntaxKey::Property => self.property = target,
            SyntaxKey::Operator => self.operator = target,
            SyntaxKey::Punctuation => self.punctuation = target,
            SyntaxKey::Macro => self.macro_ = target,
        }
    }
}

const fn hue(h: HueKey) -> SyntaxTarget {
    SyntaxTarget::Hue(h)
}

const fn txt(t: TextKey) -> SyntaxTarget {
    SyntaxTarget::Text(t)
}

impl Syntax {
    /// Wana reading: orange keywords, green strings, yellow calls, cyan types.
    pub const fn wana() -> Self {
        Self {
            keyword: hue(HueKey::Orange),
            string: hue(HueKey::Green),
            number: hue(HueKey::Magenta),
            constant: hue(HueKey::Magenta),
            comment: txt(TextKey::Muted),
            function: hue(HueKey::Yellow),
            method: hue(HueKey::Yellow),
            type_: hue(HueKey::Cyan),
            class: hue(HueKey::Cyan),
            namespace: hue(HueKey::Purple),
            variable: txt(TextKey::Text),
            parameter: txt(TextKey::Text),
            property: hue(HueKey::Blue),
            operator: hue(HueKey::Brown),
            punctuation: txt(TextKey::Faint),
            macro_: hue(HueKey::Red),
        }
    }

    /// Warm-terminal reading: keywords red, strings green, calls blue.
    pub const fn gruvbox() -> Self {
        Self {
            keyword: hue(HueKey::Red),
            string: hue(HueKey::Green),
            number: hue(HueKey::Purple),
            constant: hue(HueKey::Purple),
            comment: txt(TextKey::Muted),
            function: hue(HueKey::Blue),
            method: hue(HueKey::Blue),
            type_: hue(HueKey::Yellow),
            class: hue(HueKey::Yellow),
            namespace: hue(HueKey::Cyan),
            variable: txt(TextKey::Text),
            parameter: txt(TextKey::Text),
            property: hue(HueKey::Cyan),
            operator: hue(HueKey::Orange),
            punctuation: txt(TextKey::Faint),
            macro_: hue(HueKey::Red),
        }
    }

    /// Classic reading: keywords magenta, strings yellow, calls green.
    pub const fn classic() -> Self {
        Self {
            keyword: hue(HueKey::Magenta),
            string: hue(HueKey::Yellow),
            number: hue(HueKey::Orange),
            constant: hue(HueKey::Orange),
            comment: txt(TextKey::Faint),
            function: hue(HueKey::Green),
            method: hue(HueKey::Green),
            type_: hue(HueKey::Cyan),
            class: hue(HueKey::Cyan),
            namespace: hue(HueKey::Blue),
            variable: txt(TextKey::Text),
            parameter: txt(TextKey::Text),
            property: hue(HueKey::Blue),
            operator: hue(HueKey::Magenta),
            punctuation: txt(TextKey::Faint),
            macro_: hue(HueKey::Magenta),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PrimitiveKey {
    Neutral(NeutralKey),
    Text(TextKey),
    Hue(HueKey),
}

impl PrimitiveKey {
    pub fn as_str(self) -> &'static str {
        match self {
            PrimitiveKey::Neutral(k) => k.as_str(),
            PrimitiveKey::Text(k) => k.as_str(),
            PrimitiveKey::Hue(k) => k.as_str(),
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        let trimmed = name.trim();
        if let Some(k) = NeutralKey::ALL
            .iter()
            .find(|k| k.as_str().eq_ignore_ascii_case(trimmed))
        {
            return Some(PrimitiveKey::Neutral(*k));
        }
        if let Some(k) = TextKey::ALL
            .iter()
            .find(|k| k.as_str().eq_ignore_ascii_case(trimmed))
        {
            return Some(PrimitiveKey::Text(*k));
        }
        if let Some(k) = HueKey::ALL
            .iter()
            .find(|k| k.as_str().eq_ignore_ascii_case(trimmed))
        {
            return Some(PrimitiveKey::Hue(*k));
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResolvableKey {
    Semantic(SemanticKey),
    Syntax(SyntaxKey),
}

pub(crate) fn dependent_slots(key: PrimitiveKey) -> &'static [&'static str] {
    match key {
        PrimitiveKey::Neutral(NeutralKey::Bg) => &["base10", "base11"],
        PrimitiveKey::Text(TextKey::Text) => &["base06", "base07"],
        PrimitiveKey::Hue(HueKey::Red) => &["base12"],
        PrimitiveKey::Hue(HueKey::Yellow) => &["base13"],
        PrimitiveKey::Hue(HueKey::Green) => &["base14"],
        PrimitiveKey::Hue(HueKey::Cyan) => &["base15"],
        PrimitiveKey::Hue(HueKey::Blue) => &["base16"],
        PrimitiveKey::Hue(HueKey::Magenta) => &["base17"],
        _ => &[],
    }
}

impl Palette {
    pub fn primitive(&self, key: PrimitiveKey) -> Oklch {
        match key {
            PrimitiveKey::Neutral(k) => self.neutral.get(k),
            PrimitiveKey::Text(k) => self.text.get(k),
            PrimitiveKey::Hue(k) => self.hues.get(k),
        }
    }

    pub fn set_primitive(&mut self, key: PrimitiveKey, value: Oklch) {
        if self.primitive(key) == value {
            return;
        }
        // These slots are derived from the token when nothing is imported, so an
        // imported copy is stale once the token moves.
        for slot in dependent_slots(key) {
            self.passthrough.remove(*slot);
        }
        if key == PrimitiveKey::Neutral(NeutralKey::Bg) {
            self.mode = Mode::of_canvas(value);
        }
        match key {
            PrimitiveKey::Neutral(k) => self.neutral.set(k, value),
            PrimitiveKey::Text(k) => self.text.set(k, value),
            PrimitiveKey::Hue(k) => self.hues.set(k, value),
        }
    }

    /// The primitive a syntax role lands on after fallback.
    pub fn syntax_primitive(&self, key: SyntaxKey) -> PrimitiveKey {
        match self.syntax.get(key) {
            SyntaxTarget::Hue(h) => PrimitiveKey::Hue(h),
            SyntaxTarget::Text(t) => PrimitiveKey::Text(t),
        }
    }

    pub fn syntax_color(&self, key: SyntaxKey) -> Oklch {
        self.primitive(self.syntax_primitive(key))
    }

    pub fn semantic_color(&self, key: SemanticKey) -> Oklch {
        self.hues.get(self.semantic.get(key))
    }

    pub fn resolve(&self, key: ResolvableKey) -> Oklch {
        match key {
            ResolvableKey::Semantic(k) => self.semantic_color(k),
            ResolvableKey::Syntax(k) => self.syntax_color(k),
        }
    }
}

pub const NEUTRAL_ROLES: [(NeutralKey, &str); 5] = [
    (NeutralKey::Bg, "Page canvas"),
    (NeutralKey::BgDim, "Sunken area, sidebar"),
    (NeutralKey::Surface, "Cards, panels, inputs"),
    (NeutralKey::Overlay, "Popups, tooltips, hover"),
    (NeutralKey::Border, "Dividers, outlines"),
];

pub const TEXT_ROLES: [(TextKey, &str); 3] = [
    (TextKey::Text, "Body text"),
    (TextKey::Muted, "Secondary text, metadata"),
    (TextKey::Faint, "Placeholder, comments"),
];

pub const HUE_ROLES: [(HueKey, &str); 9] = [
    (HueKey::Red, "Red"),
    (HueKey::Orange, "Orange"),
    (HueKey::Yellow, "Yellow"),
    (HueKey::Green, "Green"),
    (HueKey::Cyan, "Cyan"),
    (HueKey::Blue, "Blue"),
    (HueKey::Purple, "Purple"),
    (HueKey::Magenta, "Magenta"),
    (HueKey::Brown, "Brown"),
];

pub const SEMANTIC_ROLES: [(SemanticKey, &str); 5] = [
    (SemanticKey::Accent, "Identity, links, focus"),
    (SemanticKey::Success, "Positive status"),
    (SemanticKey::Warning, "Caution"),
    (SemanticKey::Error, "Destructive, invalid"),
    (SemanticKey::Info, "Neutral information"),
];

pub const SYNTAX_ROLES: [(SyntaxKey, &str); 16] = [
    (SyntaxKey::Keyword, "Keywords, control flow"),
    (SyntaxKey::String, "Strings, text literals"),
    (SyntaxKey::Number, "Numbers"),
    (SyntaxKey::Constant, "Constants, booleans"),
    (SyntaxKey::Comment, "Comments, docstrings"),
    (SyntaxKey::Function, "Functions"),
    (SyntaxKey::Method, "Methods (falls back to function)"),
    (SyntaxKey::Type, "Types, structs"),
    (SyntaxKey::Class, "Classes (falls back to type)"),
    (SyntaxKey::Namespace, "Modules (falls back to type)"),
    (SyntaxKey::Variable, "Variables"),
    (SyntaxKey::Parameter, "Parameters (falls back to variable)"),
    (SyntaxKey::Property, "Fields (falls back to variable)"),
    (SyntaxKey::Operator, "Operators"),
    (SyntaxKey::Punctuation, "Punctuation (falls back to faint)"),
    (
        SyntaxKey::Macro,
        "Macros, decorators (falls back to keyword)",
    ),
];

pub fn text_role(key: TextKey) -> &'static str {
    TEXT_ROLES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, r)| *r)
        .unwrap_or("")
}

pub fn neutral_role(key: NeutralKey) -> &'static str {
    NEUTRAL_ROLES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, r)| *r)
        .unwrap_or("")
}

pub fn hue_role(key: HueKey) -> &'static str {
    HUE_ROLES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, r)| *r)
        .unwrap_or("")
}

pub fn semantic_role(key: SemanticKey) -> &'static str {
    SEMANTIC_ROLES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, r)| *r)
        .unwrap_or("")
}

pub fn syntax_role(key: SyntaxKey) -> &'static str {
    SYNTAX_ROLES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, r)| *r)
        .unwrap_or("")
}

/// Below this OKLab distance two neutral steps read as the same surface.
pub const LADDER_FLOOR: f64 = 0.012;

/// Perceptual distance between consecutive steps; the ladder audit uses it.
#[derive(Clone, Debug, PartialEq)]
pub struct LadderStep {
    pub from: NeutralKey,
    pub to: NeutralKey,
    pub d: f64,
}

impl LadderStep {
    pub fn pass(&self) -> bool {
        self.d >= LADDER_FLOOR
    }
}

pub fn delta_e_chain(colors: &[Oklch]) -> Vec<f64> {
    colors.windows(2).map(|w| delta_e(w[0], w[1])).collect()
}

pub fn ladder_steps(palette: &Palette) -> Vec<LadderStep> {
    let keys = NeutralKey::ALL;
    let colors: Vec<Oklch> = keys.iter().map(|k| palette.neutral.get(*k)).collect();
    let ds = delta_e_chain(&colors);
    keys.windows(2)
        .zip(ds)
        .map(|(w, d)| LadderStep {
            from: w[0],
            to: w[1],
            d,
        })
        .collect()
}

/// Every token with its resolved colour, in a stable order.
pub struct FlatToken {
    pub key: String,
    pub value: Oklch,
    pub layer: &'static str,
}

pub fn flatten(p: &Palette) -> Vec<FlatToken> {
    let mut out = Vec::with_capacity(38);
    for k in NeutralKey::ALL {
        out.push(FlatToken {
            key: k.as_str().into(),
            value: p.neutral.get(*k),
            layer: "neutral",
        });
    }
    for k in TextKey::ALL {
        out.push(FlatToken {
            key: k.as_str().into(),
            value: p.text.get(*k),
            layer: "text",
        });
    }
    for k in HueKey::ALL {
        out.push(FlatToken {
            key: k.as_str().into(),
            value: p.hues.get(*k),
            layer: "hue",
        });
    }
    for k in SemanticKey::ALL {
        out.push(FlatToken {
            key: k.as_str().into(),
            value: p.semantic_color(*k),
            layer: "semantic",
        });
    }
    for k in SyntaxKey::ALL {
        out.push(FlatToken {
            key: format!("syntax-{}", k.as_str()),
            value: p.syntax_color(*k),
            layer: "syntax",
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_syntax_role_resolves_to_a_primitive() {
        let mut p = crate::presets::preset("Wana Dark").expect("preset");
        let before = p.syntax_color(SyntaxKey::Comment);
        assert_eq!(before, p.text.muted);
        p.syntax
            .set(SyntaxKey::Comment, SyntaxTarget::Hue(HueKey::Cyan));
        assert_eq!(p.syntax_color(SyntaxKey::Comment), p.hues.cyan);
    }

    #[test]
    fn semantic_follows_the_mapping_not_a_copy() {
        let mut p = crate::presets::preset("Wana Dark").expect("preset");
        p.semantic.accent = HueKey::Cyan;
        assert_eq!(p.semantic_color(SemanticKey::Accent), p.hues.cyan);
    }

    #[test]
    fn flatten_has_a_stable_size_and_order() {
        let p = crate::presets::preset("Wana Dark").expect("preset");
        let flat = flatten(&p);
        assert_eq!(flat.len(), 5 + 3 + 9 + 5 + 16);
        assert_eq!(flat[0].key, "bg");
        assert_eq!(flat[17].key, "accent");
        assert_eq!(flat[22].key, "syntax-keyword");
    }

    #[test]
    fn the_mode_follows_the_canvas() {
        let mut p = crate::presets::preset("Wana Dark").expect("preset");
        let bg = PrimitiveKey::Neutral(NeutralKey::Bg);
        p.set_primitive(bg, Oklch::new(0.95, 0.01, 80.0));
        assert_eq!(p.mode, Mode::Light);
        p.set_primitive(bg, Oklch::new(0.2, 0.01, 80.0));
        assert_eq!(p.mode, Mode::Dark);
    }

    #[test]
    fn editing_a_token_drops_only_the_slots_derived_from_it() {
        let mut p = crate::presets::preset("Wana Dark").expect("preset");
        for slot in ["base07", "base12", "base13"] {
            p.passthrough.insert(slot.into(), "123456".into());
        }
        let red = PrimitiveKey::Hue(HueKey::Red);
        p.set_primitive(red, p.primitive(red));
        assert_eq!(p.passthrough.len(), 3, "a no-op edit keeps the import");
        p.set_primitive(red, Oklch::new(0.5, 0.1, 30.0));
        assert!(!p.passthrough.contains_key("base12"));
        assert_eq!(p.passthrough.len(), 2);
    }

    #[test]
    fn setters_round_trip_every_primitive_key() {
        let mut p = crate::presets::preset("Wana Dark").expect("preset");
        let v = Oklch::new(0.5, 0.05, 123.0);
        let keys: Vec<PrimitiveKey> = NeutralKey::ALL
            .iter()
            .map(|k| PrimitiveKey::Neutral(*k))
            .chain(TextKey::ALL.iter().map(|k| PrimitiveKey::Text(*k)))
            .chain(HueKey::ALL.iter().map(|k| PrimitiveKey::Hue(*k)))
            .collect();
        for k in keys {
            p.set_primitive(k, v);
            assert_eq!(p.primitive(k), v);
        }
    }
}
