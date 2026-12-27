# 4. Typography

Most of what anyone sees on your blog or portfolio is text. Typography is where a
design system becomes a voice.

## The parts

| Setting | What it decides | Studio field |
|---|---|---|
| Faces | the voice: sans, serif, mono, display | Type → faces |
| Weights | emphasis levels; three is plenty | weights |
| Base size | body text size, usually 16–18px on screen | base |
| Scale | the ratio between heading sizes | scale |
| Leading | line height: tight (headings), body, loose | leading ×3 |
| Measure | line length in characters | measure |

## Pairing faces

Pair for **contrast in structure, harmony in proportion**:

- **Structure contrast.** A serif with a sans, or a geometric with a humanist. If
  two faces are only slightly different, it looks like a mistake.
- **Proportion harmony.** Similar x-height and overall width, so they sit
  together on a line.
- **Roles, not decoration.** One face for reading (body), one for structure
  (headings, UI), and a mono for code. A display face only for the largest text.
- **At most two families plus a mono.** Each extra family is weight to download
  and a decision to keep making.
- **Check the licence.** Prefer SIL Open Font License faces for anything you
  self-host.

## The scale

A modular scale multiplies the base by one ratio per step:

| Ratio | Name | 16px base → h1 at 4 steps |
|---|---|---|
| 1.125 | major second | 25.6px |
| 1.2 | minor third | 33.2px |
| 1.25 | major third | 39.1px |
| 1.333 | perfect fourth | 50.5px |
| 1.5 | perfect fifth | 81.0px |

Small ratios suit dense UI and dotfiles; large ratios suit editorial pages and
landing pages. A blog can use 1.25 for body pages and a larger ratio for the
home page title. Pick one main scale.

## Leading and measure

- **Measure.** Robert Bringhurst's *The Elements of Typographic Style* gives
  45–75 characters as satisfactory for a single column, with 66 widely regarded as
  ideal. The studio's default is 65.
- **Leading.** Body text around 1.4–1.6, headings tighter (1.1–1.25). Longer lines
  need more leading; dark mode often benefits from a touch more.

## Mono matters for you

Your terminal and editor are half the system. Choose the monospace face as
deliberately as the body face: check its italics, its ligatures (or lack of
them), and whether `0O`, `1lI` and `{}` are easy to tell apart.

## Wana today

Wana's foundations use Inter for text and Fira Code for code, a 1.25 scale, a
65-character measure and weights 400/500/700. Fira Code is a choice: it is the
face you read in the terminal and the editor all day. Inter is the default named
below, so it needs a written reason or a replacement. The body face is where
Wana can gain the most identity per minute spent.

## The slop default here

Inter for everything at 16/24 with weights 400 and 600, headings two sizes up,
lines running the full width of the screen.

## Exercise

[Exercise 8: a voice in type](exercises.md#8-a-voice-in-type).

## Sources

- Robert Bringhurst, *The Elements of Typographic Style*, section 2.1.2 (measure).
