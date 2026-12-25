# 7. Applying it: dotfiles, portfolio, blog

One system, three destinations. The studio exports interchange files; each
destination's own tooling turns them into configs.

## The exports

| Export | Holds | Goes to |
|---|---|---|
| native JSON | everything, lossless | your own archive; re-import later |
| base24 YAML | 24 colour slots (+ Wana's slot map) | `wana/schemes/` → `gen.py` → terminal, editor, yazi … |
| base16 YAML | 16 slots | any base16 template |
| DESIGN.md | palette, roles, type, spacing, motion, as prose and tables | the portfolio and blog repos, for humans and agents |
| PROMPT.md | the same system as an agent's work order | coding agents building pages |

## Dotfiles

```sh
# 1. In the studio: Export → base24 → download.
# 2. Copy into the wana repo and regenerate every target.
cp ~/Downloads/wana-dark.base24.yaml ~/path/to/wana/schemes/wana-dark.yaml
cd ~/path/to/wana && uv run --with pyyaml python3 tools/gen.py && \
  uv run --with pyyaml python3 tools/gen.py --check
```

The Wana slot map makes the round trip byte-exact: export, import, export gives
the same file. The dotfiles repo consumes the generated themes; no colour is
typed by hand there.

## Logo

The logo candidates in `fn/logo` are recoloured from the final tokens by
`logo/recolor.py`. After the palette is final, re-run it, then do the 16px pass
in Inkscape. At favicon size only L contrast survives, so check the mark against
both `bg` values.

## Portfolio and blog

1. Put `DESIGN.md` in each repo root (and `PROMPT.md` if agents build pages).
2. Turn the tokens into CSS custom properties once, by hand or with a small
   script. The studio deliberately doesn't emit CSS:
   ```css
   :root { --bg: oklch(…); --text: oklch(…); --accent: oklch(…); --space-4: 16px; }
   @media (prefers-color-scheme: light) { :root { --bg: oklch(…); … } }
   ```
3. Build the ten components from [chapter 6](06-components.md) against those
   properties.
4. Review generated pages with the [anti-slop checklist](00b-ai-slop.md#review-checklist).

## Keeping agents on-system

Point the agent at the files instead of describing taste:

> Build the post layout. Follow DESIGN.md exactly: only its tokens, its type
> scale and its spacing ramp. Every interactive element needs the full state
> matrix. Do not add colours, fonts, shadows or gradients that DESIGN.md doesn't
> define.

## One signature everywhere

The test of the system is recognition. Someone who has seen your terminal in a
screenshot should recognise your blog, and the other way round. The same
background tint, the same accent and the same mono face in both places do most of
that work.

## Exercise

[Exercise 11: ship it](exercises.md#11-ship-it).
