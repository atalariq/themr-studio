import { formatOklch } from '../color/oklch';
import type { Palette } from '../palette/types';
import { resolve } from '../palette/types';
import { ansiHex, base16Slots, base24Slots } from './base16';

const oklch = (p: Palette, key: Parameters<typeof resolve>[1]) => formatOklch(resolve(p, key));

/** shadcn/ui + Tailwind v4: names from the shadcn theme contract, values in OKLCH. */
export function shadcnCss(p: Palette): string {
  const fg = formatOklch(p.text.text);
  const onPrimary = formatOklch(p.neutral.bg);
  const v = {
    background: formatOklch(p.neutral.bg),
    foreground: fg,
    card: formatOklch(p.neutral.surface),
    'card-foreground': fg,
    popover: formatOklch(p.neutral.overlay),
    'popover-foreground': fg,
    primary: oklch(p, 'accent'),
    'primary-foreground': onPrimary,
    secondary: formatOklch(p.neutral.overlay),
    'secondary-foreground': fg,
    muted: formatOklch(p.neutral.surface),
    'muted-foreground': formatOklch(p.text.muted),
    accent: formatOklch(p.neutral.overlay),
    'accent-foreground': fg,
    destructive: oklch(p, 'error'),
    'destructive-foreground': onPrimary,
    border: formatOklch(p.neutral.border),
    input: formatOklch(p.neutral.border),
    ring: oklch(p, 'accent'),
    'chart-1': oklch(p, 'accent'),
    'chart-2': formatOklch(p.hues.blue),
    'chart-3': formatOklch(p.hues.yellow),
    'chart-4': formatOklch(p.hues.magenta),
    'chart-5': formatOklch(p.hues.orange),
  };
  const body = Object.entries(v)
    .map(([k, val]) => `  --${k}: ${val};`)
    .join('\n');
  return `/* ${p.name} — shadcn/ui theme (Tailwind v4, OKLCH)

   Drop into your global stylesheet. The names are shadcn's contract; the values
   are this palette. Wall-clock note: shadcn v3 themes use hsl() triplets, so a
   v3 project needs the hsl() form instead, or an upgrade to v4. */

:root {
${body}
  --radius: 0.25rem;
}
`;
}

/** Plain CSS custom properties under this project's own names. */
export function tokensCss(p: Palette): string {
  const rows = [
    ['bg', formatOklch(p.neutral.bg)],
    ['bg-dim', formatOklch(p.neutral.bgDim)],
    ['surface', formatOklch(p.neutral.surface)],
    ['overlay', formatOklch(p.neutral.overlay)],
    ['border', formatOklch(p.neutral.border)],
    ['text', formatOklch(p.text.text)],
    ['muted', formatOklch(p.text.muted)],
    ['faint', formatOklch(p.text.faint)],
    ['accent', formatOklch(resolve(p, 'accent'))],
    ['success', formatOklch(resolve(p, 'success'))],
    ['warning', formatOklch(resolve(p, 'warning'))],
    ['error', formatOklch(resolve(p, 'error'))],
    ['info', formatOklch(resolve(p, 'info'))],
    ['syntax-keyword', formatOklch(resolve(p, 'keyword'))],
    ['syntax-string', formatOklch(resolve(p, 'string'))],
    ['syntax-func', formatOklch(resolve(p, 'func'))],
    ['syntax-number', formatOklch(resolve(p, 'number'))],
  ];
  return `/* ${p.name} — ${p.mode}. OKLCH is canonical; hex is in the audit. */
:root {
${rows.map(([k, v]) => `  --${k}: ${v};`).join('\n')}
}
`;
}

/** Alacritty / kitty style terminal block, useful for a quick ricing check. */
export function terminalColors(p: Palette): string {
  const names = [
    'black', 'red', 'green', 'yellow', 'blue', 'magenta', 'cyan', 'white',
    'bright_black', 'bright_red', 'bright_green', 'bright_yellow',
    'bright_blue', 'bright_magenta', 'bright_cyan', 'bright_white',
  ];
  const hexes = ansiHex(p);
  const body = names
    .map((n, i) => `color${i} = ${hexes[i]}`)
    .join('\n');
  return `# ${p.name} — ANSI 16\nbackground = ${base16Slots(p)['base00']}\nforeground = ${base16Slots(p)['base06']}\n${body}\n`;
}

export const base24Json = (p: Palette): string =>
  JSON.stringify({ name: p.name, variant: p.mode, ...base24Slots(p) }, null, 2);
