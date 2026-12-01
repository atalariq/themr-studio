import { describe, expect, it } from 'vitest';
import { contrast, hexToOklch, oklchToHex } from '../color/oklch';
import { importScheme, paletteFromScheme, parseScheme } from '../import/base16';
import { preset } from '../palette/presets';
import { resolve } from '../palette/types';
import { base16Slots, base24Slots, base24Yaml, base16Yaml } from './base16';
import { designMd, promptMd } from './docs';
import { TARGETS, renderTarget } from './index';
import { shadcnCss, tokensCss } from './targets';

const p = preset('Wana Dark');

describe('base16 export', () => {
  it('fills every slot with a valid hex', () => {
    const slots = base16Slots(p);
    expect(Object.keys(slots)).toHaveLength(16);
    for (const v of Object.values(slots)) expect(v).toMatch(/^[0-9a-f]{6}$/);
  });

  it('puts the canvas in base00 and body text in base05', () => {
    const slots = base16Slots(p);
    expect(slots['base00']).toBe(oklchToHex(p.neutral.bg).slice(1));
    expect(slots['base05']).toBe(oklchToHex(p.text.text).slice(1));
    expect(slots['base03']).toBe(oklchToHex(p.text.faint).slice(1));
  });

  it('emits a scheme header', () => {
    const yaml = base16Yaml(p);
    expect(yaml).toContain('system: "base16"');
    expect(yaml).toContain('variant: "dark"');
    expect(yaml.split('\n').filter((l) => l.startsWith('base'))).toHaveLength(16);
  });
});

describe('base24 export', () => {
  it('adds eight slots', () => {
    const slots = base24Slots(p);
    expect(Object.keys(slots)).toHaveLength(24);
    expect(slots['base10']).toMatch(/^[0-9a-f]{6}$/);
    expect(slots['base17']).toMatch(/^[0-9a-f]{6}$/);
  });

  it('keeps brights lighter than their normal slot in dark mode', () => {
    const slots = base24Slots(p);
    const normal = hexToOklch('#' + slots['base08']!).l;
    const bright = hexToOklch('#' + slots['base12']!).l;
    expect(bright).toBeGreaterThan(normal);
  });

  it('is valid YAML-ish', () => {
    expect(base24Yaml(p).split('\n').filter((l) => l.startsWith('base'))).toHaveLength(24);
  });
});

describe('round trip', () => {
  it('survives base16 export and import', () => {
    const back = importScheme(base16Yaml(p), 'Back');
    expect(back.mode).toBe('dark');
    // base16 carries bg, surface, and the text ramp, not overlay/border.
    for (const key of ['bg', 'surface'] as const) {
      expect(oklchToHex(back.neutral[key])).toBe(oklchToHex(p.neutral[key]));
    }
    expect(oklchToHex(back.text.faint)).toBe(oklchToHex(p.text.faint));
    expect(oklchToHex(back.text.muted)).toBe(oklchToHex(p.text.muted));
    expect(oklchToHex(back.hues.red)).toBe(oklchToHex(p.hues.red));
    expect(oklchToHex(back.text.text)).toBe(oklchToHex(p.text.text));
  });

  it('parses bare hex without quotes', () => {
    const slots = parseScheme('base00: 282828\nbase05: "ebdbb2"\n');
    expect(slots).toEqual({ base00: '282828', base05: 'ebdbb2' });
  });

  it('refuses a scheme without the essential slots', () => {
    expect(() => importScheme('base00: "282828"')).toThrow(/missing/);
  });

  it('infers light mode from a light canvas', () => {
    const light = paletteFromScheme(
      { base00: 'fffcf0', base05: '100f0f', base08: 'bc4039', base0B: '5f7a0a', base0D: '1c6aae' },
      'Light',
    );
    expect(light.mode).toBe('light');
  });
});

describe('shadcn export', () => {
  it('writes oklch values under the shadcn names', () => {
    const css = shadcnCss(p);
    expect(css).toContain('--background: oklch(');
    expect(css).toContain('--primary:');
    expect(css).toContain('--destructive:');
    expect(css).not.toMatch(/#[0-9a-f]{6}/i);
  });

  it('keeps body text within a readable range of the canvas', () => {
    const css = tokensCss(p);
    expect(css).toContain('--text: oklch(');
    expect(contrast(p.text.text, p.neutral.bg)).toBeGreaterThan(4.5);
  });
});

describe('documents', () => {
  it('DESIGN.md carries the rules and a contrast table', () => {
    const md = designMd(p, 'Try a cooler green.');
    expect(md).toContain('## Hard rules');
    expect(md).toContain('Try a cooler green.');
    expect(md.match(/\| `--/g)!.length).toBeGreaterThan(10);
  });

  it('PROMPT.md embeds the palette as JSON', () => {
    const md = promptMd(p);
    const json = md.match(/```json\n([\s\S]*?)\n```/)![1]!;
    const parsed = JSON.parse(json);
    expect(parsed.bg.hex).toMatch(/^#[0-9a-f]{6}$/);
    expect(parsed.accent.oklch).toContain('oklch(');
  });

  it('registers every target with a filename and a render', () => {
    for (const t of TARGETS) {
      expect(t.filename(p)).toMatch(/\.(css|yaml|json|md|conf)$/);
      expect(renderTarget(t.id, p).length).toBeGreaterThan(20);
    }
  });
});

describe('semantic resolution', () => {
  it('follows the mapping, not a copy of the color', () => {
    const swapped = structuredClone(p);
    swapped.semantic.accent = 'cyan';
    expect(oklchToHex(resolve(swapped, 'accent'))).toBe(oklchToHex(p.hues.cyan));
  });

  it('resolves a comment to the muted text ramp', () => {
    expect(oklchToHex(resolve(p, 'comment'))).toBe(oklchToHex(p.text.muted));
  });
});
