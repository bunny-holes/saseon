# saseon for the web

The line language for pages built with [Tailwind CSS](https://tailwindcss.com) v4 and
[Skeleton](https://www.skeleton.dev) v5: the same colours, lines and cuts as the GPUI crate.

- `theme.css`: saseon's palettes for Skeleton (primary, the orange; surface, warm greys).
- `line.css`: the tokens (`--ground`, `--panel`, `--ink`, `--accent` …, also as Tailwind colours `bg-panel`,
  `text-ink` …), the base, `.cmd` buttons, `.field`, `.micro`, `.stock`, and the utilities `cut-tr-14` (and `tl`,
  `br`, `bl`), `hatch`, `cross`, `brackets`, `stack`.

```css
@import "tailwindcss";
@import "@skeletonlabs/skeleton";
@import "saseon/theme.css";
@import "saseon/line.css";
```

Install it from the repository, pinned to a release tag:

```sh
pnpm add -D "saseon@github:bunny-holes/saseon#v0.2.0&path:/web"
```

The page loads the fonts itself: Chakra Petch 600, Inter Tight 400 to 600, JetBrains Mono 400 and 500 (the files are in
`assets/fonts` of this repository, OFL-1.1).
