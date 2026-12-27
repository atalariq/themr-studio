//! Plain-language help for every colour role: what it is for, where it lands,
//! and which export carries it. The guide and the inline token tooltips read
//! the same table, so they cannot disagree.

pub struct RoleHelp {
    pub name: &'static str,
    pub group: &'static str,
    pub purpose: &'static str,
    pub used_in: &'static str,
    pub exports: &'static str,
}

pub const GROUPS: [&str; 5] = ["Neutral", "Text", "Hues", "Semantic", "Syntax"];

pub const ROLES: &[RoleHelp] = &[
    // Neutral
    RoleHelp {
        name: "bg",
        group: "Neutral",
        purpose: "The page canvas. Every other colour is read against it.",
        used_in: "Page background, app shell, terminal background.",
        exports: "base16 base00.",
    },
    RoleHelp {
        name: "bgDim",
        group: "Neutral",
        purpose: "A sunken canvas: sidebars, gutters, the area behind a panel.",
        used_in: "Sidebar, code gutter, terminal selection context.",
        exports: "base16 base01.",
    },
    RoleHelp {
        name: "surface",
        group: "Neutral",
        purpose: "The first raised layer: cards, panels, inputs, menus.",
        used_in: "Cards, dialogs, form fields, table rows.",
        exports: "base16 base02.",
    },
    RoleHelp {
        name: "overlay",
        group: "Neutral",
        purpose: "The top layer: popovers, tooltips, hover and selection.",
        used_in: "Dropdowns, tooltips, hover rows, selected text.",
        exports: "native JSON. base16 has no slot for it.",
    },
    RoleHelp {
        name: "border",
        group: "Neutral",
        purpose: "A quiet divider or outline. Structure, never information.",
        used_in: "Dividers, input outlines, table rules, focus-adjacent edges.",
        exports: "native JSON. base16 has no slot for it.",
    },
    // Text
    RoleHelp {
        name: "text",
        group: "Text",
        purpose: "Body copy and headings. The highest-contrast text in the system.",
        used_in: "Paragraphs, headings, labels, the main reading layer.",
        exports: "base16 base05.",
    },
    RoleHelp {
        name: "muted",
        group: "Text",
        purpose: "Secondary text that still has to be read, not squinted at.",
        used_in: "Metadata, captions, table headers, secondary labels.",
        exports: "base16 base04.",
    },
    RoleHelp {
        name: "faint",
        group: "Text",
        purpose: "Placeholders, comments, disabled hints. Decorative, never the only cue.",
        used_in: "Placeholders, code comments, disabled labels, timestamps.",
        exports: "base16 base03.",
    },
    // Hues
    RoleHelp {
        name: "red",
        group: "Hues",
        purpose: "The error hue: destructive actions, invalid input, failed checks.",
        used_in: "Errors, delete buttons, invalid fields, failed status.",
        exports: "base16 base08.",
    },
    RoleHelp {
        name: "orange",
        group: "Hues",
        purpose: "The warning hue: caution, review, something needs attention.",
        used_in: "Warnings, review badges, unsaved changes.",
        exports: "base16 base09.",
    },
    RoleHelp {
        name: "yellow",
        group: "Hues",
        purpose: "A highlight hue: search matches, attention, numeric syntax.",
        used_in: "Search matches, highlights, chart series, number tokens.",
        exports: "base16 base0A. Semantic warning uses orange by default.",
    },
    RoleHelp {
        name: "green",
        group: "Hues",
        purpose: "The success and identity hue. In Wana it is also the accent.",
        used_in: "Success, primary actions, links, focus, charts.",
        exports: "base16 base0B.",
    },
    RoleHelp {
        name: "cyan",
        group: "Hues",
        purpose: "A cool secondary hue: strings, secondary charts, quiet information.",
        used_in: "String tokens, secondary chart series, info accents.",
        exports: "base16 base0C.",
    },
    RoleHelp {
        name: "blue",
        group: "Hues",
        purpose: "The information hue: links, info states, primary navigation.",
        used_in: "Links, info badges, charts, selected navigation.",
        exports: "base16 base0D.",
    },
    RoleHelp {
        name: "purple",
        group: "Hues",
        purpose: "A syntax hue: keywords, types, and the odd accent.",
        used_in: "Keyword/type tokens, chart series, decorative accents.",
        exports: "native JSON. base16 has no slot for it; base0E is magenta.",
    },
    RoleHelp {
        name: "magenta",
        group: "Hues",
        purpose: "A syntax hue: constants, macros, and the second accent.",
        used_in: "Constant/macro tokens, chart series, badges.",
        exports: "base16 base0E; base24 base17 bright.",
    },
    RoleHelp {
        name: "brown",
        group: "Hues",
        purpose: "A warm neutral hue for punctuation, annotations, and texture.",
        used_in: "Punctuation, annotations, warm chart series.",
        exports: "base16 base0F.",
    },
    // Semantic
    RoleHelp {
        name: "accent",
        group: "Semantic",
        purpose: "The one colour that carries identity: links, focus, primary CTA.",
        used_in: "Links, focus ring, primary buttons, active navigation.",
        exports: "base16 via the mapped hue (base0B by default).",
    },
    RoleHelp {
        name: "success",
        group: "Semantic",
        purpose: "Positive confirmation. Always pair it with a label or icon.",
        used_in: "Saved state, passed checks, positive status.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "warning",
        group: "Semantic",
        purpose: "Caution. A warning must say what to do next, not only that something is wrong.",
        used_in: "Review state, risky actions, near-threshold contrast.",
        exports: "base16 base09 by default.",
    },
    RoleHelp {
        name: "error",
        group: "Semantic",
        purpose: "Failure and destruction. Red is a promise, not decoration.",
        used_in: "Invalid input, failed checks, delete actions.",
        exports: "base16 base08 by default.",
    },
    RoleHelp {
        name: "info",
        group: "Semantic",
        purpose: "Neutral information: a hint, a note, a link to more.",
        used_in: "Info badges, help text, notes, links.",
        exports: "base16 base0D by default.",
    },
    // Syntax
    RoleHelp {
        name: "keyword",
        group: "Syntax",
        purpose: "Language keywords: fn, let, if, return, struct.",
        used_in: "Editor preview, code blocks, syntax specimens.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "string",
        group: "Syntax",
        purpose: "String literals and quoted text.",
        used_in: "Editor preview, code blocks, docs code samples.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "number",
        group: "Syntax",
        purpose: "Numeric literals and measurements.",
        used_in: "Editor preview, code blocks, chart labels.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "constant",
        group: "Syntax",
        purpose: "Constants and immutable literals: true, false, fixed values.",
        used_in: "Editor preview, code blocks, config samples.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "comment",
        group: "Syntax",
        purpose: "Comments and prose inside code. Quiet, but still readable.",
        used_in: "Editor preview, code comments, annotations.",
        exports: "base16 base03/base04 depending on the map.",
    },
    RoleHelp {
        name: "function",
        group: "Syntax",
        purpose: "Function names and call sites.",
        used_in: "Editor preview, code blocks, API examples.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "method",
        group: "Syntax",
        purpose: "Methods on a value, often the same hue as functions.",
        used_in: "Editor preview, code blocks, chain calls.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "type",
        group: "Syntax",
        purpose: "Type names: f64, String, Color.",
        used_in: "Editor preview, code blocks, signatures.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "class",
        group: "Syntax",
        purpose: "Classes, structs, and named data shapes.",
        used_in: "Editor preview, code blocks, model definitions.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "namespace",
        group: "Syntax",
        purpose: "Modules, packages, and namespaces.",
        used_in: "Editor preview, imports, qualified names.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "variable",
        group: "Syntax",
        purpose: "Local variables and bindings.",
        used_in: "Editor preview, code blocks, examples.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "parameter",
        group: "Syntax",
        purpose: "Function parameters and arguments.",
        used_in: "Editor preview, signatures, call sites.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "property",
        group: "Syntax",
        purpose: "Fields, keys, and object properties.",
        used_in: "Editor preview, config objects, JSON samples.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "operator",
        group: "Syntax",
        purpose: "Operators and assignment: +, =, ->.",
        used_in: "Editor preview, expressions, code blocks.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "punctuation",
        group: "Syntax",
        purpose: "Braces, semicolons, and brackets. Structure, not emphasis.",
        used_in: "Editor preview, code blocks, JSON samples.",
        exports: "base16 via the mapped hue.",
    },
    RoleHelp {
        name: "macro",
        group: "Syntax",
        purpose: "Macros, attributes, and annotations.",
        used_in: "Editor preview, Rust attributes, annotations.",
        exports: "base16 via the mapped hue.",
    },
];

