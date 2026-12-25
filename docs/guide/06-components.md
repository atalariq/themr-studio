# 6. Components

A component is a decision made once: what a button *is*, in every state, built
only from tokens.

## Token tiers

```
primitive      green = oklch(0.77 0.09 126)
semantic       accent → green
component      button.primary.bg → accent
               button.primary.fg → bg
```

The component tier is optional for one person; the semantic tier is not. A
button that points at `accent` follows every palette change for free. A button
that holds a hex never does.

## Anatomy

Describe each component by its parts before styling it. A button has a container,
a label, an optional icon, and a focus ring. A text input has a label, a field, a
placeholder, helper text and an error message. Naming the parts tells you which
tokens each part needs.

## The state matrix

Every interactive component fills this table. Missing cells are where generated
UI usually breaks.

| State | Visual change | Token |
|---|---|---|
| default | — | `surface`, `text` |
| hover | slightly lifted | `overlay` |
| focus-visible | ring at 3:1 or better | `accent` (or `text` if accent is too faint) |
| active / pressed | slightly sunk | `bg_dim` |
| selected | persistent marker, not only colour | `accent` + an icon or weight |
| disabled | reduced contrast, no pointer | `faint` |
| loading | progress, keeps its size | `muted` |
| error | message plus colour | `error` |
| empty | explains what goes here | `muted` |

Two rules from WCAG worth keeping in the matrix: **don't signal state by colour
alone** (add an icon, text or weight), and **non-text indicators, such as focus
rings and borders, need 3:1**.

The studio's **Components** scene shows the default, hover, focus and disabled
states for the current palette, and the **Inspector** (hover any element) tells
you which token painted it. Selected, loading, error and empty are yours to add
when you build the components for real.

## Variants and restraint

- **Variants are a few deliberate options,** for example button = primary,
  secondary, ghost, danger. If a design needs a fifth variant, it usually has a
  hierarchy problem, not a component problem.
- **Size variants follow the type and spacing scales.** No one-off paddings.
- **Document by example.** One sentence for when to use it, one for when not
  to, and a screenshot of every state.

## The ten components a personal system needs

Button, link, text input, select/toggle, card (only where grouping helps), tag,
code block, callout (note/warning), navigation, and the terminal prompt/status
line for dotfiles.

## The slop default here

A card around every piece of content, hover styles without focus styles, and
disabled buttons that are just 50% opacity of the enabled one.

## Exercise

[Exercise 10: the state matrix](exercises.md#10-the-state-matrix).
