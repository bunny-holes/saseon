# saseon

사선 (*saseon*, "diagonal line"): a line language for [GPUI](https://github.com/zed-industries/gpui), and the same for web
pages built with Tailwind CSS and Skeleton.

Ink on a quiet panel and one accent colour. 45-degree cut corners, hatching and crosshair marks, small letter-spaced mono
lines, and every control an app needs drawn with them: buttons, inputs, selects, menus, dialogs, lists, tables, trees, a
calendar, a dock and the rest, each with its keys and what it tells assistive technology.

**See it at [saseon.xiyo.dev](https://saseon.xiyo.dev)**: the line language on one page (principles, colour tokens,
type, drawing, icons, every part with its code), the gallery drawn on macOS, iOS, Windows, Linux and the web, and how to
use it. The gallery runs in the browser at [saseon.xiyo.dev/gallery](https://saseon.xiyo.dev/gallery/) (WebAssembly).

saseon follows the structure of [GPUI Kit](https://github.com/longbridge/gpui-kit) 1.0: a module for each part at the
crate's root, named as Kit names it, with Kit's builders (`with_size`, `disabled`, `selected`, `on_click`) and Kit's
shared traits at the root, so an app that knows Kit knows where everything is. Under the parts is Kit's behaviour layer,
`gpui-base`; the look is saseon's own.

## Compare components

Run `cargo xtask components` from this checkout to open GPUI Kit 1.0 on the left and saseon on the right.
Each window keeps its own page, selections and appearance. Run `cargo xtask components --list` to see the
[catalogue](kit/side-by-side/catalog.rs), or open a page directly with `cargo xtask components date-picker dark`.
The default is Buttons in system mode. Running the command again replaces the pair after a successful build.
Close both windows to finish.

- Click the magnifying glass or press ⌘K on macOS or Ctrl+K elsewhere. Type a name or category, move with the
  arrow keys and press Enter. This also works in focus mode. ⌘1–4 or Ctrl+1–4 jump to Buttons, Checkboxes,
  Radios and Switches.
- The grid at the right of the component toolbar changes category. The toolbar and sidebar show the current
  category's pages. Hover for names, or use the left and right arrow keys within the toolbar. Click the grid at
  the top of the sidebar to show or hide its labels. The icons stay in place.
- **Colors** changes the palette. The swatch and hex code show the current accent. GPUI Kit starts on
  **Default** and keeps its own fonts, corners and shadows when using a matching palette. **Appearance**
  follows the system or fixes the window in light or dark mode. **Background** changes just the page fill.
- **Focus on samples** hides the sidebar, toolbar and status bar together. Escape restores the previous layout.
  **View options** (⋯) toggles each region separately and resets the layout.
- Click a section heading, or focus it with Tab and press Enter or Space, to fold the examples out of the tab
  order. The examples keep their state. Narrow windows reflow the comparison tables with local state labels.

The **Saseon** category includes Chip, Linked Text, Corner Label, Nav Stack and Surface. The left window
names the related Kit or GPUI primitive it demonstrates for each. The commands `cargo xtask buttons` and
`cargo xtask components layout` still open the Buttons page.

## Install

```toml
[dependencies]
saseon = "0.6"
# GPUI as saseon pins it, under the name `gpui`: the app writes no GPUI version of its own.
gpui = { package = "saseon-gpui", version = "0.6" }
```

An app reaches GPUI only through saseon, so the GPUI release it runs on is decided once, by saseon. The second line is
named `gpui` because GPUI's macros (`#[gpui::test]`, `#[derive(IntoElement)]`, `actions!`) write `::gpui::…` into the
code they make, and Rust finds a name with `::` in front only among the crates the app depends on itself. Keep the two on
the same version. The platform (`Application` on each system) is `saseon::platform`.

```rust
use gpui::{AppContext as _, WindowOptions};
use saseon::theme::{Scheme, Theme};

let app = saseon::platform::application().with_assets(saseon::assets::Assets);
app.run(|cx| {
    // The fonts, and the behaviour layer under the parts.
    saseon::init(cx);
    // The keys and menus of the system it runs on. The app adds only what is its own.
    saseon::app::install(cx, saseon::app::Commands::new("My App"));
    saseon::open_window(WindowOptions::default(), cx, |window, cx| {
        // saseon's scheme in the window's look, and again each time the system's look changes.
        Theme::sync_system_appearance(&Scheme::SASEON, None, window, cx);
        // A view reads the theme with `cx.theme()`, with `saseon::ActiveTheme` in scope.
        cx.new(|_| MyView)
    });
});
```

Parts are used by their module's path, as in GPUI Kit: `saseon::button::Button`, `saseon::select::Select`. The shared
traits stand at the root (`saseon::Sizable`, `saseon::Disableable`), to be brought in scope with `use … as _`, and so does
what Kit's root holds besides (`saseon::IconName`, `saseon::TitleBar`, `saseon::Placement`). There is no prelude.

### GPUI's patches

GPUI 0.3.0 lacks three fixes saseon's own builds take from [XIYO/gpui](https://github.com/XIYO/gpui) (v0.3.0 and the
fixes, on the branch `backport/v0.3.0-window-pointer-exit`). saseon builds and works without them; with them three things
are right that are otherwise wrong:

1. **The pointer leaving a window** ([zed-industries/gpui#427](https://github.com/zed-industries/gpui/pull/427)): without
   it, what the pointer was over when it left the window keeps its hover, the title strip's keys among them.
2. **Return on iOS** ([XIYO/gpui#3](https://github.com/XIYO/gpui/pull/3)): without it, the return key of the iOS keyboard
   is no Enter key press, and Return in an input sends no `PressEnter`.
3. **A window opened hidden on Windows** ([XIYO/gpui#4](https://github.com/XIYO/gpui/pull/4)): without it, a pop-up or a
   floating window (a notice, a picture in picture) takes the focus from the window the user is typing in when it is
   shown.

Cargo reads `[patch]` only in the workspace root it builds, never in a dependency, so to take them an app copies the
`[patch.crates-io]` table of saseon's [`Cargo.toml`](Cargo.toml) into its own workspace root, whole: every GPUI crate
must come from one source. The GPUI release that brings all three drops the table.

### Supported Rust

saseon follows the latest stable Rust: `rust-version` is the release GPUI's makers build the pinned GPUI with, and a
new saseon may raise it. The channel is in [`rust-toolchain.toml`](rust-toolchain.toml).

## The crates

They are published together, at one version. An app depends on `saseon` and `saseon-gpui`; the rest come with them.

| Crate | What |
| --- | --- |
| `saseon` | Every part, the drawing and the window: what an app uses |
| `saseon-gpui` | GPUI as saseon pins it, for an app to take under the name `gpui` |
| `saseon-theme` | The colours and steps: `Scheme` (Skeleton's colour system in OKLCH), `Theme` (its light and dark tokens), `Space`, `Step`, the font families. GPUI's side is behind its default `gpui` feature |
| `saseon-assets` | The fonts and icons compiled in, as a GPUI asset source an app's own can stand behind |
| `saseon-core` | The behaviour under the parts, with no look: the window with no system frame, the keys and menus, the accessibility marks, hover, the pictures |
| `saseon-test` | Tests that keep text instead of pictures: the colour and contrast tables, the accessibility tree, the boxes, the scene drawn with no GPU and no window |
| `saseon-kit` | The code taken from GPUI Kit, under its Apache-2.0 licence, each file saying where it came from and what changed |
| `saseon-kit-macros` | GPUI Kit's derive, `IntoPlot`, under its Apache-2.0 licence, which saseon re-exports as `plot::IntoPlot` |
| `saseon-os` | The calls to the system Rust cannot make safe, the one crate with `unsafe` |

Beside them: `web/`, the line language for the web (`npm i -D saseon`, [web/README.md](web/README.md)); `gallery/`, every
part in one window on macOS, Windows, Linux, iOS and the web, the smallest whole app on saseon (not published); `site/`,
the homepage.

## A scheme and icons of your own

A `Scheme` is seven roles (primary, secondary, tertiary, success, warning, error, surface), each eleven OKLCH shades with
the colour text takes on each; light and dark are two pairings of one scheme. saseon gives three, named after lines:
`saseon` (the default), `silseon` and `gwangseon`. An app makes its own from the palettes, or from palettes of its own:

```rust
use saseon::theme::{Scheme, Theme, palettes};

static MINE: Scheme = Scheme::new("mine", palettes::BLUE, palettes::COOL_GREY)
    .success(palettes::EMERALD)
    .warning(palettes::AMBER);

Theme::sync_system_appearance(&MINE, None, window, cx);
```

Check that its text still reads on every fill, in a test with `saseon::test::pairs(&theme)`: each pair says whether it
passes its contrast. The web takes the same scheme as a Skeleton theme ([web/README.md](web/README.md)).

An app's own icons are SVG files in its own asset source, under a folder of its own; saseon's assets stand in front of it,
and any part that takes an icon takes a path:

```rust
let app = saseon::platform::application().with_assets(saseon::assets::Assets::with(MyAssets));

Button::icon_only("rocket", "my-icons/rocket.svg", "Launch")
```

An app's own boxes take saseon's look with `saseon::ThemeStyled`, never with a colour, a size or a weight:
`div().fill(Fill::Panel, &theme).rule(Side::Bottom, Tone::Hair, &theme)`, text with `.step(Step::Small).tone(Tone::Muted,
&theme)`, and space with `.pad_x(Space::Margin).gap_by(Space::Near)`.

## Keys and menus

`app::install` gives an app what a SwiftUI app has from the system, and the app writes none of it:

| Where | What |
| --- | --- |
| macOS menu bar | *name*: About, Settings… ⌘, \*, Services, Hide ⌘H, Hide Others ⌥⌘H, Show All, Quit ⌘Q. File: New Window ⌘N \*, Close ⌘W. Edit: Undo ⌘Z, Redo ⇧⌘Z, Cut ⌘X, Copy ⌘C, Paste ⌘V, Select All ⌘A, Find… ⌘F \*, and the system's Emoji & Symbols ⌃⌘Space. View: Enter Full Screen ⌃⌘F. The app's menus. Window: Minimize ⌘M, Zoom, Cycle Through Windows ⌘\` (⇧⌘\` back), Bring All to Front, the windows. Help: *name* Help ⌘? \* |
| Windows, Linux | No menu bar. Alt-F4 closes the window, F11 fills the screen, F1 is Help \*, Control-N and Control-F are New Window and Find \*. Linux adds Control-W (close) and Control-Q (quit) |
| Every system | Tab and Shift-Tab move the focus, inside a dialog round its own controls. Escape is `keys::Cancel`; in a dialog Return is `keys::Confirm`, and Space and Return press the focused button elsewhere. The arrows move in a choice group or list. Undo, Redo, Cut, Copy, Paste and Select All with Command on macOS and iOS, Control elsewhere. An input's keys, the behaviour layer's, for the system saseon was built for: on a Mac ⌥ word, ⌘ line, ⌘↑↓, ⌃A ⌃E ⌃K ⌃H, Home and End |

\* Only when the app gives an action for it. An app adds what is its own:

```rust
use saseon::app::{Commands, StandardMenu, Words};

saseon::app::install(
    cx,
    Commands::new("My App")
        .words(Words::korean("My App"))   // the menus' words, in the app's language
        .on_quit(|cx| ask_then_quit(cx))  // what Quit does; App::quit until then
        .on_close(|window, cx| hide(window, cx)) // what Close does; closing the window until then
        .settings(OpenSettings)           // Settings… ⌘,: an action of the app's
        .find(FocusSearch)                // Find… ⌘F
        .menu(Menu::new("Library").items([MenuItem::action("Open Library", OpenLibrary)]))
        .items(StandardMenu::View, [MenuItem::action("Show Sidebar", ShowSidebar)])
        .keys([KeyBinding::new("cmd-l", OpenLibrary, None)]), // after saseon's keys
);
```

A view takes the keys it answers with `on_action`, where the focus is: a dialog sets `key_context(keys::DIALOG)` and
takes `keys::Confirm` and `keys::Cancel` (`AlertDialog` does); an `Input` takes the editing actions (`keys::INPUT`, the
behaviour layer's `Input`), and Return and Escape there go on to the dialog when it has done with them. A view that
does not take Cut, Copy or Paste leaves their items greyed out. Global actions run in
the window the keys went to.

## Testing an app

A change of look is checked with the text the tests leave, kept with [insta](https://insta.rs): the colour table of
every scheme and look and the contrast of every pair the parts draw; each view's accessibility tree and boxes in each
state; and the scene of each state drawn with no GPU and no window, on any OS. An app checks its own the same way with
`saseon::test`; its `test-support` feature turns on GPUI's own too, for `#[gpui::test]`:

```toml
[dev-dependencies]
saseon = { version = "0.6", features = ["test-support"] }
```

## Working on saseon

`cargo xtask check` is the one check: rustfmt, clippy with warnings as errors, the tests (cargo-nextest), cargo-deny,
then the homepage's build, tests and checks (Vite+, `vp`). `cargo run --locked -p saseon-gallery` opens the gallery.
`cargo xtask` lists the rest. See [CONTRIBUTING.md](CONTRIBUTING.md).

saseon is 0.x and follows semver as Cargo reads it: a change that breaks an app is a new minor version, and
`cargo-semver-checks` compares each pull request with the last release. `CHANGELOG.md` says what each release changes
and, for a break, how to move.

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`). `saseon-kit` and `saseon-kit-macros` are Apache-2.0 alone, as GPUI Kit is.
The compiled-in fonts keep their own licence, OFL-1.1: Chakra Petch, Inter Tight and JetBrains Mono. The icons saseon has
not drawn are Lucide's, ISC (MIT for those Lucide took from Feather), in `assets/LICENSE-LUCIDE`. `REUSE.toml` records
every file.
