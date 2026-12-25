# 2. Colour grading: giving a palette a mood

Film colourists change how a scene *feels* without changing what's in it. The
same tools work on a palette, because a theme is a scene that you look at for
eight hours a day.

## Lift, gamma, gain → neutrals

Grading software (DaVinci Resolve and others) splits an image into three tonal
bands and lets you push each one toward a hue:

| Grading band | Controls | Palette equivalent |
|---|---|---|
| **Lift** (shadows) | the darkest tones | `bg`, `bg_dim`: the room |
| **Gamma** (midtones) | the middle | `surface`, `overlay`, `border`, `faint`, `muted` |
| **Gain** (highlights) | the brightest tones | `text` and the light end of accents |

"Push lift toward blue" in grading means "give the darkest neutrals a small blue
chroma" here. You'll rarely need more than **C 0.005–0.03** on a neutral: Everforest
uses 0.015, Catppuccin Mocha 0.030, and above that the room starts to look
coloured instead of tinted.

## Temperature

Hues sort roughly into warm (h ≈ 20–100: reds, oranges, yellows) and cool (h ≈
160–300: teals, blues, violets). Temperature in a palette is set by:

1. **The neutral tint.** It sets the room's temperature. This has the biggest
   effect because it covers most of the screen.
2. **The text tint.** It's the second largest area. Cream text (h ≈ 85–95, C ≈
   0.04) warms everything; blue-white text cools it.
3. **The accent balance.** How many accents sit on each side of the wheel, and how
   loud they are.

## Split toning: warm against cool

A classic grade puts cool shadows under warm highlights (the "teal and orange"
look is the loud version). Everforest does a quiet version: its background is
slate (h 240), its text is cream (h 86). Opposite temperatures in the two largest
areas create depth without any extra colour. Same-temperature neutrals and text
(Catppuccin's violet on violet) feel unified instead, and can feel flat if the
chroma is low.

## Contrast as mood

- **Low lightness contrast with intact hue contrast** feels calm and paper-like
  (Solarized's "selective contrast").
- **Deep background with bright text** feels crisp and technical (Flexoki,
  Material).
- **Lifted background** feels soft and matte (Everforest's 0.324).

## Saturation as loudness

Chroma is volume. One palette-wide ceiling keeps everything at the same loudness.
Raise one hue above it and that hue becomes the shout: use that deliberately for
`error` or `accent`, never by accident.

## Night and screens

Everforest was designed to work "with redshift and f.lux", tools that warm the
screen at night. If you use night shift, a palette that leans warm in daylight
turns orange after sunset. Check Wana with night shift on.

## The slop default here

Neutral greys at C 0 with one saturated brand colour. It's not wrong; it's just
not graded. Nothing about the room says anything.

## Exercise

[Exercise 5: grade the room](exercises.md#5-grade-the-room).
