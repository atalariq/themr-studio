# Ship checklist

Scope: the static OKLCH workbench (v0.3). No backend and no accounts; palettes
live in localStorage and in the files the workbench exports.

## Before the deploy

- [ ] `cargo test` passes for the engine and the studio.
- [ ] `cargo fmt --check` and `cargo clippy -- -D warnings` pass.
- [ ] `trunk build crates/themr-studio --release` succeeds, and gzip size stays
      under 240 KiB (v0.2 measured 227.3 KiB).
- [ ] Exports are deterministic: the same palette renders the same bytes twice,
      and the native JSON round-trips every preset.
- [ ] Import `wana/schemes/wana-dark.yaml`, export base24, and compare. base00 to
      base05 and base08 to base0F match; base06, base07, base10, base11 and the
      brights are derived by the workbench and can differ from a hand-authored
      file.
- [ ] One pass at phone width: sliders, checks, export, reload.

## Deploy

- [ ] `npx wrangler deploy` from the repo root. `wrangler.jsonc` points at
      `crates/themr-studio/dist` and serves it as a single-page app.
- [ ] Open the deployed URL: the default palette loads, a hex edit moves the
      workbench, an export downloads, and a reload restores the working palette.
- [ ] Roll back with `npx wrangler versions rollback <version>` if the deploy
      regresses.

## Known limits

- base24 slots 06, 07, 10, 11 and the twelve-to-seventeen brights are derived
  from the primitives. A scheme that picks its own values there will not
  round-trip byte for byte.
- Palette edits stay in one browser; there is no account and no sync.
