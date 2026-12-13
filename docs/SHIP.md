# Ship checklist

Scope: the static OKLCH workbench. No backend and no accounts; palettes live in
localStorage and in the six files the workbench exports.

## Before the release

- [ ] `cargo fmt --all -- --check` passes.
- [ ] `cargo clippy -p themr-engine -p themr-cli --all-targets -- -D warnings`
      passes.
- [ ] `cargo clippy -p themr-studio --target wasm32-unknown-unknown -- -D warnings`
      passes.
- [ ] `cargo test -p themr-engine -p themr-cli` passes.
- [ ] `scripts/smoke.sh` reports `0 failed` against a release build. It covers
      the eight scenes, the six export targets, reload, the share round-trip,
      accessible names, axe-core and both reduced-motion states. What it cannot
      prove is listed in `docs/SMOKE.md`.
- [ ] Exports are deterministic: the same palette renders the same bytes twice,
      and the native JSON round-trips every preset.
- [ ] Import `wana/schemes/wana-dark.yaml`, export base24, and compare. base00 to
      base05 and base08 to base0F match; base06, base07, base10, base11 and the
      brights are derived by the workbench and can differ from a hand-authored
      file.
- [ ] One pass at phone width: sliders, checks, export, reload.
- [ ] Record the measured gzip total in the release note. It is reported, not
      gated; the last release build measured about 346 KiB.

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
- The previews are illustrations, not parsers: tokenising, editor file switching
  and docs anchors are out of scope by decision (PRD §8).
