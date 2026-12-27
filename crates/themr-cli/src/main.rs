//! `themr`: one binary, three interfaces — a CLI for scripts, an MCP server
//! for editors, and an optional localhost-only collaboration bridge.
//!
//! Every subcommand works on a palette reference (a preset name or a native
//! JSON document) and prints to stdout only what the caller can pipe onwards.
//! Progress and changes go to stderr, so `themr fix ... > palette.json` stays
//! machine-readable.

mod bridge;
mod mcp;
mod tools;

use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use themr_engine::{
    DEFAULT_PRESET, FusionSource, HueKey, NeutralKey, Oklch, Palette, SemanticKey, SyntaxKey,
    TextKey, format_oklch, live::palette_from_value, oklch_to_hex, to_native_json,
};

use bridge::{BridgeClient, BridgeConfig, BridgeServer};
use tools::{
    AuditReport, CompareReport, FixAllReport, FixOutcome, FuseReport, ImportFormat,
    MultiCompareReport, ToolError,
};

#[derive(Parser)]
#[command(
    name = "themr",
    version,
    about = "Portable colour systems: audit, fix, fuse and export palettes, or serve them over MCP and local bridge"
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
    /// Check a palette and list the number and the fix for every failure.
    /// Exits 1 when a check fails, so it can gate a script
    Audit {
        #[command(flatten)]
        source: PaletteSource,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Apply one named check fix, or all of them, and print the native palette
    Fix {
        #[command(flatten)]
        source: PaletteSource,
        /// A failing check row (`text/bg`, `syntax-keyword`) or primitive (`red`)
        #[arg(long, value_name = "CHECK", required_unless_present = "all")]
        check: Option<String>,
        /// Apply every available fix
        #[arg(long, conflicts_with = "check")]
        all: bool,
    },
    /// Render a palette for one export target
    Export {
        #[command(flatten)]
        source: PaletteSource,
        /// Target id: base16, base24, base24-json, design, prompt, native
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
    /// Diff two palettes over the 24 base24 slots, or measure up to five
    /// others against the first over the 17 primitives
    Compare {
        /// 2 to 6 palettes: preset names or native palette files
        #[arg(value_name = "PALETTE", num_args = 2..=6, required = true)]
        palettes: Vec<String>,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Fuse 2..=6 palettes in OKLCH space
    Fuse {
        /// Source palette as `<preset_or_file>[:weight]` (repeat 2..=6 times)
        #[arg(long = "source", value_name = "REF[:WEIGHT]", required = true)]
        sources: Vec<String>,
        /// Name for the fused palette
        #[arg(long, value_name = "NAME", default_value = "")]
        name: String,
        /// Automatically apply contrast fixes after blending
        #[arg(long)]
        auto_fit: bool,
        /// Source index (0-based) to inherit foundations from
        #[arg(long, default_value_t = 0)]
        foundations_from: usize,
        /// Source index (0-based) to inherit semantic/syntax mappings from
        #[arg(long, default_value_t = 0)]
        mappings_from: usize,
        /// Lock a primitive to a specific source index, e.g. `--lock bg=0`
        #[arg(long = "lock", value_name = "PRIMITIVE=INDEX")]
        locks: Vec<String>,
        /// Print full fusion report JSON (instead of bare native palette JSON)
        #[arg(long)]
        json: bool,
    },
    /// Run a localhost-only HTTP/SSE collaboration bridge for Studio + MCP agents
    Bridge {
        /// Port on 127.0.0.1 to bind
        #[arg(long, default_value_t = 4321)]
        port: u16,
        /// Owner token for the Studio browser (generated randomly if omitted)
        #[arg(long = "owner-token", value_name = "TOKEN")]
        owner_token: Option<String>,
        /// Agent token for `themr mcp` clients (generated randomly if omitted)
        #[arg(long = "agent-token", alias = "token", value_name = "TOKEN")]
        agent_token: Option<String>,
        /// Native JSON file to load on start and write on updates; the original
        /// is kept as `<PATH>.bak` before the first write
        #[arg(long, value_name = "PATH")]
        file: Option<PathBuf>,
        /// Another origin a self-hosted Studio connects from (repeatable)
        #[arg(long = "origin", value_name = "URL")]
        origins: Vec<String>,
    },
    /// Run the MCP server on stdio
    Mcp {
        /// Connect to a running local bridge (or set THEMR_BRIDGE_URL)
        #[arg(long, value_name = "URL")]
        bridge: Option<String>,
        /// Session token for the bridge (or set THEMR_BRIDGE_TOKEN)
        #[arg(long, value_name = "TOKEN")]
        token: Option<String>,
        /// Display name for this agent in the Studio Live panel (or set THEMR_AGENT_NAME)
        #[arg(long, value_name = "NAME")]
        agent: Option<String>,
    },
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
        Ok(code) => code,
        Err(error) => {
            eprintln!("themr: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, ToolError> {
    let printed = match cli.command {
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
                write_stdout(&to_native_json(&palette))
            } else {
                write_stdout(&show_human(&palette))
            }
        }
        Command::Audit { source, json } => {
            let report = tools::audit_report(&source.resolve()?);
            if json {
                print_json(&report)?;
            } else {
                write_stdout(&audit_human(&report))?;
            }
            if report.failures > 0 {
                return Ok(ExitCode::FAILURE);
            }
            Ok(())
        }
        Command::Fix { source, check, .. } => {
            let palette = source.resolve()?;
            match check {
                Some(check) => {
                    let outcome = tools::fix_outcome(&palette, &check)?;
                    write_stdout(&native_text(&outcome.palette)?)?;
                    eprintln!("{}", fix_human(&outcome));
                }
                None => {
                    let (fixed, report) = tools::fix_everything(&palette);
                    write_stdout(&to_native_json(&fixed))?;
                    eprintln!("{}", fix_all_human(&report));
                }
            }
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
            write_stdout(&native_text(&tools::import_palette(format, &text)?)?)
        }
        Command::Compare { palettes, json } => {
            let palettes = palettes
                .iter()
                .map(|p| resolve_reference(p))
                .collect::<Result<Vec<_>, _>>()?;
            if let [left, right] = palettes.as_slice() {
                let report = tools::compare_report(left, right);
                if json {
                    print_json(&report)
                } else {
                    write_stdout(&compare_human(&report))
                }
            } else {
                let report = tools::compare_report_multi(&palettes)?;
                if json {
                    print_json(&report)
                } else {
                    write_stdout(&compare_multi_human(&report))
                }
            }
        }
        Command::Fuse {
            sources,
            name,
            auto_fit,
            foundations_from,
            mappings_from,
            locks,
            json,
        } => {
            let mut resolved_sources = Vec::with_capacity(sources.len());
            for raw in &sources {
                let (reference, weight) = parse_weighted_source(raw)?;
                let palette = resolve_reference(&reference)?;
                resolved_sources.push(FusionSource::new(palette, weight));
            }
            let mut lock_map = BTreeMap::new();
            for raw in &locks {
                let (prim, idx_str) = raw.split_once('=').ok_or_else(|| {
                    ToolError::new(format!("invalid --lock '{raw}'; expected PRIMITIVE=INDEX"))
                })?;
                let idx: usize = idx_str
                    .parse()
                    .map_err(|_| ToolError::new(format!("invalid lock index in '{raw}'")))?;
                lock_map.insert(prim.trim().to_string(), idx);
            }
            let report = tools::fuse_palettes_resolved(
                name,
                resolved_sources,
                &lock_map,
                foundations_from,
                mappings_from,
                auto_fit,
            )?;
            if json {
                print_json(&report)
            } else {
                write_stdout(&native_text(&report.palette)?)?;
                eprintln!("{}", fuse_human(&report));
                Ok(())
            }
        }
        Command::Bridge {
            port,
            owner_token,
            agent_token,
            file,
            origins,
        } => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| ToolError::new(format!("cannot start the runtime: {error}")))?;
            runtime.block_on(async move {
                let server = BridgeServer::bind(BridgeConfig {
                    port,
                    owner_token,
                    agent_token,
                    file: file.clone(),
                    origins: origins.clone(),
                })
                .await?;
                let url = server.url();
                let owner_tok = server.owner_token().to_string();
                let agent_tok = server.agent_token().to_string();
                eprintln!("themr bridge listening on {url}");
                eprintln!("  owner token: {owner_tok}");
                eprintln!("  agent token: {agent_tok}");
                if let Some(path) = &file {
                    eprintln!("  file:        {}", path.display());
                }
                for origin in &origins {
                    let origin = origin.trim_end_matches('/');
                    eprintln!("  self-hosted: {origin}/#bridge={url}&token={owner_tok}");
                }
                eprintln!("  studio:      http://127.0.0.1:5173/#bridge={url}&token={owner_tok}");
                eprintln!(
                    "  hosted:      https://themr.atalariq.dev/#bridge={url}&token={owner_tok}"
                );
                eprintln!(
                    "  mcp:         themr mcp --bridge {url} --token {agent_tok} --agent claude"
                );
                server.run().await
            })
        }
        Command::Mcp {
            bridge,
            token,
            agent,
        } => {
            let bridge_url = bridge.or_else(|| std::env::var("THEMR_BRIDGE_URL").ok());
            let bridge_token = token.or_else(|| std::env::var("THEMR_BRIDGE_TOKEN").ok());
            let agent_name = agent
                .or_else(|| std::env::var("THEMR_AGENT_NAME").ok())
                .unwrap_or_else(|| "mcp-agent".to_string());

            let client = match (bridge_url, bridge_token) {
                (Some(url), Some(tok)) => Some(BridgeClient::new(&url, tok, agent_name)?),
                (Some(_), None) => {
                    return Err(ToolError::new(
                        "--bridge requires --token (or THEMR_BRIDGE_TOKEN)",
                    ));
                }
                (None, _) => None,
            };

            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| ToolError::new(format!("cannot start the runtime: {error}")))?;
            runtime
                .block_on(mcp::serve_stdio(client))
                .map_err(ToolError::new)
        }
    };
    printed.map(|()| ExitCode::SUCCESS)
}

