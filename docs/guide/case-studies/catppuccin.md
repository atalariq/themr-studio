# Catppuccin (2021)

Catppuccin org · [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin) · MIT

## The brief

> Catppuccin is a community-driven pastel theme that aims to be the middle ground
> between low and high-contrast themes. It consists of 4 soothing warm flavors
> with 26 eye-candy colors each

The four flavours are Latte (light), Frappé, Macchiato and Mocha (darkest). The
repo also links a
[style guide](https://github.com/catppuccin/catppuccin/blob/main/docs/style-guide.md)
"for general use cases and guidelines".

## The decisions

1. **One structure, many flavours.** Every flavour has the same 26 names: 14
   accents (rosewater … lavender) and 12 neutrals (text, subtext 1/0, overlay
   2/1/0, surface 2/1/0, base, mantle, crust). Ports are written once against the
   names, and a flavour is just a different value table. That's a design-token
   system in practice, long before the word was popular in theming.
2. **A usage guide is part of the palette.** The style guide maps functions to
   names: "Background Pane → Base", "Secondary Panes → Crust, Mantle", "Surface
   Elements → Surface 0, 1, 2". It also says when to break the rules: "Legibility
   always comes first, so please use your own judgement."
3. **Pastel means high L, moderate C.** Mocha's accents sit at L 0.756–0.919 with
   a mean C of 0.098, the brightest set in these case studies. They read as soft
   because they're light, not because they're grey.
4. **Tinted neutrals.** Mocha's base is h 284 (violet) with C 0.030. The whole
   room has one colour cast.

## The numbers (Mocha)

| Role | L | C | h |
|---|---|---|---|
| bg (base) | 0.243 | 0.030 | 283.9 |
| text | 0.879 | 0.043 | 272.3 |
| red | 0.756 | 0.130 | 2.8 |
| peach (orange) | 0.824 | 0.101 | 52.6 |
| yellow | 0.919 | 0.070 | 86.5 |
| green | 0.858 | 0.109 | 142.7 |
| teal (cyan) | 0.858 | 0.079 | 182.7 |
| blue | 0.766 | 0.111 | 259.9 |
| pink (magenta) | 0.870 | 0.075 | 336.3 |

It's the only dark preset here with zero audit failures: text/bg is 11.34:1 and
muted/bg is 7.37:1.

## What Wana can borrow

- **Write the usage table.** Wana already has a slot map; add a one-page "which
  token for which job" table to Wana's README. The studio's
  [DESIGN.md export](../07-applying-it.md) is a first draft of it.
- **Pastel by lightness.** If you want a touch of Catppuccin's sweetness without
  its violet cast, raise L on one or two accents (pink, blue) rather than
  lowering C.

## What not to copy

- **26 names for a personal theme.** Catppuccin needs 14 accents because a
  community writes ports for hundreds of apps. Wana's nine hues are enough;
  every extra name is a decision you have to keep making.
- **A strongly tinted base** (C 0.030) if Everforest is your base. Two casts
  (violet and green-slate) fight each other.

Sources: README and `docs/style-guide.md` of `catppuccin/catppuccin`. Quotes are
verbatim.
