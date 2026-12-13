# Changelog

All notable changes to themr studio. Format: Keep a Changelog; versions follow
Semantic Versioning.

## [0.6.0] - unreleased

### Added

- Edit the spacing ramp, motion durations, and easing in Settings. The previews
  use the palette values and skip these transitions when reduced motion is on.
- Simulate protanopia, deuteranopia, and tritanopia in any preview scene without
  changing the palette, checks, or exports.
- Share a palette as a link: the snapshot rides in the URL fragment, opening
  one offers to load instead of replacing the working palette, and the
  fragment is cleared once read. A palette named outside the built-in presets
  now appears in the preset select as "(shared)" instead of leaving it blank.

### Changed

- **Breaking against v0.5.0:** the export set shrank from eleven targets to
  six. A file that named `css`, `shadcn`, `terminal`, `kitty`, `alacritty`,
  `ghostty`, `wezterm` or `nvim` now gets `unknown target`, and the Neovim
  palette module that `wana.nvim` reads is gone.

### Removed

- Eight export targets: CSS custom properties, shadcn/Tailwind, terminal ANSI,
  kitty, alacritty, ghostty, wezterm and the Neovim palette. The workbench
  exports the interchange set now — base16, base24 (YAML and JSON), DESIGN.md,
  PROMPT.md and the native palette — and leaves the rest to the tools that
  consume those files. Foundations now travel in the native file, DESIGN.md and
  PROMPT.md only.

### Fixed

- Unknown top-level keys in a palette document survive a load, a save and a
  share link instead of being dropped on read, and a document naming a schema
  version this build does not know is rejected rather than rewritten as v1.
- Font names and easing values from an imported or shared palette are filtered
  before they reach a CSS declaration, so palette data can no longer add
  declarations of its own to the workbench.
- Accessibility pass with runtime evidence. Labelled the export output field and
  the export target select, gave empty table headers a hidden name, added the
  page's missing `h1` and named its landmark regions, and moved the token-rail
  caret behind the reduced-motion gate. Verified at runtime: dialogs trap Tab,
  close on Escape and return focus to the trigger; the focus ring measures
  6.52:1 against the background.
- A repeatable browser smoke: `scripts/smoke.sh` runs the release build through
  eight scenes, the export select and output, reload, the share round-trip,
  accessible names, axe-core and both reduced-motion states. `docs/SMOKE.md`
  records what each check proves and what it cannot.

## [0.5.0] - 2026-12-13

### Added

- Design system foundations on the palette: two typefaces, weights, a scale,
  line heights, measure, the spacing ramp and motion durations. Native JSON,
  CSS, DESIGN.md and PROMPT.md carry them; terminal targets ignore them.
- Typography workspace in the header, between the preset and Settings: font
  pairings, face inputs, scale, leading, measure, weights and a live specimen.
- In-app guide and first-run welcome: foundations, a searchable 38-role token
  dictionary with "used in" and exports, MCP/AI instructions and the workflow.
- Token inspector: turn it on in the preview bar, hover an element, and see the
  token, hex and purpose.
- Custom presets in the preset select; saved palettes survive switching and
  reload.
- Collapsible primitive rail with expand/collapse all; inline role help on the
  role text instead of info icons.
- Interactive components scene, richer editor with a file tree, status bar and
  line numbers, and docs with a copy control and FAQ.
- Eight preview scenes plus the Type workspace.

### Changed

- Header cleanup: undo/redo moved left; subtitle, preset label and mode chip
  removed.
- Type is no longer a preview scene; it has its own workspace trigger.
- Guide and settings sheets return to their smaller sizes; the scrollbar is
  expected.
- `cargo test -p themr-engine -p themr-cli` is the contract: 136 tests.
- v0.5 measures 337.7 KiB gzip; the bundle gate is still a report, not a failure.

### Deferred

- Spacing/motion editing controls (values ship read-only), editor file
  switching, and docs TOC anchors. These are P1.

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
