# Preset provenance

Most curated schemes copy their hex values from
[`tinted-theming/schemes`](https://github.com/tinted-theming/schemes), directory
`base16/`, pinned at commit
`6f92e2d42f1ecff784a7a7b2e1dc9da00a97b8b6` (branch `spec-0.11`). Six are placed by
hand from the upstream project's own palette, which publishes tones base16 has no
slot for; the table names the file.

`tinted-theming/schemes` is MIT licensed, Copyright (c) 2022 Tinted Theming.
The repository carries no per-scheme licence field, so each row also names the
upstream project and its licence. Hex colour values are facts and are not
copyrightable; the attribution below is credit for the design and for the
maintenance of the scheme, not a claim of endorsement.

The engine maps each upstream scheme onto this project's token model. That
mapping is ours: which upstream slot feeds which hue, and, for the schemes read
from base16 files, an overlay and border derived from `base02`. A scheme that
does not define one of our nine hues repeats its nearest neighbour; it does not
invent a colour. See `crates/themr-engine/src/presets_data.rs` for the slot
tables and `presets.rs` for the six placed by hand.

| Preset | Upstream project | Licence | Upstream file |
|---|---|---|---|
| Gruvbox Dark | [morhetz/gruvbox](https://github.com/morhetz/gruvbox) | MIT/X11 (stated in README) | its own [`colors/gruvbox.vim`](https://github.com/morhetz/gruvbox/blob/master/colors/gruvbox.vim) |
| Everforest Dark | [sainnhe/everforest](https://github.com/sainnhe/everforest) | MIT | its own [`autoload/everforest.vim`](https://github.com/sainnhe/everforest/blob/master/autoload/everforest.vim), dark medium |
| Catppuccin Mocha | [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin) | MIT | [`catppuccin/palette`](https://github.com/catppuccin/palette/blob/main/palette.json) `palette.json` |
| Dracula | [dracula/dracula-theme](https://github.com/dracula/dracula-theme) | MIT | the [Dracula specification](https://draculatheme.com/spec) and [`dracula/xresources`](https://github.com/dracula/xresources) |
| Flexoki Dark | [kepano/flexoki](https://github.com/kepano/flexoki) | MIT | the palette tables in its own README |
| Flexoki Light | [kepano/flexoki](https://github.com/kepano/flexoki) | MIT | the palette tables in its own README |
| Wana Dark | [atalariq/wana](https://github.com/atalariq/wana), same author | MIT | `palette/wana-dark.json` at `a94af9e` ("Dune Dark"), copied unedited |
| Wana Light | [atalariq/wana](https://github.com/atalariq/wana), same author | MIT | `palette/wana-light.json` at `a94af9e` ("Sietch Light"), copied unedited |
| Nord | [nordtheme/nord](https://github.com/nordtheme/nord) | MIT | `nord.yaml` |
| Tokyo Night | [folke/tokyonight.nvim](https://github.com/folke/tokyonight.nvim) | Apache-2.0 | `tokyo-night-dark.yaml` |
| Tokyo Night Storm | [folke/tokyonight.nvim](https://github.com/folke/tokyonight.nvim) | Apache-2.0 | `tokyo-night-storm.yaml` |
| Tokyo Night Light | [folke/tokyonight.nvim](https://github.com/folke/tokyonight.nvim) | Apache-2.0 | `tokyo-night-light.yaml` |
| Kanagawa | [rebelot/kanagawa.nvim](https://github.com/rebelot/kanagawa.nvim) | MIT | `kanagawa.yaml` |
| Kanagawa Dragon | [rebelot/kanagawa.nvim](https://github.com/rebelot/kanagawa.nvim) | MIT | `kanagawa-dragon.yaml` |
| Nightfox | [EdenEast/nightfox.nvim](https://github.com/EdenEast/nightfox.nvim) | MIT | `nightfox.yaml` |
| Rosé Pine | [rose-pine/neovim](https://github.com/rose-pine/neovim) | MIT | `rose-pine.yaml` |
| Rosé Pine Dawn | [rose-pine/neovim](https://github.com/rose-pine/neovim) | MIT | `rose-pine-dawn.yaml` |
| One Dark | [navarasu/onedark.nvim](https://github.com/navarasu/onedark.nvim) | MIT | `onedark.yaml` |
| Solarized Dark | [altercation/solarized](https://github.com/altercation/solarized) | MIT | `solarized-dark.yaml` |
| Solarized Light | [altercation/solarized](https://github.com/altercation/solarized) | MIT | `solarized-light.yaml` |
| Ayu Mirage | [ayu-theme/ayu-colors](https://github.com/ayu-theme/ayu-colors) | MIT | `ayu-mirage.yaml` |
| Ayu Light | [ayu-theme/ayu-colors](https://github.com/ayu-theme/ayu-colors) | MIT | `ayu-light.yaml` |
| Oxocarbon Dark | [nyoom-engineering/oxocarbon.nvim](https://github.com/nyoom-engineering/oxocarbon.nvim) | MIT | `oxocarbon-dark.yaml` |
| Catppuccin Latte | [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin) | MIT | `catppuccin-latte.yaml` |
| Gruvbox Light | [morhetz/gruvbox](https://github.com/morhetz/gruvbox) | MIT/X11 (stated in README) | `gruvbox-light-medium.yaml` |
| Everforest Light | [sainnhe/everforest](https://github.com/sainnhe/everforest) | MIT | `everforest-light-medium.yaml` |
| Material | [ntpeters/base16-materialtheme-scheme](https://github.com/ntpeters/base16-materialtheme-scheme), after Mattia Astorino's Material Theme | MIT | `material.yaml` |
| Material Palenight | [ntpeters/base16-materialtheme-scheme](https://github.com/ntpeters/base16-materialtheme-scheme), after Mattia Astorino's Material Theme | MIT | `material-palenight.yaml` |

## Material 3 Baseline

Not from tinted-theming. The values are the dark scheme that Google's
[material-color-utilities](https://github.com/material-foundation/material-color-utilities)
(Apache-2.0, npm `@material/material-color-utilities` 0.3.0, source commit
`e7dd2e6b54aa20d9a820aa11598a020e04ff9aa1`) produces from the M3 baseline seed
`#6750A4`: `Scheme.dark(argbFromHex("#6750A4"))` plus the neutral tones 6, 17
and 22 from `CorePalette.of(seed).n1`. M3 defines UI roles (primary, secondary,
tertiary, error), not syntax hues, so each of our nine hues repeats the nearest
role instead of inventing one; `crates/themr-engine/src/presets.rs` names the
mapping. The accent points at `primary`.

## Notes on exclusions

- **Material Palenight** was first dropped because the draft attributed it to
  `marko-cerovac/material.nvim` (GPL-2.0). The tinted-theming file is authored by
  Nate Peterson and comes from `ntpeters/base16-materialtheme-scheme` (MIT), so it
  is bundled from that source. The original Material Theme by Mattia Astorino is
  now the commercial Vira theme; it is credited for the design, not redistributed.
- **Sonokai, Cyberdream, Melange, Poimandres, Bamboo, Kanso, Mellow** are popular
  but have no base16/base24 entry at the pinned commit; they are not bundled.
  Import your own base16 YAML instead.
- **Tokyo Night** is Apache-2.0. Keep this attribution if you redistribute the
  scheme values; the Apache licence notice lives in the upstream repository.
- **Monokai Pro** is not bundled: the available base16 file is unlabelled
  "Monokai" and the Pro palette is commercially licensed.

## Agent skills

`.agents/skills/` holds third-party guidance for coding agents. It is not part of
any build. `skills-lock.json` records the source commit of each.

| Skill | Upstream | Licence |
|---|---|---|
| `leptos` | [TerminalSkills/skills](https://github.com/TerminalSkills/skills) | Apache-2.0 |
| `rust-router` | [actionbook/rust-skills](https://github.com/actionbook/rust-skills) | MIT (stated in README; the repository has no licence file) |
| `rust-skills` | [leonardomso/rust-skills](https://github.com/leonardomso/rust-skills) | MIT |
