# AGENTS.md

Guidance for coding agents working in this repository. Read this first; it is
general on purpose and does not name any model or vendor.

## What this project is

themr studio is a static, single-page workbench for portable colour systems:
edit primitives in OKLCH, map semantic and syntax tokens onto them, verify
contrast/gamut/dE with real numbers, and export files other tools can read.
No backend, no accounts, no network calls at runtime.

`docs/PRD.md` is the source of truth for scope. `LICENSES.md` is the source of
truth for preset provenance. If code and those documents disagree, fix one of
them in the same change.

## Architecture map

```
crates/themr-engine/     pure Rust: colour math, token model, history,
                         checks, import, native schema, exports, presets
crates/themr-studio/     Leptos 0.8 CSR + Trunk; UI only
  src/state.rs           the only place that mutates history
  src/components/        token editor, preview scenes, checks panel
  style.css              global workbench chrome (not palette-scoped)
docs/                    PRD, screenshots
```

The engine has no framework, network, filesystem, or global state. It is the
contract: this app, a future CLI, or a wasm consumer reads it. Do not import
Leptos or `web-sys` there.

## Commands

```sh
nix develop                              # Rust, Trunk, Binaryen
cargo test -p themr-engine               # engine contract (70+ tests)
cargo clippy -p themr-engine --all-targets -- -D warnings
cargo check -p themr-studio --target wasm32-unknown-unknown
cd crates/themr-studio && trunk serve    # http://127.0.0.1:5173
cd crates/themr-studio && trunk build --release
```

Without Nix: Rust >= 1.96.1, `wasm32-unknown-unknown`, Trunk >= 0.21,
Binaryen. Trunk manages wasm-bindgen itself.

## Invariants (do not break)

1. **OKLCH is canonical.** Hex and CSS are generated. Never store hex as the
   edit source.
2. **Native schema v1 round-trips byte-identically.** `cargo test -p
   themr-engine` covers every preset and every export target. A change that
   breaks this is a bug, not a formatting preference.
3. **Exports are deterministic.** No `HashMap` iteration, no timestamps, no
   random ordering in rendered output.
4. **Three layers stay separate.** Primitives are edited; semantic and syntax
   tokens only point at primitives. Do not copy colours into mappings.
5. **Every failing check offers a number and a fix.** Gamut uses
   `max_chroma`; contrast uses `fit_lightness`. Bare warnings are regressions.
6. **History goes through `Studio`.** Slider input mutates the draft; `change`
   commits one entry. Undo must restore preset loads, imports, and fixes too.
7. **Preset hex needs provenance.** `presets_data.rs` is generated from the
   pinned tinted-theming commit recorded in `LICENSES.md`. Do not invent or
   edit preset hex by hand; a scheme that lacks a role repeats its nearest
   neighbour rather than inventing a colour.
8. **Budget is enforced.** CI fails if the gzip total of the built site exceeds
   230 KiB. Avoid `regex`, broad `web-sys` feature sets, and new runtime
   dependencies without measuring the wasm size first.
9. **Accessibility is not optional.** Native controls, labels, visible focus,
   status not by colour alone. Preserve them when refactoring.

## Scope discipline

MVP/P0 is complete. P1 work is listed in the PRD: extra preview scenes, CVD
simulation, share URL, CSS/shadcn import, terminal config syntaxes, DTCG
export, real editor theme exports, accessibility pass. Do not start post-MVP
work (MCP server, CLI, accounts, AI generation, typography tokens) without the
owner changing the PRD.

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
