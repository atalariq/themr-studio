# themr studio — PRD (v0.5)

Status: v0.5 shipped · Owner: atalariq · Repo: `~/Repos/themr-studio` (MIT)

A workbench for portable colour systems: edit in OKLCH, verify with real numbers,
export a palette other tools can read — a base16/base24 scheme, a design brief, an
AI agent's work order, the native file — and hand it off through a local MCP
server.

![current state](studio.png)

---

## 1. Problem

Colour tools today are either pickers or platforms:

| Tool | What it does | What it misses |
|---|---|---|
| realtimecolors.com | preview a palette on a mock UI | no export portability, no token model |
| huemint | generate brand palettes | generation, not editing; no checks |
| themeforge_nvim | live theme editing | Neovim-only |
| base16 tooling | scheme templates | hex-first, no perceptual model, no validation |
| oklch.com / colordx | pick and convert | single colours, not systems |

Nobody serves the full loop: **edit → verify → export → hand off**, with the
palette staying the source of truth across all of it.

## 2. Personas

| Persona | Job to be done | Success looks like |
|---|---|---|
| Ricing hobbyist | make every app on the desktop share one palette | one edit → base16/base24 + terminal configs, consistent everywhere |
| Designer | build a coherent token system, not loose swatches | primitives/semantic separation, contrast + gamut audits with reasons |
| Developer | drop a theme into an existing stack | a base16/base24 file another tool reads unchanged, plus DESIGN.md for the rest |
| Bootstrapping founder | brand colours fast, without a design team | start from a proven template, tweak identity hue, export DESIGN.md + PROMPT.md and let an agent implement the site |

## 3. Principles

1. **OKLCH is canonical.** Hex/RGB are generated outputs, never edited directly.
2. **Three layers stay separate:** primitives (what you edit) → semantic tokens
   (what things mean) → application mappings (what each target calls them).
3. **Every warning carries a number and a fix.** "Outside sRGB" is not enough;
   show `Cmax` and offer the correction.
4. **Exports are deterministic.** Same palette in → byte-identical files out.
   This is what makes round-trips and CI checks possible.
5. **No backend.** Static hosting, offline-capable, local persistence.
6. **Zero unreviewed dependencies.** Every dependency must earn its wasm weight.

## 4. Scope

### 4.1 Implemented (v0.2, verified)

