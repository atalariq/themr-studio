#!/usr/bin/env bash
# Repeatable browser smoke for themr studio.
#
# Runs the release build against a real Chromium and checks the things that only
# exist at runtime: the eight preview scenes, the workspaces, drafts and undo, backup,
# the export select, reload behaviour, the share link round-trip, accessible
# names, axe-core, and the two reduced-motion states. Deterministic: it clears local storage first, and the
# share check drives its own reloads.
#
# What this cannot prove, and does not pretend to: that the colours look right,
# that clipboard copy works (headless blocks navigator.clipboard), that an
# exported file loads in the tool it targets, or anything on the live deploy.
#
# Usage:
#   scripts/smoke.sh                 # build, serve, run
#   SKIP_BUILD=1 scripts/smoke.sh    # reuse the last dist/
#   PORT=9000 scripts/smoke.sh
#   SKIP_BUILD=1 DIST=/some/dist scripts/smoke.sh
#
# Requires: trunk, agent-browser with a Chromium install, python3, curl.
# Exit status is 0 only when every check passes.

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PORT="${PORT:-8899}"
SESSION="${SESSION:-themr-smoke}"
URL="http://127.0.0.1:${PORT}/"
DIST="${DIST:-$ROOT/crates/themr-studio/dist}"
LOG="${TMPDIR:-/tmp}/themr-smoke-server.log"

pass=0
fail=0

check() { # label expected actual
    local label="$1" want="$2" got="$3"
    if [ "$got" = "$want" ]; then
        pass=$((pass + 1))
        printf 'ok    %-22s %s\n' "$label" "$got"
    else
        fail=$((fail + 1))
        printf 'FAIL  %-22s want=%s got=%s\n' "$label" "$want" "$got"
    fi
}

js() { # Run JavaScript in the pinned tab and print the raw value.
    agent-browser --session "$SESSION" eval "$1" 2>/dev/null | tail -1 | sed -e 's/^"//' -e 's/"$//'
}

ready() { # Wait until the app has mounted; a CI runner needs longer than a desktop.
    for _ in $(seq 50); do
        [ "$(js 'String(!!document.querySelector("#preset"))')" = "true" ] && return
        sleep 0.2
    done
    printf 'the app did not mount within 10 s\n'
    exit 1
}

if [ "${SKIP_BUILD:-0}" != "1" ]; then
    printf 'building release\n'
    ( cd "$ROOT/crates/themr-studio" && trunk build --release --locked >/dev/null ) || {
        printf 'build failed\n'
        exit 1
    }
fi

[ -d "$DIST" ] || { printf 'no dist at %s\n' "$DIST"; exit 1; }

python3 -m http.server -d "$DIST" "$PORT" >"$LOG" 2>&1 &
SERVER=$!
cleanup() {
    kill "$SERVER" 2>/dev/null
    agent-browser --session "$SESSION" close >/dev/null 2>&1
}
trap cleanup EXIT
for _ in $(seq 50); do
    curl -fs -o /dev/null "$URL" && break
    sleep 0.1
done

opened="$(agent-browser --session "$SESSION" --pin-tab open "$URL" 2>&1)" || {
    printf '%s\ncould not open %s (port %s busy? see %s)\n' "$opened" "$URL" "$PORT" "$LOG"
    exit 1
}

ready

printf '\nworkbench\n'
# Deterministic starting point: default preset, no saved palettes, no welcome.
js '(() => { localStorage.clear(); return "cleared"; })()' >/dev/null
agent-browser --session "$SESSION" reload >/dev/null 2>&1
ready
js '(() => { const b = [...document.querySelectorAll("button")].find(x => x.textContent.trim() === "Start with the studio"); if (b) b.click(); return "dismissed"; })()' >/dev/null
sleep 1

check "export targets" "base16,base24,base24-json,design,prompt,native" \
    "$(js '(() => { const s = [...document.querySelectorAll("select")].find(x => [...x.options].some(o => o.value === "base16")); return [...s.options].map(o => o.value).join(","); })()')"

check "scene tabs" "8" \
    "$(js '(() => document.querySelectorAll("[role=tablist][aria-label=\"Preview scene\"] button").length)()')"

