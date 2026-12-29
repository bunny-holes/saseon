# saseon

A line language for GPUI: a public library on crates.io (`saseon` and its crates) and npm (`saseon`, from `web/`),
taken out of Burrow on 2026-12-11. Burrow is its first user; the look is saseon's own.

- Eight Rust packages share the workspace release version (`[workspace.package]`). A ninth package,
  `saseon-gpui-macros`, has an independent version and an exact pin.

  | Crate | Folder | Holds |
  | --- | --- | --- |
  | `saseon` | `src/` | the design: `draw`, `styled`, `text`, `label`, `icon`, every part, the window's frame and strip, `init`; it re-exports the others at the paths an app uses |
  | `saseon-core` | `core/` | behaviour added to `gpui-base`: `a11y`, `app`, `keys`, `hover`, `image`, `platform`, `window` (frame off, region, resize strips), `surface`, reduce motion, `guard`, `message_scroller`'s state, the window keys |
  | `saseon-theme` | `theme/` | colour: `Oklch`, `Palette`, `Scheme`, `Role`, `Shade`, `Token`, `Pairing`, `Tone`, `Fill`, `Space`, `Step`; with the feature `gpui` (default) `Theme` and `ActiveTheme` |
  | `saseon-assets` | `assets/` | fonts (OFL-1.1), icon SVGs (saseon's, and Lucide's in the line's stroke, ISC), `IconName`, `IconNamed`, `Assets`, `AllAssets`, `icon_assets!` |
  | `saseon-test` | `test/` | the text tests leave: colour, token and contrast tables, accessibility tree, boxes, `SceneTest`, `ControlTrace` |
  | `saseon-kit` | `kit/` | code copied from GPUI Kit (Apache-2.0) |
  | `saseon-component-macros` | `kit/component-macros/` | Kit's `IntoPlot` and `icon_named!` (Apache-2.0) |
  | `saseon-gpui-macros` | `kit/gpui-macros/` | The separately versioned GPUI macros for the app's name for saseon (Apache-2.0) |
  | `saseon-os` | `os/` | calls to the system Rust cannot make safe |

  `saseon-web` (`web/`, which reads the fonts from `assets/`), `saseon-gallery` (`gallery/`) and `xtask` are
  private Cargo packages. The CSS package in `web/` goes to npm separately.
- The boundary: a module that knows a colour, a size or a shape is in `saseon`; one that knows none is in
  `saseon-core`. `saseon-core` depends on neither `saseon` nor `saseon-theme`, so the compiler keeps the line; a shape
  the window needs (its cut corners) reaches core as a value from `saseon`. `saseon-test` does not depend on `saseon`,
  which takes it under the feature `test-support`.
- saseon follows semver from 0.6.0. In 0.x a breaking change raises the minor version and a fix or an addition the
  patch; raising the supported Rust (`rust-version`) is a minor change. When there is a crates.io baseline,
  `cargo semver-checks` compares the next release against it before publication. Public enums and structs that may grow are
  `#[non_exhaustive]`, and public structs keep their fields private behind accessors and builders.

- Nothing here knows what an app is about: no business words in names, fields, types or default text. An app's own parts
  (Burrow's logo, for one) stay in the app.
- Colours are made only in `saseon-theme` (`theme/`). Every other file reads `Theme` tokens. Colour is Skeleton's colour system as it
  is: a `Scheme` is seven roles (primary, secondary, tertiary, success, warning, error, surface) of eleven OKLCH shades
  with their contrast colours, and light and dark are two pairings of one scheme, not two schemes. The built-in schemes
  are few and named after lines (`saseon`, the default; `jikseon`, `gokseon` and `neungseon`, which differ from it in their
  signal; `silseon`; `gwangseon`), never after an app. An app brings its
  own colours as a `Scheme` of its own (`Scheme::new`, `const`), and checks it with `saseon::test::pairs`.
- The look is saseon's own: the line language's tokens, the `draw` primitives, the gallery and `web/`. A new part
  is drawn from those; Burrow's draft is no longer the reference.
- Form has steps and a rule (`theme/src/form.rs`, `web/line.css`). A filled shape is a plate and has one cut, at its top
  right, by a `Chamfer`; a shape that is only a line is square, and so is a mark under 24px; the window alone has two
  cuts. A line takes a `Stroke`, a change a `Pace`, what is not now a `Fade`: a part writes no such number of its own
  where a step says it. A change of a step is made in the crate and in `line.css`, and a test there fails when they
  differ.
- What floats over the window casts its own shape on it, as far to the right as down (`Lift`), so at 45 degrees, and with
  an edge as hard as its own: a cut at the top right goes on in the shadow along one line (`draw::shadow`; `lift-float`
  and `lift-dialog` in `line.css`). A sheet's falls on the page, from whichever side of the window it came. No shadow is
  blurred, and what stands in the page casts none. It is black that lets what is under it through (`Theme::shadow`), more
  of it in dark and under a dialog, where a veil has darkened the page.
- A font has one job (`theme/src/step.rs`, `web/line.css`): a place and a measure are in saseon's lettering, a thing's
  name in Chakra Petch, a sentence in Inter Tight, a fact in JetBrains Mono. A line takes a `Step`, never a size. The
  lettering is never set under 20px. It is drawn in `xtask/src/lettering/drawing.rs`, which says what every letter keeps
  to, and made with `cargo xtask lettering`; Korean falls to the system's font, bold, since on the same grid a syllable
  such as 결 has no room for a stem and its cuts.
- Dots say whether a thing is there: a full screen of them is there, hatching in dots is away, a broken edge waits, the
  bare field is nothing. They stand on one lattice at 45 degrees whose half step is a whole number of the screen's
  pixels (`src/draw/dots.rs`). The dots of a thing are one path and the field one repeated picture, never an element or a
  path for each dot, and no words stand on them: they leave the words a clear room.
- What stands on a box of colour is drawn in the look that reads on it (`Theme::on`, `theme::on_fill`, `plate::Plate`):
  on the accent and on a status colour every word, line and mark is in the colour for text on it. A test holds every
  pair of `saseon::test::pairs` on every fill, in every scheme.
- What is chosen turns over: the chosen one of several is the plate, with its cut, and all it holds is drawn as it
  stands on the plate (`theme::on_plate`, `Theme::inverted`; what floats over the window from it is not). `panel2` says
  only that the pointer or the keys are there. The accent says on, new or this one, never chosen. It is a fill, with its
  own colour for what stands on it, and may be too light for the panel: a line or a small mark of it that stands on the
  panel alone takes `ring` (`Tone::Accent`), and a word `signal`. A picture that is
  chosen (a card, a piece on a board) keeps its face and is marked round in the ink.
- Colour and shape are two choices. An app brings any colours as a `Scheme`, and picks one of saseon's shapes: a
  `styles::Controls` says how a switch, a checkbox and a radio are made (`Instrument`, `Block`, `Round`), a
  `styles::Corners` how edges are cut, for all of an app or for a region (`StyleSheet`). One painter draws every way
  (`src/draw/control.rs`), and a way changes the picture alone: a test holds what is read, the room it takes and what the
  pointer and the keys do to be the same in all. A new shape is made here, in every state and both looks.
- The only application UI dependency is `saseon`. GPUI is at its root and in `prelude`. The named layers are
  `base`, `component`, `assets`, `platform`, `web` on WebAssembly and `test` with test support. Check macro paths in
  `gallery/tests/facade.rs`, where a direct GPUI dependency or crate alias would hide a broken expansion.
  Keep GPUI pinned exactly in `[workspace.dependencies]`. When updating it, check Kit's matching version and refresh
  the Apache-2.0 macro ports in `kit/gpui-macros/src/gpui`. Only generated paths resolve through the app's name for saseon.
  Until a release has zed-industries/gpui#427, iOS's return key as an Enter key press (XIYO/gpui#3) and a window opened hidden on Windows
  shown without the focus (XIYO/gpui#4), `[patch.crates-io]` takes every GPUI crate from v0.3.0 and those three fixes
  (XIYO/gpui, `backport/v0.3.0-window-pointer-exit`), Kit's GPUI too, copied into each app's workspace root, since Cargo
  reads patches only there; the bump that brings all three drops it everywhere.
- saseon takes its structure from [GPUI Kit](https://github.com/longbridge/gpui-kit) and its design from itself (#56):
  1. Kit's structure and concepts are followed: a behaviour layer under a design layer, `init`, `Root`,
     `open_window`; a module for each part at the crate's root with Kit's name (`button::Button`, `switch::Switch`,
     `tooltip::Tooltip`), the shape of their API (`with_size`, `disabled`, `selected`, `on_click`), and the traits they
     share (`Sizable`, `Disableable`, `Selectable`, `ThemeStyled`, `ActiveTheme`, and the behaviour layer's `StyledExt`
     with `h_flex`, `v_flex`). What saseon has of what Kit's
     `gpui_component` puts at its root stands at saseon's root too, its module kept: those traits, `Theme`,
     `ThemeMode`, `Icon`, `IconName`, `TitleBar`, `WindowBorder`, `Placement`, `WindowExt`. A new part takes Kit's name and place
     when Kit has one, and Kit's builder shape (its constructor, its builders and its callbacks' names) unless that
     would change what is drawn.
  2. Whatever can be reused is taken, the first of these that will do: depend on `gpui-base`; port Kit's code, from
     `gpui-base`, `gpui-component` or `gpui-kit`, keeping its Apache-2.0 notice, into the crate `saseon-kit` (`kit/`,
     Apache-2.0): each file there says in its header the Kit version, commit and path it came from and what saseon
     changed, and `REUSE.toml` records it. Keep all Kit ports in `kit/`, with component macros in
     `kit/component-macros/` and GPUI macro ports in `kit/gpui-macros/`. Write original code when neither source suffices.
     saseon depends on no Kit crate but `gpui-base`: `gpui-component` and `gpui-kit` are read, never depended on.
     Zed's `ui` crate is GPL: never read into here.
  3. The design is saseon's only: the theme and its tokens, the line language and the drawing. Kit's themes, colours,
     icons and looks are not used; saseon's theme is handed to the behaviour layer, which draws in it. saseon draws
     every glyph its parts use and GPUI Kit's own; the rest of Kit's icon catalog, Lucide's glyphs (ISC), comes as
     Lucide drew it in the line's stroke (`assets/lucide/`), held only when an app asks (`AllAssets`,
     `icon_assets!`), until saseon draws it.
  4. Kit's crates are pinned exactly, in `[workspace.dependencies]` like GPUI. Besides `base`, expose Kit's
     shared traits and types (`Disableable`, `Selectable`, `Placement`, `Sizable`, `Size`, `dialog::DialogId`), the state and events an
     app holds for a part Kit draws from one (`input::{InputState, InputEvent, MaskPattern}`), the behaviour layer's
     actions the Edit menu sends (`input::{Undo, Redo, Cut, Copy, Paste, SelectAll}`) and a dialog answers
     (`keys::{Confirm, Cancel}`), and test helpers, at the names
     and places Kit gives them, the root among them; an app depends on no Kit crate. A part drawn on a `gpui-base`
     part also re-exports the state, events and types an app holds for it, at the part's module: `calendar`
     (`CalendarState`, `CalendarEvent`, `Date`, `Matcher`, `civil`), `time_field`, `color_picker`, `slider`, `tree`,
     `resizable`, `dock`, `scroll`, `input` (`NumberInputEvent`, `TextareaState`, `OtpState`), and at the root
     `IndexPath`, `Side`, `Collapsible`, `ChildElement`.
  5. Wrapping is one layer: a saseon part wraps the `gpui-base` part itself, never a layer over it.
  6. An app should move from Kit by changing `gpui-kit` to `saseon` in its manifest and `gpui_kit` to `saseon` in
     its code. Only the theme changes. Use saseon's `Theme` and `Scheme` in place of Kit's colour fields and JSON themes.
     Follow Kit's root facade with GPUI's own `Size`, `base`, `platform`, `application`, `assets`, `init`, `open_window`
     and `is_mobile`. Match `gpui_kit::component` under `saseon::component`, including Kit's names, builders,
     traits, delegates and events. `kit/compat` is
     Kit 1.1's own stories with `gpui_kit` renamed and nothing else; `cargo xtask compat` compiles them, and a gap it
     shows is filled in saseon, never in the stories. What differs on purpose is named in `kit/compat/meant.txt`: it
     fails on an error about anything else. It is no part of `check` or CI.
  7. A Kit case is done as Kit does it or not taken at all: a size, a variant or a builder Kit has is never folded into
     another of saseon's just to compile (`Size::Size(px)` drawn as `Medium`, a builder that does nothing). Until it is
     done it is a gap, filed as an issue, and an app that reaches it learns so at compile time.
- An app can leave parts out with saseon's features, all on by default. A part no other one stands on is behind `parts`,
  in `src/lib.rs` and `src/component.rs`; one the window, a dialog, a button, an input, a list or a menu stands on is in
  every app. The charts, the diff, the carousel and speech have a feature each, since `saseon-kit` is mostly those.
  `cargo xtask verify` compiles saseon without any of them.
- A View draws from plain values and callbacks, builder style, and has a test that renders each of its states and
  snapshots, for each, its accessibility tree, its boxes and its scene (`saseon::test`).
- Every public item is documented (`missing_docs`). Smallest visibility that works.
- Clean code as in Burrow's `AGENTS.md`: no `unwrap` outside tests, `expect("…")` says why it cannot fail, silence a lint
  only with `#[expect(lint, reason = "…")]`, `#![forbid(unsafe_code)]`. A call to the system that Rust cannot make safe
  goes in `os/` (`saseon-os`, a crate of the workspace) with its reason, and nowhere else.
- saseon is a general library for any GPUI app: its controls, the window with its frame, strip and keys, their
  behaviour, the colours and the drawing. An app may draw its own parts beside them, with saseon's tokens. What a part
  needs is made here generic and with its tests; what is an app's own (its logo, its words, its data) stays in the app.
- A part comes here when it is on the roadmap (Kit's parts saseon lacks) or someone asks for it in an issue; no code
  for a need nobody has named.
- MIT OR Apache-2.0; fonts OFL-1.1; Lucide's glyphs ISC. Never copy GPL code here, Burrow's included: a part moves from Burrow only when its
  owner says so.
- `web/` is the line language for Tailwind v4 and Skeleton v5 (`theme.css`, `line.css`), moved from Burrow's draft on
  2026-12-11 with its owner's leave; the draft now uses it. Its schemes (`web/themes/`) are the `Scheme`s of
  `theme/src/scheme.rs` in the same OKLCH numbers, and `line.css` pairs the tokens as `Token::pairing` does: a change of colour is
  made in both, and a test there fails when they differ. It is published to npm as `saseon`.
- `gallery/` is an app of its own (not published): every part in one window, on macOS, Windows, Linux, iOS and the web.
  It takes GPUI only through saseon, opens its window with `saseon::open_window` on every platform and, on a desktop,
  draws saseon's frame, as an app does. `gallery/src/groups.rs` is the one list of the parts: it puts each in a group by
  what it is for. The library page shows a group at a time, and the homepage's lists of parts read the same file, so a
  new part goes there first; one in no group or in two stops the homepage's build.
  `gallery/src/screens/` holds whole screens as a product has them, made of
  saseon's parts alone: what one cannot be made without is missing from saseon, and is never drawn there.
  Its pictures on the homepage are retaken at a release: `cargo xtask shots <macos|ios|linux|windows>` on each
  platform, then `cargo xtask webp` puts them on the site.
- `site/` is the homepage (saseon.xiyo.dev): SvelteKit, Tailwind and Skeleton on vite-plus, the stack of Burrow's draft,
  drawn with `web/`; colours come from the tokens, never written in a page. It reads `theme/src/`, the palettes and pairs of
  `web/`, the icons, the fonts and the gallery's code when it is built and stops on a name it cannot find. It is prerendered and sends no
  script. Write the page's text in both Paraglide message files (`site/messages/en.json` and `ko.json`). English keeps
  the page's address and Korean adds `/ko/`. The address alone picks the language. The site's words are in those two
  files alone: it reads no README, and the READMEs (`README.md`, `web/README.md`) are written in English only. Change
  both message files in the same pull request; code and names stay as written in both. `cargo xtask site` builds it with
  Burrow's draft at `/draft/` and the gallery at `/gallery/` (`cargo xtask web`) and checks it, and with `--deploy`
  sends it. In `site/`, `vp test` runs its tests with Vitest (the extractor and the words in `site/src`, then the built
  site in `site/tests`, after `vp build`), `vp run types` runs svelte-check and `vp check` formats, lints and checks
  types with Oxc. No package manager is named: Vite+ (`vp install`, `vp dev`, `vp build`, `vp test`, `vp check`,
  `vp run`, `vpx`) runs it. The page's Svelte is runes only.
- Every developer task is `cargo xtask <word>`, with the words all our repositories share (`jeopseon-tasks`) and a few of
  saseon's own; `cargo xtask` lists them, and there are no scripts and no other aliases. While a change is made,
  `cargo xtask check` (Clippy; never `cargo check` beside it) and `cargo xtask test [-p <crate>] [-- <filter>]` are the
  quick ones, and `cargo xtask dev` opens the gallery. A change is done, and may be merged, when `cargo xtask verify`
  passes on a Mac (the crates, the gallery, xtask and the site); one to the window or the platform also builds with
  `cargo xtask ios`. CI runs on `main` after the merge, for what a Mac does not run: `verify` on Linux, the quick two on
  Windows and the web build. Nobody waits for it, and what fails there gets an issue.
- All of them build with `--workspace` and the same features, so GPUI and what stands on it are compiled once for the
  tests and the gallery. After a task what no task uses any more is taken out of `target/`, and what is built twice is
  named with the reason. So nobody cleans after a build; `cargo xtask clean` is for starting anew.
- A change starts from an issue and reaches `main` through a pull request, never pushed to `main` itself. What an app or
  a page sees is written in `CHANGELOG.md` under Unreleased in the same pull request: a break says so in bold, with how
  to move.
- A change of look is checked with the text the tests leave, not with pictures of a window: the colour and contrast
  tables, each View's accessibility tree and boxes, and the scene drawn with no GPU and no window (`saseon::test`,
  kept with insta in `snapshots/` beside the tests; accept a change with `cargo insta review` or `INSTA_UPDATE=always`).
  Its pull request shows the diff of those snapshots and the contrast table, and says what stayed the same and how that
  was checked. A pair under its contrast is a test failure, unless the test lists it with its issue.
- Pictures of before and after (a video when it moves) are made only for the last comparison: a release pull request,
  or when asked. `cargo xtask compare [ref] --attach` draws the base and this checkout headless (the window in every
  scheme, the library's pages, the whole screens and every part's examples) and attaches only the pictures of a window that
  changed to the pull request itself (`gh pr edit --attach`), never kept in the repository or in a branch of it; those of
  the parts stay in `target/compare/changed`. The other platforms' pictures (iOS, Linux, Windows, the web) are taken at a
  release.
- When the GPUI macro code changes, update `kit/gpui-macros/Cargo.toml` and the exact
  `saseon-gpui-macros` pin together. For an approved macro release use `cargo xtask publish-gpui-macros`
  before publishing any Saseon version that needs the new snapshot. `cargo xtask publish --dry-run`
  packs both groups locally. A normal Saseon release publishes only the eight packages sharing its version.
- A release is a commit that moves Unreleased under the version and the date in `CHANGELOG.md` and sets the version in
  `Cargo.toml` (`[workspace.package]` and the eight matching workspace dependency versions), `web/package.json`
  and both READMEs. It reaches
  `main` through a pull request like any change; the tag `vX.Y.Z` is made on `main` once that is merged, then
  `cargo xtask publish` sends the crates in their order, `npm publish` in `web/` sends the CSS and
  `cargo xtask site --deploy` the homepage. `main` is always ready for an app to take.
