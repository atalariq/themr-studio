<script lang="ts">
  import { oklchToHex } from '../lib/color/oklch';
  import type { Palette } from '../lib/palette/types';
  import { resolve } from '../lib/palette/types';

  interface Props { palette: Palette; scene: 'app' | 'editor' | 'terminal' }
  let { palette, scene }: Props = $props();

  const v = $derived.by(() => {
    const n = palette.neutral;
    return {
      bg: oklchToHex(n.bg),
      bgDim: oklchToHex(n.bgDim),
      surface: oklchToHex(n.surface),
      overlay: oklchToHex(n.overlay),
      border: oklchToHex(n.border),
      text: oklchToHex(palette.text.text),
      muted: oklchToHex(palette.text.muted),
      faint: oklchToHex(palette.text.faint),
      accent: oklchToHex(resolve(palette, 'accent')),
      success: oklchToHex(resolve(palette, 'success')),
      warning: oklchToHex(resolve(palette, 'warning')),
      error: oklchToHex(resolve(palette, 'error')),
      info: oklchToHex(resolve(palette, 'info')),
      kw: oklchToHex(resolve(palette, 'keyword')),
      str: oklchToHex(resolve(palette, 'string')),
      fn: oklchToHex(resolve(palette, 'func')),
      num: oklchToHex(resolve(palette, 'number')),
    };
  });

  const ansi = $derived.by(() => {
    const dir = palette.mode === 'dark' ? 1 : -1;
    const shift = (c: { l: number; c: number; h: number }) => ({ ...c, l: Math.min(1, Math.max(0, c.l + 0.06 * dir)) });
    const normal = [
      palette.neutral.bgDim,
      palette.hues.red,
      palette.hues.green,
      palette.hues.yellow,
      palette.hues.blue,
      palette.hues.magenta,
      palette.hues.cyan,
      palette.text.muted,
    ];
    const bright = normal.slice(1, 7).map(shift);
    return [...normal, ...bright].map(oklchToHex);
  });
</script>



<div
  class="scene"
  style="
    --bg: {v.bg}; --bg-dim: {v.bgDim}; --surface: {v.surface}; --overlay: {v.overlay};
    --border: {v.border}; --text: {v.text}; --muted: {v.muted}; --faint: {v.faint};
    --accent: {v.accent}; --success: {v.success}; --warning: {v.warning}; --error: {v.error};
    --info: {v.info}; --kw: {v.kw}; --str: {v.str}; --fn: {v.fn}; --num: {v.num};
  "
