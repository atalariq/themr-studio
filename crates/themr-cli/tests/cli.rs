//! End-to-end coverage for the `themr` binary: real process, real stdio.
//!
//! These tests are the TDD red line for the CLI: they only pass once the
//! subcommands actually parse input and print machine-readable output.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::Value;
use themr_engine::{hex_to_oklch, oklch_to_hex};

const EXE: &str = env!("CARGO_BIN_EXE_themr");

fn themr(args: &[&str]) -> Output {
    Command::new(EXE)
        .args(args)
        .output()
        .expect("run the themr binary")
}

fn themr_with_stdin(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(EXE)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn the themr binary");
    child
        .stdin
        .as_mut()
        .expect("stdin pipe")
        .write_all(input.as_bytes())
        .expect("write stdin");
    child.wait_with_output().expect("collect output")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is utf-8")
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "exit {:?}; stderr: {}",
        output.status.code(),
        stderr_of(output)
    );
}

/// The engine prints slots as bare lowercase hex; line the test up with it.
fn slot_hex(hex: &str) -> String {
    oklch_to_hex(hex_to_oklch(hex))
        .trim_start_matches('#')
        .to_lowercase()
}

#[test]
fn list_names_the_presets() {
    let output = themr(&["list"]);
    assert_success(&output);
    let text = stdout_of(&output);
    assert!(text.contains("Wana Dark"), "{text}");
    assert!(text.contains("dark"), "{text}");
}

#[test]
fn list_json_entries_carry_a_mode() {
    let output = themr(&["list", "--json"]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&stdout_of(&output)).expect("list JSON");
    let presets = value["presets"].as_array().expect("presets array");
    let wana = presets
        .iter()
        .find(|p| p["name"] == "Wana Dark")
        .expect("Wana Dark entry");
    assert_eq!(wana["mode"], "dark");
}

#[test]
fn audit_json_carries_check_rows_with_numbers() {
    let output = themr(&["audit", "--preset", "Wana Dark", "--json"]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&stdout_of(&output)).expect("audit JSON");
    let checks = value["checks"].as_array().expect("checks array");
    assert_eq!(checks.len(), 26, "{checks:#?}");
    let row = checks
        .iter()
        .find(|c| c["name"] == "text/bg")
        .expect("text/bg row");
    assert_eq!(row["pass"], true);
    assert!(row["ratio"].as_f64().expect("ratio") >= row["floor"].as_f64().expect("floor"));
}

#[test]
fn export_base24_starts_with_the_system_header() {
    let output = themr(&["export", "--target", "base24", "--preset", "Wana Dark"]);
    assert_success(&output);
    let yaml = stdout_of(&output);
    assert!(yaml.starts_with("system: \"base24\""), "{yaml}");
    assert!(yaml.contains("  base00: \"232c2f\"\n"), "{yaml}");
    assert!(yaml.contains("base05: \"e5d4b5\"\n"), "{yaml}");
}

#[test]
fn import_base24_round_trips_a_small_scheme() {
    let scheme = concat!(
        "system: \"base24\"\n",
        "name: \"Small\"\n",
        "base00: \"232c2f\"\n",
        "base02: \"3c3836\"\n",
        "base03: \"928374\"\n",
        "base05: \"e5d4b5\"\n",
        "base08: \"fb4934\"\n",
        "base0B: \"b8bb26\"\n",
        "base0D: \"83a598\"\n",
        "base12: \"fb5a46\"\n",
    );
    let imported = themr_with_stdin(&["import", "--format", "base24", "-"], scheme);
    assert_success(&imported);
    let native_text = stdout_of(&imported);
    let native: Value = serde_json::from_str(&native_text).expect("native JSON");
    assert_eq!(native["schema"], "themr.palette/1");
    assert_eq!(native["mode"], "dark");

    let exported = themr_with_stdin(
        &["export", "--target", "base24", "--native", "-"],
        &native_text,
    );
    assert_success(&exported);
    let back = stdout_of(&exported);
    for (slot, hex) in [
        ("base00", "232c2f"),
        ("base02", "3c3836"),
        ("base03", "928374"),
        ("base05", "e5d4b5"),
        ("base08", "fb4934"),
        ("base0B", "b8bb26"),
        ("base0D", "83a598"),
    ] {
        let line = format!("{slot}: \"{}\"", slot_hex(hex));
        assert!(back.contains(&line), "{slot} missing from {back}");
    }
}

#[test]
fn show_json_is_the_native_document() {
    let output = themr(&["show", "Wana Dark", "--json"]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&stdout_of(&output)).expect("show JSON");
    assert_eq!(value["schema"], "themr.palette/1");
    assert_eq!(value["name"], "Wana Dark");
    assert!(value["neutral"]["bg"]["l"].is_number());
}

