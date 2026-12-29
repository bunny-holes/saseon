# saseon for the web

The line language for pages built with [Tailwind CSS](https://tailwindcss.com) v4 and
[Skeleton](https://www.skeleton.dev) v5: the same colours, lines and cuts as the GPUI crate.

- `theme.css`: saseon's colour for Skeleton: the default scheme, `saseon`, set on the page with no `data-theme`.
- `themes/`: the schemes, one Skeleton theme each (seven roles of eleven OKLCH shades): `saseon` (apricot on white and warm paper), `jikseon`, `gokseon` and `neungseon` (the same with an orange, a coral or a green signal), `silseon` (blue on cool greys) and `gwangseon` (amber on ink and paper, dark first). Import one beside
  `theme.css` and take it with `data-theme`, on the page or on one box.
- `line.css`: the tokens (`--ground`, `--panel`, `--ink`, `--accent` …, also as Tailwind colours `bg-panel`,
  `text-ink` …), the base, `.cmd` buttons, `.field`, `.micro`, `.stock`, the steps of form
  (`--cut-*`, `--lift-*`, `--stroke-*`, `--pace-*`, `--fade-*`), and the utilities `cut-tr-row` (`key`, `row`, `plate`, `window` or a
  number of pixels; and `tl`, `br`, `bl`), `lift-float` and `lift-dialog` (the shadow of what floats), `hatch`, `dots-6` (the field of dots nothing stands in, 6px to half a step), `cross`, `brackets`, `stack`.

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

Install it from npm:

```sh
npm i -D saseon@0.7
```

(or `vp add -D saseon@0.7`, `pnpm add -D saseon@0.7`). It needs Tailwind CSS v4 and Skeleton v5 beside it.

## A page a server writes

A page that a server writes needs neither Tailwind nor Skeleton, and nothing is built for it. `page.css` has the parts such a
page is made of (the frame with its menu, commands and fields, cards, lists, tables, tabs, notices, code, a diff, a log, bars and
lines) as plain CSS over the same tokens, each a class named at the top of the file. `page.js` has what those parts do beyond links
and forms, as functions a page calls with words in its own language; a page works without it.

The crate `saseon-web`, in this folder, holds them compiled in: `stylesheet(Scheme::Saseon, "/fonts/")` is one stylesheet of a scheme,
the tokens and the parts, `SCRIPT` the module and `FONTS` the fonts. A server serves them under addresses of its own.

```sh
cargo run -p saseon-web --example page > page.html # a page with every part on it
```

It is not on crates.io: its fonts are the files of `assets/fonts`.

## A scheme of your own

A scheme is one Skeleton theme: seven roles (`primary`, `secondary`, `tertiary`, `success`, `warning`, `error`,
`surface`), each eleven OKLCH shades from 50 to 950 with the colour text takes on each. Copy one of `themes/` under a
name of your own, change the numbers, import it after `theme.css`, and take it with `data-theme`:

```css
/* mine.css */
[data-theme="mine"] {
  --color-primary-50: oklch(0.97 0.02 160);
  /* … every shade 50 to 950, and --color-primary-contrast-dark, -light and -50 to -950 … */
  --color-primary-500: oklch(0.65 0.15 160);
  /* … the same for secondary, tertiary, success, warning, error and surface … */
}
```

```css
@import "saseon/theme.css";
@import "./mine.css";
@import "saseon/line.css";
```

```html
<html data-theme="mine">
```

`line.css` pairs the tokens from the roles as the GPUI crate's `Theme::new` does (`--panel` from surface 50 in light and
900 in dark, `--accent` from primary 500 and 400, and so on), so a page needs nothing else: the light and the dark look both follow.
To keep a scheme the same in an app, give the GPUI crate the same numbers as a `Scheme` (`saseon::theme::Scheme::new`),
and check its contrast with `saseon::test::pairs`.

A line of text takes a step, which is its font, size, line and weight: `step-sign` the name of a place, `step-figure` a
measure, `step-name`, `step-heading` and `step-banner` the name of a thing, `step-small`, `step-label`, `step-body`,
`step-strong`, `step-lead` and `step-title` a sentence, `step-mono` and `step-value` a fact. They are the GPUI crate's
`Step`.

`line.css` brings saseon's own lettering, Saseon Stencil 700 (`fonts/`, OFL-1.1), which is nowhere else. The page loads
the other fonts itself: Chakra Petch 600, Inter Tight 400 to 600, JetBrains Mono 400 and 500 (the files are in
`assets/fonts` of this repository, OFL-1.1).
