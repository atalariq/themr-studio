# themr studio

A workbench for portable colour systems: edit in OKLCH, verify with real
numbers, export to wherever the palette is consumed.

- **Canonical OKLCH.** Hex and CSS are generated outputs.
- **Three layers.** Primitives → semantic tokens → syntax roles (16, treesitter
  and LSP shaped) stay separate.
- **Checks that fix.** Every failing contrast or gamut row gives you the number
  and a one-click correction (`Cmax`, `fit_lightness`).
- **Portable exports.** base16, base24 (YAML/JSON), shadcn/Tailwind v4, CSS
  variables, ANSI 16, DESIGN.md, PROMPT.md, and a lossless native JSON v1.
- **25 curated presets** with pinned upstream provenance in
  [LICENSES.md](LICENSES.md).
- **No backend.** Static build, localStorage persistence, no network calls.

## Develop

```sh
nix develop            # Rust stable + wasm32 + Trunk + Binaryen
cargo test -p themr-engine
cd crates/themr-studio && trunk serve   # http://127.0.0.1:5173
```

Without Nix: Rust ≥ 1.96.1, `rustup target add wasm32-unknown-unknown`,
[Trunk](https://trunkrs.dev) ≥ 0.21, Binaryen.

```sh
cargo clippy -p themr-engine --all-targets -- -D warnings
cd crates/themr-studio && trunk build --release
```

## Layout

```
crates/themr-engine/   pure Rust: colour math, model, checks, import, native, exports
crates/themr-studio/   Leptos 0.8 CSR app
docs/PRD.md            scope and acceptance criteria
AGENTS.md              working rules for coding agents
```

## Deploy (owner steps)

The workflow deploys the static `dist/` to Cloudflare Pages via Wrangler direct
upload. Before the first deploy:

1. Create a Pages project named `themr-studio`.
2. Add repository secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
3. Push to `main`, or run the **deploy** workflow manually.

Cloudflare Pages has no non-commercial clause, which is why it is preferred over
Vercel Hobby for a site that may later carry ads.

## Licence

MIT for this project. Scheme values keep their upstream attribution; see
[LICENSES.md](LICENSES.md).
