# themr studio — PRD (draft v0.1)

Status: draft · Owner: atalariq · Repo: `~/Repos/themr-studio` (open source, MIT)

A workbench for portable color systems: edit in OKLCH, verify with real numbers,
export to wherever the palette is consumed — terminal, editor, shadcn, CSS, or an
AI agent's work order.

![current state](studio.png)

---

## 1. Problem

Color tools today are either pickers or platforms:

| Tool | What it does | What it misses |
|---|---|---|
| realtimecolors.com | preview a palette on a mock UI | no export portability, no token model |
| huemint | generate brand palettes | generation, not editing; no checks |
| themeforge_nvim | live theme editing | Neovim-only |
| base16 tooling | scheme templates | hex-first, no perceptual model, no validation |
| oklch.com / colordx | pick and convert | single colors, not systems |

Nobody serves the full loop: **edit → verify → export → hand off**, with the
palette staying the source of truth across all of it.

## 2. Personas

| Persona | Job to be done | Success looks like |
|---|---|---|
| Ricing hobbyist | make every app on the desktop share one palette | one edit → base16/base24 + terminal configs, consistent everywhere |
| Designer | build a coherent token system, not loose swatches | primitives/semantic separation, contrast + gamut audits with reasons |
| Developer | drop a theme into an existing stack | shadcn/CSS export that pastes in without renaming anything |
| Bootstrapping founder | brand colors fast, without a design team | start from a proven template, tweak identity hue, export DESIGN.md + PROMPT.md and let an agent implement the site |

## 3. Principles

1. **OKLCH is canonical.** Hex/RGB are generated outputs, never edited directly.
2. **Three layers stay separate:** primitives (what you edit) → semantic tokens
   (what things mean) → application mappings (what each target calls them).
3. **Every warning carries a number and a fix.** "Outside sRGB" is not enough;
   show `Cmax` and offer the correction.
4. **Exports are deterministic.** Same palette in → byte-identical files out.
   This is what makes round-trips and CI checks possible.
5. **No backend in the MVP.** Static hosting, offline-capable, local persistence.

## 4. MVP scope (v0.1)

### 4.1 Already implemented in this bootstrap (verified)

| Area | State |
|---|---|
| Color engine | `src/lib/color/oklch.ts` — conversions, WCAG, dE, gamut, `maxChroma`, `fitLightness`. Pure, zero deps |
| Token model | 5 neutral + 3 text + 9 hues primitives; 5 semantic + 5 syntax tokens as *mappings* onto hues (`src/lib/palette/types.ts`) |
| Templates | 7 presets: Gruvbox Dark, Everforest Dark, Catppuccin Mocha, Dracula, Flexoki Dark/Light, Wana Dark |
| Editing | live L/C/H sliders per primitive; semantic/syntax remapping via selects |
| History | snapshot undo/redo, Ctrl+Z / Ctrl+Shift+Z, drag coalescing, 100-step cap |
| Checks | WCAG per role (text 7:1, muted 4.5:1, faint 3:1…), dE between neutral steps, sRGB gamut without clamping |
| Preview | 3 scenes: app UI, code editor (syntax + diff), terminal (ANSI 16) |
| Export | 8 targets: base16 YAML, base24 YAML, base24 JSON, shadcn/ui (Tailwind v4 OKLCH), CSS custom properties, terminal ANSI 16, **DESIGN.md**, **PROMPT.md** |
| Import | base16/base24 YAML (quoted or bare hex) |
| Quality | 39/39 vitest, `svelte-check` 0 errors, build 88 KB JS (33 KB gzip), no runtime dependencies |

### 4.2 Remaining for MVP — the work queue

**P0 (MVP is not done without these)**

1. **Native palette format (JSON, schema v1).** Lossless export + import including
   semantic/syntax mappings. base16 cannot carry overlay/border or mappings — the
   native format is the portability backbone. Round-trip must be byte-identical.
2. **Preset selector bug.** Dropdown shows the first option ("Gruvbox Dark") while
   state loads "Wana Dark". Bind `value` to the loaded palette name.
3. **Template breadth.** Add: Tokyo Night, Nord, Solarized Dark/Light, Rosé Pine,
   One Dark, Catppuccin Latte, Gruvbox Light, Everforest Light. Hex values sourced
   from upstream repos with commit pins + attribution file (`LICENSES.md`).
4. **Warnings with rationale and one-click fixes.**
   - Gamut fail → show `maxChroma(L, H)`, offer "clamp chroma to X".
   - Contrast fail → show `fitLightness` result, offer "move L to X (ratio Y)".
   - Both functions already exist in the engine; this is UI work.
