# Gruvbox (2012)

Pavel Pertsev (morhetz) · [morhetz/gruvbox](https://github.com/morhetz/gruvbox) · MIT/X11

## The brief

> gruvbox is heavily inspired by badwolf, jellybeans and solarized.
>
> Designed as a bright theme with pastel 'retro groove' colors and light/dark
> mode switching in the way of solarized. The main focus when developing gruvbox
> is to keep colors easily distinguishable, contrast enough and still pleasant
> for the eyes.

Three goals in one sentence, and they're ranked: *distinguishable*, then
*contrast enough*, then *pleasant*.

## The decisions

1. **Warmth lives in the text and accents, not the background.** The dark
   background `#282828` is a true grey (C 0.000). The cream text `#ebdbb2` (C
   0.057, h 89) and the orange and yellow accents carry the "retro" mood.
2. **Accents are uneven on purpose.** Yellow sits at L 0.832 and red at L 0.660.
   That's a 0.173 spread, more than double Solarized's 0.074, so every colour is
   easy to tell apart.
3. **Contrast as a setting.** The README points to a `contrast_dark` option
   (soft, medium, hard), which changes the background and nothing else. One
   palette serves three different tastes.
4. **Light/dark "in the way of solarized"**: the same accent families in both
   modes, with the neutrals swapped.

## The numbers

| Role | L | C | h |
|---|---|---|---|
| bg | 0.277 | 0.000 | — |
| text | 0.894 | 0.057 | 89.2 |
| red | 0.660 | 0.218 | 30.4 |
| orange | 0.731 | 0.182 | 51.7 |
| yellow | 0.832 | 0.159 | 83.0 |
| green | 0.765 | 0.158 | 110.8 |
| cyan (aqua) | 0.756 | 0.108 | 137.7 |
| blue | 0.693 | 0.042 | 169.8 |
| magenta | 0.705 | 0.098 | 2.2 |

Notice the "blue" at h 169.8 and C 0.042. Gruvbox's blue `#83a598` is really a
muted teal. Gruvbox has almost no true blue, and that absence is part of why it
feels warm. Text on the background reaches 10.75:1.

## What Wana can borrow

- **A neutral background with warm text.** It's the cheapest way to get warmth
  without making the whole screen look sepia.
- **Rank your goals.** Write Wana's brief as Gruvbox did, with three adjectives
  in order. When two choices conflict, the order decides.

## What not to copy

- **High-chroma red and orange** (C 0.218 and 0.182) sit next to Everforest's
  0.128 and 0.106. Combining them in one palette is how you get a theme where
  the errors shout and everything else whispers. Pick one loudness level.

Source: README of `morhetz/gruvbox`. Quotes are verbatim.
