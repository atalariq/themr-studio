# 0b. Design systems against AI slop

## What "slop" means here

AI-generated UI often looks finished and still feels like nobody made it.
Nothing is broken; nothing is decided. The cause is simple. When a model gets a
request with no constraints, it fills every open choice with the most common
choice in its training data. Average every landing page on the internet and you
get the same landing page.

A design system is the strongest antidote, because it removes open choices
*before* the model sees the request.

## Recognisable defaults

Treat this as a field guide, not a measurement. Each item is fine on its own;
slop is when several appear together and none of them were chosen.

| Area | The default | Why it shows up |
|---|---|---|
| Colour | indigo/violet primary (Tailwind's `indigo-500` is `#6366f1`), purple-to-blue gradients | the framework default, repeated in countless examples |
| Colour | pure grey neutrals with one saturated accent | no tinting decision was made |
| Type | Inter or the system font for everything, 16/24, weights 400 and 600 | the safest choice, so it is chosen every time |
| Shape | `rounded-2xl` on every surface, soft drop shadows | the component library default |
| Layout | centred hero, headline, subline, two buttons, then a three-card feature grid | the most common landing page structure |
| Surfaces | glassmorphism, blurred blobs, gradient borders | "make it modern" with no further brief |
| Content | emoji bullets, "Lightning fast ⚡", "Seamless", "Supercharge" | filler copy for slots that had no real content |
| Components | a card for everything, every list item the same weight | no hierarchy decision was made |
| States | hover only; no focus-visible, empty, loading or error states | the happy path is all a prompt describes |

The same thing happens in prose; see the `prose-edit` skill for that side.

## Why a design system prevents it

| Slop cause | System countermeasure |
|---|---|
| open colour choice | a fixed token set; nothing outside it is allowed |
| open type choice | a named pairing, scale, leading and measure |
| no hierarchy | semantic tokens: one `accent` per view, `muted` for metadata |
| missing states | a component state matrix ([chapter 6](06-components.md)) that every component must fill |
| generic copy | real content in the previews; no lorem ipsum, no placeholder emoji |
| "make it modern" | a written brief with ranked adjectives ([exercise 1](exercises.md#1-write-the-brief)) |

## Anti-slop patterns

1. **Constrain the palette.** Nine hues, eight neutrals, five semantic roles.
   An agent can only use what exists.
2. **Make one opinionated choice per foundation.** A tinted neutral, an
   unexpected but deliberate accent hue, a type pairing with a point of view. One
   strong decision per layer is enough to stop the drift toward the average.
3. **Name tokens by role, not by look.** `accent` and `error`, never
   `purple-500`. A role tells an agent *when* to use it.
4. **Write the "don't" list.** Guidelines need prohibitions: "no gradients", "no
   shadows deeper than one step", "no emoji in UI copy".
5. **Ship real content early.** Your real name, real projects, real post titles.
   Placeholder content invites placeholder design.
6. **Hand the system to the agent as a file.** The studio's DESIGN.md and
   PROMPT.md exports exist for exactly this. Put them in the repo and point the
   agent at them ([chapter 7](07-applying-it.md)).
7. **Review against the system, not against taste.** Is every colour a token? Is
   every size on the scale? Does every component have its states?

## Review checklist

Use this on any generated screen before you accept it:

- [ ] Every colour is a token from the palette. No stray hex values.
- [ ] Exactly one `accent` action per view.
- [ ] Type sizes come from the scale; body text respects the measure.
- [ ] Spacing values come from the ramp.
- [ ] Focus-visible, disabled, empty, loading and error states exist.
- [ ] No default-library radius or shadow that the system didn't choose.
- [ ] Copy is real content, not filler or emoji decoration.
- [ ] It's recognisably *yours*: would someone who knows your terminal know
      this page is yours too?

## The slop default here

Asking an agent to "make it look professional and modern". That sentence
contains no decisions, so the agent supplies the average ones.

## Exercise

[Exercise 2: spot the slop](exercises.md#2-spot-the-slop).
