import { describe, expect, it } from 'vitest';
import {
  contrast,
  deltaE,
  fitLightness,
  formatOklch,
  hexToOklch,
  inGamut,
  luminance,
  maxChroma,
  oklchToHex,
  oklchToLinear,
  parseOklch,
  wcagGrade,
} from './oklch';

const round = (n: number, d = 3) => Number(n.toFixed(d));

describe('oklch conversions', () => {
  it('maps the sRGB corners', () => {
    expect(round(hexToOklch('#000000').l)).toBe(0);
    expect(round(hexToOklch('#ffffff').l, 2)).toBe(1);
    expect(round(hexToOklch('#ffffff').c, 4)).toBe(0);
  });

  it('round-trips every channel of a sample of real colors', () => {
    const samples = [
      '#282828', '#ebdbb2', '#7abb87', '#fb4934', '#83a598',
      '#fffcf0', '#100f0f', '#1e1e2e', '#bd93f9', '#a7c080',
    ];
    for (const hex of samples) {
      expect(oklchToHex(hexToOklch(hex))).toBe(hex);
    }
  });

  it('keeps white and black free of chroma', () => {
    expect(hexToOklch('#000000').c).toBeLessThan(1e-6);
    expect(hexToOklch('#ffffff').c).toBeLessThan(1e-6);
  });
});

describe('gamut', () => {
  it('accepts every shipped Wana token', () => {
    for (const hex of ['#282828', '#ebdbb2', '#7abb87', '#9b5f00', '#1c6aae']) {
      expect(inGamut(oklchToLinear(hexToOklch(hex)))).toBe(true);
    }
  });

  it('rejects a chroma that sRGB cannot hold', () => {
    const hot = { l: 0.54, c: 0.2, h: 68.5 };
    expect(inGamut(oklchToLinear(hot))).toBe(false);
    expect(maxChroma(0.54, 68.5)).toBeLessThan(0.2);
  });

  it('finds the boundary chroma at a known lightness', () => {
    // oklch(54% 0.121 68.5) is the shipped light --warning; it clips.
    expect(maxChroma(0.54, 68.5)).toBeLessThan(0.121);
    expect(maxChroma(0.54, 68.5)).toBeGreaterThan(0.11);
  });
});

describe('contrast', () => {
  it('matches the WCAG extremes', () => {
    expect(round(contrast('#000000', '#ffffff'))).toBe(21);
    expect(contrast('#282828', '#282828')).toBeCloseTo(1, 6);
  });

  it('agrees with the published Wana pair', () => {
    // tokens/base.css documents 10.75:1 for text on bg.
    expect(round(contrast('#ebdbb2', '#282828'), 2)).toBe(10.75);
  });

  it('grades a ratio', () => {
    expect(wcagGrade(21)).toBe('AAA');
    expect(wcagGrade(7)).toBe('AAA');
    expect(wcagGrade(4.5)).toBe('AA');
    expect(wcagGrade(3)).toBe('AA-large');
    expect(wcagGrade(2.9)).toBe('fail');
  });

  it('computes relative luminance of white as 1', () => {
    expect(round(luminance([1, 1, 1]), 6)).toBe(1);
  });
});

describe('fitLightness', () => {
  it('lands on the requested target', () => {
    const { l, ratio } = fitLightness(0.1, 150, '#282828', 4.5, 'dark');
    expect(ratio).toBeGreaterThanOrEqual(4.5);
    expect(contrast({ l: l - 0.02, c: 0.1, h: 150 }, '#282828')).toBeLessThan(4.5);
  });

  it('returns the lightest passing lightness, not the darkest', () => {
    const { l, ratio } = fitLightness(0.1, 150, '#fffcf0', 4.5, 'light');
    expect(ratio).toBeGreaterThanOrEqual(4.5);
    // One step lighter must fail: that is what "boundary" means here.
    expect(contrast({ l: l + 0.02, c: 0.1, h: 150 }, '#fffcf0')).toBeLessThan(4.5);
  });
});

describe('deltaE', () => {
  it('is zero for the same color', () => {
    const o = hexToOklch('#7abb87');
    expect(deltaE(o, o)).toBe(0);
  });

  it('measures the neutral chroma ladder', () => {
    const a = { l: 0.25, c: 0, h: 80 };
    const b = { l: 0.25, c: 0.015, h: 80 };
    expect(round(deltaE(a, b), 4)).toBe(0.015);
  });
});

describe('text helpers', () => {
  it('round-trips formatOklch', () => {
    const o = { l: 0.25, c: 0.015, h: 80 };
    expect(parseOklch(formatOklch(o))).toEqual(o);
  });

  it('accepts a unitless lightness', () => {
    expect(parseOklch('oklch(0.25 0.015 80)')).toEqual({ l: 0.25, c: 0.015, h: 80 });
  });

  it('rejects nonsense', () => {
    expect(parseOklch('#282828')).toBeNull();
    expect(parseOklch('oklch(1 2)')).toBeNull();
  });
});
