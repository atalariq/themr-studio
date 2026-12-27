# themr studio

A workbench for portable colour systems: edit in OKLCH, verify with real
numbers, export to wherever the palette is consumed.

- **Canonical OKLCH.** Hex and CSS are generated outputs, and every primitive
  also accepts typed `#rrggbb` / `#rgb` input.
- **Three layers.** Primitives → semantic tokens → syntax roles (16, treesitter
  and LSP shaped) stay separate.
- **Checks that fix.** Every failing contrast or gamut row gives you the number
  and a one-click correction (`Cmax`, `fit_lightness`).
- **Portable exports.** 6 targets: base16, base24 (YAML/JSON), DESIGN.md,
  PROMPT.md, and a lossless native JSON v1. Interchange and hand-off files only;
  CSS and terminal configs are deliberately not emitted.
- **Eight preview scenes.** App, editor, terminal, components, landing,
  dashboard, mobile, and docs.
- **An OKLCH map.** Every primitive plotted as lightness × chroma and on a hue
  wheel, with up to three presets overlaid and per-primitive ΔE, so "a touch of
  Gruvbox" becomes a number.
- **A tonal ramp.** One hue at every tone, kept inside sRGB, with contrast on
  the page and one-click assignment to a primitive.
- **A Type workspace.** Font pairings, two faces, weights, scale, leading,
  measure and a live specimen, stored on the palette and exported with it.
- **Design system foundations.** Typography, spacing and motion travel through
  the native file, DESIGN.md and PROMPT.md; scheme targets ignore them.
- **Lessons.** A short course in building your own design system, from colour
  theory to components, with exercises that open the tool they need. The full
  chapters and case studies live in [`docs/guide/`](docs/guide/README.md).
- **Guide and token inspector.** A first-run welcome, a searchable 38-role
  dictionary, inline role help, MCP/AI instructions, and a hover inspector on
  the previews.
- **Multi-WIP drafts.** Editing any built-in preset automatically saves a
  `<Preset> (WIP)` draft without touching the built-in; switch freely to
  inspect other presets, jump right back with the `"Back to <last WIP>"`
  header button, or promote a WIP draft into Saved palettes.
- **Multi-theme Compare workspace.** Compare 2 to 6 palettes side-by-side
  (mini live previews, audit scoreboard, and 17-primitive OKLCH/Hex/ΔE matrix)
  and pull individual colours or whole layers (`Neutrals` / `Text` / `Accents`)
  into your active WIP in a single undo step.
- **OKLCH Fusion workspace.** Deterministically blend 2 to 6 palettes in OKLCH
  with global or per-layer weights, primitive source locks, chroma-weighted
  circular hue averaging, automatic sRGB gamut clamping, and optional contrast
  auto-fit.
- **Optional local AI multiplayer.** Run `themr bridge` locally and connect
  Studio's `Live` panel (offline until you connect) so local MCP
  agents can inspect state, post primitive notes, suggest compare lists, and
  submit proposal-first palette diffs (`Allow Direct Co-Edit` is OFF by default).
- **Custom presets.** Saved palettes and WIP drafts join the preset select and survive a switch.
- **Backup.** One file with every saved palette and draft, and a restore that adds
  them back without replacing anything.
- **29 curated presets** with pinned upstream provenance in
  [LICENSES.md](LICENSES.md).
- **No backend.** Static build, localStorage persistence, and no network calls
  unless you connect the optional local bridge.
- **The workbench themes itself.** The whole chrome follows the palette live,
  with a neutral fallback when a palette cannot carry readable text.

## Develop

```sh
nix develop            # Rust stable + wasm32 + Trunk + Binaryen
cargo test --workspace
cd crates/themr-studio && trunk serve   # http://127.0.0.1:5173
```