#[test]
fn fix_prints_native_json_and_reports_the_change() {
    let show = themr(&["show", "Wana Dark", "--json"]);
    assert_success(&show);
    let mut flat: Value = serde_json::from_str(&stdout_of(&show)).expect("show JSON");
    flat["text"]["text"] = flat["neutral"]["bg"].clone();

    let fixed = themr_with_stdin(
        &["fix", "--check", "text/bg", "--native", "-"],
        &flat.to_string(),
    );
    assert_success(&fixed);
    let value: Value = serde_json::from_str(&stdout_of(&fixed)).expect("fixed palette JSON");
    assert_eq!(value["schema"], "themr.palette/1");
    let before = flat["text"]["text"]["l"].as_f64().expect("before l");
    let after = value["text"]["text"]["l"].as_f64().expect("after l");
    assert!(after > before, "{before} -> {after}");
    let change = stderr_of(&fixed);
    assert!(change.contains("text/bg"), "{change}");
}

#[test]
fn compare_lists_only_the_slots_that_differ() {
    let output = themr(&["compare", "Wana Dark", "Nord", "--json"]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&stdout_of(&output)).expect("compare JSON");
    assert_eq!(value["left"], "Wana Dark");
    let diffs = value["diffs"].as_array().expect("diffs array");
    assert!(!diffs.is_empty(), "{value:#?}");
    assert!(diffs.iter().all(|d| d["left"] != d["right"]));
    assert!(diffs.iter().all(|d| d["slot"].as_str().is_some()));
}

#[test]
fn audit_exits_one_when_a_check_fails() {
    assert_success(&themr(&["audit", "--preset", "wana dark"]));
    let failing = themr(&["audit", "--preset", "Solarized Dark", "--json"]);
    assert_eq!(failing.status.code(), Some(1));
    let value: Value = serde_json::from_str(&stdout_of(&failing)).expect("the report still prints");
    assert!(value["failures"].as_u64().unwrap() > 0);
}

#[test]
fn fix_all_leaves_nothing_failing() {
    let source = themr(&["show", "Solarized Dark", "--json"]);
    let fixed = themr_with_stdin(&["fix", "--all", "--native", "-"], &stdout_of(&source));
    assert_success(&fixed);
    let audit = themr_with_stdin(&["audit", "--native", "-"], &stdout_of(&fixed));
    assert_success(&audit);
}

#[test]
fn show_import_and_export_print_the_same_bytes() {
    let show = stdout_of(&themr(&["show", "Nord", "--json"]));
    let export = stdout_of(&themr(&[
        "export", "--target", "native", "--preset", "Nord",
    ]));
    assert_eq!(show, export);
    let import = themr_with_stdin(&["import", "--format", "native"], &show);
    assert_eq!(stdout_of(&import), show);
}

#[test]
fn compare_takes_up_to_six_palettes() {
    let output = themr(&["compare", "Nord", "Dracula", "Wana Dark", "--json"]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&stdout_of(&output)).expect("compare JSON");
    assert_eq!(value["palettes"].as_array().unwrap().len(), 3);
    assert_eq!(value["rows"].as_array().unwrap().len(), 17);
    assert!(!themr(&["compare", "Nord"]).status.success());
}

#[test]
fn a_closed_stdout_is_not_a_panic() {
    let mut child = Command::new(EXE)
        .arg("list")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn the themr binary");
    drop(child.stdout.take());
    let output = child.wait_with_output().expect("collect output");
    let err = stderr_of(&output);
    assert!(!err.contains("panicked"), "{err}");
    assert!(
        output.status.success(),
        "exit {:?}: {err}",
        output.status.code()
    );
}

#[test]
fn an_unknown_preset_is_an_error_not_a_panic() {
    let output = themr(&["show", "No Such Palette"]);
    assert!(!output.status.success());
    let err = stderr_of(&output);
    assert!(err.contains("No Such Palette"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
}

#[test]
fn fuse_prints_native_json_and_supports_report_flag() {
    let output = themr(&[
        "fuse",
        "--source",
        "Wana Dark:0.6",
        "--source",
        "Nord:0.4",
        "--name",
        "Wana Nord",
        "--auto-fit",
    ]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&stdout_of(&output)).expect("fused native JSON");
    assert_eq!(value["schema"], "themr.palette/1");
    assert_eq!(value["name"], "Wana Nord");
    assert!(stderr_of(&output).contains("Wana Nord"));

    let report_out = themr(&[
        "fuse",
        "--source",
        "Wana Dark:0.5",
        "--source",
        "Everforest Dark:0.5",
        "--auto-fit",
        "--json",
    ]);
    assert_success(&report_out);
    let report: Value = serde_json::from_str(&stdout_of(&report_out)).expect("fusion report JSON");
    assert_eq!(report["palette"]["schema"], "themr.palette/1");
    assert_eq!(report["failuresAfter"], 0);
}
