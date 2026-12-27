# 7. Applying it: dotfiles, portfolio, blog

One system, three destinations. The studio exports interchange files; each
destination's own tooling turns them into configs.

## The exports

| Export | Holds | Goes to |
|---|---|---|
| native JSON | everything, lossless | your theme repo, as the source every other file is made from |
| base24 YAML | 24 colour slots | any base24 template: terminal, editor, file manager … |
| base16 YAML | 16 slots | any base16 template |
| DESIGN.md | palette, roles, type, spacing, motion, as prose and tables | the portfolio and blog repos, for humans and agents |
| PROMPT.md | the same system as an agent's work order | coding agents building pages |

## Dotfiles

Keep the native file as the source, and generate the rest from it:

```sh
# 1. In the studio: Export → native → download into your theme repo.
# 2. Check it, then write the interchange files. `audit` exits 1 on a failure.
themr audit --native wana-dark.json &&
themr export --native wana-dark.json --target base24 > wana-dark.base24.yaml
```

Exports are deterministic, so a changed file in `git diff` always means a changed
palette. The dotfiles consume the generated files; no colour is typed by hand
there.

With [tinty](https://github.com/tinted-theming/tinty), put the file in its
`custom-schemes` folder, under the scheme system, and name it after the `name:`
inside it: lower case, spaces as dashes, nothing else before `.yaml`. A palette
named "Wana Dusk":

```sh
schemes="$(tinty config --data-dir-path)/custom-schemes/base24"
mkdir -p "$schemes" && cp wana-dusk-dark.base24.yaml "$schemes/wana-dusk.yaml"
tinty apply base24-wana-dusk
```

Under the downloaded name, tinty finds the scheme but no theme for it. A name
that tinty already ships, such as "Nord", is refused; rename the palette first.

## Logo

Recolour the logo from the final tokens, with a script if you have more than one
file, then check it at 16px. At favicon size only L contrast survives, so check
the mark against both `bg` values.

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
