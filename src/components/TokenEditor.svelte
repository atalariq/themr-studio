<script lang="ts">
  import { formatOklch, oklchToHex } from '../lib/color/oklch';
  import type { Oklch } from '../lib/color/oklch';

  interface Props {
    label: string;
    role?: string;
    hint?: string;
    color: Oklch;
    onInput: (next: Oklch) => void;
    onBegin?: () => void;
    onCommit?: () => void;
  }

  let { label, role, hint, color, onInput, onBegin, onCommit }: Props = $props();

  const hex = $derived(oklchToHex(color));
  const spec = $derived(formatOklch(color));

  function upd(channel: 'l' | 'c' | 'h', raw: string) {
    // Snapshot before the first change of a drag; onBegin is a no-op while a
    // drag is already open, so this is safe to call on every input event.
    onBegin?.();
    const value = Number(raw);
    if (!Number.isFinite(value)) return;
    onInput(
      channel === 'l'
        ? { ...color, l: value / 100 }
        : channel === 'c'
          ? { ...color, c: value }
          : { ...color, h: value },
    );
  }
</script>

<div class="row">
  <div class="head">
    <span class="chip" style="background: {hex}"></span>
    <span class="name">{label}</span>
    {#if role}<span class="role">{role}</span>{/if}
    <span class="hex">{hex}</span>
  </div>
  <div class="sliders">
    <label>
      <span class="ch">L</span>
      <input
        type="range" min="0" max="100" step="0.5"
        value={color.l * 100}
        oninput={(e) => upd('l', e.currentTarget.value)}
        onchange={() => onCommit?.()}
      />
      <output>{(color.l * 100).toFixed(0)}</output>
    </label>
    <label>
      <span class="ch">C</span>
      <input
        type="range" min="0" max="0.3" step="0.001"
        value={color.c}
        oninput={(e) => upd('c', e.currentTarget.value)}
        onchange={() => onCommit?.()}
      />
      <output>{color.c.toFixed(3)}</output>
    </label>
    <label>
      <span class="ch">H</span>
      <input
        type="range" min="0" max="360" step="1"
        value={color.h}
        oninput={(e) => upd('h', e.currentTarget.value)}
        onchange={() => onCommit?.()}
      />
      <output>{color.h.toFixed(0)}</output>
    </label>
  </div>
  {#if hint}<p class="hint">{hint}</p>{/if}
  <p class="spec">{spec}</p>
</div>

<style>
  .row {
    border: 1px solid transparent;
    border-radius: 4px;
    padding: 6px 6px 5px;
    margin-bottom: 2px;
  }
  .row:hover { border-color: var(--ui-border); background: #1e1b18; }
  .head { display: flex; align-items: center; gap: 7px; }
  .chip {
    width: 16px; height: 16px; border-radius: 3px;
    border: 1px solid #00000066; flex: none;
  }
  .name { font: 500 12px/1.2 var(--mono); }
  .role { font-size: 10.5px; color: var(--ui-faint); }
  .hex { margin-left: auto; font: 11px/1 var(--mono); color: var(--ui-faint); }
  .sliders { margin: 5px 0 0 23px; }
  label {
    display: grid;
    grid-template-columns: 12px 1fr 44px;
    gap: 6px;
    align-items: center;
    margin-top: 3px;
  }
  .ch { font: 10.5px/1 var(--mono); color: var(--ui-faint); }
  output { font: 11px/1 var(--mono); text-align: right; color: var(--ui-muted); }
  input[type='range'] {
    -webkit-appearance: none;
    appearance: none;
    width: 100%;
    height: 14px;
    background: transparent;
    margin: 0;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: #3a342d;
  }
  input[type='range']::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 11px; height: 11px;
    margin-top: -3.5px;
    border-radius: 50%;
    background: var(--ui-text);
    border: 0;
    cursor: ew-resize;
  }
  input[type='range']:nth-of-type(1)::-webkit-slider-runnable-track {
    background: linear-gradient(90deg, #000, #fff);
  }
  input[type='range']:nth-of-type(3)::-webkit-slider-runnable-track {
    background: linear-gradient(90deg, #a55, #aa5, #7a5, #5a9, #59a, #75a, #a5a, #a55);
  }
  .spec { margin: 4px 0 0 23px; font: 10.5px/1.4 var(--mono); color: #6f6557; }
  .hint { margin: 4px 0 0 23px; font-size: 11px; color: var(--ui-muted); }
</style>