printf '\nscenes\n'
# One root class per scene, so this fails when a scene renders the wrong panel.
for pair in App:app-scene Editor:editor-scene Terminal:term-scene \
    Components:components-scene Landing:landing-scene Dashboard:dash-scene \
    Mobile:mobile-scene Docs:docs-scene; do
    scene="${pair%%:*}"
    cls="${pair##*:}"
    ok=$(js "(() => { const t = [...document.querySelectorAll('[role=tablist][aria-label=\"Preview scene\"] button')].find(b => b.textContent.trim() === '$scene'); if (!t) return 'no-tab'; t.click(); return new Promise(r => setTimeout(() => r(document.querySelector('#scene-panel .$cls') ? 'true' : 'false'), 350)); })()")
    check "renders $scene" "true" "$ok"
    # Heading order and landmarks are per-scene: the docs scene used to add a
    # second h1 that an App-only run never saw.
    agent-browser --session "$SESSION" a11y --json >"${TMPDIR:-/tmp}/themr-smoke-axe-scene.json" 2>/dev/null
    bad=$(python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))
print(",".join(sorted({v["id"] for v in d["data"]["violations"] if v["id"] != "color-contrast"})) or 0)
' "${TMPDIR:-/tmp}/themr-smoke-axe-scene.json" 2>/dev/null || echo axe-failed)
    check "axe $scene" "0" "$bad"
done

printf '\nworkspaces\n'
ws_open() { # header button label → workspace root class present after click
    js "(() => { const b = [...document.querySelectorAll('header button')].find(x => x.textContent.trim() === '$1'); if (!b) return 'no-button'; b.click(); return new Promise(r => setTimeout(() => r(document.querySelector('.$2') ? 'true' : 'false'), 350)); })()"
}
ws_axe() {
    agent-browser --session "$SESSION" a11y --json >"${TMPDIR:-/tmp}/themr-smoke-axe-ws.json" 2>/dev/null
    python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))
print(",".join(sorted({v["id"] for v in d["data"]["violations"] if v["id"] != "color-contrast"})) or 0)
' "${TMPDIR:-/tmp}/themr-smoke-axe-ws.json" 2>/dev/null || echo axe-failed
}
check "map opens" "true" "$(ws_open Map map-workspace)"
check "map plots every primitive" "17" \
    "$(js 'String(document.querySelectorAll(".map-table tbody tr").length)')"
check "map draws a reference" "17" \
    "$(js '(async () => { const s = document.querySelector(".map-refs select"); s.value = "Everforest Dark"; s.dispatchEvent(new Event("change", { bubbles: true })); await new Promise(r => setTimeout(r, 300)); return String(document.querySelectorAll(".map-ghost").length); })()')"
check "axe Map" "0" "$(ws_axe)"
check "map closes" "false" "$(ws_open Map map-workspace)"
check "ramp opens" "true" "$(ws_open Ramp ramp-workspace)"
check "ramp has every tone" "15" \
    "$(js 'String(document.querySelectorAll(".ramp-stop").length)')"
check "ramp assign is one undo" "true" \
    "$(js '(async () => { const note = () => document.querySelector(".ramp-note").textContent; const before = note(); const stop = [...document.querySelectorAll(".ramp-stop")].find(li => li.querySelector(".ramp-chip").textContent.trim() === "40"); stop.querySelector("button").click(); await new Promise(r => setTimeout(r, 300)); const moved = note() !== before; [...document.querySelectorAll("header button")].find(b => b.textContent.includes("Undo")).click(); await new Promise(r => setTimeout(r, 300)); return String(moved && note() === before); })()')"
