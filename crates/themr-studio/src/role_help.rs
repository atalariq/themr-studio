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
        exports: "CSS --bg; base16 base00; kitty background; nvim Normal bg.",
    },
    RoleHelp {
        name: "bg_dim",
        group: "Neutral",
        purpose: "A sunken canvas: sidebars, gutters, the area behind a panel.",
        used_in: "Sidebar, code gutter, terminal selection context.",
        exports: "CSS --bg-dim; base16 base01, or the slot map's bg_dim.",
    },
    RoleHelp {
        name: "surface",
        group: "Neutral",
        purpose: "The first raised layer: cards, panels, inputs, menus.",
        used_in: "Cards, dialogs, form fields, table rows.",
        exports: "CSS --surface; base16 base02 (generic) or base01 (Wana); nvim surface.",
    },
    RoleHelp {
        name: "overlay",
        group: "Neutral",
        purpose: "The top layer: popovers, tooltips, hover and selection.",
        used_in: "Dropdowns, tooltips, hover rows, selected text.",
        exports: "CSS --overlay; native JSON; nvim sel. base16 has no slot for it.",
    },
    RoleHelp {
        name: "border",
        group: "Neutral",
        purpose: "A quiet divider or outline. Structure, never information.",
        used_in: "Dividers, input outlines, table rules, focus-adjacent edges.",
        exports: "CSS --border; native JSON. base16 has no slot for it.",
    },
    // Text
    RoleHelp {
        name: "text",
        group: "Text",
        purpose: "Body copy and headings. The highest-contrast text in the system.",
        used_in: "Paragraphs, headings, labels, the main reading layer.",
        exports: "CSS --text; base16 base05; nvim fg; kitty foreground.",
    },
    RoleHelp {
        name: "muted",
        group: "Text",
        purpose: "Secondary text that still has to be read, not squinted at.",
        used_in: "Metadata, captions, table headers, secondary labels.",
        exports: "CSS --muted; base16 base04 (generic) or base03 (Wana).",
    },
    RoleHelp {
        name: "faint",
        group: "Text",
        purpose: "Placeholders, comments, disabled hints. Decorative, never the only cue.",
        used_in: "Placeholders, code comments, disabled labels, timestamps.",
        exports: "CSS --faint; base16 base03 (generic); derived when a slot map owns muted.",
    },
    // Hues
    RoleHelp {
        name: "red",
        group: "Hues",
        purpose: "The error hue: destructive actions, invalid input, failed checks.",
        used_in: "Errors, delete buttons, invalid fields, failed status.",
        exports: "CSS --error via the semantic map; base16 base08; kitty color1; nvim red.",
    },
    RoleHelp {
        name: "orange",
        group: "Hues",
        purpose: "The warning hue: caution, review, something needs attention.",
        used_in: "Warnings, review badges, unsaved changes.",
        exports: "CSS --warning via the semantic map; base16 base09; kitty color3; nvim orange.",
    },
    RoleHelp {
        name: "yellow",
        group: "Hues",
        purpose: "A highlight hue: search matches, attention, numeric syntax.",
        used_in: "Search matches, highlights, chart series, number tokens.",
        exports: "base16 base0A; kitty color3; nvim yellow. Semantic warning uses orange by default.",
    },
    RoleHelp {
        name: "green",
        group: "Hues",
        purpose: "The success and identity hue. In Wana it is also the accent.",
        used_in: "Success, primary actions, links, focus, charts.",
        exports: "CSS --success/--accent via the semantic map; base16 base0B; kitty color2; nvim green.",
    },
    RoleHelp {
        name: "cyan",
        group: "Hues",
        purpose: "A cool secondary hue: strings, secondary charts, quiet information.",
        used_in: "String tokens, secondary chart series, info accents.",
        exports: "base16 base0C; kitty color6; nvim cyan.",
    },
    RoleHelp {
        name: "blue",
        group: "Hues",
        purpose: "The information hue: links, info states, primary navigation.",
        used_in: "Links, info badges, charts, selected navigation.",
        exports: "CSS --info via the semantic map; base16 base0D; kitty color4; nvim blue.",
    },
    RoleHelp {
        name: "purple",
        group: "Hues",
        purpose: "A syntax hue: keywords, types, and the odd accent.",
        used_in: "Keyword/type tokens, chart series, decorative accents.",
        exports: "base16 base0E (shared with magenta); nvim magenta. Not a separate base16 slot.",
    },
    RoleHelp {
        name: "magenta",
        group: "Hues",
        purpose: "A syntax hue: constants, macros, and the second accent.",
        used_in: "Constant/macro tokens, chart series, badges.",
        exports: "base16 base0E; nvim magenta; base24 base17 bright.",
    },
    RoleHelp {
        name: "brown",
        group: "Hues",
        purpose: "A warm neutral hue for punctuation, annotations, and texture.",
        used_in: "Punctuation, annotations, warm chart series.",
        exports: "base16 base0F; nvim brown.",
    },
    // Semantic
    RoleHelp {
        name: "accent",
        group: "Semantic",
        purpose: "The one colour that carries identity: links, focus, primary CTA.",
        used_in: "Links, focus ring, primary buttons, active navigation.",
        exports: "CSS --accent; base16 via the mapped hue (base0B by default); kitty cursor.",
    },
    RoleHelp {
        name: "success",
        group: "Semantic",
        purpose: "Positive confirmation. Always pair it with a label or icon.",
        used_in: "Saved state, passed checks, positive status.",
        exports: "CSS --success; base16 via the mapped hue; nvim green.",
    },
    RoleHelp {
        name: "warning",
        group: "Semantic",
        purpose: "Caution. A warning must say what to do next, not only that something is wrong.",
        used_in: "Review state, risky actions, near-threshold contrast.",
        exports: "CSS --warning; base16 base09 by default; nvim orange.",
    },
    RoleHelp {
        name: "error",
        group: "Semantic",
        purpose: "Failure and destruction. Red is a promise, not decoration.",
        used_in: "Invalid input, failed checks, delete actions.",
        exports: "CSS --error; base16 base08 by default; nvim red.",
    },
    RoleHelp {
        name: "info",
        group: "Semantic",
        purpose: "Neutral information: a hint, a note, a link to more.",
        used_in: "Info badges, help text, notes, links.",
        exports: "CSS --info; base16 base0D by default; nvim blue.",
    },
    // Syntax
    RoleHelp {
        name: "keyword",
        group: "Syntax",
        purpose: "Language keywords: fn, let, if, return, struct.",
        used_in: "Editor preview, code blocks, syntax specimens.",
        exports: "CSS --keyword; nvim keyword; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "string",
        group: "Syntax",
        purpose: "String literals and quoted text.",
        used_in: "Editor preview, code blocks, docs code samples.",
        exports: "CSS --string; nvim string; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "number",
        group: "Syntax",
        purpose: "Numeric literals and measurements.",
        used_in: "Editor preview, code blocks, chart labels.",
        exports: "CSS --number; nvim number; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "constant",
        group: "Syntax",
        purpose: "Constants and immutable literals: true, false, fixed values.",
        used_in: "Editor preview, code blocks, config samples.",
        exports: "CSS --constant; nvim constant; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "comment",
        group: "Syntax",
        purpose: "Comments and prose inside code. Quiet, but still readable.",
        used_in: "Editor preview, code comments, annotations.",
        exports: "CSS --comment; nvim comment; base16 base03/base04 depending on the map.",
    },
    RoleHelp {
        name: "function",
        group: "Syntax",
        purpose: "Function names and call sites.",
        used_in: "Editor preview, code blocks, API examples.",
        exports: "CSS --function; nvim function; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "method",
        group: "Syntax",
        purpose: "Methods on a value, often the same hue as functions.",
        used_in: "Editor preview, code blocks, chain calls.",
        exports: "CSS --method; nvim method; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "type",
        group: "Syntax",
        purpose: "Type names: f64, String, Color.",
        used_in: "Editor preview, code blocks, signatures.",
        exports: "CSS --type; nvim type; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "class",
        group: "Syntax",
        purpose: "Classes, structs, and named data shapes.",
        used_in: "Editor preview, code blocks, model definitions.",
        exports: "CSS --class; nvim class; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "namespace",
        group: "Syntax",
        purpose: "Modules, packages, and namespaces.",
        used_in: "Editor preview, imports, qualified names.",
        exports: "CSS --namespace; nvim namespace; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "variable",
        group: "Syntax",
        purpose: "Local variables and bindings.",
        used_in: "Editor preview, code blocks, examples.",
        exports: "CSS --variable; nvim variable; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "parameter",
        group: "Syntax",
        purpose: "Function parameters and arguments.",
        used_in: "Editor preview, signatures, call sites.",
        exports: "CSS --parameter; nvim parameter; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "property",
        group: "Syntax",
        purpose: "Fields, keys, and object properties.",
        used_in: "Editor preview, config objects, JSON samples.",
        exports: "CSS --property; nvim property; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "operator",
        group: "Syntax",
        purpose: "Operators and assignment: +, =, ->.",
        used_in: "Editor preview, expressions, code blocks.",
        exports: "CSS --operator; nvim operator; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "punctuation",
        group: "Syntax",
        purpose: "Braces, semicolons, and brackets. Structure, not emphasis.",
        used_in: "Editor preview, code blocks, JSON samples.",
        exports: "CSS --punctuation; nvim punctuation; base16 via the mapped hue.",
    },
    RoleHelp {
        name: "macro",
        group: "Syntax",
        purpose: "Macros, attributes, and annotations.",
        used_in: "Editor preview, Rust attributes, annotations.",
        exports: "CSS --macro; nvim macro; base16 via the mapped hue.",
    },
];

pub fn find(name: &str) -> Option<&'static RoleHelp> {
    // The UI label for one token is `bgDim`; the model and the guide use
    // `bg_dim`. Normalise both spellings instead of keeping an alias table.
    let key = name.replace('_', "");
    ROLES
        .iter()
        .find(|role| role.name.replace('_', "").eq_ignore_ascii_case(&key))
}

pub fn matches(role: &RoleHelp, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let q = query.to_lowercase();
    role.name.contains(&q)
        || role.group.to_lowercase().contains(&q)
        || role.purpose.to_lowercase().contains(&q)
        || role.used_in.to_lowercase().contains(&q)
        || role.exports.to_lowercase().contains(&q)
}
