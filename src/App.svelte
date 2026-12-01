<script lang="ts">
  import { onMount } from 'svelte';
  import TokenEditor from './components/TokenEditor.svelte';
  import Preview from './components/Preview.svelte';
  import Checks from './components/Checks.svelte';
  import { commit, createHistory, redo, undo } from './lib/history/history';
  import { PRESET_NAMES, preset } from './lib/palette/presets';
  import {
    HUE_KEYS,
    HUE_ROLES,
    NEUTRAL_KEYS,
    NEUTRAL_ROLES,
    SEMANTIC_KEYS,
    SEMANTIC_ROLES,
    SYNTAX_KEYS,
    SYNTAX_ROLES,
    TEXT_KEYS,
    TEXT_ROLES,
    type HueKey,
    type NeutralKey,
    type Palette,
    type PrimitiveKey,
    type SemanticKey,
    type SyntaxKey,
    type SyntaxTarget,
    type TextKey,
  } from './lib/palette/types';
  import { TARGETS, renderTarget } from './lib/export/index';
  import { importScheme, ImportError } from './lib/import/base16';

  // $state values are proxies; structuredClone refuses those, so snapshot first.
  const clone = (p: Palette): Palette => structuredClone($state.snapshot(p)) as Palette;

  let history = $state(createHistory(clone(preset('Wana Dark'))));
  const palette = $derived(history.present);

  let scene = $state<'app' | 'editor' | 'terminal'>('app');
  let targetId = $state('base16');
  let notes = $state('');
  let importText = $state('');
  let toast = $state('');
  let dragBase: Palette | null = $state(null);

  const output = $derived(renderTarget(targetId, palette, notes));
  const target = $derived(TARGETS.find((t) => t.id === targetId)!);

  function say(message: string) {
    toast = message;
    setTimeout(() => (toast = ''), 1800);
  }

  function begin() {
    if (!dragBase) dragBase = clone(history.present);
  }

  function commitEdit() {
    if (!dragBase) return;
    const next = commit(
      { past: history.past, present: dragBase, future: history.future },
      history.present,
    );
    history = { past: next.past, present: history.present, future: next.future };
    dragBase = null;
  }

  function setPrimitive(key: PrimitiveKey, value: { l: number; c: number; h: number }) {
    const draft = clone(history.present);
    if ((NEUTRAL_KEYS as readonly string[]).includes(key)) draft.neutral[key as NeutralKey] = value;
    else if ((TEXT_KEYS as readonly string[]).includes(key)) draft.text[key as TextKey] = value;
    else draft.hues[key as HueKey] = value;
    history.present = draft;
  }

  function setSemantic(key: SemanticKey, hue: HueKey) {
    const draft = clone(history.present);
    draft.semantic[key] = hue;
    history = commit(history, draft);
  }

  function setSyntax(key: SyntaxKey, value: SyntaxTarget) {
    const draft = clone(history.present);
    draft.syntax[key] = value;
    history = commit(history, draft);
  }

  function loadPreset(name: string) {
    const p = preset(name);
    p.name = name;
    history = commit(history, p);
    say(`loaded ${name}`);
  }

  function doImport() {
    try {
      const p = importScheme(importText);
      history = commit(history, p);
      importText = '';
      say('scheme imported');
    } catch (err) {
      say(err instanceof ImportError ? err.message : 'could not parse that scheme');
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(output);
      say(`${target.label} copied`);
    } catch {
      say('clipboard blocked — select the text and press Ctrl+C');
    }
  }

  function download() {
    const blob = new Blob([output], { type: 'text/plain' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = target.filename(palette);
    a.click();
    URL.revokeObjectURL(a.href);
  }

  onMount(() => {
    const onKey = (e: KeyboardEvent) => {
      const meta = e.ctrlKey || e.metaKey;
      if (!meta || e.key.toLowerCase() !== 'z') return;
      e.preventDefault();
      history = e.shiftKey ? redo(history) : undo(history);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });
</script>

<header>
  <strong>themr studio</strong>
  <span class="sub">oklch → tokens → checks → portable export</span>
  <span class="spacer"></span>

  <label class="sub" for="preset">preset</label>
  <select id="preset" onchange={(e) => loadPreset(e.currentTarget.value)}>
    {#each PRESET_NAMES as name}<option>{name}</option>{/each}
  </select>

  <div class="seg">
    <button class="btn" onclick={() => (history = undo(history))} disabled={history.past.length === 0} title="Ctrl+Z">Undo</button>
    <button class="btn" onclick={() => (history = redo(history))} disabled={history.future.length === 0} title="Ctrl+Shift+Z">Redo</button>
  </div>
  <span class="chip" class:light={palette.mode === 'light'}>{palette.mode}</span>
</header>

<aside class="rail">
  <section>
    <h3>Neutral</h3>
    {#each NEUTRAL_KEYS as key}
      <TokenEditor
        label={key}
        role={NEUTRAL_ROLES[key]}
        color={palette.neutral[key]}
        onBegin={begin}
        onCommit={commitEdit}
        onInput={(v) => setPrimitive(key, v)}
      />
    {/each}
  </section>
  <section>
    <h3>Text</h3>
    {#each TEXT_KEYS as key}
      <TokenEditor
        label={key}
        role={TEXT_ROLES[key]}
        color={palette.text[key]}
        onBegin={begin}
        onCommit={commitEdit}
        onInput={(v) => setPrimitive(key, v)}
      />
    {/each}
  </section>
  <section>
    <h3>Hues</h3>
    {#each HUE_KEYS as key}
      <TokenEditor
        label={key}
        role={HUE_ROLES[key]}
        color={palette.hues[key]}
        onBegin={begin}
        onCommit={commitEdit}
        onInput={(v) => setPrimitive(key, v)}
      />
    {/each}
  </section>
</aside>

<main>
  <div class="tabs">
    {#each ['app', 'editor', 'terminal'] as s}
      <button class:on={scene === s} onclick={() => (scene = s as typeof scene)}>{s}</button>
    {/each}
    <span class="spacer"></span>
    <span class="sub">dE ladder and contrast update as you drag</span>
  </div>
  <div class="stage"><Preview {palette} {scene} /></div>
</main>

<aside class="right">
  <div class="card">
    <Checks {palette} />
  </div>

  <div class="card">
    <h3>Mapping</h3>
    {#each SEMANTIC_KEYS as key}
      <label class="map">
        <span>{key}</span>
        <select value={palette.semantic[key]} onchange={(e) => setSemantic(key, e.currentTarget.value as HueKey)}>
          {#each HUE_KEYS as h}<option value={h}>{h}</option>{/each}
        </select>
        <span class="hint">{SEMANTIC_ROLES[key]}</span>
      </label>
    {/each}
    {#each SYNTAX_KEYS as key}
      <label class="map">
        <span>syntax-{key}</span>
        <select value={palette.syntax[key]} onchange={(e) => setSyntax(key, e.currentTarget.value as SyntaxTarget)}>
          {#each [...HUE_KEYS, ...TEXT_KEYS] as h}<option value={h}>{h}</option>{/each}
        </select>
        <span class="hint">{SYNTAX_ROLES[key]}</span>
      </label>
    {/each}
  </div>

  <div class="card">
    <h3>Export</h3>
    <select bind:value={targetId}>
      {#each TARGETS as t}<option value={t.id}>{t.label}</option>{/each}
    </select>
    <div class="grid2">
      <button class="btn" onclick={copy}>Copy</button>
      <button class="btn" onclick={download}>Download</button>
    </div>
    <textarea readonly rows="8" value={output}></textarea>
  </div>

  <div class="card">
    <h3>Import</h3>
    <textarea bind:value={importText} rows="4" placeholder="base00: &quot;282828&quot; …"></textarea>
    <button class="btn" onclick={doImport} disabled={!importText.trim()}>Import base16</button>
  </div>

  <div class="card">
    <h3>Notes → DESIGN.md</h3>
    <textarea bind:value={notes} rows="3" placeholder="What is decided, what is still open…"></textarea>
  </div>
</aside>

{#if toast}<div class="toast">{toast}</div>{/if}

<style>
  :global(body) { margin: 0; height: 100%; }
  /* The mount target is the only child of body, so the grid lives there. */
  :global(#app) {
    display: grid;
    grid-template-columns: 300px minmax(0, 1fr) 330px;
    grid-template-rows: 48px minmax(0, 1fr);
    grid-template-areas: 'head head head' 'rail main right';
    height: 100%;
  }
  header {
    grid-area: head;
    display: flex; align-items: center; gap: 12px;
    padding: 0 14px;
    border-bottom: 1px solid var(--ui-border);
    background: var(--ui-panel);
  }
  header strong { font-size: 14px; letter-spacing: -0.01em; }
  .sub { color: var(--ui-faint); font-size: 12px; }
  .spacer { flex: 1; }
  .seg { display: flex; gap: 6px; }
  .chip {
    font: 600 10.5px/1 var(--sans); text-transform: uppercase; letter-spacing: 0.08em;
    padding: 5px 8px; border-radius: 3px; background: #2b2722; color: var(--ui-muted);
  }
  .chip.light { background: #3a352b; color: #e8dcc0; }

  .rail {
    grid-area: rail; overflow-y: auto; padding: 10px 10px 40px;
    border-right: 1px solid var(--ui-border); background: var(--ui-panel);
  }
  .rail h3, .card h3 {
    margin: 14px 0 6px; font: 600 10.5px/1 var(--sans);
    letter-spacing: 0.09em; text-transform: uppercase; color: var(--ui-faint);
  }
  .rail section:first-child h3 { margin-top: 2px; }

  main { grid-area: main; overflow: hidden; display: flex; flex-direction: column; padding: 12px 14px; min-width: 0; }
  .tabs { display: flex; gap: 4px; align-items: center; margin-bottom: 10px; }
  .tabs button {
    font: 500 12px/1 var(--sans); padding: 7px 11px; border-radius: 4px;
    background: transparent; border: 1px solid transparent; color: var(--ui-muted); cursor: pointer;
  }
  .tabs button.on { background: var(--ui-panel); border-color: var(--ui-border); color: var(--ui-text); }
  .stage {
    flex: 1; min-height: 0; display: flex; overflow: hidden;
    border: 1px solid var(--ui-border); border-radius: 6px; background: var(--ui-panel);
  }

  .right {
    grid-area: right; overflow-y: auto; padding: 10px 10px 40px;
    border-left: 1px solid var(--ui-border); background: var(--ui-panel);
  }
  .card {
    background: var(--ui-panel-2); border: 1px solid var(--ui-border);
    border-radius: 5px; padding: 10px 11px; margin-bottom: 10px;
  }
  .card h3:first-child { margin-top: 0; }
  .map { display: grid; grid-template-columns: 78px 1fr; gap: 4px 8px; align-items: center; margin-bottom: 6px; }
  .map span:first-child { font: 11.5px/1.4 var(--mono); color: var(--ui-muted); }
  .map .hint { grid-column: 2; font-size: 10.5px; color: var(--ui-faint); }
  .map select { width: 100%; }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin: 8px 0; }
  textarea {
    width: 100%; background: #151310; color: var(--ui-text);
    border: 1px solid var(--ui-border); border-radius: 4px; padding: 8px;
    font: 11px/1.55 var(--mono); resize: vertical;
  }
  .toast {
    position: fixed; bottom: 16px; left: 50%; transform: translateX(-50%);
    background: #2b4a33; color: #e9f4e7; padding: 9px 14px; border-radius: 4px; font-size: 12px;
  }
</style>
