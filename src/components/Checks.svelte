<script lang="ts">
  import { contrast, formatOklch, inGamut, oklchToHex, oklchToLinear, wcagGrade } from '../lib/color/oklch';
  import type { Oklch } from '../lib/color/oklch';
  import {
    NEUTRAL_KEYS,
    SEMANTIC_KEYS,
    SYNTAX_KEYS,
    TEXT_KEYS,
    deltaEChain,
    flatten,
    type Palette,
  } from '../lib/palette/types';
  import { resolve } from '../lib/palette/types';

  interface Props { palette: Palette }
  let { palette }: Props = $props();

  type Pair = { name: string; fg: Oklch; bgKey: string; bg: Oklch; floor: number };

  const pairs = $derived.by<Pair[]>(() => {
    const bg = palette.neutral.bg;
    const surface = palette.neutral.surface;
    const list: Pair[] = [];
    for (const k of TEXT_KEYS) {
      list.push({
        name: k,
        fg: palette.text[k],
        bgKey: 'bg',
        bg,
        floor: k === 'faint' ? 3 : k === 'muted' ? 4.5 : 7,
      });
    }
    for (const k of SEMANTIC_KEYS) {
      list.push({ name: k, fg: resolve(palette, k), bgKey: 'bg', bg, floor: 4.5 });
    }
    for (const k of SYNTAX_KEYS) {
      list.push({ name: `syntax-${k}`, fg: resolve(palette, k), bgKey: 'bg', bg, floor: 3 });
    }
    list.push({ name: 'text', fg: palette.text.text, bgKey: 'surface', bg: surface, floor: 7 });
    list.push({ name: 'muted', fg: palette.text.muted, bgKey: 'surface', bg: surface, floor: 4.5 });
    return list;
  });

  const ladder = $derived(
    NEUTRAL_KEYS.map((k) => ({ key: k, color: palette.neutral[k] })),
  );
  const steps = $derived(deltaEChain(ladder.map((x) => x.color)));

  const outOfGamut = $derived(
    flatten(palette)
      .filter((t) => !inGamut(oklchToLinear(t.value)))
      .map((t) => String(t.key)),
  );

  function badge(ratio: number, floor: number) {
    if (ratio < floor) return 'b-fail';
    const g = wcagGrade(ratio);
    return g === 'AAA' ? 'b-aaa' : g === 'AA' ? 'b-aa' : 'b-large';
  }
  function label(ratio: number, floor: number) {
    if (ratio < floor) return 'fail';
    return wcagGrade(ratio);
  }
</script>

<section>
  <h3>Contrast</h3>
  <ul>
    {#each pairs as p}
      {@const ratio = contrast(p.fg, p.bg)}
      <li>
        <span class="pair">{p.name} / {p.bgKey}</span>
        <span class="val">
          {ratio.toFixed(2)}
          <b class="badge {badge(ratio, p.floor)}">{label(ratio, p.floor)}</b>
        </span>
        <span class="bar"><i style="width: {Math.min(100, (ratio / 21) * 100)}%; background: {ratio < p.floor
          ? 'var(--ui-danger)'
          : ratio >= 7
            ? 'var(--ui-ok)'
            : 'var(--ui-warn)'}"></i></span>
      </li>
    {/each}
  </ul>

  <h3>Neutral ladder</h3>
  <ul>
    {#each ladder as l}
      <li>
        <span class="pair">{l.key}</span>
        <span class="val">L {(l.color.l * 100).toFixed(1)} · H {l.color.h.toFixed(0)}</span>
      </li>
    {/each}
  </ul>
  {#each steps as s}
    {#if s.d < 0.012}
      <p class="warn">{ladder[s.from]?.key} → {ladder[s.to]?.key}: dE {s.d.toFixed(3)} — not distinguishable.</p>
    {/if}
  {/each}

  <h3>Gamut</h3>
  {#if outOfGamut.length}
    {#each outOfGamut as k}<p class="danger">{k} is outside sRGB.</p>{/each}
  {:else}
    <p class="ok">Every token sits inside sRGB.</p>
  {/if}

  <h3>Canvas</h3>
  <p class="mono">{formatOklch(palette.neutral.bg)} → {oklchToHex(palette.neutral.bg)}</p>
</section>

<style>
  section { font-size: 12px; }
  h3 {
    margin: 14px 0 6px;
    font: 600 10.5px/1 var(--sans);
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--ui-faint);
  }
  h3:first-child { margin-top: 0; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { margin-bottom: 4px; }
  .pair { font: 11.5px/1.6 var(--mono); color: var(--ui-muted); }
  .val { float: right; font: 11.5px/1.6 var(--mono); }
  .bar { display: block; height: 3px; border-radius: 2px; background: #37312a; overflow: hidden; }
  .bar i { display: block; height: 100%; }
  .badge { font: 600 10px/1 var(--sans); padding: 2px 5px; border-radius: 3px; }
  .b-aaa { background: #23402c; color: #a8d99a; }
  .b-aa { background: #2c3f26; color: #b9d68a; }
  .b-large { background: #43381f; color: #e0c078; }
  .b-fail { background: #46262a; color: #f0a0a2; }
  .warn { color: var(--ui-warn); margin: 4px 0 0; }
  .danger { color: var(--ui-danger); margin: 4px 0 0; }
  .ok { color: var(--ui-ok); margin: 0; }
  .mono { font: 11.5px/1.5 var(--mono); color: var(--ui-muted); margin: 0; }
</style>