Without Nix: Rust ≥ 1.96.1, `rustup target add wasm32-unknown-unknown`,
[Trunk](https://trunkrs.dev) ≥ 0.21, Binaryen.

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p themr-studio --target wasm32-unknown-unknown -- -D warnings
cd crates/themr-studio && trunk build --release
scripts/smoke.sh                        # browser checks against the release build
```

## Layout

```
crates/themr-engine/   pure Rust: colour math, model, checks, import, native, exports
crates/themr-studio/   Leptos 0.8 CSR app
crates/themr-cli/      `themr` binary: CLI subcommands and a local MCP server
docs/PRD.md            scope and acceptance criteria
docs/SHIP.md           release and rollback checklist
docs/SMOKE.md          what the browser checks prove
docs/STABILITY.md      what 1.x keeps compatible: files, links, storage, CLI, MCP
docs/guide/            build-your-own design system course, with case studies
AGENTS.md              working rules for coding agents
```

## CLI and MCP server

One install, two interfaces over the same engine. Async and file I/O live in
`crates/themr-cli`; the engine stays pure.

```sh
cargo install --path crates/themr-cli
themr list
themr show "Wana Dark"
themr audit --preset "Nord"                 # numbers and fixes; exits 1 on a failure
themr fix --check error --preset "Nord"     # one fix, or --all
themr export --target base24 --preset "Wana Dark"
themr import --format base16 scheme.base16.yaml
themr compare "Wana Dark" Nord              # base24 slots; 3 to 6 palettes: primitives
themr fuse --source "Wana Dark:0.6" --source "Nord:0.4" --name "Wana Nord" --auto-fit
themr bridge --port 4321 --file palette.json
```

A palette is a preset name or a native JSON document. `audit`, `fix` and
`export` take `--preset <name>` or `--native <file|->`; `show` takes the name
positionally or `--native`; `compare` takes 2 to 6 names or files positionally;
`fuse` takes 2..=6 `--source <ref>[:weight]` flags plus optional `--lock <prim=idx>`,
`--auto-fit`, and `--json`. `bridge` starts a localhost-only (`127.0.0.1`) HTTP +
SSE collaboration server with separate `owner_token` (for Studio via `#bridge=...&token=<owner_token>`)
and `agent_token` (for `themr mcp --bridge ... --token <agent_token>`). `--file`
loads a native file and writes edits back to it atomically, after copying the
original to `<file>.bak`. A self-hosted Studio needs its own address allowed with
`--origin https://studio.example`.
`--json` exists on `list`, `show`, `audit`, `compare` and `fuse`; `fix` prints the
corrected native palette. stdout carries only the payload, and progress/change
descriptions go to stderr.
Export target ids: `base16`, `base24`, `base24-json`, `design`, `prompt`,
`native`.

`themr mcp` serves 12 tools on stdio: 8 always-available offline tools
(`list_presets`, `get_palette`, `audit_palette`, `fix_palette`,
`export_palette`, `import_palette`, `compare_palette`, `fuse_palettes`) plus 4
live-multiplayer tools (`get_live_state`, `propose_palette`, `add_live_note`,
`set_live_compare`) activated by passing `--bridge <url> --token <agent_token> --agent <name>`
(or `THEMR_BRIDGE_URL`, `THEMR_BRIDGE_TOKEN`, `THEMR_AGENT_NAME`). Offline tools
never write files. stdout is the protocol; diagnostics go to stderr.

Claude Desktop config:

```json
{"mcpServers":{"themr":{"command":"themr","args":["mcp"]}}}
```

## Deploy (owner steps)

The workflow builds `crates/themr-studio/dist` and deploys it to **Cloudflare
Workers Static Assets** with Wrangler 4 (`wrangler.jsonc`, assets-only).
`crates/themr-studio/_headers` sets the content security policy and caching.
Static asset requests are free and unlimited.

Before the first deploy:

1. Enable a `workers.dev` subdomain once: Workers & Pages → **Your subdomain**.
2. Create a placeholder Worker named `themr-studio` (Hello World). Deploying
   over an existing Worker only needs **Workers Scripts: Edit**; creating a new
   one needs **Admin**.
3. Create an API token: My Profile → API Tokens → Account → **Workers Scripts
   → Edit** (use Admin for the very first create if you skip step 2).
4. Add repository secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
5. Push to `main`, or run the **deploy** workflow manually. A push deploys
   only after the `ci` workflow succeeds.

The Worker is served at `https://themr-studio.<subdomain>.workers.dev`. Custom
domains require the domain's nameservers to be on Cloudflare; Workers does not
support an external CNAME custom domain the way Pages did.

Cloudflare has no non-commercial clause, which is why it is preferred over
Vercel Hobby for a site that may later carry ads.

## Licence

MIT for this project. Scheme values keep their upstream attribution; see
[LICENSES.md](LICENSES.md).
