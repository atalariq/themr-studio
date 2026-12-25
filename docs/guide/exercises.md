# Exercises: crafting Wana

Do these in order. Each one changes Wana a little and leaves a note behind.
Keep a `NOTES.md` (or a Grimoire page) with one line per decision: *what you
chose, and why*. That page becomes Wana's guidelines.

Before you start, save the current palette as a custom preset ("Wana before") so
you can always compare against where you began.

## 1. Write the brief

*Chapter 0.* Write Wana's brief in three lines:

1. A metaphor (Flexoki has "ink on paper"; Wana means forest. What kind of
   forest, at what time of day?).
2. Three adjectives, **ranked** (Gruvbox: distinguishable > contrast enough >
   pleasant).
3. Where it lives: terminal, editor, portfolio, blog.

Done when: you can settle any later choice by pointing at a line in the brief.

## 2. Spot the slop

*Chapter 0b.* Ask any AI tool for "a modern developer portfolio". Mark every
item from the defaults table that appears. Then write Wana's "don't" list:
three things the system will never do.

Done when: the "don't" list is in your notes.

## 3. Pick your base

*Chapter 1, case studies.* Load **Everforest Dark**. Open the **Map**, then add
**Wana Dark** and **Gruvbox Dark** as references.

- Notice that today's Wana neutrals sit on Gruvbox's dots, not on
  Everforest's (`compare` says 7 of 24 slots are Gruvbox's, 0 are Everforest's).
- Decide: does Wana keep a neutral room with warm text (Gruvbox), or take
  Everforest's tinted slate? Write the reason down.

Done when: you've chosen the base for the neutrals and saved it as "Wana wip".

## 4. The neutral ladder

*Chapters 1 and 3.* Set `bg_dim`, `bg`, `surface`, `overlay` and `border`.

- Keep the steps even on the Map's neutral ladder.
- Adjacent ΔE ≥ 0.02 (Checks → neutral ladder).
- One tint for all five: the same h, C between 0.005 and 0.03.

Done when: the ladder passes and looks like one material.

## 5. Grade the room

*Chapter 2.* Choose the temperature split: cool room with warm text, warm room
with cool text, or same temperature. Try two versions as custom presets and
switch between them in the Editor and Docs scenes. Then turn night shift on.

Done when: you prefer one version for a reason that matches your brief.

## 6. The accent budget

*Chapter 3.* Set one chroma ceiling and one lightness band for the nine hues.
Then borrow **one property** each:

- from Gruvbox: warm, distinguishable yellow and orange;
- from Flexoki: a deeper `bg_dim` or the ink metaphor for `error`;
- from Material: one clean blue (h ≈ 255);
- from Catppuccin: one pastel by raising L, not C.

Check the Editor scene and the Checks panel after each change.

Done when: no accent sticks out on the Map unless you meant it to, and the
Checks panel is green.

## 7. Ramps and light mode

*Chapter 3, Material case study.* Open the **Ramp** view for each Wana hue.
Write your rule ("accent text: tone X on dark, tone Y on light"). Build Wana Light
by moving each hue down its ramp, not by inverting.

Done when: Wana Light passes Checks and feels like the same family.

## 8. A voice in type

*Chapter 4.* Pick a body face, a heading face and a mono. Set the scale, leading
and measure in the **Type** workspace. Read the Docs scene for five minutes.

Done when: Wana's typography is no longer the system default, and you can say why
each face was chosen.

## 9. Space and motion

*Chapter 5.* Review the spacing ramp and motion timings in Settings. Write which
step each context uses (list rows, card padding, section gap).

Done when: your notes have a density table.

## 10. The state matrix

*Chapter 6.* In the **Components** scene, use the Inspector to check the states
it shows against the table in chapter 6, then write the token for each missing
state (selected, loading, error, empty). Note any state where colour is the only
signal.

Done when: every state has a token and a non-colour cue.

## 11. Ship it

*Chapter 7.* Export base24 to `wana/schemes`, run `gen.py --check`, re-run the
logo recolour and do the 16px pass, then put DESIGN.md in the portfolio and blog
repos. Close FN-D9S8 and FN-4ADE yourself.

Done when: your terminal, editor and site share one signature.