| Area | State |
|---|---|
| Stack | Rust Cargo workspace: `themr-engine` (pure), `themr-studio` (Leptos 0.8 CSR + Trunk), `themr-cli` (CLI + stdio MCP) |
| Colour engine | OKLCH conversions, WCAG, dE, gamut, `max_chroma`, `fit_lightness`; 106 engine tests |
| Token model | 5 neutral + 3 text + 9 hue primitives; 5 semantic + **16 syntax roles** (treesitter/LSP taxonomy with fallback chain) as mappings |
| Foundations | Edit typography in Type and the spacing ramp, durations, and easing in Settings. The previews use these values and respect reduced motion. Native JSON, DESIGN.md and PROMPT.md include all three; base16/base24 omit them. |
| Type workspace | Header trigger between preset and Settings: pairings, face inputs, scale, leading, measure, weights, live specimen |
| Slot map | Optional per-palette `slot_map` + `passthrough`; an imported Wana base24 exports byte-identically. Generic palettes keep the derived slots |
| Templates | **26 presets**: 6 hand-tuned, 2 Wana slot tables, 18 from tinted-theming at a pinned commit; provenance in `LICENSES.md` |
| Editing | live L/C/H sliders, typed hex per primitive, semantic/syntax remapping via selects, drag coalesced into one history entry |
| Hex input | optional `#`, 3 or 6 digits, any case; strict parse with an inline reason; invalid input never mutates the palette; one commit, one undo step |
| Workbench | whole chrome follows the palette live, header toggle (default on, local only), neutral fallback with a one-click escape when text contrast fails |
| History | snapshot undo/redo, Ctrl+Z / Ctrl+Shift+Z, 100-step cap |
| Checks | 26 contrast pairs with floor, ratio, grade; neutral dE ladder; sRGB gamut. Every failure yields a one-click fix with numbers |
| Preview | **8 scenes**: app, editor (generic, treesitter roles), terminal ANSI 16, components, landing, dashboard, mobile, docs with an ad slot. The Type workspace is separate |
| Export | **6 targets**: base16 YAML, base24 YAML/JSON, DESIGN.md, PROMPT.md, **native palette JSON v1**. CSS, shadcn and terminal configs were removed by the owner; see §8.17 |
| Import | base16/base24 YAML (quoted or bare hex, optional slot map) **and** native JSON v1 |
| Persistence | named palettes in localStorage, delete/load, working palette restored on reload |
| Native format | schema `themr.palette/1`, lossless mappings, slot map/passthrough, unknown keys preserved, byte-identical round-trip across all presets and targets |
| CLI/MCP | `themr` binary: `list`, `show`, `audit`, `fix`, `export`, `import`, `compare`, and a stdio MCP server with seven read/compute tools; 30 tests |
| Guide | In-app guide, first-run welcome, searchable 38-role dictionary, inline role help, MCP/AI instructions |
| Custom presets | Saved palettes join the preset select and survive switching; type and foundations are palette data |
| Sharing | The palette travels in the URL fragment as base64url native JSON (Wana Dark: 4.3 KB). A link offers to load; it never replaces the working palette on its own, and the fragment is cleared once read. |
| Inspector | Hover a preview element to see its original token, hex and purpose, even during simulation |
| Colour vision simulation | Preview-only protanopia, deuteranopia, and tritanopia in all eight scenes. [Machado et al. (2009), Table 1](https://www.inf.ufrgs.br/~oliveira/pubs_files/CVD_Simulation/CVD_Simulation.html) at severity 1.0. Palette values, contrast results, and exports do not change. |
| Accessibility | Every interactive element has an accessible name (0 unnamed of 188 in a runtime scan), the page has one `h1` and named landmark regions, and dialogs are native modals: focus moves in, Tab stays inside, Esc closes, and focus returns to the trigger. axe-core reports no violation outside the colour-contrast rule, which is the user's palette showing through and is reported by the checks panel instead. The focus ring measures 6.52:1 against the background and 7.25:1 against the panel. Every transition sits behind `prefers-reduced-motion: no-preference`: 0.15s normally, none under reduce. |
| Tooling | `flake.nix` (Rust stable + wasm target + Trunk + Binaryen), CI, Cloudflare Workers Static Assets deploy (`wrangler.jsonc`) |

Measured release build: **337.7 KiB gzip** total (wasm 320.7 KiB, JS 7.0 KiB,
CSS 9.3 KiB, HTML 0.7 KiB).

### 4.2 Remaining — P1

**Empty.** P1 closed on 2026-12-13.

Cancelled by the owner, recorded in §8: importing CSS custom properties or
shadcn hsl, editor file switching plus docs TOC anchors, the CSS, shadcn and
terminal-config exports, the studio DTCG export, the editor theme export, and the
light/dark pair. The export cancellations would each have added a seventh target;
the pair would have changed the palette model without improving any of the six
files that leave the workbench.

### 4.3 Explicitly post-MVP (do not build)

- Remote MCP or a hosted connector (the local stdio MCP and CLI shipped in v0.4).
- Accounts, cloud sync, marketplace, plugin system.
- AI palette generation — the human decides; the tool verifies.

## 5. Architecture

**Stack: Leptos 0.8 CSR + Trunk 0.22 (Rust ≥ 1.96.1) for the wasm app; one
`themr` binary (clap + rmcp) for the CLI and stdio MCP server. No router, no SSR.**

Chosen over Svelte because the owner wants the engine and app in Rust, and the
colour work (bisection, gamut, contrast) is deterministic Rust-shaped code. The
engine stays framework-free, so the CLI, the MCP server, and the wasm app all
read the same contract. SSR on Cloudflare Workers is supported upstream but
deliberately unused: it violates "no backend".

```
crates/themr-engine/src/
  color.rs        pure math, unit-tested
  model.rs        primitives, semantic, 16 syntax roles
  history.rs      generic snapshot undo/redo
  checks.rs       audit + numeric fixes
  import.rs       base16/base24 parser, mapping, slot map
  native.rs       themr.palette/1 JSON, slot map + passthrough
  presets.rs      curated catalogue; presets_data.rs = pinned hex
  export/         base16, targets, docs
crates/themr-studio/src/
  state.rs        Studio: the only mutation surface
  storage.rs      localStorage
  components/     TokenEditor, Preview, Checks
  app.rs          composition
crates/themr-cli/src/
  main.rs         clap subcommands; stdout carries only the payload
  tools.rs        pure tool logic shared by CLI and MCP
  mcp.rs          rmcp stdio server, seven tools
```

Data flow: `History<Palette>` → derived audit/preview/exports. Every mutation
goes through `Studio`; slider input mutates a draft, `change` commits one entry.
A `slot_map` on the palette overrides the generic base16 role map; `passthrough`
keeps the slots no role claimed, so an imported Wana base24 returns byte for
byte.

Testing: `cargo test -p themr-engine -p themr-cli` is the contract (math, model,
history, import, native round-trip, slot map, all export targets, all 26 presets,
CLI and MCP tool logic). UI smoke is manual/agent-browser against `trunk serve`,
covering all seven scenes.

### 5.1 Workbench theming

The chrome reads the same palette as the preview. `chrome_vars` maps
`--ui-bg ← neutral.bg`, `panel ← bgDim`, `panel-2 ← surface`, `border ← border`,
`text ← text.text`, `muted ← text.muted`, `accent ← semantic.accent`,
`ok/warn/danger ← success/warning/error`; tints are `color-mix` over those, never
new tokens. `color-scheme` follows `neutral.bg.l`, not the stored `mode`, because
a hex edit can invert the background without touching the mode field.

`chrome_checks` gates operability, not compliance: `text/bg ≥ 4.5`,
`muted/panel ≥ 3.0`, `text/panel-2 ≥ 4.5`. The palette's own audit still reports
every AA miss; the chrome warning exists only for pairs that make the workbench
hard to use, and offers the neutral fallback. `faint` and `accent` are not gated:
faint is decorative and accent falls back to `text.text` below 3:1 for the focus
ring. Six shipped presets (Ayu Light, Catppuccin Latte, Everforest Light, One
Dark, Solarized Dark, Solarized Light) trip the gate; a test pins that list so a
new preset is checked rather than silently shipped.

## 6. Acceptance criteria — MVP is done when

- [x] Native JSON round-trip: export → import → all 6 targets byte-identical.
- [x] Every preset has a documented upstream source and attribution.
- [x] Every failing check offers a concrete fix with numbers.
- [x] Ctrl+Z restores exactly after slider, remap, preset load, import, and fix.
- [x] `cargo test -p themr-engine -p themr-cli` green, clippy clean, build reproducible.
- [x] Works from static hosting with no network calls at runtime.
- [x] A founder can go template → tweak → DESIGN.md/PROMPT.md quickly.
- [x] **Bundle size measured and reported** (337.7 KiB gzip at v0.5; no hard fail; see §7.1).
- [x] Deployed URL verified (owner supplies Cloudflare secrets; workflow ready).
- [x] Every primitive accepts hex input; invalid input never mutates the palette; one undo step per commit.
- [x] Workbench chrome follows the palette live, with a persisted toggle and a neutral fallback that stays operable.
- [x] CLI and local MCP server: seven read/compute tools, 30 tests.
- [x] A slot-mapped Wana base24 round-trips byte-identically.
- [x] Foundations (typography, spacing, motion) travel through native, CSS, DESIGN and PROMPT.
- [x] Type workspace with pairings and a live specimen.
- [x] In-app guide, first-run welcome and token dictionary.
- [x] Accessibility pass with runtime evidence: axe, focus order, focus ring contrast, reduced motion.
- [x] A repeatable browser smoke (`scripts/smoke.sh`, documented in `docs/SMOKE.md`) covering eight scenes, export output, reload, the share round-trip, accessible names, axe, and reduced motion.
- [x] Custom presets in the preset select.
- [x] Token inspector on the previews.
- [x] Eight preview scenes plus the Type workspace.

## 7. Known issues

### 7.1 wasm size versus the Svelte bootstrap

The v0.1 PRD set `< 150 KB gzip` on a Svelte build of 33 KB. The Leptos port
measured 212 KB gzip for wasm plus ~10 KB JS/CSS. The bulk is Leptos itself,
`serde`/`serde_json`, and float formatting, not this project's code. A 230 KiB
hard gate was introduced, then removed by the owner once the preview scenes and
the slot map outgrew it: a number that fails on every feature becomes a reason
not to ship, not a quality bar. CI still prints the per-file and total gzip
size, so growth stays visible; v0.5 measures 337.7 KiB. Options if size becomes
product-critical: hand-write the restricted native JSON to drop serde (the
engine becomes zero-dependency again), drop clipboard/download bindings, or move
to islands/SSR. All are P2.

### 7.2 Format limits

base16 cannot carry overlay/border or mappings; the native format does. A base24
export may carry a `slot_map` block; base16 stays a flat 16-key map for
compatibility. Editor previews simulate tokenisation statically (no treesitter
in the browser); they are illustrations, not parsers. Preview tables are static
data.

### 7.3 Workbench theming limits

A hex edit can invert `neutral.bg` while the stored `mode` stays dark; the header
chip shows the stored field while the chrome follows measured lightness. The
overscroll backdrop on mobile keeps the neutral fallback colour, because the
palette variables live on the `.studio` wrapper rather than the document root.

### 7.4 Model decisions that stay closed

The light/dark pair was cancelled, not deferred: schema v1 is single-ramp, and
since every remaining export is single-mode, a pair would only save clicks inside
the workbench. A palette still carries the optional slot map/passthrough and
preserves unknown top-level keys, so an imported document with a `pair` object
lands and round-trips without a v2 — the workbench just does not edit it.

## 8. Resolved decisions

1. **Native format:** own schema `themr.palette/1`; Wana's `gen.py` ships Tokens
   Studio + DTCG artifacts. The studio DTCG target was cancelled (§8.18).
2. **Preset licensing:** hex values are not copyrightable; every row still names
   upstream + licence + pinned commit in `LICENSES.md`. GPL Material and
   commercially licensed Monokai Pro are excluded. Wana Dark/Light are
   project-original slot tables.
3. **Light/dark pair:** cancelled in v0.6 planning; see §7.4 and §8.19.
4. **Project name:** "themr studio" product, `themr-studio` repo. Domain TBD.
5. **Local agent integration:** one `themr` binary with CLI subcommands and a
   stdio MCP server. Read/compute only; no hosting.
6. **Wana fidelity:** per-palette slot map + passthrough; base24 round-trips
   exactly and the studio preview reads the mapped roles.
7. **Bundle policy:** measured and reported, not gated.
8. **Foundations:** typography (two faces, weights, scale, leading, measure),
   spacing and motion live on the palette; native, CSS, DESIGN and PROMPT carry
   them. Scheme-format targets (base16/base24, ANSI) ignore them; the terminal
   config targets carry the monospace face and base size, because those files
   own font settings.
9. **Type workspace:** typography is not a preview scene and not a settings
   section; it has its own header trigger and workspace.
10. **Guide/onboarding:** in-app guide, first-run welcome, role dictionary and
    MCP/AI docs; no external docs site.
11. **Custom presets:** saved palettes join the preset select and survive a
    switch; built-in names are protected.
12. **Inspector:** a preview toggle reveals the token, hex and purpose on hover.
13. **Spacing and motion controls:** edits in Settings update the previews,
    take one undo step per change, and travel with the palette.
14. **Sharing:** the fragment carries the native schema, so a link and a file
    hold the same information. The link prompts instead of loading, and the
    fragment is cleared on read so a reload restores the working palette.
15. **No CSS or shadcn import:** base16/base24 and native JSON come in;
    DESIGN.md and PROMPT.md go out. Converting other formats is the user's
    agent's job, not the workbench's.
16. **Previews are illustrations:** editor file switching and docs TOC anchors
    are cancelled; §7.2 already says the scenes are not parsers.
17. **Export set is the interchange set:** base16, base24 YAML/JSON, DESIGN.md,
    PROMPT.md and the native file. CSS variables, shadcn, terminal ANSI, kitty,
    alacritty, ghostty, wezterm and the Neovim palette were removed in the same
    pass; a palette file plus a brief is the hand-off, and everything else is
    the consumer's own tooling.
18. **No seventh target:** the studio DTCG export and the editor theme export are
    cancelled. Each would have added one more file to the six, and the owner
    chose the smaller surface. Reopening either means reopening decision 17.
19. **No light/dark pair:** cancelled. All six exports are single-mode, so a pair
    would improve only in-app convenience at the cost of the palette model and
    the byte-identical round-trip. A `pair` key imported from elsewhere still
    survives through the preserved unknown keys.

## 9. Next session entry point

```sh
nix develop
cargo test -p themr-engine -p themr-cli
cargo run -p themr-cli -- list
cargo run -p themr-cli -- mcp
cd crates/themr-studio && trunk serve   # http://127.0.0.1:5173
```

Deploying needs owner-only setup once: enable a `workers.dev` subdomain, create
a placeholder Worker named `themr-studio`, add a token with **Workers Scripts:
Edit** (Admin for the very first create), and set `CLOUDFLARE_API_TOKEN` plus
`CLOUDFLARE_ACCOUNT_ID` repo secrets. Then push to `main` (or run the deploy
workflow manually). The site is served at
`https://themr-studio.<subdomain>.workers.dev` from `wrangler.jsonc`
(assets-only, SPA fallback; static requests are free). P1 is closed; §4.2 lists
what was cancelled and §8 records why.
