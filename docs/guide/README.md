# Build your own design system

A course in making a visual system by hand: colour, type, space, motion and
components. The running project is **Wana**, a personal theme that has to work in
a terminal, an editor, a portfolio and a blog. Every chapter explains one idea,
names the AI-slop default for that idea, and ends with an exercise you do in
themr studio.

The studio checks your numbers. It doesn't make your choices. That's
deliberate: the point is that the result is yours.

## Learning path

| # | Chapter | You will be able to | Studio tools |
|---|---|---|---|
| 0 | [What a design system is](00-introduction.md) | explain how a system relates to UI, UX and product design, and when you need one | — |
| 0b | [Design systems against AI slop](00b-ai-slop.md) | recognise generated-UI defaults and build the constraints that prevent them | Checks |
| 1 | [Colour theory](01-color-theory.md) | read any colour as L, C and h; reason about contrast and gamut | Map, Checks |
| 2 | [Colour grading](02-color-grading.md) | give a palette a mood with temperature and tint, the way a colourist does | Map, Token editor |
| 3 | [Building a palette](03-building-a-palette.md) | design neutrals, accents and roles; derive light from dark | Ramp, Map, Checks |
| 4 | [Typography](04-typography.md) | pair faces, set a scale, leading and measure | Type |
| 5 | [Spacing and motion](05-spacing-motion.md) | choose a spacing ramp and motion timings | Settings |
| 6 | [Components](06-components.md) | turn tokens into components with a full state matrix | Components scene, Inspector |
| 7 | [Applying it](07-applying-it.md) | ship the system to dotfiles, a portfolio and a blog | Export |
| — | [Case studies](case-studies/README.md) | see how Solarized, Gruvbox, Everforest, Flexoki, Catppuccin and Material were made | Map overlay |
| — | [Exercises](exercises.md) | do all of the above on Wana, in order | everything |

Read the case studies alongside chapters 1 to 3. They are the worked examples.

## How to use the studio while reading

```sh
nix develop
cd crates/themr-studio && trunk serve    # http://127.0.0.1:5173
cargo run -q -p themr-cli -- show "Everforest Dark" --json
```

The **Lessons** section of the Guide dialog mirrors this path and keeps a checklist
of the exercises in your browser.
