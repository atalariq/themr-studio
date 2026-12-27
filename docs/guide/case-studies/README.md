# Case studies: how real themes were made

Six palettes, read the same way: what the author set out to do, which decisions
made it feel like itself, and what the numbers say. Read them in this order; each
one borrows from the one before.

| Page | Year | The one idea worth stealing |
|---|---|---|
| [Solarized](solarized.md) | 2011 | Lightness is the structure; hue is decoration on top of it |
| [Gruvbox](gruvbox.md) | 2012 | Warm, distinguishable accents beat perceptual evenness |
| [Everforest](everforest.md) | 2020 | Lower chroma, tinted neutrals: the same skeleton, softer |
| [Flexoki](flexoki.md) | 2023 | A material metaphor (ink on paper) decides every edge case |
| [Catppuccin](catppuccin.md) | 2021 | One structure, four flavours, and a written usage guide |
| [Material](material.md) | 2014/2021 | Tonal ramps and roles: a colour is a *tone* on a *ramp* |

```
Solarized ──► Gruvbox ──► gruvbox-material ──► Everforest
     └──────► Flexoki (Oklab instead of CIELAB)
Material Design ──► gruvbox-material ("Inspirations")
```

The arrows are the authors' own statements, quoted on each page.

## How the numbers were measured

Every table comes from the built-in presets, so you can reproduce it:

```sh
cargo run -q -p themr-cli -- show "Everforest Dark" --json   # OKLCH per primitive
cargo run -q -p themr-cli -- audit --preset "Everforest Dark" # contrast with floors
cargo run -q -p themr-cli -- compare "Wana Dark" "Gruvbox Dark"
```

L is OKLCH lightness (0 to 1), C is chroma (0 to about 0.32 in sRGB), h is hue in
degrees. The presets are this project's *reading* of each upstream palette
(see `LICENSES.md`), so a hue name such as "blue" is our slot assignment, not the
author's word.

## Side by side (dark variants)

| Palette | bg L | bg C | bg h | text/bg | accent L range | mean accent C |
|---|---|---|---|---|---|---|
| Solarized Dark | 0.267 | 0.049 | 219.8 | 5.61:1 | 0.581–0.654 | 0.156 |
| Gruvbox Dark | 0.277 | 0.000 | — | 10.75:1 | 0.622–0.832 | 0.137 |
| Everforest Dark | 0.324 | 0.015 | 240.4 | 7.38:1 | 0.709–0.808 | 0.093 |
| Flexoki Dark | 0.170 | 0.002 | — | 11.98:1 | 0.597–0.735 | 0.136 |
| Catppuccin Mocha | 0.243 | 0.030 | 283.9 | 11.34:1 | 0.756–0.919 | 0.098 |
| Material | 0.309 | 0.019 | 229.8 | 12.77:1 | 0.685–0.884 | 0.139 |
| Material 3 Baseline | 0.225 | 0.006 | 301.1 | 13.29:1 | 0.829–0.838 | 0.068 |
| **Wana Dark (today)** | 0.285 | 0.014 | 225.0 | 9.79:1 | 0.660–0.830 | 0.095 |

The accent columns cover all nine hues, `brown` included.

Read the table like this:

- **bg L** sets how heavy the room feels. Flexoki's 0.170 is ink-black, and
  Everforest's 0.324 is a dim forest floor.
- **bg C and h** say whether the neutral is tinted. Solarized's teal (h 220, C
  0.049) is a strong tint. Everforest's blue-grey is a light one. Gruvbox and
  Flexoki are close to pure grey, so their warmth comes from the text and
  accents, not from the background.
- **accent L range** is how even the accents are. Solarized keeps them all
  within 0.074 of each other, which is its signature. Gruvbox lets yellow climb
  to 0.832 because "easily distinguishable" mattered more than evenness.
- **mean C** is the "loudness" knob. Everforest at 0.093 is the quietest
  of the editor themes, and Solarized at 0.156 is the loudest. Material 3 is
  lower still because its hues are UI roles, not syntax colours.

> **Wana today.** `compare` reports that Wana Dark shares no base24 slot with
> Gruvbox Dark or Everforest Dark, but the table shows the relation: Everforest's
> cool, lightly tinted background and quiet accents, a step darker, with more
> contrast on the text. [Exercise 3](../exercises.md#3-pick-your-base) tests that
> choice.
