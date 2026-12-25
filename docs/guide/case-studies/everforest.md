# Everforest (2020) and its parent, Gruvbox Material

Sainnhe Park · [sainnhe/everforest](https://github.com/sainnhe/everforest),
[sainnhe/gruvbox-material](https://github.com/sainnhe/gruvbox-material) · MIT

## The lineage

Before Everforest there was Gruvbox Material:

> Gruvbox Material is a modified version of Gruvbox, the contrast is adjusted to
> be softer in order to protect developers' eyes.

Its README lists its inspirations as the original gruvbox, "atom.io: the `white`
color in the dark variant", "zefei/cake16: the `black` color in the light
variant", and "Google Material Design".

Everforest then moved the same idea onto a new base hue:

> Everforest is a green based color scheme; it's designed to be warm and soft in
> order to protect developers' eyes.

Features listed: "Green based but warm-toned", "Designed to have soft contrast
for eye protection", and "Works well with redshift and f.lux". Inspirations:
vim-color-spring-night, sacredforest-vim, gruvbox, and vim-colors-solarized.

## The decisions

1. **Lower chroma across the board.** The mean accent C is 0.086, against
   Gruvbox's 0.126. Every colour is the same hue family made quieter. That is
   the single biggest reason it reads as "soft".
2. **A tinted, lifted background.** bg is L 0.324, C 0.015, h 240: a blue-grey
   noticeably lighter than Gruvbox's 0.277. With text at L 0.830, text/bg falls
   to 7.38:1. It still passes the 7:1 floor, but only just.
3. **Warm text on a cool background.** The text has h 86 (cream) and the
   background has h 240 (slate). Opposite temperatures keep "soft" from turning
   into "muddy".
4. **Night-shift aware.** Designing for redshift/f.lux means designing for a
   screen that will be warmed further. That's why the base leans cool and the
   accents aren't pushed toward orange.
5. **Contrast as a setting** (hard, medium, soft), as in Gruvbox.

## The numbers

| Role | L | C | h |
|---|---|---|---|
| bg | 0.324 | 0.015 | 240.4 |
| text | 0.830 | 0.041 | 86.1 |
| red | 0.709 | 0.128 | 19.6 |
| orange | 0.750 | 0.106 | 44.9 |
| yellow | 0.808 | 0.086 | 83.7 |
| green | 0.773 | 0.091 | 125.8 |
| cyan (aqua) | 0.754 | 0.091 | 151.4 |
| blue | 0.749 | 0.063 | 185.5 |
| magenta | 0.750 | 0.082 | 349.2 |

The accents span L 0.709–0.808: even like Solarized, but bright like Gruvbox.
Everforest's base16 file has one purple, so `purple` and `magenta` land on the
same colour. A scheme that lacks a role repeats its neighbour; it doesn't invent
one.

## What Wana can borrow (you said Everforest is the base)

- **The chroma budget.** Pick one ceiling (Everforest's is about 0.13) and keep
  every accent under it. The [OKLCH map](../01-color-theory.md#the-map) draws
  your palette and Everforest's together, so you can see which dots stick out.
- **Opposite-temperature neutrals.** A cool background with warm text, or the
  reverse. [Colour grading](../02-color-grading.md) explains why this works.

## What not to copy

- **text/bg this close to the floor.** At 7.38:1, any further softening fails.
  If you also lift the background, re-check `text/bg` in the Checks panel every
  time.

Sources: READMEs of `sainnhe/everforest` and `sainnhe/gruvbox-material`. Quotes
are verbatim.