>
  {#if scene === 'app'}
    <div class="app">
      <aside>
        <div class="brand">themr</div>
        {#each ['Overview', 'Palettes', 'Exports', 'Settings'] as item, i}
          <a href="#/" class={i === 0 ? 'on' : ''} onclick={(e) => e.preventDefault()}>{item}</a>
        {/each}
      </aside>
      <main>
        <h2>Palettes</h2>
        <p class="lede">A canvas, a ramp, and one identity hue. Secondary text looks like this.</p>
        <div class="toolbar">
          <input class="field" placeholder="Search palettes…" />
          <button class="ghost">Filter</button>
          <button class="cta">New</button>
        </div>
        <table>
          <thead><tr><th>Name</th><th>Status</th><th>Updated</th><th></th></tr></thead>
          <tbody>
            {#each [
              ['wana', 'live', 'ok'],
              ['flexoki-port', 'draft', 'info'],
              ['gruvbox-remap', 'review', 'warn'],
              ['everforest-ci', 'failed', 'err'],
            ] as [name, status, tone]}
              <tr>
                <td>{name}</td>
                <td><span class="pill {tone}">{status}</span></td>
                <td class="dim">2 days ago</td>
                <td><a class="link" href="#/" onclick={(e) => e.preventDefault()}>open</a></td>
              </tr>
            {/each}
          </tbody>
        </table>
        <div class="actions">
          <button class="ghost">Export</button>
          <button class="ghost">Delete</button>
        </div>
      </main>
    </div>
  {:else if scene === 'editor'}
    <div class="editor">
      <pre><code><span class="c"># palette.py — neutral ladder</span>
<span class="kw">from</span> dataclasses <span class="kw">import</span> dataclass

@dataclass
<span class="kw">class</span> <span class="fn">Step</span>:
    name: str
    lightness: float
    chroma: float = <span class="num">0.015</span>

<span class="kw">def</span> <span class="fn">ladder</span>(steps: int = <span class="num">7</span>) -> list[Step]:
    <span class="str">"""One hue, even steps."""</span>
    <span class="kw">return</span> [<span class="fn">Step</span>(f<span class="str">"step-&#123;i&#125;"</span>,
        <span class="num">0.18</span> + i * <span class="num">0.09</span>)
        <span class="kw">for</span> i <span class="kw">in</span> <span class="fn">range</span>(steps)]</code></pre>
      <div class="gutter">
        <h4>Diagnostics</h4>
        <p>1 warning, 0 errors</p>
        <h4>Git</h4>
        <p class="add">+ palette.py</p>
        <p class="del">- old.py</p>
        <h4>Cursor</h4>
        <p class="cursor">▍ accent</p>
      </div>
    </div>
  {:else}
    <div class="term">
      <div><span class="muted">$</span> git status</div>
      <div><span class="accent">On branch</span> main</div>
      <div><span class="str">Changes to be committed:</span></div>
      <div class="add">  modified: src/palette.css</div>
      <div><span class="muted">Untracked files:</span></div>
      <div><span class="kw">  exports/base16.yaml</span></div>
      <div class="ansi">
        {#each ansi as c, i}
          <span style="background: {c}" title="color{i}">{i}</span>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .scene { flex: 1; display: flex; min-height: 0; width: 100%; font-family: var(--sans); }
  .app { display: grid; grid-template-columns: 180px 1fr; flex: 1; }
  .app aside { background: var(--bg-dim); border-right: 1px solid var(--border); padding: 14px 12px; }
  .brand { font-weight: 700; font-size: 13px; color: var(--text); margin-bottom: 14px; }
  .app aside a {
    display: block; padding: 6px 8px; border-radius: 4px;
    color: var(--muted); text-decoration: none; font-size: 12.5px;
  }
  .app aside a.on { background: var(--overlay); color: var(--text); }
  .app main { background: var(--bg); padding: 18px 20px; flex: 1; }
  h2 { margin: 0 0 2px; font-size: 17px; color: var(--text); letter-spacing: -0.01em; }
  .lede { margin: 0 0 14px; color: var(--muted); font-size: 12.5px; }
  .toolbar { display: flex; gap: 8px; margin-bottom: 14px; }
  .field {
    flex: 1; background: var(--surface); border: 1px solid var(--border);
    border-radius: 4px; padding: 6px 9px; color: var(--text); min-width: 0;
  }
  .field::placeholder { color: var(--faint); }
  .ghost {
    background: transparent; border: 1px solid var(--border); color: var(--text);
    border-radius: 4px; padding: 6px 10px; font-size: 12px; cursor: pointer;
  }
  .cta {
    background: var(--accent); border: 1px solid var(--accent); color: var(--bg);
    border-radius: 4px; padding: 6px 12px; font-size: 12px; font-weight: 600; cursor: pointer;
  }
  table { width: 100%; border-collapse: collapse; font-size: 12.5px; }
  th {
    text-align: left; font-size: 10.5px; letter-spacing: 0.07em; text-transform: uppercase;
    color: var(--faint); padding: 0 10px 7px 0; border-bottom: 1px solid var(--border);
  }
  td { padding: 8px 10px 8px 0; border-bottom: 1px solid var(--border); color: var(--text); }
  td.dim { color: var(--muted); }
  .pill { font-size: 11px; padding: 3px 8px; border-radius: 999px; font-weight: 600; }
  .pill.ok { background: color-mix(in oklch, var(--success) 22%, var(--surface)); color: var(--success); }
  .pill.info { background: color-mix(in oklch, var(--info) 22%, var(--surface)); color: var(--info); }
  .pill.warn { background: color-mix(in oklch, var(--warning) 22%, var(--surface)); color: var(--warning); }
  .pill.err { background: color-mix(in oklch, var(--error) 22%, var(--surface)); color: var(--error); }
  .link { color: var(--accent); text-decoration: none; border-bottom: 1px solid color-mix(in oklch, var(--accent) 40%, transparent); }
  .actions { display: flex; gap: 8px; margin-top: 16px; }

  .editor { display: grid; grid-template-columns: 1fr 180px; flex: 1; background: var(--bg); }
  .editor pre {
    margin: 0; padding: 16px 20px; overflow: auto;
    font: 12.5px/1.75 var(--mono); color: var(--text);
  }
  .editor .gutter { background: var(--bg-dim); border-left: 1px solid var(--border); padding: 16px 12px; font-size: 11.5px; }
  .editor h4 { margin: 0 0 6px; font-size: 10px; letter-spacing: 0.08em; text-transform: uppercase; color: var(--faint); }
  .editor .gutter p { margin: 0 0 6px; color: var(--muted); }
  .editor .gutter h4:not(:first-child) { margin-top: 12px; }
  .kw { color: var(--kw); }
  .str { color: var(--str); }
  .fn { color: var(--fn); }
  .num { color: var(--num); }
  .c { color: var(--faint); font-style: italic; }
  .add { color: var(--success); background: color-mix(in oklch, var(--success) 12%, transparent); }
  .del { color: var(--error); background: color-mix(in oklch, var(--error) 12%, transparent); }
  .cursor { color: var(--accent); }

  .term { flex: 1; background: var(--bg); padding: 16px 20px; font: 12.5px/1.7 var(--mono); color: var(--text); }
  .term .muted { color: var(--muted); }
  .term .accent { color: var(--accent); }
  .ansi { display: grid; grid-template-columns: repeat(8, 1fr); gap: 5px; margin-top: 12px; max-width: 560px; }
  .ansi span { height: 30px; border-radius: 3px; font-size: 9px; line-height: 30px; text-align: center; color: #00000099; }
</style>
