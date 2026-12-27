# 1. Colour theory for screens

## Why not hex, RGB or HSL

Hex and RGB describe what the screen does, not what you see. HSL looks friendlier,
but its "lightness" is a lie: `hsl(60 100% 50%)` (yellow) and `hsl(240 100% 50%)`
(blue) share L 50%, yet the yellow looks far brighter. Build a palette in HSL and
you spend all your time fixing lightness by eye.

A **perceptual** colour space models what you see. Björn Ottosson designed
**Oklab** (2020) to be "simple to use, while doing a good job at predicting
perceived lightness, chroma and hue". **OKLCH** is Oklab in polar form. It's
what the studio stores and what CSS now supports as `oklch(L C h)`.

## The three numbers

| | Meaning | Range | Think of it as |
|---|---|---|---|
| **L** | perceived lightness | 0 (black) to 1 (white) | how heavy the colour feels |
| **C** | chroma: distance from grey | 0 to about 0.32 in sRGB | how loud the colour is |
| **h** | hue angle | 0 to 360° | which colour it is |

Rough hue map in OKLCH: red ≈ 25, orange ≈ 50, yellow ≈ 90, green ≈ 140, teal ≈
180, blue ≈ 250, violet ≈ 300, pink ≈ 350.

The core habit of this guide: **decide L first, then C, and h last.** Lightness
carries legibility and hierarchy. Chroma carries mood and loudness. Hue is mostly
naming.

## Gamut: not every L/C/h exists

A screen can only show so much chroma, and the limit depends on L and h. Yellow
reaches high chroma only when it's light; blue only when it's dark-ish. Ask for
`oklch(0.9 0.2 250)` and no sRGB screen can show it.

The studio computes the ceiling for every primitive (`max_chroma`) and offers a
one-click fix when you go past it. In the **Map** view the grey boundary is that
ceiling, so you can see how much room each hue has.

## Contrast: what the numbers mean

The studio uses the WCAG 2 contrast ratio, from 1:1 (identical) to 21:1 (black on
white). WCAG 2.2 sets:

| Criterion | Level | Ratio |
|---|---|---|
| 1.4.3 Contrast (Minimum), body text | AA | 4.5:1 |
| 1.4.3, large text (≈ 24px, or 19px bold) | AA | 3:1 |
| 1.4.6 Contrast (Enhanced), body text | AAA | 7:1 |
| 1.4.11 Non-text contrast (borders, icons, focus rings) | AA | 3:1 |

The studio gates body text at 7:1 and secondary text lower. Everforest passes
`text/bg` at 7.38:1, Solarized doesn't at 5.61:1 (see the
[case studies](case-studies/README.md)).

WCAG 2's formula is known to misjudge some pairs, especially light text on dark
backgrounds. **APCA** is a newer model, proposed for a future WCAG 3, that
accounts for polarity and font size and reports an "Lc" value instead of a ratio.
It isn't a standard yet. Treat it as a second opinion, and keep WCAG 2 as the
rule you pass.

## Distance: ΔE

ΔE (here, Euclidean distance in Oklab) says how different two colours *look*.
Two neutral steps closer than about 0.012 read as the same colour. The Checks
panel's neutral ladder reports ΔE between adjacent neutrals for this reason:
`surface` and `overlay` have to be visibly different, or the overlay is useless.

## The map

The **Map** view plots the whole palette:

- **L × C scatter.** Each primitive is a dot. Neutrals sit on the left edge (C ≈
  0), and accents spread right. A tight horizontal band of accents means even
  lightness (Solarized). A tall spread means distinguishable but uneven accents
  (Gruvbox, Material).
- **Hue wheel.** Angle is hue, radius is chroma. Gaps on the wheel are hues the
  palette doesn't have. Gruvbox has almost nothing at blue.
- **Neutral ladder.** The L of each neutral, top to bottom. Even steps feel
  calm. A big jump draws a hard edge.
- **Reference layers.** Up to three presets drawn as ghost dots, with a ΔE table
  per primitive. This is how you see what "a touch of Gruvbox" means in numbers.

## The slop default here

Picking colours as hex from a swatch site, then fixing contrast by nudging until
the checker turns green. You end up with a palette that passes but has no
structure: lightness all over the place and chroma that's random.

## Exercises

[Exercise 3: pick your base](exercises.md#3-pick-your-base) and
[Exercise 4: the neutral ladder](exercises.md#4-the-neutral-ladder).

## Sources

- Björn Ottosson, "A perceptual color space for image processing", 2020,
  [bottosson.github.io/posts/oklab](https://bottosson.github.io/posts/oklab/).
  Quote is verbatim.
- W3C, *Web Content Accessibility Guidelines (WCAG) 2.2*,
  [w3.org/TR/WCAG22](https://www.w3.org/TR/WCAG22/), success criteria 1.4.3,
  1.4.6 and 1.4.11.