check "axe Ramp" "0" "$(ws_axe)"
check "ramp closes" "false" "$(ws_open Ramp ramp-workspace)"

check "compare opens" "true" "$(ws_open Compare compare-workspace)"
check "compare has every row" "17" \
    "$(js 'String(document.querySelectorAll(".compare-matrix tbody tr").length)')"
check "pick is one undo" "true" \
    "$(js '(async () => { const wait = () => new Promise(r => setTimeout(r, 300)); const name = () => document.querySelector("#preset").value; localStorage.removeItem("themr.studio.drafts.v1"); window.dispatchEvent(new Event("storage")); const before = name(); const pick = document.querySelector(".compare-matrix tbody button"); pick.focus(); pick.click(); await wait(); const forked = name() === before + " (WIP)" && document.activeElement === pick; [...document.querySelectorAll("header button")].find(b => b.textContent.trim() === "Undo").click(); await wait(); return String(forked && name() === before); })()')"
check "axe Compare" "0" "$(ws_axe)"
check "compare closes" "false" "$(ws_open Compare compare-workspace)"
check "fusion opens" "true" "$(ws_open Fusion fusion-workspace)"
check "fusion applies once" "true" \
    "$(js '(async () => { const wait = () => new Promise(r => setTimeout(r, 300)); const press = t => [...document.querySelectorAll("button")].find(b => b.textContent.trim() === t).click(); const colours = () => { const p = JSON.parse(localStorage.getItem("themr.studio.current.v1")); return JSON.stringify([p.neutral, p.text, p.hues]); }; press("Apply to active palette"); await wait(); const once = colours(); press("Apply to active palette"); await wait(); const same = colours() === once; press("Undo"); await wait(); return String(same && colours() !== once); })()')"
check "axe Fusion" "0" "$(ws_axe)"
check "fusion closes" "false" "$(ws_open Fusion fusion-workspace)"

printf '\ndrafts\n'
check "edit forks a draft" "Wana Dark (WIP)" \
    "$(js '(async () => { localStorage.removeItem("themr.studio.drafts.v1"); window.dispatchEvent(new Event("storage")); const e = document.querySelector("input[aria-label=\"red lightness\"]"); e.value = "50"; e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true })); await new Promise(r => setTimeout(r, 300)); return Object.keys(JSON.parse(localStorage.getItem("themr.studio.drafts.v1"))).join(); })()')"
check "delete can be undone" "true" \
    "$(js '(async () => { const wait = () => new Promise(r => setTimeout(r, 300)); const list = () => Object.keys(JSON.parse(localStorage.getItem("themr.studio.drafts.v1"))).join(); document.querySelector("[aria-label=\"Delete Wana Dark (WIP)\"]").click(); await wait(); const gone = list() === ""; [...document.querySelectorAll(".toast button")].find(b => b.textContent.trim() === "Undo").click(); await wait(); return String(gone && list() === "Wana Dark (WIP)"); })()')"
js '(async () => { [...document.querySelectorAll("header button")].find(b => b.textContent.trim() === "Undo").click(); await new Promise(r => setTimeout(r, 300)); return "back"; })()' >/dev/null

