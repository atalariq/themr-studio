import { hexToOklch, type Oklch } from '../color/oklch';
import type { Palette } from '../palette/types';

/**
 * Read the base16/base24 YAML this project emits, plus the common hand-written
 * variant where values are bare hex without quotes. Deliberately a small parser:
 * a scheme file is a flat map of sixteen keys, not a YAML document.
 */
export function parseScheme(text: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const line of text.split('\n')) {
    const m = line.match(/^\s*(base[0-1][0-9A-F])\s*:\s*["']?#?([0-9a-fA-F]{6})["']?/);
    if (m) out[m[1]!] = m[2]!.toLowerCase();
  }
  return out;
}

export class ImportError extends Error {}

const shiftL = (c: Oklch, d: number): Oklch => ({ ...c, l: Math.min(1, Math.max(0, c.l + d)) });

/**
 * Map 16 slots back onto the token model.
 *
 * base16 has no slot for "overlay" or "border", so those two are reconstructed
 * from the surface. That is a real limitation of the format, not a bug: anything
 * written to base16 and read back keeps its canvas, text ramp, and hues, and
 * loses the two intermediate neutral steps.
 */
export function paletteFromScheme(slots: Record<string, string>, name = 'Imported'): Palette {
  const need = ['base00', 'base05', 'base08', 'base0B', 'base0D'];
  const missing = need.filter((k) => !slots[k]);
  if (missing.length) throw new ImportError(`scheme is missing ${missing.join(', ')}`);

  const get = (k: string, fallback: string): string => slots[k] ?? fallback;

  const bgHex = slots['base00']!;
  const textHex = slots['base05']!;
  const bg = hexToOklch(bgHex);
  const mode = bg.l > 0.5 ? 'light' : 'dark';
  const surface = hexToOklch(get('base02', bgHex));
  const dir = mode === 'dark' ? 1 : -1;

  return {
    name,
    mode,
    neutral: {
      bg,
      bgDim: hexToOklch(get('base01', bgHex)),
      surface,
      overlay: shiftL(surface, 0.03 * dir),
      border: shiftL(surface, 0.07 * dir),
    },
    text: {
      text: hexToOklch(textHex),
      muted: hexToOklch(get('base04', textHex)),
      faint: hexToOklch(get('base03', textHex)),
    },
    hues: {
      red: hexToOklch(slots['base08']!),
      orange: hexToOklch(get('base09', slots['base08']!)),
      yellow: hexToOklch(get('base0A', slots['base0B']!)),
      green: hexToOklch(slots['base0B']!),
      cyan: hexToOklch(get('base0C', slots['base0B']!)),
      blue: hexToOklch(slots['base0D']!),
      purple: hexToOklch(get('base0E', slots['base0D']!)),
      magenta: hexToOklch(get('base0E', slots['base0D']!)),
      brown: hexToOklch(get('base0F', slots['base08']!)),
    },
    semantic: { accent: 'green', success: 'green', warning: 'orange', error: 'red', info: 'blue' },
    syntax: { keyword: 'red', string: 'green', func: 'blue', number: 'purple', comment: 'muted' },
  };
}

export function importScheme(text: string, name?: string): Palette {
  const slots = parseScheme(text);
  if (Object.keys(slots).length === 0) throw new ImportError('no base00..base0F keys found');
  return paletteFromScheme(slots, name ?? 'Imported scheme');
}
