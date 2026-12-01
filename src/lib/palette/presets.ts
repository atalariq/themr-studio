import { hexToOklch } from '../color/oklch';
import type { Palette } from './types';

/**
 * Starter palettes. Each is one reading of an existing scheme mapped onto this
 * token model, not a byte-for-byte extraction: the hue names are ours, the
 * hex values are theirs. Treat them as a place to start, then edit.
 */

type HexPalette = {
  name: string;
  mode: 'dark' | 'light';
  neutral: [string, string, string, string, string];
  text: [string, string, string];
  hues: Record<
    'red' | 'orange' | 'yellow' | 'green' | 'cyan' | 'blue' | 'purple' | 'magenta' | 'brown',
    string
  >;
  syntax: 'gruvbox' | 'classic';
};

const build = (h: HexPalette): Palette => ({
  name: h.name,
  mode: h.mode,
  neutral: {
    bg: hexToOklch(h.neutral[0]),
    bgDim: hexToOklch(h.neutral[1]),
    surface: hexToOklch(h.neutral[2]),
    overlay: hexToOklch(h.neutral[3]),
    border: hexToOklch(h.neutral[4]),
  },
  text: {
    text: hexToOklch(h.text[0]),
    muted: hexToOklch(h.text[1]),
    faint: hexToOklch(h.text[2]),
  },
  hues: {
    red: hexToOklch(h.hues.red),
    orange: hexToOklch(h.hues.orange),
    yellow: hexToOklch(h.hues.yellow),
    green: hexToOklch(h.hues.green),
    cyan: hexToOklch(h.hues.cyan),
    blue: hexToOklch(h.hues.blue),
    purple: hexToOklch(h.hues.purple),
    magenta: hexToOklch(h.hues.magenta),
    brown: hexToOklch(h.hues.brown),
  },
  semantic: { accent: 'green', success: 'green', warning: 'orange', error: 'red', info: 'blue' },
  syntax:
    h.syntax === 'gruvbox'
      ? { keyword: 'red', string: 'green', func: 'blue', number: 'purple', comment: 'muted' }
      : { keyword: 'magenta', string: 'yellow', func: 'green', number: 'orange', comment: 'faint' },
});

const HEX: HexPalette[] = [
  {
    name: 'Gruvbox Dark',
    mode: 'dark',
    neutral: ['282828', '1d2021', '3c3836', '504945', '665c54'],
    text: ['ebdbb2', 'a89984', '928374'],
    hues: {
      red: 'fb4934', orange: 'fe8019', yellow: 'fabd2f', green: 'b8bb26',
      cyan: '8ec07c', blue: '83a598', purple: 'd3869b', magenta: 'd3869b', brown: 'bb8e6e',
    },
    syntax: 'gruvbox',
  },
  {
    name: 'Everforest Dark',
    mode: 'dark',
    neutral: ['2d353b', '232a2e', '343f44', '3d484d', '4f585e'],
    text: ['d3c6aa', '9da9a0', '859289'],
    hues: {
      red: 'e67e80', orange: 'e69875', yellow: 'dbbc7f', green: 'a7c080',
      cyan: '83c092', blue: '7fbbb3', purple: 'd699b6', magenta: 'd699b6', brown: 'b8a48a',
    },
    syntax: 'gruvbox',
  },
  {
    name: 'Catppuccin Mocha',
    mode: 'dark',
    neutral: ['1e1e2e', '181825', '313244', '45475a', '585b70'],
    text: ['cdd6f4', 'a6adc8', '6c7086'],
    hues: {
      red: 'f38ba8', orange: 'fab387', yellow: 'f9e2af', green: 'a6e3a1',
      cyan: '94e2d5', blue: '89b4fa', purple: 'cba6f7', magenta: 'f5c2e7', brown: 'eba0ac',
    },
    syntax: 'gruvbox',
  },
  {
    name: 'Dracula',
    mode: 'dark',
    neutral: ['282a36', '21222c', '44475a', '4d5066', '6272a4'],
    text: ['f8f8f2', 'bfbfbf', '6272a4'],
    hues: {
      red: 'ff5555', orange: 'ffb86c', yellow: 'f1fa8c', green: '50fa7b',
      cyan: '8be9fd', blue: '8be9fd', purple: 'bd93f9', magenta: 'ff79c6', brown: 'c9a37a',
    },
    syntax: 'classic',
  },
  {
    name: 'Flexoki Dark',
    mode: 'dark',
    neutral: ['100f0f', '070606', '1c1b1a', '282726', '403e3c'],
    text: ['cecdc3', '878580', '575653'],
    hues: {
      red: 'd14d41', orange: 'da702c', yellow: 'd0a215', green: '879a39',
      cyan: '3aa99f', blue: '4385be', purple: '8b7ec8', magenta: 'ce5d97', brown: 'a8875f',
    },
    syntax: 'gruvbox',
  },
  {
    name: 'Wana Dark',
    mode: 'dark',
    neutral: ['282828', '161310', '32302f', '3c3836', '4b4644'],
    text: ['ebdbb2', 'a89984', '7d7167'],
    hues: {
      red: 'fe8b89', orange: 'eeb562', yellow: 'fabd2f', green: '7abb87',
      cyan: '8ec07c', blue: '80b7f0', purple: 'd3869b', magenta: 'd3869b', brown: 'bb8e6e',
    },
    syntax: 'gruvbox',
  },
  {
    name: 'Flexoki Light',
    mode: 'light',
    neutral: ['fffcf0', 'f2f0e5', 'f2f0e5', 'e6e4d9', 'd8d6cc'],
    text: ['100f0f', '6e6d68', '8f8e86'],
    hues: {
      red: 'bc4039', orange: '9b5f00', yellow: '8b7300', green: '5f7a0a',
      cyan: '24837b', blue: '1c6aae', purple: '5e409d', magenta: 'a02f6f', brown: '8a6b4f',
    },
    syntax: 'gruvbox',
  },
];

export const PRESETS: Record<string, Palette> = Object.fromEntries(
  HEX.map((h) => [h.name, build(h)]),
);

export const PRESET_NAMES = Object.keys(PRESETS);

export function preset(name: string): Palette {
  const found = PRESETS[name];
  if (!found) throw new Error(`unknown preset: ${name}`);
  return structuredClone(found);
}
