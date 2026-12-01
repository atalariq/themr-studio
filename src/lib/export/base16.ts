import type { Oklch } from '../color/oklch';
import { oklchToHex } from '../color/oklch';
import type { Palette } from '../palette/types';

/** Move lightness without touching hue. Gamut is checked separately. */
export function shiftL(o: Oklch, d: number): Oklch {
  return { ...o, l: Math.min(1, Math.max(0, o.l + d)) };
}

const hex = (o: Oklch): string => oklchToHex(o).replace(/^#/, '');

/**
 * base16 slots. The spec names colors by role, not by hue, so this mapping is a
 * decision: 00-07 is the neutral ramp, 08-0F the hue ring.
 *
 * base06 and base07 have no first-class token (they are "light foreground" and
 * "lightest"), so they are derived from body text. overlay and border have no
 * slot at all; base16 simply cannot carry a five-step neutral ramp.
 */
export function base16Slots(p: Palette): Record<string, string> {
  const dir = p.mode === 'dark' ? 1 : -1;
  return {
    base00: hex(p.neutral.bg),
    base01: hex(p.neutral.bgDim),
    base02: hex(p.neutral.surface),
    base03: hex(p.text.faint), // base16 calls this slot "comments"
    base04: hex(p.text.muted),
    base05: hex(p.text.text),
    base06: hex(shiftL(p.text.text, 0.04 * dir)),
    base07: hex(shiftL(p.text.text, 0.08 * dir)),
    base08: hex(p.hues.red),
    base09: hex(p.hues.orange),
    base0A: hex(p.hues.yellow),
    base0B: hex(p.hues.green),
    base0C: hex(p.hues.cyan),
    base0D: hex(p.hues.blue),
    base0E: hex(p.hues.magenta),
    base0F: hex(p.hues.brown),
  };
}

/**
 * base24 adds a darker pair for the canvas and six bright ANSI colors. Brights
 * move toward the foreground: in a terminal "bright" should read as lighter,
 * not as more saturated.
 */
export function base24Slots(p: Palette): Record<string, string> {
  const dir = p.mode === 'dark' ? 1 : -1;
  return {
    ...base16Slots(p),
    base10: hex(shiftL(p.neutral.bg, -0.04 * dir)),
    base11: hex(shiftL(p.neutral.bg, -0.08 * dir)),
    base12: hex(shiftL(p.hues.red, 0.06 * dir)),
    base13: hex(shiftL(p.hues.yellow, 0.06 * dir)),
    base14: hex(shiftL(p.hues.green, 0.06 * dir)),
    base15: hex(shiftL(p.hues.cyan, 0.06 * dir)),
    base16: hex(shiftL(p.hues.blue, 0.06 * dir)),
    base17: hex(shiftL(p.hues.magenta, 0.06 * dir)),
  };
}

function schemeYaml(system: string, p: Palette, slots: Record<string, string>): string {
  return [
    `system: "${system}"`,
    `name: "${p.name}"`,
    'author: "themr studio"',
    `variant: "${p.mode}"`,
    ...Object.entries(slots).map(([k, v]) => `${k}: "${v}"`),
    '',
  ].join('\n');
}

export const base16Yaml = (p: Palette): string => schemeYaml('base16', p, base16Slots(p));
export const base24Yaml = (p: Palette): string => schemeYaml('base24', p, base24Slots(p));

/** ANSI 16 as a flat hex list: black, six hues, white, then the brights. */
export function ansiHex(p: Palette): string[] {
  const dir = p.mode === 'dark' ? 1 : -1;
  const normal = [
    oklchToHex(p.neutral.bgDim),
    oklchToHex(p.hues.red),
    oklchToHex(p.hues.green),
    oklchToHex(p.hues.yellow),
    oklchToHex(p.hues.blue),
    oklchToHex(p.hues.magenta),
    oklchToHex(p.hues.cyan),
    oklchToHex(p.text.muted),
  ];
  const bright = normal
    .slice(1, 7)
    .map((_, i) =>
      oklchToHex(shiftL([p.hues.red, p.hues.green, p.hues.yellow, p.hues.blue, p.hues.magenta, p.hues.cyan][i]!, 0.06 * dir)),
    );
  return [...normal, oklchToHex(p.text.faint), ...bright, oklchToHex(p.text.text)];
}
