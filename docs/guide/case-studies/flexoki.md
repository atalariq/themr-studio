# Flexoki (2023)

Steph Ango (kepano) · [stephango.com/flexoki](https://stephango.com/flexoki),
[kepano/flexoki](https://github.com/kepano/flexoki) · MIT

## The brief

> Flexoki is an inky color scheme for prose and code. Flexoki is designed for
> reading and writing on digital screens. It is inspired by analog inks and warm
> shades of paper.

The name "comes from flexography — a common printing process for paper and
cardboard." Ango spent years working with dyes and inks and wanted "to bring the
comfort of analog color to emissive digital screens".

## The decisions

1. **A material metaphor decides the hard cases.** Ink on paper is subtractive,
   while screens are additive. Ango notes that diluted watercolour "retain[s] [its]
   saturation", but "reducing the opacity of digital colors makes them look
   desaturated". So the accents get *more* intense toward the light and dark
   ends: "ramping up color intensity exponentially to emulate the vibrancy that
   pigments exhibit even when diluted."
2. **Oklab, standing on Solarized.** "Ethan Schoonover's color scheme Solarized
   (2011) was an important inspiration … Flexoki derives colors from the more
   recent Oklab color space to maintain those perceptual relationships at the
   light and dark ends of the spectrum".
3. **Science against art, stated openly.**
   > I found that choosing colors with perfect perceptual consistency can be at
   > odds with the distinctiveness of colors in practical applications like
   > syntax highlighting. If you adhere too closely to evenness in perceptual
   > lightness you can end up with a palette that looks washed out and difficult
   > to parse.
4. **A tiny, named base set.** "8 values are used in light and dark mode: 3 text
   values: normal, muted, faint · 3 interface values: normal, hover, active · 2
   background values: primary, secondary". The base tones blend black into
   paper, and "incremental values can be derived using opacity".
5. **A full scale per hue, 50 to 950,** with a rule of use: "Light themes should
   use 600 for syntax highlighted text, dark themes should use 400." Paper and
   black act as 0 and 1000.

## The numbers

| Role | L | C | h |
|---|---|---|---|
| bg (black) | 0.170 | 0.002 | — |
| text (base-200) | 0.846 | 0.014 | 102.1 |
| red-400 | 0.597 | 0.169 | 28.4 |
| orange-400 | 0.658 | 0.154 | 49.3 |
| yellow-400 | 0.735 | 0.146 | 87.5 |
| green-400 | 0.651 | 0.124 | 119.4 |
| cyan-400 | 0.670 | 0.100 | 186.6 |
| blue-400 | 0.599 | 0.110 | 247.0 |
| magenta-400 | 0.635 | 0.156 | 350.5 |

The deepest background here (0.170) gives the highest text contrast (11.98:1)
even though the text is only cream-grey (C 0.014). The warmth is in the *paper*:
the light-mode background `#FFFCF0` is the one tinted value.

## What Wana can borrow

- **A metaphor.** "Wana" means forest. Let it settle questions the numbers can't:
  should errors be a berry red or a bark red? What does "faint" look like in
  shade?
- **Ramps with a usage rule.** "400 on dark, 600 on light" is the simplest
  possible light/dark rule. The [tonal ramp](../03-building-a-palette.md#ramps)
  builds one for each Wana hue.
- **Name the base set by role** (text ×3, interface ×3, background ×2) rather
  than base00–07.

## What not to copy

- **Opacity for derived neutrals in a terminal theme.** Terminals and base16
  need opaque hex. Derive the steps, then bake them in.

Source: [stephango.com/flexoki](https://stephango.com/flexoki), sections *Why?*,
*Base color*, *Accent colors* and *Extended palette*. Quotes are verbatim.
