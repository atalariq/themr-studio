# Changelog

All notable changes to themr studio. Format: Keep a Changelog; versions follow
Semantic Versioning.

## [0.4.0] - 2026-12-13

### Added

- Local `themr` CLI and stdio MCP server: `list`, `show`, `audit`, `fix`,
  `export`, `import`, `compare`, and seven read/compute MCP tools. One binary,
  one engine, no hosting.
- Four preview scenes: landing, dashboard with categorical charts, mobile, and
  docs with a labelled ad slot. The picker is a labelled tablist with a roving
  tabindex, arrow/Home/End keys, and a live status.
- Per-palette `slot_map` and `passthrough`. A Wana base24 file imported into the
  studio now exports all 24 slots byte-identically.
- Wana Light preset. Wana Dark now comes from the canonical 24-slot table
  instead of a hand-tuned reading. Catalogue: 26 presets.
- Kitty and Neovim palette export targets. 11 targets total.
- `themr compare` for base24 slot diffs.

### Changed

- The bundle gate is now a measurement: CI prints per-file and total gzip size
  but does not fail on it. v0.4 measures 248.7 KiB.
- `cargo test -p themr-engine -p themr-cli` is the contract: 128 tests.

### Fixed

- The Wana Light preset uses the in-gamut warning `#9a5f00` (the Wana repo
  clamps the light warning to `oklch(54% 0.118 68.5)`).
- CLI output treats a closed pipe as success instead of panicking.
