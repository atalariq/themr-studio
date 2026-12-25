# Material: the editor theme and the design system

Two different things share the name, and Wana can learn from both.

- **Material Theme** (Mattia Astorino, 2015 onward) is an editor colour scheme.
  The bundled presets come from Nate Peterson's
  [base16 port](https://github.com/ntpeters/base16-materialtheme-scheme) (MIT),
  which "follow[s] the color guidelines from the original Material Theme as
  closely as possible". The original is now the commercial Vira theme.
- **Material Design 3 (M3)** is Google's design system. Its colour engine is
  open source as
  [material-color-utilities](https://github.com/material-foundation/material-color-utilities)
  (Apache-2.0). The `Material 3 Baseline` preset is that library's output for the
  M3 baseline seed `#6750A4`.

## Material Theme: the modern-editor look

| Role | L | C | h |
|---|---|---|---|
| bg | 0.309 | 0.019 | 229.8 |
| text | 0.988 | 0.018 | 196.9 |
| red | 0.701 | 0.157 | 18.6 |
| orange | 0.749 | 0.138 | 37.5 |
| yellow | 0.869 | 0.128 | 81.1 |
| green | 0.884 | 0.124 | 126.8 |
| cyan | 0.856 | 0.094 | 225.9 |
| blue | 0.744 | 0.131 | 264.3 |
| purple | 0.743 | 0.135 | 311.1 |

What makes it read as "modern":

1. **A blue-slate background** (h 230, C 0.019). It has a cool cast, but it's
   subtle.
2. **Near-white text** (L 0.988). That gives 12.77:1 against the background. It's
   crisp, but much louder than Everforest's 7.38:1.
3. **The widest accent spread here** (L 0.685–0.884, spread 0.199) and high
   chroma (mean 0.139). Green and yellow glow; red and purple sit back.
4. **A real purple and a real blue** (h 311 and 264). Gruvbox and Everforest
   barely have a blue; Material leans on one. That cool pair is most of the
   "Material" feel.

Palenight is the same accents on a violet room (bg h 274, C 0.031) with lilac,
low-contrast text (L 0.706). It trips the studio's workbench gate for exactly that
reason.

## M3: a colour is a tone on a ramp

M3 doesn't hand-pick colours. From one seed it builds **tonal palettes**,
ramps that "vary only in tone", in its own HCT space (hue, chroma, tone; tone is
CIE L\*). In the library's `CorePalette`, one seed becomes five ramps:

```ts
// material-color-utilities, typescript/palettes/core_palette.ts
this.a1 = TonalPalette.fromHueAndChroma(hue, Math.max(48, chroma));  // primary
this.a2 = TonalPalette.fromHueAndChroma(hue, 16);                    // secondary
this.a3 = TonalPalette.fromHueAndChroma(hue + 60, 24);               // tertiary
this.n1 = TonalPalette.fromHueAndChroma(hue, 4);                     // neutral
this.n2 = TonalPalette.fromHueAndChroma(hue, 8);                     // neutral variant
```

Then **roles point at tones** (`typescript/scheme/scheme.ts`):

| Role | Light | Dark |
|---|---|---|
| primary | a1 tone 40 | a1 tone 80 |
| onPrimary | a1 tone 100 | a1 tone 20 |
| primaryContainer | a1 tone 90 | a1 tone 30 |
| surface / background | n1 tone 99 | n1 tone 10 |
| onSurface | n1 tone 10 | n1 tone 90 |
| outline | n2 tone 50 | n2 tone 60 |

Three lessons sit inside those few lines:

- **Neutrals are tinted by the seed.** n1 is the seed hue at chroma 4. Every grey
  in M3 carries a trace of the brand. Everforest's slate background does the same
  thing by hand.
- **Tertiary is "hue + 60".** It's a fixed hue rotation, which gives harmony by
  rule instead of by eye.
- **Light and dark come from the same ramp, mirrored.** Primary is tone 40 on
  light and tone 80 on dark, and "on" colours are the far end of the ramp. That's
  Solarized's symmetry, generalised.

## What the M3 preset shows when you load it

| Role | L | C | h |
|---|---|---|---|
| bg (surface, n1 t10) | 0.225 | 0.006 | 301.1 |
| text (onSurface) | 0.915 | 0.009 | 325.6 |
| red ← error | 0.838 | 0.089 | 26.8 |
| blue, purple ← primary | 0.834 | 0.094 | 297.3 |
| green, cyan ← secondary | 0.829 | 0.036 | 302.0 |
| others ← tertiary | 0.837 | 0.067 | 359.4 |

Every accent sits at L 0.829–0.838, because every dark-mode role is tone 80.
Load it in the Editor scene and the code looks flat. That's not a bug in the
preset. **M3 is a UI system, not a syntax palette.** It has four colour families
(primary, secondary, tertiary, error), and a syntax theme needs seven or eight
distinguishable hues. The preset repeats the nearest role rather than invent the
missing ones, so the gap is visible.

## What Wana can borrow

- **Ramps with role rules.** Build each Wana hue as a ramp, then write rules such
  as "accent text: tone 80 on dark, 40 on light; container: 30 and 90". The
  [tonal ramp](../03-building-a-palette.md#ramps) in the studio does this.
- **Seed-tinted neutrals,** with a small chroma (about 0.005–0.02 in OKLCH) at
  your brand hue.
- **A modern cool pair.** If you want a touch of Material, give Wana one clean
  blue (h ≈ 250–265) and keep it, even if Everforest's blue is teal-ish.

## What not to copy

- **One tone for every accent** in a code theme. Syntax needs lightness
  variation as well as hue.
- **Near-white text** if the brief says "soft". Material's L 0.988 is the
  opposite of Everforest.

Sources: `ntpeters/base16-materialtheme-scheme` README;
material-color-utilities README, `typescript/palettes/core_palette.ts` and
`typescript/scheme/scheme.ts` at commit `e7dd2e6`. Quotes and code are verbatim.
