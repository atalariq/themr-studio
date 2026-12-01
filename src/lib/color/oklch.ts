/**
 * OKLab / OKLCH (Björn Ottosson) with no dependencies.
 *
 * `l` is perceptual lightness in 0..1, `c` chroma (0..0.4 is the useful sRGB
 * range), `h` hue in degrees. Hex is a rendering target, never the source.
 */

export type Oklch = { l: number; c: number; h: number };
export type Rgb = readonly [number, number, number];

const srgbToLinear = (c: number): number =>
  c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;

const linearToSrgb = (c: number): number =>
  c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055;

/** OKLCH -> linear sRGB, unclamped. Out-of-range channels mean out of gamut. */
export function oklchToLinear({ l, c, h }: Oklch): Rgb {
  const rad = (h * Math.PI) / 180;
  const a = c * Math.cos(rad);
  const b = c * Math.sin(rad);
  const l_ = l + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = l - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = l - 0.0894841775 * a - 1.291485548 * b;
  const l3 = l_ ** 3;
  const m3 = m_ ** 3;
  const s3 = s_ ** 3;
  return [
    4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3,
    -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3,
    -0.0041960863 * l3 - 0.7034186147 * m3 + 1.707614701 * s3,
  ];
}

export function inGamut(linear: Rgb, eps = 1e-6): boolean {
  return linear.every((v) => v >= -eps && v <= 1 + eps);
}

/** OKLCH -> sRGB in 0..1, clamped the way a browser clips an out-of-gamut color. */
export function oklchToRgb(o: Oklch): Rgb {
  return oklchToLinear(o).map((v) =>
    Math.min(1, Math.max(0, linearToSrgb(v))),
  ) as unknown as Rgb;
}

export function rgbToOklch(rgb: Rgb): Oklch {
  const [r, g, b] = rgb.map(srgbToLinear) as unknown as Rgb;
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  const h = (Math.atan2(B, A) * 180) / Math.PI;
  return { l: L, c: Math.hypot(A, B), h: h < 0 ? h + 360 : h };
}

const hex2 = (v: number): string =>
  Math.round(Math.min(1, Math.max(0, v)) * 255)
    .toString(16)
    .padStart(2, '0');

export function oklchToHex(o: Oklch): string {
  return '#' + oklchToRgb(o).map(hex2).join('');
}

export function hexToRgb(hex: string): Rgb {
  const h = hex.trim().replace(/^#/, '');
  const full =
    h.length === 3
      ? h
          .split('')
          .map((c) => c + c)
          .join('')
      : h;
  return [0, 2, 4].map((i) => parseInt(full.slice(i, i + 2), 16) / 255) as unknown as Rgb;
}

export function hexToOklch(hex: string): Oklch {
  return rgbToOklch(hexToRgb(hex));
}

export function luminance(rgb: Rgb): number {
  const [r, g, b] = rgb.map(srgbToLinear) as unknown as Rgb;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** WCAG 2.x contrast ratio. Accepts OKLCH or a hex string. */
export function contrast(a: Oklch | string, b: Oklch | string): number {
  const rgbOf = (x: Oklch | string): Rgb =>
    typeof x === 'string' ? hexToRgb(x) : oklchToRgb(x);
  const la = luminance(rgbOf(a));
  const lb = luminance(rgbOf(b));
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

export type Grade = 'AAA' | 'AA' | 'AA-large' | 'fail';

export function wcagGrade(ratio: number): Grade {
  if (ratio >= 7) return 'AAA';
  if (ratio >= 4.5) return 'AA';
  if (ratio >= 3) return 'AA-large';
  return 'fail';
}

export function oklabOf(o: Oklch): Rgb {
  const rad = (o.h * Math.PI) / 180;
  return [o.l, o.c * Math.cos(rad), o.c * Math.sin(rad)];
}

/** Euclidean distance in OKLab. ~0.02 is about one just-noticeable difference. */
export function deltaE(a: Oklch, b: Oklch): number {
  const p = oklabOf(a);
  const q = oklabOf(b);
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]);
}

/** Largest in-gamut chroma for a lightness and hue, by bisection. */
export function maxChroma(l: number, h: number, eps = 1e-4): number {
  let lo = 0;
  let hi = 0.5;
  while (hi - lo > eps) {
    const mid = (lo + hi) / 2;
    if (inGamut(oklchToLinear({ l, c: mid, h }))) lo = mid;
    else hi = mid;
  }
  return lo;
}

/**
 * Find the lightness that hits a contrast target against `bg`, keeping chroma
 * and hue. This is how a contrast fix should move: lightness first.
 */
export function fitLightness(
  c: number,
  h: number,
  bg: Oklch | string,
  target: number,
  mode: 'light' | 'dark',
): { l: number; ratio: number } {
  // Keep the closest lightness that still meets the target: for dark text on a
  // light canvas that means the lightest passing value, and the mirror for a
  // dark canvas. Bisection on a monotonic contrast curve.
  let lo = mode === 'light' ? 0.05 : 0.45;
  let hi = mode === 'light' ? 0.95 : 0.99;
  let best = mode === 'light' ? hi : lo;
  for (let i = 0; i < 30; i++) {
    const mid = (lo + hi) / 2;
    const ratio = contrast({ l: mid, c, h }, bg);
    if (ratio >= target) {
      best = mid;
      if (mode === 'light') lo = mid;
      else hi = mid;
    } else if (mode === 'light') {
      hi = mid;
    } else {
      lo = mid;
    }
  }
  return { l: best, ratio: contrast({ l: best, c, h }, bg) };
}

export function formatOklch(o: Oklch, digits = 3): string {
  const c = o.c.toFixed(digits).replace(/0+$/, '').replace(/\.$/, '') || '0';
  return `oklch(${(o.l * 100).toFixed(1)}% ${c} ${o.h.toFixed(1)})`;
}

export function parseOklch(input: string): Oklch | null {
  const m = input
    .trim()
    .toLowerCase()
    .match(/^oklch\(\s*([\d.]+)(%?)\s+([\d.]+)\s+([\d.]+)(?:deg)?\s*\)$/);
  if (!m) return null;
  const lRaw = Number(m[1]);
  const l = m[2] === '%' || lRaw > 1 ? lRaw / 100 : lRaw;
  return { l, c: Number(m[3]), h: Number(m[4]) };
}