impl RoleHelp {
    /// The name DESIGN.md and PROMPT.md use for this token.
    pub fn css_name(&self) -> String {
        if self.group == "Syntax" {
            format!("--syntax-{}", self.name)
        } else {
            format!("--{}", self.name)
        }
    }
}

pub fn find(name: &str) -> Option<&'static RoleHelp> {
    ROLES.iter().find(|role| role.name == name)
}

pub fn matches(role: &RoleHelp, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let q = query.to_lowercase();
    role.css_name().to_lowercase().contains(&q)
        || role.group.to_lowercase().contains(&q)
        || role.purpose.to_lowercase().contains(&q)
        || role.used_in.to_lowercase().contains(&q)
        || role.exports.to_lowercase().contains(&q)
}

#[cfg(test)]
mod tests {
    use super::*;
    use themr_engine::{SemanticKey, SyntaxKey, map::primitive_keys};

    #[test]
    fn every_token_has_an_entry() {
        let names = primitive_keys()
            .into_iter()
            .map(|k| k.as_str())
            .chain(SemanticKey::ALL.iter().map(|k| k.as_str()))
            .chain(SyntaxKey::ALL.iter().map(|k| k.as_str()));
        for name in names {
            assert!(find(name).is_some(), "{name}");
        }
    }
}
