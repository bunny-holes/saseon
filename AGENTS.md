# saseon

A line language for GPUI, taken out of Burrow (bunny-holes/burrow, `crates/burrow-ui/src/shared`) on 2026-12-11 so other
apps can use it. Burrow is its first user and the reference for how it looks.

- Nothing here knows what an app is about: no business words in names, fields, types or default text. An app's own parts
  (Burrow's logo, for one) stay in the app.
- Colours are made only in `src/theme.rs`. Every other file reads `Theme` tokens. Colour is Skeleton's colour system as it
  is: a `Scheme` is seven roles (primary, secondary, tertiary, success, warning, error, surface) of eleven OKLCH shades
  with their contrast colours, and light and dark are two pairings of one scheme, not two schemes. The built-in schemes
  are few and named after lines (`saseon`, the default; `silseon`; `gwangseon`), never after an app.
- The look follows the Svelte draft in Burrow's `design/`. A change of look is compared side by side there
  (`node scripts/ui-compare.mjs` in Burrow) before it is tagged.
- GPUI is pinned exactly (`=0.3.0`), the same release as Burrow. Bump both together; never add `gpui-pre` or gpui-kit.
- A View draws from plain values and callbacks, builder style, and has a test that renders each of its states.
- Every public item is documented (`missing_docs`). Smallest visibility that works.
- Clean code as in Burrow's `AGENTS.md`: no `unwrap` outside tests, `expect("…")` says why it cannot fail, silence a lint
  only with `#[expect(lint, reason = "…")]`, `#![forbid(unsafe_code)]`.
- No code for a later need: a part comes here when an app uses it.
- MIT OR Apache-2.0; fonts OFL-1.1. Never copy GPL code here, Burrow's included: a part moves from Burrow only when its
  owner says so.
- `web/` is the line language for Tailwind v4 and Skeleton v5 (`theme.css`, `line.css`), moved from Burrow's draft on
  2026-12-11 with its owner's leave; the draft now uses it. Its schemes (`web/themes/`) are the `Scheme`s of
  `src/theme.rs` in the same OKLCH numbers: a change of colour is made in both, and a test there fails when they differ. A change here changes the draft, so it is compared there too.
- `gallery/` is an app of its own (not published): every part in one window, on macOS, Windows, Linux, iOS and the web.
  When the look changes, retake its pictures with the scripts `scripts/shots.sh` lists.
- `site/` is the homepage (saseon.xiyo.dev): SvelteKit, Tailwind and Skeleton on vite-plus, the stack of Burrow's draft,
  drawn with `web/`; colours come from the tokens, never written in a page. It reads `src/theme.rs`, the palettes and pairs of
  `web/`, the icons, the fonts and the gallery's code when it is built and stops on a name it cannot find. It is prerendered and sends no
  script. `scripts/site.sh deploy` builds and sends it, with Burrow's draft at `/draft/` and the gallery at `/gallery/`.
- A change is done when `scripts/check.sh` passes (the crate, the gallery and the site). It starts from an issue and
  reaches `main` through a pull request, never pushed to `main` itself. What an app or a page sees is written in
  `CHANGELOG.md` under Unreleased in the same pull request: a break says so in bold, with how to move. A change of look
  carries pictures of before and after in its pull request (a video when it moves), and says what stayed the same and
  how that was checked. They are uploaded to the pull request itself (`gh pr edit --attach`), never kept in the
  repository or in a branch of it.
- A release is a commit that moves Unreleased under the version and the date in `CHANGELOG.md` and sets the version in
  `Cargo.toml`, `web/package.json` and both READMEs. It reaches `main` through a pull request like any change; the tag
  `vX.Y.Z` is made on `main` once that is merged. Burrow follows `main`, in Cargo and in the draft's `package.json`, and
  its locks keep the commit; another app may pin a tag. So `main` is always ready for an app to take.