5. **Local persistence.** Save/load named palettes to `localStorage`; survive
   reload; list + delete.

**P1 (next after MVP)**

6. Import CSS custom properties (`--name: oklch(…)` / hex) and shadcn hsl themes.
7. Shareable URL: palette serialized into the location hash (base64 JSON), no server.
8. Light + dark as a *pair* in one palette (shared identity hue, separate ramps).
9. Terminal targets with real config syntax: kitty, alacritty TOML, ghostty, wezterm.
10. W3C DTCG (design tokens) JSON export — the interchange format design tools read.
11. Accessibility pass: aria labels on sliders/selects, focus order, reduced motion.

**Explicitly post-MVP (do not build in v0.1)**

- AI integration: MCP server exposing palette state + exports; agent skill.
  (DESIGN.md/PROMPT.md already cover the agent handoff for now.)
- CLI (`npx themr export palette.json --target base16`).
- VS Code / Neovim theme generation.
- Accounts, cloud sync, marketplace, plugin system.
- Typography/spacing tokens — this is a *color* workbench.
- AI palette generation — the human decides; the tool verifies.

## 5. Architecture

**Stack: Svelte 5 (runes) + Vite 8 + TypeScript strict. Zero runtime deps.**

Chosen over Leptos/Trunk because: no wasm toolchain for contributors, 33 KB gzip
today, and the compute here (bisection searches) is trivial. The engine in
`src/lib/` is pure TS with no framework imports — if heavy compute ever appears
(gamut mapping, CVD simulation at scale), it can move to Rust/wasm without
touching the UI contract.

```
src/lib/
  color/     oklch.ts            pure math, unit-tested
  palette/   types.ts presets.ts model + templates
  history/   history.ts          snapshot undo/redo, framework-free
  export/    base16.ts targets.ts docs.ts index.ts
  import/    base16.ts
src/components/  TokenEditor / Preview / Checks (Svelte)
src/App.svelte   composition + state ($state history, $derived everything else)
```

Data flow: `history.present` (one `Palette`) → derived checks, preview, exports.
Every mutation goes through `commit()`; slider drags coalesce into one entry.

Testing: vitest on `lib/` (the contract), agent-browser for UI smoke tests.
UI screenshot for this doc: `docs/studio.png`.

## 6. Acceptance criteria — MVP is done when

- [ ] Native JSON round-trip: export → import → all 8+ targets byte-identical.
- [ ] Every preset has a documented upstream source and attribution.
- [ ] Every failing check offers a concrete fix with numbers (no bare warnings).
- [ ] Ctrl+Z restores exactly after slider, remap, preset load, and import.
- [ ] `npm test` green, `svelte-check` 0 errors, build < 150 KB gzip.
- [ ] Works from static hosting with no network calls at runtime.
- [ ] A founder can go template → tweak → DESIGN.md/PROMPT.md in under 5 minutes.

## 7. Known issues from the bootstrap

| Issue | Where | Note |
|---|---|---|
| Preset select shows wrong initial label | `App.svelte` | P0 #2 above |
| base16 round-trip loses overlay/border | by format design | documented in `import/base16.ts`; native format (P0 #1) fixes it |
| `structuredClone` on `$state` proxies throws | fixed via `$state.snapshot` | keep this pattern for any future clone |
| Preview table rows are static | `Preview.svelte` | fine for MVP; scenes are illustrations, not data |

## 8. Open questions

1. Native format: own schema v1, or adopt W3C DTCG as the native format outright?
   (Leaning: own schema for MVP simplicity, DTCG as a P1 export.)
2. Preset licensing: hex values aren't copyrightable, but names/READMEs are —
   what attribution satisfies each upstream (mostly MIT)?
3. Light/dark pair model: one `Palette` with two ramps, or two palettes linked by
   an identity hue? Affects the native schema — decide before P0 #1 ships.
4. Project name: "themr studio" (product) vs `themr-studio` (repo). Domain TBD.

## 9. Next session entry point

```sh
cd ~/Repos/themr-studio
npm install
npm run dev      # vite, default port 5173
npm test         # 39 tests
npm run check    # svelte-check
```

Work queue = §4.2 P0, in order. Aven: project `atalariq-fn`, task "themr-studio:
kerjakan MVP P0 sesuai PRD". The earlier prototype lives at
`~/Works/experiments/wana/studio/` — superseded by this repo; mine it for ideas
(hue-lock control, harmonize-L, foundation sliders) but do not extend it.
