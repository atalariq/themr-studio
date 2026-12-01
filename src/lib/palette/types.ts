import { deltaE } from '../color/oklch';
import type { Oklch } from '../color/oklch';

/**
 * Three layers, kept apart on purpose:
 *
 *   primitives  the colors you actually edit (neutral ramp, text ramp, hues)
 *   semantic    names that mean something in a UI, mapped onto a hue
 *   syntax      code roles, mapped onto a hue
 *
 * A semantic token has no color of its own. It points at a hue. That is what
 * makes a palette portable: swap the mapping, keep the geometry.
 */

export const NEUTRAL_KEYS = ['bg', 'bgDim', 'surface', 'overlay', 'border'] as const;
export const TEXT_KEYS = ['text', 'muted', 'faint'] as const;
export const HUE_KEYS = [
  'red',
  'orange',
  'yellow',
  'green',
  'cyan',
  'blue',
  'purple',
  'magenta',
  'brown',
] as const;
export const SEMANTIC_KEYS = ['accent', 'success', 'warning', 'error', 'info'] as const;
export const SYNTAX_KEYS = ['keyword', 'string', 'func', 'number', 'comment'] as const;

export type NeutralKey = (typeof NEUTRAL_KEYS)[number];
export type TextKey = (typeof TEXT_KEYS)[number];
export type HueKey = (typeof HUE_KEYS)[number];
export type SemanticKey = (typeof SEMANTIC_KEYS)[number];
export type SyntaxKey = (typeof SYNTAX_KEYS)[number];

/** A syntax role points at a hue, or at one of the text ramps (comments). */
export type SyntaxTarget = HueKey | TextKey;

export type PrimitiveKey = NeutralKey | TextKey | HueKey;
export type ResolvableKey = SemanticKey | SyntaxKey;
export type AnyKey = PrimitiveKey | ResolvableKey;

export type Mode = 'dark' | 'light';

export interface Palette {
  name: string;
  mode: Mode;
  neutral: Record<NeutralKey, Oklch>;
  text: Record<TextKey, Oklch>;
  hues: Record<HueKey, Oklch>;
  semantic: Record<SemanticKey, HueKey>;
  syntax: Record<SyntaxKey, SyntaxTarget>;
}

export const NEUTRAL_ROLES: Record<NeutralKey, string> = {
  bg: 'Page canvas',
  bgDim: 'Sunken area, sidebar',
  surface: 'Cards, panels, inputs',
  overlay: 'Popups, tooltips, hover',
  border: 'Dividers, outlines',
};

export const TEXT_ROLES: Record<TextKey, string> = {
  text: 'Body text',
  muted: 'Secondary text, metadata',
  faint: 'Placeholder, comments',
};

export const SEMANTIC_ROLES: Record<SemanticKey, string> = {
  accent: 'Identity, links, focus',
  success: 'Positive status',
  warning: 'Caution',
  error: 'Destructive, invalid',
  info: 'Neutral information',
};

export const SYNTAX_ROLES: Record<SyntaxKey, string> = {
  keyword: 'Keywords, control flow',
  string: 'Strings, text literals',
  func: 'Functions, methods',
  number: 'Numbers, constants',
  comment: 'Comments, docstrings',
};

export const HUE_ROLES: Record<HueKey, string> = {
  red: 'Red',
  orange: 'Orange',
  yellow: 'Yellow',
  green: 'Green',
  cyan: 'Cyan',
  blue: 'Blue',
  purple: 'Purple',
  magenta: 'Magenta',
  brown: 'Brown',
};

/** Resolve a semantic or syntax token to the primitive it points at. */
export function resolve(p: Palette, key: ResolvableKey): Oklch {
  if ((SEMANTIC_KEYS as readonly string[]).includes(key)) {
    return p.hues[p.semantic[key as SemanticKey]];
  }
  const target = p.syntax[key as SyntaxKey];
  if ((TEXT_KEYS as readonly string[]).includes(target)) {
    return p.text[target as TextKey];
  }
  return p.hues[target as HueKey];
}

export function getPrimitive(p: Palette, key: PrimitiveKey): Oklch {
  if ((NEUTRAL_KEYS as readonly string[]).includes(key)) {
    return p.neutral[key as NeutralKey];
  }
  if ((TEXT_KEYS as readonly string[]).includes(key)) {
    return p.text[key as TextKey];
  }
  return p.hues[key as HueKey];
}

export function clonePalette(p: Palette): Palette {
  return structuredClone(p);
}

/** Perceptual distance between consecutive steps; the ladder audit uses it. */
export function deltaEChain(colors: Oklch[]): { from: number; to: number; d: number }[] {
  const out: { from: number; to: number; d: number }[] = [];
  for (let i = 1; i < colors.length; i++) {
    out.push({ from: i - 1, to: i, d: deltaE(colors[i - 1]!, colors[i]!) });
  }
  return out;
}

/** Every token with its resolved color, in a stable order. */
export function flatten(p: Palette): { key: AnyKey; value: Oklch; layer: string }[] {
  const out: { key: AnyKey; value: Oklch; layer: string }[] = [];
  for (const k of NEUTRAL_KEYS) out.push({ key: k, value: p.neutral[k], layer: 'neutral' });
  for (const k of TEXT_KEYS) out.push({ key: k, value: p.text[k], layer: 'text' });
  for (const k of HUE_KEYS) out.push({ key: k, value: p.hues[k], layer: 'hue' });
  for (const k of SEMANTIC_KEYS)
    out.push({ key: k, value: resolve(p, k), layer: 'semantic' });
  for (const k of SYNTAX_KEYS)
    out.push({ key: k, value: resolve(p, k), layer: 'syntax' });
  return out;
}
