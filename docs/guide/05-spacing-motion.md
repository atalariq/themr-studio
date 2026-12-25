# 5. Spacing and motion

## Spacing: a ramp, not a ruler

Space groups things, and the amount of space says how related they are. A
spacing ramp is a short list of allowed gaps:

```
Wana today:  4  8  12  16  24  40  64   (px)
```

- **Base unit.** 4 or 8px. Every value is a multiple, so things line up.
- **Grow faster at the top.** Small steps are for inside components; big jumps
  are for between sections. Equal steps (8, 16, 24, 32 …) make sections look as
  close as buttons.
- **Proximity rule.** Space inside a group < space between groups. If a label
  sits closer to the next field than to its own, the form lies.
- **Seven steps is enough.** If you need a value that isn't on the ramp, change
  the layout rather than the ramp.

The studio's Settings sheet edits the seven steps; every preview uses them.

## Density

The same ramp can feel dense or airy depending on which steps you use for what.
Dotfiles (status bars, prompts) want the bottom of the ramp; a blog article wants
the top. Write down which step each context uses: "list rows: 8; card padding:
16; section gap: 64".

## Motion: timing and easing

| Token | Typical | Use |
|---|---|---|
| fast | 100–150ms | hover, toggles, small state changes |
| base | 200–300ms | dialogs, panels, page-level changes |
| easing | ease-out to enter, ease-in to leave | how motion starts and stops |

Motion explains change: where something came from and where it went. If an
animation doesn't explain anything, remove it.

**Reduced motion is part of the system.** Respect `prefers-reduced-motion`:
replace movement with an instant change or a short fade. The studio's previews
already switch off their transitions when reduced motion is on.

## The slop default here

Arbitrary padding (`p-5` here, `p-7` there), everything centred with equal gaps,
and fade-and-slide-up on every element as it scrolls in.

## Exercise

[Exercise 9: space and motion](exercises.md#9-space-and-motion).