printf '\nbackup\n'
# The download is read where the page creates it, and the file input gets that
# same text, so this covers both ends without a file dialog.
check "backup brings a palette back" "Smoke|Smoke|themr.backup/1" \
    "$(js '(async () => { const wait = () => new Promise(r => setTimeout(r, 300)); const press = t => [...document.querySelectorAll("button")].find(b => b.textContent.trim() === t).click(); const saved = () => Object.keys(JSON.parse(localStorage.getItem("themr.studio.palettes.v1") || "{}")).join(); const name = document.querySelector("[aria-label=\"Name to save the palette as\"]"); name.value = "Smoke"; name.dispatchEvent(new Event("input", { bubbles: true })); await wait(); press("Save"); await wait(); const before = saved(); let blob; const create = URL.createObjectURL; URL.createObjectURL = b => { blob = b; return create.call(URL, b); }; press("Back up all"); URL.createObjectURL = create; const text = await blob.text(); document.querySelector("[aria-label=\"Delete Smoke\"]").click(); await wait(); if (saved() !== "") return "not deleted"; const input = [...document.querySelectorAll("label.file-btn")].find(l => l.textContent.trim() === "Restore backup").querySelector("input"); const files = new DataTransfer(); files.items.add(new File([text], "backup.json")); input.files = files.files; input.dispatchEvent(new Event("change", { bubbles: true })); await wait(); return [before, saved(), JSON.parse(text).schema].join("|"); })()')"

printf '\nlessons\n'
check "guide lists lessons" "9" \
    "$(js '(async () => { [...document.querySelectorAll("header button")].find(b => b.textContent.trim() === "Guide").click(); await new Promise(r => setTimeout(r, 400)); return String(document.querySelectorAll(".lesson").length); })()')"
check "lesson tick is stored" "[\\\"colour\\\"]" \
    "$(js '(async () => { localStorage.removeItem("themr.studio.lessons.v1"); document.querySelector("#lesson-colour").click(); await new Promise(r => setTimeout(r, 200)); const v = localStorage.getItem("themr.studio.lessons.v1"); document.querySelector("#lesson-colour").click(); return v; })()')"
check "lesson opens its tool" "closed+map" \
    "$(js '(async () => { [...document.querySelectorAll(".lesson button")].find(b => b.textContent.trim() === "Open Map").click(); await new Promise(r => setTimeout(r, 400)); const r = (document.querySelector("dialog.guide-dialog[open]") ? "open" : "closed") + "+" + (document.querySelector(".map-workspace") ? "map" : "none"); [...document.querySelectorAll("header button")].find(b => b.textContent.trim() === "Map").click(); return r; })()')"

printf '\nexport\n'
check "native schema" "themr.palette/1" \
    "$(js '(async () => { const s = [...document.querySelectorAll("select")].find(x => [...x.options].some(o => o.value === "native")); s.value = "native"; s.dispatchEvent(new Event("change", { bubbles: true })); await new Promise(r => setTimeout(r, 300)); const doc = JSON.parse(document.querySelector("textarea[readonly]").value); return doc.schema; })()')"

check "design has foundations" "true" \
    "$(js '(async () => { const s = [...document.querySelectorAll("select")].find(x => [...x.options].some(o => o.value === "design")); s.value = "design"; s.dispatchEvent(new Event("change", { bubbles: true })); await new Promise(r => setTimeout(r, 300)); return document.querySelector("textarea[readonly]").value.includes("## Foundations") ? "true" : "false"; })()')"

printf '\nreload\n'
js '(async () => { const s = document.querySelector("#preset"); s.value = "Nord"; s.dispatchEvent(new Event("change", { bubbles: true })); await new Promise(r => setTimeout(r, 300)); return s.value; })()' >/dev/null
agent-browser --session "$SESSION" reload >/dev/null 2>&1
ready
check "preset survives reload" "Nord" \
    "$(js 'document.querySelector("#preset").value')"

printf '\nshare link\n'
check "share writes a fragment" "true" \
    "$(js '(() => { [...document.querySelectorAll("button")].find(b => b.textContent.trim() === "Share link").click(); return location.hash.length > 1000 ? "true" : "false"; })()')"

js '(async () => { const s = document.querySelector("#preset"); s.value = "Wana Dark"; s.dispatchEvent(new Event("change", { bubbles: true })); await new Promise(r => setTimeout(r, 300)); return s.value; })()' >/dev/null
agent-browser --session "$SESSION" reload >/dev/null 2>&1
ready
check "banner names the link" "true" \
    "$(js '(() => { const b = document.querySelector(".share-banner"); return b && b.textContent.includes("Nord") ? "true" : "false"; })()')"
