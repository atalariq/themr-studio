# What stays the same in 1.x

These promises start with v1.0.0. Until then a minor version may still change
one of them, and `CHANGELOG.md` lists it under **Changed**. The tests named here
already run on every push.

From 1.0 on, breaking a promise needs a new major version. Adding something, such
as an optional key, a flag, a command or a tool, needs only a minor one.

## Your palettes

| Surface | Promise | Held by |
|---|---|---|
| Native file, `themr.palette/1` | Every file an earlier version wrote opens, and saving it unchanged gives the same bytes. Top-level keys this version does not know are kept | `crates/themr-engine/tests/compat.rs` |
| Share link | A link made by an earlier version opens with the same palette | `compat.rs` |
| Browser storage, `themr.studio.*.v1` | Saved palettes, drafts, the working palette and preferences from an earlier version load | `state.rs`, `local_storage_from_v0_7_still_opens` |
| Backup, `themr.backup/1` | A backup restores in every later version. Restoring adds palettes and never replaces one | `state.rs`, the backup tests, against `fixtures/backup-1.json` |

## Files other tools read

| Surface | Promise | Held by |
|---|---|---|
| base16, base24 (YAML and JSON) | The layout stays, and one palette always gives the same colours | `compat.rs` against `tests/fixtures/formats/` |
| Export target ids | `base16`, `base24`, `base24-json`, `design`, `prompt`, `native` stay | `export/mod.rs`, `scripts/smoke.sh` |

DESIGN.md and PROMPT.md are prose for people and agents. They keep carrying the
whole palette, but headings and wording can change in a minor version.

## Scripts and agents

| Surface | Promise | Held by |
|---|---|---|
| `themr` commands and flags | Those in `themr <command> --help` stay | `crates/themr-cli/tests/cli.rs` |
| `--json` output | Keys stay and keep their meaning; new ones may appear | `cli.rs` |
| Exit status | See below | `cli.rs` |
| MCP tools | The 12 names and their parameters stay, and no new parameter becomes required | `crates/themr-cli/src/mcp.rs` |
| `themr bridge` | The hosted studio works with a bridge from any 1.x release, because the site updates by itself and an installed `themr` does not | `compat.rs`, for the messages a bridge sends |

| Status | Meaning |
|---|---|
| 0 | Done. For `audit`, every check passes |
| 1 with a report on stdout | `audit` only: at least one check fails |
| 1 with nothing on stdout | The command could not do its work; stderr says why |
| 2 | The command line is wrong |

## What can change at any time

- The Rust API of `themr-engine`. It is a workspace crate, it is not published,
  and only this repository uses it.
- The colours of a built-in preset, when it follows its upstream project. Preset
  names stay.
- The ratios, distances and suggested fixes a check reports, and the result of a
  fusion, when a calculation is corrected. One version always gives one answer.
- Text meant for people: output without `--json`, messages, and the interface.
- The page's markup and class names.

## Changing something on this page

1. Do not edit or regenerate a file in a `fixtures/` folder to make a test pass.
   A fixture that no longer reads is the broken promise the test is there for.
2. A format that has to break gets a new id (`themr.palette/2`), and the old id
   still reads.
3. At each release that changes what is written, record new files with the
   released build and add them in a folder next to the old ones:

   ```sh
   themr export --target native --preset "Wana Dark" \
     > crates/themr-engine/tests/fixtures/v1.0.0/wana-dark.json
   ```

   The storage fixture is `localStorage` of the released page as one JSON object.
