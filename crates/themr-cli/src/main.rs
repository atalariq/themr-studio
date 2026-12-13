//! `themr`: one binary, two interfaces — a CLI for scripts and an MCP server
//! for editors.
//!
//! Every subcommand works on a palette reference (a preset name or a native
//! JSON document) and prints to stdout only what the caller can pipe onwards.
//! Progress and changes go to stderr, so `themr fix ... > palette.json` stays
//! machine-readable.

mod mcp;
mod tools;

use std::io::Read;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use themr_engine::{
    DEFAULT_PRESET, HueKey, NeutralKey, Oklch, Palette, SemanticKey, SyntaxKey, TextKey,
    format_oklch, oklch_to_hex,
};

use tools::{AuditReport, CompareReport, FixOutcome, ImportFormat, ToolError};

#[derive(Parser)]
#[command(
    name = "themr",
    version,
    about = "Portable colour systems: audit, fix and export palettes, or serve them to an editor over MCP"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the curated presets
    List {
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Print a whole palette: primitives, mappings and resolved colours
    Show {
        /// Preset name (defaults to the default preset)
        #[arg(value_name = "PRESET")]
        preset: Option<String>,
        /// Read a native palette from a file, or from stdin with `-`
        #[arg(long, value_name = "FILE", conflicts_with = "preset")]
        native: Option<String>,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Check a palette and list the number and the fix for every failure
    Audit {
        #[command(flatten)]
        source: PaletteSource,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Apply one named check fix and print the corrected native palette
    Fix {
        #[command(flatten)]
        source: PaletteSource,
        /// A failing check row (`text/bg`, `syntax-keyword`) or primitive (`red`)
        #[arg(long, value_name = "CHECK")]
        check: String,
    },
    /// Render a palette for one export target
    Export {
        #[command(flatten)]
        source: PaletteSource,
        /// Target id: base16, base24, base24-json, css, shadcn, terminal, kitty,
        /// alacritty, ghostty, wezterm, nvim, design, prompt, native
        #[arg(long, value_name = "ID")]
        target: String,
        /// Notes for the design and prompt targets
        #[arg(long, value_name = "TEXT", default_value = "")]
        notes: String,
    },
    /// Read base16, base24 or native palette text into a native palette
    Import {
        /// Input format
        #[arg(long, value_enum)]
        format: ImportFormat,
        /// File to read, or `-` for stdin
        #[arg(value_name = "FILE", default_value = "-")]
        file: String,
    },
    /// Diff two palettes over the 24 base24 slots
    Compare {
        /// Left palette: preset name or native palette file
        #[arg(value_name = "LEFT")]
        left: String,
        /// Right palette: preset name or native palette file
        #[arg(value_name = "RIGHT")]
        right: String,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Run the MCP server on stdio
    Mcp,
}

#[derive(Args)]
struct PaletteSource {
    /// Preset name
    #[arg(long, value_name = "NAME", default_value = DEFAULT_PRESET, conflicts_with = "native")]
    preset: String,
    /// Read a native palette from a file, or from stdin with `-`
    #[arg(long, value_name = "FILE")]
    native: Option<String>,
}

impl PaletteSource {
    fn resolve(&self) -> Result<Palette, ToolError> {
        match &self.native {
            Some(path) => read_palette(path),
            None => tools::resolve_palette(&self.preset),
        }
    }
}

fn read_input(path: &str) -> Result<String, ToolError> {
    if path == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| ToolError::new(format!("cannot read stdin: {error}")))?;
        return Ok(text);
    }
    std::fs::read_to_string(path)
        .map_err(|error| ToolError::new(format!("cannot read {path}: {error}")))
}

fn read_palette(path: &str) -> Result<Palette, ToolError> {
    tools::resolve_palette(&read_input(path)?)
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("themr: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), ToolError> {
    match cli.command {
        Command::List { json } => {
            let list = tools::list_presets();
            if json {
                print_json(&list)
            } else {
                let mut out = String::new();
                for entry in &list.presets {
                    out.push_str(&format!("{:<24} {}\n", entry.name, entry.mode));
                }
                write_stdout(&out)
            }
        }
        Command::Show {
            preset,
            native,
            json,
        } => {
            let palette = match &native {
                Some(path) => read_palette(path)?,
                None => tools::resolve_palette(preset.as_deref().unwrap_or(DEFAULT_PRESET))?,
            };
            if json {
                print_json(&tools::native_value(&palette)?)
            } else {
                write_stdout(&show_human(&palette))
            }
        }
        Command::Audit { source, json } => {
            let report = tools::audit_report(&source.resolve()?);
            if json {
                print_json(&report)
            } else {
                write_stdout(&audit_human(&report))
            }
        }
        Command::Fix { source, check } => {
            let outcome = tools::fix_outcome(&source.resolve()?, &check)?;
            write_stdout(&to_json(&outcome.palette)?)?;
            eprintln!("{}", fix_human(&outcome));
            Ok(())
        }
        Command::Export {
            source,
            target,
            notes,
        } => {
            let report = tools::export_report(&source.resolve()?, &target, &notes)?;
            write_stdout(&report.content)
        }
        Command::Import { format, file } => {
            let text = read_input(&file)?;
            print_json(&tools::import_palette(format, &text)?)
        }
        Command::Compare { left, right, json } => {
            let left = resolve_reference(&left)?;
            let right = resolve_reference(&right)?;
            let report = tools::compare_report(&left, &right);
            if json {
                print_json(&report)
            } else {
                write_stdout(&compare_human(&report))
            }
        }
        Command::Mcp => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| ToolError::new(format!("cannot start the runtime: {error}")))?;
            runtime.block_on(mcp::serve_stdio()).map_err(ToolError::new)
        }
    }
}

