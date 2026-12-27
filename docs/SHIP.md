# Ship checklist

Scope: the static OKLCH workbench. No backend and no accounts; palettes live in
localStorage and in the six files the workbench exports.

## Before the release

- [ ] `cargo fmt --all -- --check` passes.
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes.
- [ ] `cargo clippy -p themr-studio --target wasm32-unknown-unknown -- -D warnings`
      passes.
- [ ] `cargo test --workspace` passes.
- [ ] Nothing on `docs/STABILITY.md` broke, and no file in a `fixtures/` folder was
      edited. If this release writes something new, its fixtures are recorded.
- [ ] `scripts/smoke.sh` reports `0 failed` against a release build. CI runs it
      too, and a deploy waits for CI. It covers the eight scenes, the workspaces,
      drafts, the backup, the six export targets, reload, the share round-trip,
      accessible names, axe-core and both reduced-motion states. What it cannot
      prove is listed in `docs/SMOKE.md`.
- [ ] Exports are deterministic: the same palette renders the same bytes twice,
      and the native JSON round-trips every preset.
- [ ] Import a hand-authored base24 file, export base24, and compare: all 24
      colours match.
- [ ] One pass at phone width: sliders, checks, export, reload.
- [ ] Record the measured gzip total in the release note. It is reported, not
      gated; `docs/PRD.md` §4.1 holds the last measurement.

## Deploy

- [ ] `npx wrangler deploy` from the repo root. `wrangler.jsonc` points at
      `crates/themr-studio/dist`. Do not also set headers in the dashboard;
      `_headers` in that folder is the one place for them.
- [ ] Open the deployed URL: the default palette loads, a hex edit moves the
      workbench, an export downloads, and a reload restores the working palette.
- [ ] If the deploy regresses, `npx wrangler rollback` returns to the previous
      version; add a version id from `npx wrangler deployments list` for an
      older one.

## Known limits

- base24 slots 06, 07, 10, 11 and the brights are derived from the primitives
  when a palette starts in the workbench. An imported scheme keeps its own values
  until you edit the primitive behind them.
- Palette edits stay in one browser; there is no account and no sync.
  "Back up all" is the way to move them or keep a copy.
- The previews are illustrations, not parsers: tokenising, editor file switching
  and docs anchors are out of scope by decision (PRD §8).
