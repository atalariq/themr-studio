# 3. Building a palette

The studio's model has three layers, and building a palette is filling them in
order.

```
primitives (you edit these)     5 neutrals · 3 text · 9 hues
   ↓ pointed at by
semantic tokens (meaning)       accent · success · warning · error · info
   ↓ and
syntax roles (code)             16 roles: keyword, string, function, comment …
```

A semantic or syntax token never holds a colour. It points at a primitive, so
changing `green` changes every string, success message and accent that uses it.

## Step 1: neutrals

Neutrals are about 90% of the screen. Build them as a ladder of L:

| Token | Job | Dark-mode L (Everforest) |
|---|---|---|
| `bg_dim` | sidebars, inactive panes | 0.280 |
| `bg` | the page | 0.324 |
| `surface` | cards, popups | slightly above bg |
| `overlay` | selection, hover | above surface |
| `border` | dividers | above overlay |

Rules of thumb:

- **Keep the steps even**, and make adjacent steps differ by at least ΔE
  0.012, the floor the Checks panel uses. Aim for 0.02 or more.
- **Use one tint for the whole ladder** (the same h, C between 0.005 and 0.03).
- **Choose text last.** `text`, `muted` and `faint` are a second ladder that
  runs the opposite way, gated by contrast against `bg`.

## Step 2: accents

1. **Set a chroma budget.** One ceiling for every accent (Everforest's is about
   0.13). Only `error`, and maybe your `accent`, may go above it.
2. **Set a lightness band.** All accents within about 0.10–0.15 of each other. A
   tighter band gives calm (Solarized, 0.074); a wider one gives distinguishable
   (Gruvbox, 0.173).
3. **Place hues on the wheel.** Fill the gaps your use needs: code needs red,
   orange, yellow, green, cyan, blue and purple to be told apart.
4. **Check them in the Editor scene.** Colours that look fine as swatches can
   blend together in code.

## Ramps

A **ramp** is one hue at many lightness steps, like M3's tonal palettes and
Flexoki's 50–950 scales. The **Ramp** view generates one:

- pick a hue (and a chroma policy: fixed, or "as much as the gamut allows");
- get tones from 0 to 100, with chroma clamped to `max_chroma` at each step so
  every swatch is displayable;
- click a tone to assign it to a primitive. It's one undo step.

Use ramps for:

- **Tinted neutrals.** A ramp at your neutral hue with very low chroma gives you
  `bg`, `surface`, `overlay`, `border` and the text ladder from one decision.
- **Light mode.** Take the same hue, then use a darker stop for light mode
  (Flexoki: "light themes should use 600 … dark themes should use 400"; M3: tone
  40 on light, 80 on dark).

## Step 3: semantic roles

| Token | Default | Rule |
|---|---|---|
| `accent` | green | the one thing to click; one per view |
| `success` | green | done, passed, added |
| `warning` | orange | needs attention, not broken |
| `error` | red | broken, failed, removed |
| `info` | blue | neutral notice, links |

When `accent` and `success` are the same hue, "click here" and "it worked" look
alike. Decide whether that's a feature (calm, monochrome) or a bug.

## Step 4: syntax

Sixteen roles map to the hues. Choose them by *frequency × importance*: the most
common tokens (variables, punctuation) get quiet colours, and rare but important
ones (keywords, errors) get the loud ones. Comments should be `faint`, readable
but recessive.

## Light from dark

Don't invert. Mirror the *structure*:

- neutrals: rebuild the ladder from the light end, with the same tint;
- text: the same three roles, with contrast gated against the light bg;
- accents: the same hues, moved down the ramp until they pass on light (Flexoki
  400 → 600). Chroma often has to drop a little, because dark colours have less
  gamut room.

## Borrowing from other palettes

"Everforest with a touch of Gruvbox" is vague until you name *which property*
you're borrowing. Use the **Map** with references:

| Borrow from | Property | How |
|---|---|---|
| Everforest | the base: tinted slate room, cream text, low chroma | start from it |
| Gruvbox | warm, distinguishable accents | widen the L band; warm yellow and orange |
| Flexoki | inky depth, a material metaphor, ramp rules | a deeper `bg_dim`; ramps per hue |
| Material | one clean cool pair, modern crispness | a true blue (h ≈ 255) and purple |
| Catppuccin | pastel sweetness | raise L (not C) on one or two accents |

Borrow one property from each, not their colours. Copying hex from five palettes
gives you a palette with five temperatures.

## The slop default here

A palette generated from one seed with no edits, or twelve accents "just in
case". The first has no point of view; the second has no constraint.

## Exercises

[Exercise 6: the accent budget](exercises.md#6-the-accent-budget) and
[Exercise 7: ramps and light mode](exercises.md#7-ramps-and-light-mode).