/// A compare argument is a preset name, a native JSON file, or inline JSON.
fn resolve_reference(reference: &str) -> Result<Palette, ToolError> {
    if std::path::Path::new(reference).is_file() {
        return read_palette(reference);
    }
    tools::resolve_palette(reference)
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, ToolError> {
    serde_json::to_string_pretty(value)
        .map(|text| text + "\n")
        .map_err(|error| ToolError::new(format!("cannot serialise JSON: {error}")))
}

fn print_json<T: serde::Serialize>(value: &T) -> Result<(), ToolError> {
    write_stdout(&to_json(value)?)
}

/// A closed stdout (`themr list | head -1`) is the reader's choice, not a
/// failure: swallow the broken pipe instead of panicking on it.
fn write_stdout(text: &str) -> Result<(), ToolError> {
    use std::io::Write;

    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(ToolError::new(format!("cannot write to stdout: {error}"))),
    }
}

fn show_human(palette: &Palette) -> String {
    let mut out = format!("{} ({})\n", palette.name, palette.mode.as_str());
    out.push_str("\nneutral\n");
    for key in NeutralKey::ALL {
        out.push_str(&color_row(key.as_str(), palette.neutral.get(*key)));
    }
    out.push_str("\ntext\n");
    for key in TextKey::ALL {
        out.push_str(&color_row(key.as_str(), palette.text.get(*key)));
    }
    out.push_str("\nhues\n");
    for key in HueKey::ALL {
        out.push_str(&color_row(key.as_str(), palette.hues.get(*key)));
    }
    out.push_str("\nsemantic\n");
    for key in SemanticKey::ALL {
        out.push_str(&format!(
            "  {:<10} -> {:<10} {}\n",
            key.as_str(),
            palette.semantic.get(*key).as_str(),
            oklch_to_hex(palette.semantic_color(*key))
        ));
    }
    out.push_str("\nsyntax\n");
    for key in SyntaxKey::ALL {
        out.push_str(&format!(
            "  {:<12} -> {:<10} {}\n",
            key.as_str(),
            palette.syntax.get(*key).as_str(),
            oklch_to_hex(palette.syntax_color(*key))
        ));
    }
    out
}

fn color_row(name: &str, color: Oklch) -> String {
    format!(
        "  {:<10} {:<9} {}\n",
        name,
        oklch_to_hex(color),
        format_oklch(color)
    )
}

fn audit_human(report: &AuditReport) -> String {
    let mut out = format!(
        "{} ({}) — {} failures\n",
        report.palette, report.mode, report.failures
    );
    out.push_str("\nchecks\n");
    for check in &report.checks {
        out.push_str(&format!(
            "  {:<4} {:>6.2}:{:<5.1} {:<22} {:<9} {:<9} {}\n",
            if check.pass { "pass" } else { "FAIL" },
            check.ratio,
            check.floor,
            check.name,
            check.fg,
            check.bg,
            check.grade
        ));
        if let Some(fix) = &check.fix {
            out.push_str(&format!(
                "       fix {} {} -> {}{}\n",
                fix.kind,
                fix.primitive,
                fix.to,
                fix.ratio
                    .map(|ratio| format!(" (ratio {ratio:.2})"))
                    .unwrap_or_default()
            ));
        }
    }
    out.push_str("\nladder\n");
    for step in &report.ladder {
        out.push_str(&format!(
            "  {:<4} {} -> {} dE {:.3}\n",
            if step.pass { "pass" } else { "FLAT" },
            step.from,
            step.to,
            step.delta_e
        ));
    }
    if !report.gamut.is_empty() {
        out.push_str("\ngamut\n");
        for issue in &report.gamut {
            out.push_str(&format!(
                "  {} {} max chroma {:.3} -> clamp to {:.3}\n",
                issue.primitive, issue.current, issue.max_chroma, issue.fix.to
            ));
        }
    }
    out
}

fn fix_human(outcome: &FixOutcome) -> String {
    let change = &outcome.change;
    let unit = if change.kind == "moveLightness" {
        "lightness"
    } else {
        "chroma"
    };
    let detail = match &change.ratio {
        Some(ratio) => format!("reaches ratio {ratio:.2}"),
        None => "clamped into sRGB".to_string(),
    };
    let remaining = if outcome.resolved {
        ""
    } else {
        " (the row still fails)"
    };
    format!(
        "fixed {}: {} {unit} {:.3} {detail}; failures {} -> {}{remaining}",
        outcome.check, change.primitive, change.to, outcome.failures_before, outcome.failures_after
    )
}

fn compare_human(report: &CompareReport) -> String {
    let mut out = format!(
        "{} vs {} — {} of {} base24 slots differ\n",
        report.left, report.right, report.changed, report.slots
    );
    for diff in &report.diffs {
        out.push_str(&format!(
            "  {:<8} {:<9} -> {}\n",
            diff.slot, diff.left, diff.right
        ));
    }
    out
}