/// A palette on stdout is the same document the `native` target writes, key
/// order included, so `show`, `fix`, `import` and `export` diff cleanly.
fn native_text(value: &serde_json::Value) -> Result<String, ToolError> {
    palette_from_value(value)
        .map(|palette| to_native_json(&palette))
        .map_err(|error| ToolError::new(error.to_string()))
}

/// Split `<preset_or_file>[:weight]` only when the trailing suffix parses as a float.
fn parse_weighted_source(raw: &str) -> Result<(String, f64), ToolError> {
    if let Some((head, tail)) = raw.rsplit_once(':')
        && !head.is_empty()
        && let Ok(weight) = tail.trim().parse::<f64>()
    {
        if !weight.is_finite() || weight < 0.0 {
            return Err(ToolError::new(format!(
                "invalid source weight in '{raw}': must be >= 0"
            )));
        }
        return Ok((head.to_string(), weight));
    }
    Ok((raw.to_string(), 1.0))
}

/// A compare/fuse argument is a preset name, a native JSON file, or inline JSON.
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
                format_args!("{:.3}", fix.to),
                fix.ratio
                    .map(|ratio| format!(" (ratio {ratio:.2})"))
                    .unwrap_or_default()
            ));
        } else if !check.pass {
            out.push_str("       no single move clears this; both colours are mid-tones\n");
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

fn fix_all_human(report: &FixAllReport) -> String {
    let cleared = if report.cleared.is_empty() {
        "nothing to fix".to_string()
    } else {
        format!("fixed {}", report.cleared.join(", "))
    };
    format!(
        "{cleared}; failures {} -> {}",
        report.failures_before, report.failures_after
    )
}

fn fuse_human(report: &FuseReport) -> String {
    let name = report.palette["name"].as_str().unwrap_or("Fused");
    let mut parts = vec![format!(
        "fused '{name}'; failures={}",
        report.failures_after
    )];
    if !report.clamped_primitives.is_empty() {
        parts.push(format!("clamped={}", report.clamped_primitives.join(",")));
    }
    if !report.auto_fixed_checks.is_empty() {
        parts.push(format!("auto-fixed={}", report.auto_fixed_checks.join(",")));
    }
    if !report.warnings.is_empty() {
        parts.push(format!("warnings={}", report.warnings.join(" | ")));
    }
    parts.join("; ")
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

fn compare_multi_human(report: &MultiCompareReport) -> String {
    let mut out = format!(
        "{:<26} {:<6} {:>5} {:>8} {:>9} {:>8}\n",
        "palette", "mode", "fails", "text/bg", "accent/bg", "mean dE"
    );
    for p in &report.palettes {
        out.push_str(&format!(
            "{:<26} {:<6} {:>5} {:>7.2}:1 {:>7.2}:1 {:>8.3}\n",
            p.name,
            p.mode,
            p.fail_count,
            p.text_bg_ratio,
            p.accent_bg_ratio,
            p.mean_delta_from_primary
        ));
    }
    out.push_str("\nprimitives (hex, dE from the first)\n");
    for row in &report.rows {
        out.push_str(&format!("  {:<8}", row.key));
        for cell in &row.cells {
            out.push_str(&format!(" {} {:.3}", cell.hex, cell.delta_e_from_primary));
        }
        out.push('\n');
    }
    out
}
