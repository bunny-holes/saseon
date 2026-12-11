# saseon for the web

The line language for pages built with [Tailwind CSS](https://tailwindcss.com) v4 and
[Skeleton](https://www.skeleton.dev) v5: the same colours, lines and cuts as the GPUI crate.

- `theme.css`: saseon's colour for Skeleton: the default scheme, `saseon`, set on the page with no `data-theme`.
- `themes/`: the schemes, one Skeleton theme each (seven roles of eleven OKLCH shades): `saseon` (orange on warm
  greys), `silseon` (blue on cool greys) and `gwangseon` (amber on ink and paper, dark first). Import one beside
  `theme.css` and take it with `data-theme`, on the page or on one box.
- `line.css`: the tokens (`--ground`, `--panel`, `--ink`, `--accent` …, also as Tailwind colours `bg-panel`,
  `text-ink` …), the base, `.cmd` buttons, `.field`, `.micro`, `.stock`, and the utilities `cut-tr-14` (and `tl`,
  `br`, `bl`), `hatch`, `cross`, `brackets`, `stack`.

```css
@import "tailwindcss";
@import "@skeletonlabs/skeleton";
@import "saseon/theme.css";
@import "saseon/themes/gwangseon.css"; /* only for another scheme */
@import "saseon/line.css";
```

```html
<html data-theme="gwangseon">
```

Install it from the repository, pinned to a release tag:

```sh
pnpm add -D "saseon@github:bunny-holes/saseon#v0.3.0&path:/web"
```

The page loads the fonts itself: Chakra Petch 600, Inter Tight 400 to 600, JetBrains Mono 400 and 500 (the files are in
`assets/fonts` of this repository, OFL-1.1).
