# AGENTS.md

Guidance for coding agents working in this repository. Read this first; it is
general on purpose and does not name any model or vendor.

## What this project is

themr studio is a static, single-page workbench for portable colour systems:
edit primitives in OKLCH, map semantic and syntax tokens onto them, verify
contrast/gamut/dE with real numbers, and export files other tools can read.
No backend, no accounts, and no network calls at runtime unless the user connects
the optional bridge, which only listens on this machine.

`docs/PRD.md` is the source of truth for scope. `LICENSES.md` is the source of
truth for preset provenance. `docs/STABILITY.md` lists what must stay compatible;
its fixtures are never regenerated to make a test pass. If code and those documents disagree, fix one of
them in the same change.

## Architecture map

```
crates/themr-engine/     pure Rust: colour math, token model, history,
                         checks, import, native schema, exports, presets,
                         foundations (typography, spacing, motion), compare,
                         fusion, map, ramp, share links, bridge wire types
crates/themr-studio/     Leptos 0.8 CSR + Trunk; UI only
  src/state.rs           the only place that mutates history
  src/storage.rs         localStorage: saved palettes, drafts, compare list
  src/backup.rs          one file with every stored palette, and the restore
  src/live.rs            bridge client, offline until the user connects
  src/dom.rs             clipboard, download, file picking, focus helpers
  src/components/        token editor, preview scenes, checks, workspaces
                         (type, map, ramp, compare, fusion), guide, settings,
                         library and export cards
  src/role_help.rs       plain-language role dictionary
  style.css              global workbench chrome (not palette-scoped)
crates/themr-cli/        `themr` binary: CLI subcommands and stdio MCP;
                         pure tool logic in src/tools.rs, the localhost
                         bridge in src/bridge/
docs/                    PRD, stability promises, ship checklist, smoke notes,
                         guide, screenshot
```

The engine has no framework, network, filesystem, or global state. It is the
contract: this app, the CLI, the MCP server, or a wasm consumer reads it. Do not
import Leptos or `web-sys` there.

## Commands

```sh
nix develop                              # Rust, Trunk, Binaryen
cargo test --workspace                   # engine contract, CLI/MCP, Studio state
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p themr-studio --target wasm32-unknown-unknown -- -D warnings
cargo run -p themr-cli -- list
cargo run -p themr-cli -- mcp             # stdio MCP server
cd crates/themr-studio && trunk serve     # http://127.0.0.1:5173
cd crates/themr-studio && trunk build --release
scripts/smoke.sh                         # browser checks, see docs/SMOKE.md
```

Without Nix: Rust >= 1.96.1, `wasm32-unknown-unknown`, Trunk >= 0.21,
Binaryen. Trunk manages wasm-bindgen itself.

## Invariants (do not break)

1. **OKLCH is canonical.** Hex and CSS are generated. Never store hex as the
   edit source.
2. **Native schema v1 round-trips byte-identically.** `cargo test -p
   themr-engine` covers every preset and every export target, including
   `slot_map`/`passthrough` and the foundations. A change that breaks this is a
   bug, not a formatting preference.
3. **Exports are deterministic.** No `HashMap` iteration, no timestamps, no
   random ordering in rendered output.
4. **Three layers stay separate.** Primitives are edited; semantic and syntax
   tokens only point at primitives. Do not copy colours into mappings.
5. **Every failing check offers a number and a fix.** Gamut uses
   `max_chroma`; contrast uses `fit_lightness`. Bare warnings are regressions.
6. **History goes through `Studio`.** Slider input mutates the draft; `change`
   commits one entry. Undo must restore preset loads, imports, and fixes too.
7. **Preset hex needs provenance.** `presets_data.rs` copies the slot tables of
   the pinned tinted-theming commit recorded in `LICENSES.md`; the hand-placed
   presets take every value from the upstream file named there; Wana Dark/Light
   are unedited copies of the palette files in atalariq/wana. Do not invent or edit preset hex
   by hand; a scheme that lacks a role repeats its nearest neighbour rather than
   inventing a colour.
8. **Budget is measured.** CI prints the per-file and total gzip size; there is
   no hard failure. Avoid `regex`, broad `web-sys` feature sets, and new runtime
   dependencies without measuring the wasm size first.
9. **Accessibility is not optional.** Native controls, labels, visible focus,
   status not by colour alone. Preserve them when refactoring.

## Scope discipline

MVP/P0, the local MCP/CLI and P1 are complete; the PRD §4.2 list is empty. The
owner then cut the surface: the export set is base16, base24 (YAML and JSON),
DESIGN.md, PROMPT.md and the native file, and importing CSS/shadcn, editor file
switching, docs TOC anchors, DTCG, editor theme exports and the light/dark pair
are cancelled rather than pending (PRD §8). README and the PRD agree on all of
it, including the export count.

Do not start post-MVP work (remote MCP, accounts, AI generation, marketplace)
without the owner changing the PRD. Do not add an export target back without
reopening decision 17.

Keep changes inside the named scope. An owner-approved brief that names this
checkout, base, local branch, write paths and acceptance covers checks, fixes,
signed commits and a verified local fast-forward. On overlap, divergence or
changed scope, leave the candidate for review. Do not delete files you did not
create unless the task explicitly says to.

## Owner-only actions

`git push`, Cloudflare secrets (`CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`),
custom domains, and any account or billing change are owner actions. Prepare
the exact command or workflow; do not run them.

## Style

- Comments say why, in one line, and only when the code cannot.
- Prefer the standard library and small modules over new dependencies.
- Layout, type scale and density stay fixed; colour follows the palette when
  workbench theming is on, with a neutral fallback that is always available.
- `.agents/skills/` contains third-party Rust/Leptos guidance installed for
  agents. It informs style; it never overrides this file.
