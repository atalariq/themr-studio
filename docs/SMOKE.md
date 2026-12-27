# Browser smoke

The checks that only exist at runtime. `scripts/smoke.sh` runs them against the
release build, in a real Chromium, and exits non-zero when one fails.

It exists because four sessions in a row rebuilt the same browser checks by
hand, and each one had to reconstruct its own evidence.

## When to run

CI runs it on every push and pull request against the build it just made, and a
deploy waits for CI. Run it by hand to see a failure before pushing:

- Before tagging a release.
- After touching a preview scene, an export target, the share link, the theme
  chrome, or anything under `prefers-reduced-motion`.
- After changing a dialog, a control label, or the heading structure.

## Prerequisites

`trunk`, `agent-browser` with a Chromium install, `python3`, `curl`. CI pins
`agent-browser@0.45.1`; change that line in `ci.yml` when you move to another
version. The script serves `crates/themr-studio/dist` (or `DIST`) with
`python3 -m http.server`, so nothing else runs.

## Run

```sh
scripts/smoke.sh                 # build, serve, check
SKIP_BUILD=1 scripts/smoke.sh    # reuse the last dist/
PORT=9000 scripts/smoke.sh       # when 8899 is taken
SKIP_BUILD=1 DIST=/path/to/dist scripts/smoke.sh   # check a build made elsewhere
```

It clears local storage first, so the run starts from the default preset with no
saved palettes, and it closes its browser session and server on exit.

## What each check proves

| Check | Proves |
|---|---|
| export targets | The export select lists exactly `base16`, `base24`, `base24-json`, `design`, `prompt`, `native` |
| scene tabs | The preview picker has eight tabs |
| renders App … Docs | Each tab mounts its own scene root, so a scene cannot render the wrong panel |
| axe App … Docs | axe-core finds nothing outside the colour-contrast rule in each of the eight scenes |
| map opens / closes | The Map header button toggles the OKLCH map workspace |
| map plots every primitive | All 17 primitives appear in the map's table |
| map draws a reference | Choosing a reference preset draws one ghost point per primitive |
| axe Map | axe-core finds nothing outside the colour-contrast rule in the map |
| ramp opens / closes | The Ramp header button toggles the tonal ramp workspace |
| ramp has every tone | All 15 tones render |
| ramp assign is one undo | Assigning a tone moves the primitive, and one Undo restores it |
| axe Ramp | axe-core finds nothing outside the colour-contrast rule in the ramp |
| compare opens / closes | The Compare header button toggles the workspace |
| compare has every row | All 17 primitives appear in the comparison |
| pick is one undo | Picking a colour forks a draft, keeps focus on the button, and one Undo returns to the preset |
| axe Compare | axe-core finds nothing outside the colour-contrast rule in Compare |
| fusion opens / closes | The Fusion header button toggles the workspace |
| fusion applies once | A second Apply gives the same colours instead of blending the result into itself |
| axe Fusion | axe-core finds nothing outside the colour-contrast rule in Fusion |
| edit forks a draft | Editing a preset stores a `<name> (WIP)` draft |
| delete can be undone | Undo in the message restores a deleted draft |
| backup brings a palette back | "Back up all" writes a `themr.backup/1` file, and restoring that file after a delete brings the palette back |
| guide lists lessons | The Guide's Lessons section shows all nine chapters |
| lesson tick is stored | Ticking an exercise persists in localStorage |
| lesson opens its tool | A lesson's tool button closes the Guide and opens that workspace |
| native schema | The native target emits parseable JSON with `themr.palette/1` |
| design has foundations | DESIGN.md still carries the foundations section |
| preset survives reload | The working palette is restored from storage |
| share writes a fragment | The Share button puts a palette in the URL |
| banner names the link | A link offers to load, and says whose palette it carries |
| link does not overwrite | Opening a link leaves the working palette alone |
| load applies the link | Loading swaps the palette and clears the fragment |
| no banner after reload | The fragment is read once, not offered forever |
| unnamed controls | Every button, select, input, textarea, link and tab has an accessible name |
| axe, other rules | axe-core finds nothing outside the colour-contrast rule |
| axe, contrast (data) | Printed, not failed: the count of contrast findings |
| settings opens | The Settings dialog is modal |
| tab stays inside | Tab does not walk out of the dialog |
| escape restores focus | Escape closes it and focus returns to the button that opened it |
| caret still under reduce | Nothing animates when the reader asks for no motion |
| caret animates normally | The motion returns when they do not |

## Why the colour-contrast rule is printed and not gated

The workbench is painted with the palette being edited, so a failing pair there
is the user's data, not a defect in this repo. The palette checks report those
pairs with a floor, a ratio and a fix — that is the right tool. Failing the smoke
on them would mean either ignoring the check locally or overriding the user's
colours, and both hide the thing the product exists to show.

Every other axe rule is gated, in all eight scenes, which is how this script
found an unnamed export select, an empty table header, a page with no `h1`, two
landmark regions with no name, a second `h1` in the landing and docs scenes, and
a heading order that skipped a level in the editor gutter.

## What this cannot prove

- That the colours look right, or that a syntax role reads correctly in context.
- That clipboard copy works: headless Chromium blocks `navigator.clipboard`, so
  the share check reads the fragment from the address bar instead.
- That an exported file loads in the tool it targets. Only that the text is what
  this repo intends.
- Anything about another browser engine.
- Anything about the live deploy. This serves `dist/` on localhost.

Checked by hand for v0.8.0, on Linux:

- tinty 0.35.0 applied the base16 and base24 export of all 29 presets, and the
  tinted-shell and Alacritty themes it built held the exported colours.
- Firefox 162 and WebKitGTK 2.54.3, with the headers from `_headers`: copy, share
  link, download, backup and restore. Every check above also passed in Firefox,
  except the axe and reduced-motion ones, which its driver cannot run; axe-core
  loaded into the page found nothing in the eight scenes.
- Not checked: Safari itself, a real phone, a screen reader.

## When a check fails

The script prints `want=` and `got=` for the failing check. Reproduce it by hand:

```sh
cd crates/themr-studio && trunk serve      # or serve dist/ as the script does
agent-browser --session probe --pin-tab open http://127.0.0.1:8899/
agent-browser --session probe eval '<the same JavaScript>'
```

`--pin-tab` with a named session is what keeps separate `agent-browser`
invocations on one page; without it each call starts from `about:blank`.
