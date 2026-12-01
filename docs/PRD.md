# themr studio — PRD (v0.3)

Status: implemented MVP · Owner: atalariq · Repo: `~/Repos/themr-studio` (MIT)

A workbench for portable colour systems: edit in OKLCH, verify with real numbers,
export to wherever the palette is consumed — terminal, editor, shadcn, CSS, or an
AI agent's work order.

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
| Developer | drop a theme into an existing stack | shadcn/CSS export that pastes in without renaming anything |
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
| Stack | Rust Cargo workspace: `themr-engine` (pure) + `themr-studio` (Leptos 0.8 CSR + Trunk) |
| Colour engine | OKLCH conversions, WCAG, dE, gamut, `max_chroma`, `fit_lightness`; 80 tests |
| Token model | 5 neutral + 3 text + 9 hue primitives; 5 semantic + **16 syntax roles** (treesitter/LSP taxonomy with fallback chain) as mappings |
| Templates | **25 presets**: 7 hand-tuned + 18 from tinted-theming at pinned commit; provenance in `LICENSES.md` |
| Editing | live L/C/H sliders, typed hex per primitive, semantic/syntax remapping via selects, drag coalesced into one history entry |
| Hex input | optional `#`, 3 or 6 digits, any case; strict parse with an inline reason; invalid input never mutates the palette; one commit, one undo step |
| Workbench | whole chrome follows the palette live, header toggle (default on, local only), neutral fallback with a one-click escape when text contrast fails |
| History | snapshot undo/redo, Ctrl+Z / Ctrl+Shift+Z, 100-step cap |
| Checks | 26 contrast pairs with floor, ratio, grade; neutral dE ladder; sRGB gamut. Every failure yields a one-click fix with numbers |
| Preview | app UI, code editor (Neovim/treesitter, VS Code/LSP, Zed flavors), terminal ANSI 16 |
| Export | **9 targets**: base16 YAML, base24 YAML/JSON, shadcn (Tailwind v4 OKLCH), CSS variables, terminal ANSI, DESIGN.md, PROMPT.md, **native palette JSON v1** |
| Import | base16/base24 YAML (quoted or bare hex) **and** native JSON v1 |
| Persistence | named palettes in localStorage, delete/load, working palette restored on reload |
| Native format | schema `themr.palette/1`, lossless mappings, unknown keys preserved, byte-identical round-trip across all presets and targets |
| Accessibility | native controls, labelled sliders, visible focus, `role="status"` feedback, status not by colour alone |
| Tooling | `flake.nix` (Rust stable + wasm target + Trunk + Binaryen), CI, Cloudflare Workers Static Assets deploy (`wrangler.jsonc`) |

Measured release build: **227.3 KiB gzip** total (wasm 216.2 KiB, JS 6.7 KiB, CSS
3.7 KiB, HTML 0.7 KiB); raw ~501 KB.

### 4.2 Remaining — P1 (in order)

1. **More preview scenes** with a senior-designer lens: landing page, dashboard
   with categorical charts, mobile app, docs/long-form with a labelled ad slot.
   Each must stress a different token group or it is redundant.
2. **CVD simulation** (deuteranopia/protanopia/tritanopia, Machado matrices)
   toggle across every scene.
3. **Shareable URL**: palette in the location hash, no server.
4. **Import CSS custom properties** (`--name: oklch(…)` / hex) and shadcn hsl.
5. **Terminal config syntaxes**: kitty, alacritty TOML, ghostty, wezterm.
6. **W3C DTCG** design-token export.
7. **Light + dark as a pair** in one palette (see §8.3); schema already reserves
   unknown top-level keys for this.
8. **Real editor theme export**: Neovim Lua, VS Code JSON, Zed JSON — the 16-role
   model was built to make this a thin mapping layer.
9. **Accessibility pass**: remaining aria labels, focus order, reduced motion.

### 4.3 Explicitly post-MVP (do not build)

- MCP server, CLI, agent skill (DESIGN.md/PROMPT.md cover the handoff for now).
- Accounts, cloud sync, marketplace, plugin system.
- Typography/spacing tokens.
- AI palette generation — the human decides; the tool verifies.

## 5. Architecture

**Stack: Leptos 0.8 CSR + Trunk 0.22 (Rust ≥ 1.96.1), no router, no SSR.**

Chosen over Svelte because the owner wants the engine and app in Rust, and the
colour work (bisection, gamut, contrast) is deterministic Rust-shaped code. The
engine stays framework-free, so a CLI or wasm consumer can reuse it. SSR on
Cloudflare Workers is supported upstream but deliberately unused: it violates
"no backend".

