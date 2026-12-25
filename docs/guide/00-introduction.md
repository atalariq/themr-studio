# 0. What a design system is

## A working definition

A design system is **a set of decisions, written down so they can be reused**,
plus the parts built from those decisions. It has layers, and each one is built
from the layer below:

| Layer | What it holds | In Wana |
|---|---|---|
| Principles | the brief: what the system is for and how it should feel | "a forest at dusk: calm, warm, legible" |
| Foundations | colour, type, space, motion, shape | the palette, the type scale, the 4/8 spacing ramp |
| Tokens | named values that carry a meaning | `bg`, `text`, `accent`, `error`, `space-4` |
| Components | reusable parts made from tokens | button, input, card, status line, prompt |
| Patterns | recurring arrangements of components | a settings page, an article layout, an empty state |
| Guidelines | when to use what, and why | "accent marks one action per view" |

Brad Frost's *Atomic Design* gives the same climb in chemistry terms: atomic
design is "a methodology composed of five distinct stages working together to
create interface design systems in a more deliberate and hierarchical manner",
namely atoms, molecules, organisms, templates and pages. Atoms are "basic HTML
elements like form labels, inputs, buttons, and others that can't be broken down
any further". Tokens sit one level below his atoms: they're the properties
atoms are made of.

Nathan Curtis summed up the operating model in an essay title: *A design system
isn't a project. It's a product, serving products.* It has users (you, your
agents, your future self), versions, and a changelog.

## How it relates to UI, UX and product design

These words get blurred, so here is how this guide uses them:

- **Product design** decides *what* to build and *why*: the problem, who has it,
  and what success looks like. For a personal brand, the "product" is how people
  perceive you and your work.
- **UX design** decides *how it works*: flows, information architecture,
  feedback, and what happens when something goes wrong.
- **UI design** decides *how it looks and feels* on screen: layout, hierarchy,
  colour, type.
- **A design system** sits underneath UI and UX. It's the shared vocabulary that
  makes each new UI decision cheap and consistent. It doesn't replace design
  work; it removes the *repeated* design work.

A rough rule: product design picks the destination, UX draws the route, UI paints
the road, and the design system is the road-building kit.

## Why it matters

1. **Consistency people can feel.** The same blue means "link" everywhere. Users
   learn your interface once.
2. **Speed.** You decide what a button looks like once, not on every page. The
   hundredth screen is faster to make than the first.
3. **Accessibility by default.** If `text/bg` is checked at the token level,
   every screen built from those tokens inherits the pass.
4. **Identity.** A system is the difference between "a nice website" and "*your*
   website". The same tokens running your terminal, editor, portfolio and blog are
   a recognisable signature. That's personal branding you don't have to explain.
5. **A shared language.** With collaborators, and now with AI agents. A token
   name is an instruction that can't be misread. See
   [chapter 0b](00b-ai-slop.md).

## When it's overkill

- **A one-off page** with nothing to stay consistent with.
- **Before you know what you're building.** A system distils decisions you've
  already made several times. Don't invent 40 tokens on day one.
- **When it becomes the work.** If you're polishing the system instead of
  shipping the blog, stop. Wana needs to be good enough to use, then it improves
  through use.

For one person, the right size is small: one palette (light and dark), one type
pairing, one spacing ramp, about ten components, and one page of guidelines.

## The slop default here

A "design system" that is really a component library someone else made, used
without changing a single decision. The parts are fine, but none of the decisions
are yours, so the result looks like everyone else's.

## Exercise

[Exercise 1: write the brief](exercises.md#1-write-the-brief).

## Sources

- Brad Frost, *Atomic Design*, chapter 2,
  [atomicdesign.bradfrost.com/chapter-2](https://atomicdesign.bradfrost.com/chapter-2/).
  Quotes are verbatim.
- Nathan Curtis, "A design system isn't a project. It's a product, serving
  products.", EightShapes on Medium, 2015 (quoted by title).
