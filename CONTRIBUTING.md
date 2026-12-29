# Contributing to saseon

Thank you for looking. saseon is a line language for GPUI and the web; [saseon.xiyo.dev](https://saseon.xiyo.dev) shows
every part.

## How a change comes in

A change starts from an issue and reaches `main` through a pull request; nothing is pushed to `main` itself. Say in the
issue what you need and which app needs it: a new part comes when it is on the roadmap or someone asks for it.

## The rules a change keeps

`AGENTS.md` holds them in full. In short:

- Colours are made only in `saseon::theme`; every other file reads `Theme` tokens. No colour is written in a page of the
  site either.
- A part takes GPUI Kit's name, place and builder shape when Kit has one. Code taken from GPUI Kit goes in `kit/`
  (Apache-2.0) with a header saying where it came from and what changed. Never copy GPL code, Zed's `ui` crate included.
- Every public item is documented. No `unwrap` outside tests; `expect("…")` says why it cannot fail; a lint is silenced
  only with `#[expect(lint, reason = "…")]`. `unsafe` lives in `os/` alone, each with its reason.
- A view has a test that renders each of its states and keeps, for each, its accessibility tree, its boxes and its
  scene (`saseon::test`, insta snapshots). A change of look is reviewed as the diff of those snapshots, with the contrast
  table; a pair under its contrast fails.
- The site's words are written in both `site/messages/en.json` and `ko.json`.
- What an app or a page sees is written in `CHANGELOG.md` under Unreleased; a breaking change says so in bold, with how to
  move.

## Checking

```sh
cargo xtask check    # Clippy on the code and its tests, warnings as errors
cargo xtask test     # the tests, through cargo-nextest; `-p saseon-kit` or `-- button` for some of them
cargo xtask dev      # the gallery, in a window
cargo xtask verify   # the one check
```

`verify` runs rustfmt, cargo-deny, the first two, the examples in the documentation, and the site's build, tests and
checks (Vite+, `vp`). A change is done when it passes. Accept a snapshot change with `cargo insta review`.

## Licence

By contributing you agree that your contribution is licensed under MIT OR Apache-2.0, as saseon is (Apache-2.0 alone
for `kit/`, OFL-1.1 for the fonts).
