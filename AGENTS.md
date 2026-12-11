# saseon

A line language for GPUI, taken out of Burrow (bunny-holes/burrow, `crates/burrow-ui/src/shared`) on 2026-12-11 so other
apps can use it. Burrow is its first user and the reference for how it looks.

- Nothing here knows what an app is about: no business words in names, fields, types or default text. An app's own parts
  (Burrow's logo, for one) stay in the app.
- Colours are made only in `src/theme.rs`. Every other file reads `Theme` tokens.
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
- `site/` is the homepage (saseon.xiyo.dev), drawn in the same tokens as `src/theme.rs`. A change of tokens, fonts or
  icons is made on the page too. `scripts/site.sh deploy` builds and sends it, with Burrow's draft at `/draft/`.
- A change is done when `scripts/check.sh` passes. A release is a tag `vX.Y.Z`; Burrow pins the tag.
