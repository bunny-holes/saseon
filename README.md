# saseon

사선 (*saseon*, "diagonal line"): a line language for [GPUI](https://github.com/zed-industries/gpui), and the same for web
pages built with Tailwind CSS and Skeleton.

Ink on a quiet panel and one accent colour. 45-degree cut corners, hatching and crosshair marks, small letter-spaced mono
lines, and a few controls drawn with them. It was drawn first as a web draft for
[Burrow](https://github.com/bunny-holes/burrow), which is its first user.

**See it at [saseon.xiyo.dev](https://saseon.xiyo.dev)**: the line language on one page (principles, colour tokens,
type, drawing, icons, modules), the gallery drawn on macOS, iOS, Windows, Linux and the web, and how to use it. The
gallery runs in the browser at [saseon.xiyo.dev/gallery](https://saseon.xiyo.dev/gallery/) (WebAssembly, 15 MB). The web
draft every part here is measured against is at
[saseon.xiyo.dev/draft](https://saseon.xiyo.dev/draft/): Burrow's window with its controls, in Korean, with buttons that
play its states. The draft's source is the `design/` folder of Burrow.

## What is in it

| Module     | What                                                                                                        |
| ---------- | ----------------------------------------------------------------------------------------------------------- |
| `theme`    | `Scheme`: colour schemes in Skeleton's colour system (`saseon`, `silseon`, `gwangseon`); `Theme`: the tokens of one, light or dark; `follow_look` and `hold_look`; the three font families |
| `draw`     | Cut-corner plates with solid or dashed borders, hatching, crosshair marks, focus rings, status rings        |
| `text`     | `title`, `micro` (a small spaced mono line, drawn in the case it is given), `spaced_line` (GPUI has no letter spacing), the dash for an unknown value |
| `motion`   | CSS `ease`, `ease-out`, `ease-in-out`, Tailwind's curve, and any `cubic-bezier`                              |
| `a11y`     | `disabled`: tells assistive technology an element is disabled, which GPUI's div cannot; `static_text`: reads a line as static text, which GPUI's plain text and `micro` are not; `modal`: tells it a dialog is modal, and `hidden_when`: takes what is behind it out of the tree while it is open |
| `assets`   | The icons and fonts, compiled in: `Assets` and `load_fonts`                                                  |
| `callback` | `Callback<Event>`, the shape a View reports its input through                                               |
| `ui`       | `title_bar`, `TitleBar`, `StatusMark`, `Button`, `ButtonRole`, `Toggle`, `OptionRow`, `Tip`, `Toast`, `AskDialog`, `WindowFrame`, `WindowBar` |
| `platform` | GPUI's `gpui_platform`, the crate behind `Application` on each system, with the features saseon picks: `application()`, and `web_init` and `single_threaded_web` in the browser; the status bar's colour on iOS; with `test-support`, the headless renderer and, on macOS, CoreText |
| `window`   | `open`: opens a window with the system's frame off, for `WindowFrame` and `WindowBar` to draw saseon's in its place; macOS without its rounded frame and lights, Windows 11 with square corners |
| `app`      | `install_quit`, called once at start: on macOS, the `Quit` action, Command-Q and the item "Quit *name*" in the application menu, which call what the app gives (`App::quit`, or a question first); the Dock's Quit stays the system's, and other platforms get nothing |
| `testing`  | Behind the `test-support` feature, for an app's tests: the colour and contrast tables, the accessibility tree and boxes, and `SceneTest`, a frame drawn with no GPU and no window, all as text to snapshot |

`Button::on_click`, `Toggle::on_change`, `OptionRow::on_change` and `AskDialog::on_answer` enable the controls.
The caller owns the value and provides it again on the next render. Without a handler a control stays disabled.

Run `cargo run --locked -p saseon-gallery` from this checkout. **Examples** opens six interactive cards.
**Library** shows the palette, type, drawing, controls, icons and dialog. The working code is in
[examples.rs](gallery/src/gallery/examples.rs).

- `Button::icon_only(id, icon, name)` uses the name for assistive technology and the tip. Use `.tip(text)` to
  change the hint. Tab to a control or hover to read it. The host binds Tab and Shift-Tab to GPUI focus navigation.
- `.role(ButtonRole::Tab).selected(active)` reports selection. Radio and check controls report checked state.
  Use `.pressed(active)` for toggle buttons and `.expanded(open)` for disclosure. The host owns group navigation.
- `.track_focus(&focus).autofocus()` takes focus once at mount. Give each control a stable, unique id.
- `.guarded("Confirm removal")` requires a second activation. Escape, focus loss or clicking away cancels.
  Give each target a separate id. The example can be undone.
- `TitleBar::new(theme).rule(true).surface_opacity(0.72).build()` leaves icons and text opaque. Check contrast
  on the intended backdrop. Reserve the native controls' space on platforms that draw them. Only use
  `.window_control(area)` on real window buttons.
- `WindowBar::new(on_close).preview(on_minimize, on_zoom)` draws the title strip in a picture of a window: the keys
  call the app instead of acting on the window, and the strip never moves it. **Examples** draws its window preview
  this way, in `WindowFrame`, as the gallery's own window is drawn.

### Trace an interaction

Run `cargo run --locked -p saseon-gallery --features trace` for the desktop gallery and a separate Event trace
window. Toggle it with Cmd-Shift-D on macOS. The normal build omits the recorder.

- Each line starts with local time to the millisecond and an event number. The newest of the last 100 entries is
  at the top. Scroll down to read older entries. **Latest** resumes following and **Clear** resets history and numbering.
- `ENTER` and `LEAVE` mark crossings of the visible control bounds. `EXIT` records window exit.
  `PAINT` marks the next observed gallery
  frame after input. `FILL` shows a change to the solid background in GPUI’s painted rectangles, including alpha.
  A transparent control may have no matching fill. Text, outlines and the final composite are separate.
- `DOWN`, `UP`, `SCROLL`, button focus changes and accepted actions are logged separately.
  Only Tab, Enter, Space and Escape are reported as keys. The history stays in memory.
- Move from the body to empty title space, out through the top, then back. The gallery test reads the resulting fills without requesting
  a draw. This catches a stale strip even when a forced snapshot would show the correct colour.

Beside the crate:

- `gpui/`: `saseon-gpui`, GPUI as saseon pins it, for an app to depend on under the name `gpui` (see [Use](#use)).
- `web/`: the line language for pages built with Tailwind CSS v4 and Skeleton v5, the same tokens as `theme`, and the
  same schemes as Skeleton themes in `web/themes/` (`web/README.md`).
- `gallery/`: every part in one window, an app of its own (not published). It runs on macOS, Windows, Linux, iOS and the
  web, and is the smallest whole app that uses saseon.

## Use

An app reaches GPUI only through saseon, so the GPUI release it runs on is decided once, here:

```
gpui -> saseon -> burrow, chrona, veil
```

saseon pins GPUI exactly, in the `[workspace.dependencies]` of its [`Cargo.toml`](Cargo.toml). An app takes GPUI from
`saseon-gpui`, a crate of saseon's workspace that re-exports it whole, under the name `gpui`, and starts on
`saseon::platform`. It has no GPUI crate of its own and writes no GPUI version:

```toml
[dependencies]
saseon = { git = "https://github.com/bunny-holes/saseon", tag = "v0.4.0" }
# GPUI as saseon pins it, with no version here: it follows saseon.
gpui = { package = "saseon-gpui", git = "https://github.com/bunny-holes/saseon", tag = "v0.4.0" }

# In the workspace root's Cargo.toml, until a GPUI release has the window exit fix:
# [patch.crates-io], copied whole from saseon's Cargo.toml.
```

Keep the two lines on the same tag or branch, so they come from one commit. The second is named `gpui` because GPUI's
macros (`#[gpui::test]`, `#[derive(IntoElement)]`, `actions!`) write `::gpui::…` into the code they make, and Rust finds
a name with `::` in front only among the crates the app depends on itself, so `saseon::gpui` would not do.

The `[patch.crates-io]` table still has to be copied. Until a GPUI release has the window exit fix of
[zed-industries/gpui#427](https://github.com/zed-industries/gpui/pull/427), saseon takes every GPUI crate from 0.3.0 with
that fix. Cargo reads patches only from the root `Cargo.toml` of the workspace it builds, never from a dependency's, so
saseon's table does nothing for an app: the app copies it into its own workspace root. Without it, the title strip keeps
its hover after the pointer leaves the window. The GPUI bump that brings the fix drops the table, here and in each app.

```rust
use gpui::{AppContext as _, WindowOptions};
use saseon::theme::{Scheme, Theme, follow_look};

let app = saseon::platform::application().with_assets(saseon::assets::Assets);
app.run(|cx| {
    saseon::assets::load_fonts(cx);
    // On macOS, Command-Q and Quit in the application menu. The closure says what Quit does.
    saseon::app::install_quit(cx, "My App", |cx| cx.quit());
    cx.open_window(WindowOptions::default(), |window, cx| {
        // saseon's scheme in the window's look, and again each time the system's look changes.
        follow_look(&Scheme::SASEON, None, window, cx);
        // A View reads the theme with `*cx.global::<Theme>()`.
        cx.new(|_| MyView)
    });
});
```

Parts are used by their full path: `saseon::draw::plate`, `saseon::ui::toggle::Toggle`. There is no prelude. How the gallery
starts on each platform, and what each needs, is on the homepage.

## Check

`scripts/check.sh`: rustfmt, clippy with warnings as errors, the tests (cargo-nextest), cargo-deny, then the homepage's
checks (svelte-check, and vite-plus's formatting and lint).

A change of look is checked with the text the tests leave, kept with [insta](https://insta.rs) in `snapshots/` beside
them, cheapest first: the colour table of every scheme and look and the contrast of every pair the parts draw; each
View's accessibility tree and boxes in each state; and the scene of each state drawn with no GPU and no window, on any
OS. `cargo insta review` (or `INSTA_UPDATE=always`) accepts a change. An app checks its own the same way with
`saseon::testing`; its `test-support` turns on GPUI's own too, for `#[gpui::test]`:

```toml
[dev-dependencies]
saseon = { git = "https://github.com/bunny-holes/saseon", tag = "v0.4.0", features = ["test-support"] }
```

Pictures are drawn only for the last comparison, a release or when asked: `scripts/compare.sh [ref] --attach` (macOS)
draws the gallery headless on the base and on this checkout and attaches the ones that changed to the pull request.

## Homepage

`site/` is the page at saseon.xiyo.dev: SvelteKit with Tailwind CSS and Skeleton, built with vite-plus and drawn with
`web/`. It reads the colours, icons, fonts and the gallery's code from this repository when it is built, and sends no
script. `scripts/site.sh` builds it into `target/site` with the draft from Burrow's `design/` (checked out at
`../burrow`, or `BURROW_DESIGN`) and the gallery's web build; `scripts/site.sh deploy` also sends it to Cloudflare with
wrangler. The pictures of the gallery are taken at a release with the scripts `scripts/shots.sh` lists, which puts them
on the page.

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`). The compiled-in fonts keep their own licence,
OFL-1.1 (`LICENSES/OFL-1.1.txt`): Chakra Petch, Inter Tight and JetBrains Mono. `REUSE.toml` records every file.