check "link does not overwrite" "Wana Dark" \
    "$(js 'document.querySelector("#preset").value')"
check "load applies the link" "Nord|" \
    "$(js '(async () => { [...document.querySelectorAll(".share-banner button")].find(b => b.textContent.trim() === "Load it").click(); await new Promise(r => setTimeout(r, 400)); return document.querySelector("#preset").value + "|" + location.hash; })()')"
agent-browser --session "$SESSION" reload >/dev/null 2>&1
ready
check "no banner after reload" "true" \
    "$(js '(() => document.querySelector(".share-banner") ? "false" : "true")()')"

printf '\naccessibility\n'
check "unnamed controls" "0" \
    "$(js '(() => { const name = el => { const a = (el.getAttribute("aria-label") || "").trim(); if (a) return a; const l = el.getAttribute("aria-labelledby"); if (l) { const n = document.getElementById(l); if (n && n.textContent.trim()) return n.textContent.trim(); } const lab = el.closest("label"); if (lab && lab.textContent.trim()) return lab.textContent.trim(); return (el.textContent || "").trim() || (el.getAttribute("title") || el.getAttribute("placeholder") || "").trim(); }; return String([...document.querySelectorAll("button, select, input, textarea, a[href], [role=tab]")].filter(e => !name(e)).length); })()')"

# The workbench is themed by the palette being edited, so a low-contrast pair is
# the user's data and the palette checks report it with numbers. This gate keeps
# every other axe rule and prints the contrast count for information.
AXE="${TMPDIR:-/tmp}/themr-smoke-axe.json"
agent-browser --session "$SESSION" a11y --json >"$AXE" 2>/dev/null
check "axe, other rules" "0" \
    "$(python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))
print(",".join(sorted({v["id"] for v in d["data"]["violations"] if v["id"] != "color-contrast"})) or 0)
' "$AXE" 2>/dev/null || echo axe-failed)"
printf 'info  %-22s %s\n' "axe, contrast nodes" "$(python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))
print(sum(len(v["nodes"]) for v in d["data"]["violations"] if v["id"] == "color-contrast"))
' "$AXE" 2>/dev/null || echo '?')"

printf '\ndialogs\n'
js '(() => { [...document.querySelectorAll("dialog[open]")].forEach(d => d.close()); const b = [...document.querySelectorAll("button")].find(x => x.textContent.trim() === "Settings"); b.focus(); b.click(); return "opened"; })()' >/dev/null
sleep 1
check "settings opens" "true" \
    "$(js '(() => document.querySelector("dialog[open]") ? "true" : "false")()')"
agent-browser --session "$SESSION" press Tab >/dev/null 2>&1
check "tab stays inside" "true" \
    "$(js '(() => { const d = document.querySelector("dialog[open]"); return d && d.contains(document.activeElement) ? "true" : "false"; })()')"
agent-browser --session "$SESSION" press Escape >/dev/null 2>&1
sleep 1
check "escape restores focus" "true" \
    "$(js '(() => { const closed = !document.querySelector("dialog[open]"); const back = (document.activeElement.textContent || "").trim() === "Settings"; return closed && back ? "true" : "false"; })()')"

printf '\nreduced motion\n'
agent-browser --session "$SESSION" set media dark reduced-motion >/dev/null 2>&1
check "caret still under reduce" "false" \
    "$(js '(() => { const c = document.querySelector(".tok-caret .icon"); return c && getComputedStyle(c).transition.includes("0.15s") ? "true" : "false"; })()')"
agent-browser --session "$SESSION" set media dark >/dev/null 2>&1
check "caret animates normally" "true" \
    "$(js '(() => { const c = document.querySelector(".tok-caret .icon"); return c && getComputedStyle(c).transition.includes("0.15s") ? "true" : "false"; })()')"

printf '\n%d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
