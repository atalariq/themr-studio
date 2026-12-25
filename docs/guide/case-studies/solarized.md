# Solarized (2011)

Ethan Schoonover · [altercation/solarized](https://github.com/altercation/solarized) · MIT

## The brief

The README opens with "Precision colors for machines and people". Schoonover
designed it "with both precise CIELAB lightness relationships and a refined set
of hues based on fixed color wheel relationships".

His reason for low contrast is a reading experience, not a spec:

> On a sunny summer day I love to read a book outside. Not right in the sun;
> that's too bright. I'll hunt for a shady spot under a tree. … Black text on
> white from a computer display is akin to reading a book in direct sunlight and
> tires the eye.

## The decisions

1. **Selective contrast.** "Solarized reduces *brightness contrast* but, unlike
   many low contrast colorschemes, retains *contrasting hues*". Lightness is
   kept close, so colour has to do the distinguishing.
2. **Symmetry.** "The monotones have symmetric CIELAB lightness differences, so
   switching from dark to light mode retains the same perceived contrast". Light
   mode is the dark mode with the eight base tones read backwards.
3. **Paired relationships.** The lightness gap between `base03:base0` and
   `base02:base1` "is identical by design", so text on a highlighted line reads
   exactly as well as text on the page.
4. **Scales down.** It works as 16 colours for terminals and as "five color
   palettes (four base monotones plus one accent color)" for web work.

## The numbers

| Role | L | C | h |
|---|---|---|---|
| bg (base03) | 0.267 | 0.049 | 219.8 |
| text (base0) | 0.698 | 0.016 | 196.8 |
| red | 0.586 | 0.206 | 27.1 |
| orange | 0.581 | 0.173 | 39.5 |
| yellow | 0.654 | 0.134 | 85.7 |
| green | 0.644 | 0.151 | 118.6 |
| cyan | 0.644 | 0.102 | 187.4 |
| blue | 0.615 | 0.139 | 244.9 |
| magenta | 0.592 | 0.202 | 355.9 |

All accents sit within L 0.581–0.654, a spread of 0.074 and the tightest of any
palette in these case studies. Body text is only 5.61:1 against the background,
and `audit` flags six failures. That is the cost of "selective contrast", paid
on purpose.

## What Wana can borrow

- **Design in lightness first.** Decide the neutral L ladder before you pick a
  single hue. The [OKLCH map](../01-color-theory.md#the-map) shows it as a
  column of dots.
- **Make the pairs equal.** If `overlay` is the highlighted line, make
  `text/overlay` read like `text/bg`. The Checks panel shows both ratios.

## What not to copy

- **Low text contrast.** 5.61:1 is below the 7:1 floor the studio uses for body
  text. Solarized's own author accepted that trade; you don't have to.
- **Perfectly even accents.** Flexoki's author found that "if you adhere too
  closely to evenness in perceptual lightness you can end up with a palette that
  looks washed out" (see [Flexoki](flexoki.md)).

Source: README of `altercation/solarized`, sections *Features* and *Usage &
Development*. Quotes are verbatim.