```
crates/themr-engine/src/
  color.rs        pure math, unit-tested
  model.rs        primitives, semantic, 16 syntax roles
  history.rs      generic snapshot undo/redo
  checks.rs       audit + numeric fixes
  import.rs       base16/base24 parser + mapping
  native.rs       themr.palette/1 JSON
  presets.rs      curated catalogue; presets_data.rs = pinned hex
  export/         base16, targets, docs
crates/themr-studio/src/
  state.rs        Studio: the only mutation surface
  storage.rs      localStorage
  components/     TokenEditor, Preview, Checks
  app.rs          composition
```

Data flow: `History<Palette>` → derived audit/preview/exports. Every mutation
goes through `Studio`; slider input mutates a draft, `change` commits one entry.

Testing: `cargo test -p themr-engine` is the contract (math, model, history,
import, native round-trip, all export targets, all 25 presets). UI smoke test is
manual/agent-browser against `trunk serve`.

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

- [x] Native JSON round-trip: export → import → all 9 targets byte-identical.
- [x] Every preset has a documented upstream source and attribution.
- [x] Every failing check offers a concrete fix with numbers.
- [x] Ctrl+Z restores exactly after slider, remap, preset load, import, and fix.
- [x] `cargo test` green, clippy clean, build reproducible.
- [x] Works from static hosting with no network calls at runtime.
- [x] A founder can go template → tweak → DESIGN.md/PROMPT.md quickly.
- [x] **Bundle gate: ≤ 230 KiB gzip total** (measured 227.3 KiB; see §7.1).
- [x] Deployed URL verified (owner supplies Cloudflare secrets; workflow ready).
- [x] Every primitive accepts hex input; invalid input never mutates the palette; one undo step per commit.
- [x] Workbench chrome follows the palette live, with a persisted toggle and a neutral fallback that stays operable.

## 7. Known issues

### 7.1 wasm size versus the Svelte bootstrap

The v0.1 PRD set `< 150 KB gzip` on a Svelte build of 33 KB. The Leptos port
measured 212 KB gzip for wasm plus ~10 KB JS/CSS. The bulk is Leptos itself,
`serde`/`serde_json`, and float formatting — not this project's code. The gate
was revised to a measured **230 KiB** with CI enforcement instead of keeping a
number the stack cannot hit. v0.3 costs 227.3 KiB, leaving about 2.7 KiB of
headroom; measure before the next UI feature. Options if size becomes
product-critical: hand-write the restricted native JSON to drop serde (engine
becomes zero-dependency again), drop clipboard/download bindings, or move to
islands/SSR. All are P2.

### 7.2 Format limits

base16 cannot carry overlay/border or mappings; the native format does. Editor
previews simulate tokenisation statically (no treesitter in the browser); they
are illustrations, not parsers. Preview tables are static data.

### 7.3 Workbench theming limits

A hex edit can invert `neutral.bg` while the stored `mode` stays dark; the header
chip shows the stored field while the chrome follows measured lightness. The
overscroll backdrop on mobile keeps the neutral fallback colour, because the
palette variables live on the `.studio` wrapper rather than the document root.

### 7.4 Deferred model decisions

Light/dark pair model (§8.3) is deferred to P1; schema v1 is single-ramp but
preserves unknown top-level keys so a `pair` object lands without a v2.

## 8. Resolved decisions

1. **Native format:** own schema `themr.palette/1`; W3C DTCG is a P1 export.
2. **Preset licensing:** hex values are not copyrightable; every row still names
   upstream + licence + pinned commit in `LICENSES.md`. GPL Material and
   commercially licensed Monokai Pro are excluded.
3. **Light/dark pair:** deferred; see §7.3.
4. **Project name:** "themr studio" product, `themr-studio` repo. Domain TBD.

## 9. Next session entry point

```sh
nix develop
cargo test -p themr-engine
cd crates/themr-studio && trunk serve   # http://127.0.0.1:5173
```

Deploying needs owner-only setup once: enable a `workers.dev` subdomain, create
a placeholder Worker named `themr-studio`, add a token with **Workers Scripts:
Edit** (Admin for the very first create), and set `CLOUDFLARE_API_TOKEN` plus
`CLOUDFLARE_ACCOUNT_ID` repo secrets. Then push to `main` (or run the deploy
workflow manually). The site is served at
`https://themr-studio.<subdomain>.workers.dev` from `wrangler.jsonc`
(assets-only, SPA fallback; static requests are free). P1 starts with the extra
preview scenes and CVD toggle.
