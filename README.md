# saseon

사선 (*saseon*, "diagonal line"): a line language for [GPUI](https://github.com/zed-industries/gpui), and the same for web
pages built with Tailwind CSS and Skeleton.

Ink on a quiet panel and one accent colour. 45-degree cut corners, hatching and crosshair marks, small letter-spaced mono
lines, and every control an app needs drawn with them: buttons, inputs, selects, menus, dialogs, lists, tables, trees, a
calendar, a dock and the rest, each with its keys and what it tells assistive technology.

**See it at [saseon.xiyo.dev](https://saseon.xiyo.dev)**: the line language on one page (principles, colour tokens,
type, drawing, icons, every part with its code), the gallery drawn on macOS, iOS, Windows, Linux and the web, and how to
use it. The gallery runs in the browser at [saseon.xiyo.dev/gallery](https://saseon.xiyo.dev/gallery/) (WebAssembly).

Saseon follows the [GPUI Kit 1.2](https://github.com/longbridge/gpui-kit/tree/v1.2.0) application interface.
Controls use Kit's builder names (`with_size`, `disabled`, `selected`, `on_click`) and the behaviour in
`gpui-base` 1.2.0. Saseon supplies the theme, drawing and icons.

## Compare components

`cargo xtask check-components` checks both examples without launching a window. This separate workspace
keeps Kit out of applications using saseon. The reference window reads colour presets exported at build time.

Run `cargo xtask components` from this checkout to open GPUI Kit 1.2 on the left and saseon on the right.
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

The **Saseon** category includes Chip, Linked Text, Corner Label, Nav Stack and Surface. **Instruments** includes
Board, Lamp, Meter, Plate and Readout. The left window names the related Kit or GPUI primitive for each.
The commands `cargo xtask buttons` and `cargo xtask components layout` still open the Buttons page.

## Install

Add one UI dependency. The single-dependency macros are available on the development branch following v0.7.0.

```toml
[dependencies]
saseon = { git = "https://github.com/bunny-holes/saseon", branch = "main" }
```

A desktop app uses GPUI at the crate root, with controls under `component`. This example opens a window with a button.

```rust
use saseon::{component::button::Button, *};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(Button::new("hello").label("Hello"))
    }
}

fn main() {
    saseon::application()
        .with_assets(saseon::assets::Assets)
        .run(|cx| {
            saseon::init(cx);
            saseon::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Hello))
                .detach_and_log_err(cx);
        });
}
```

| Path | What an app uses |
| --- | --- |
| `saseon::*`, `saseon::prelude::*` | GPUI types, traits and derives. `saseon::Size` is GPUI geometry. |
| `saseon::base` | GPUI Kit's behaviour layer |
| `saseon::component` | Saseon controls, their traits and their sizes, including `component::Size` |
| `saseon::assets` | Icons and fonts |
| `saseon::platform`, `saseon::web` | The platform selected for the target and the browser backend on WebAssembly |
| `saseon::test` | UI test helpers with `test-support` enabled |

`actions!`, `#[derive(IntoElement)]` and `#[saseon::test]` use the name Cargo gives the dependency.
When migrating, remove the extra `gpui` dependency and replace `gpui::` with `saseon::`. Existing
paths such as `saseon::button::Button` remain available.

`init` preserves a theme the app already set. Otherwise it starts with `Scheme::SASEON` in the current system
appearance. Use `Theme::sync_system_appearance` in the window builder to follow later changes. Install menus
and keyboard shortcuts with `saseon::app::install` after `init`.

### GPUI Kit 1.2 behaviour

Read-only and disabled fields suspend editing history. Undo and redo resume when the field becomes editable
again unless the text has been replaced. Assistive technology can select text in exposed inputs. Masked
password fields keep their contents and selection private.

The default overlay scrollbar first appears when the user scrolls. Opening a message list at its tail,
following new messages and jumping to a row programmatically keep a hidden scrollbar hidden.

For a large, already expanded sidebar, collect the visible order into `SidebarRows` when the data
changes. Pass a clone to `SidebarMenu::from_rows` and keep the same list state with `track_scroll`.
The menu can navigate to an offscreen row from its ID and level. The builder creates labels, menus
and actions for the current viewport. The owner retains the selection and expanded branches.

A normal list uses one row height. Delegates that wrap text can opt into
`ListDelegate::variable_item_height` and invalidate cached measurements after an offscreen edit with
`ListState::invalidate_item_heights`. A select can opt in with `Select::variable_item_height(true)`.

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

To apply all three fixes, copy the entire [`[patch.crates-io]` table](https://github.com/bunny-holes/saseon/blob/v0.7.0/Cargo.toml#L103-L122)
into the workspace root of your app. Cargo reads patches only from that manifest. Every GPUI crate must come
from the same source. Remove the table when the pinned GPUI release includes all three fixes.

### Leaving parts out

An app that does not use every part can compile less: turn the defaults off and name what it uses.

```toml
saseon = { git = "https://github.com/bunny-holes/saseon", branch = "main", default-features = false, features = ["chart"] }
```

| Feature | What it holds |
| --- | --- |
| `parts` | Every part no other one stands on: `accordion`, `alert`, `attachment`, `avatar`, `badge`, `board`, `breadcrumb`, `bubble`, `calendar`, `clipboard`, `collapsible`, `color_picker`, `combobox`, `command`, `corner_label`, `date_picker`, `description_list`, `dock`, `empty`, `form`, `grid_layout`, `group_box`, `hover_card`, `lamp`, `linked_text`, `marker`, `message`, `message_scroller`, `meter`, `nav_stack`, `pagination`, `plate`, `progress`, `questionnaire`, `rating`, `readout`, `resizable`, `searchable_list`, `select`, `setting`, `sidebar`, `skeleton`, `slider`, `status_bar`, `stepper`, `tab`, `table`, `tag`, `time_field`, `toolbar`, `tree` |
| `chart` | `chart` and `plot` |
| `diff` | `diff` and `highlighter` |
| `carousel` | `carousel` |
| `speech` | `speech` |
| `profiler` | GPUI frame and foreground task timing |
| `capture` | Offscreen images and platform text. Enables GPUI's own test support, including debug selectors in debug builds |
| `test-support` | Component observations and `saseon::test` helpers, including capture |
| `driver` | Desktop window control in debug builds. Includes test support and starts only when `GPUI_KIT_DRIVER` requests it |
| `driver-in-release` | Permits driver activation in internal release builds. Keep this out of distributed binaries |
| `bench-support` | GPUI scheduler and headless platform for `#[saseon::bench]`, off by default |
| `inspector` | GPUI inspector support in release builds, off by default |
| `shadcn` | Optional import of OKLCH colour variables from CSS, off by default |

The rest is always there, since the window, its dialogs, sheets and notices stand on it: buttons, checkboxes, radios,
switches, inputs, lists, menus, links and cards, the drawing, the text and the icons.

### Supported Rust

`rust-version` is the release GPUI's makers build the pinned GPUI with, and a new saseon may raise it. saseon itself is
built and tested with the newest stable Rust ([`rust-toolchain.toml`](rust-toolchain.toml)).

## The crates

Applications declare only `saseon`. Six Rust packages share its release version. A seventh package,
`saseon-gpui-macros`, has its own version and an exact pin. Cargo resolves both sets of macros through
the name the application gives `saseon`, including when the dependency is renamed.

Use `saseon::theme` to supply a palette, or select a built-in scheme. For the optional
accessibility, contrast and scene helpers, enable `test-support` on the dev-dependency and
import `saseon::test`. Both modules ship in the main crate. Applications migrating direct
imports can remove `saseon-theme` and `saseon-test` from their manifests. Use
`Theme::set_scheme` to change the palette without changing how the light or dark appearance
is selected. Use `Theme::set_typography` to set window and editor sizes independently.

| Crate | What |
| --- | --- |
| `saseon` | The components, window, built-in palettes, application-supplied `Scheme`s and optional `saseon::test` helpers |
| `saseon-assets` | The fonts and icons compiled in, as a GPUI asset source an app's own can stand behind |
| `saseon-core` | The behaviour under the parts, with no look: the window with no system frame, the keys and menus, the accessibility marks, hover, the pictures |
| `saseon-kit` | The code taken from GPUI Kit, under its Apache-2.0 licence, each file saying where it came from and what changed |
| `saseon-component-macros` | Kit's `component::icon_named!` and `plot::IntoPlot`, released with the UI |
| `saseon-gpui-macros` | The separately versioned GPUI derives, actions, styles and test macros |
| `saseon-os` | The calls to the system Rust cannot make safe, the one crate with `unsafe` |

Beside them: `web/`, the line language for the web (`npm i -D saseon`, [web/README.md](web/README.md)); `gallery/`, every
part in one window on macOS, Windows, Linux, iOS and the web, the smallest whole app on saseon (not published); `site/`,
the homepage.

## A scheme and icons of your own

A `Scheme` is seven roles (primary, secondary, tertiary, success, warning, error, surface), each eleven OKLCH shades with
the colour text takes on each. Light and dark are two pairings of one scheme. The six built-in schemes are
`saseon` (apricot, the default), `jikseon` (orange), `gokseon` (coral), `neungseon` (green), `silseon` (blue) and
`gwangseon` (amber). An app makes its own from the palettes, or from palettes of its own:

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
let app = saseon::application().with_assets(saseon::assets::Assets::with(MyAssets));

Button::icon_only("rocket", "my-icons/rocket.svg", "Launch")
```

To generate an icon enum from a directory, use `saseon::component::icon_named!(MyIcon, "art", [Debug, Copy]);`.
As in GPUI Kit, the application implements `RenderOnce` for the enum. The file `art/arrow-right.svg` gives
`MyIcon::ArrowRight`, which requests `icons/arrow-right.svg` from the asset source. The macro generates names
only. See the [complete example](https://github.com/bunny-holes/saseon/tree/main/kit/component-macros)
for a build-time directory and custom derives.

An app's own boxes take saseon's look with `saseon::ThemeStyled`, never with a colour, a size or a weight:
`div().fill(Fill::Panel, &theme).rule(Side::Bottom, Tone::Hair, &theme)`, text with `.step(Step::Small).tone(Tone::Muted,
&theme)`, and space with `.pad_x(Space::Margin).gap_by(Space::Near)`. A filled box of its own is cut as saseon's are with
`draw::plate(draw::cut(Chamfer::Row), Some(theme.panel2()), None)`, its first child. What is chosen turns over: a row of
its own is the plate, `theme.plate()`, and `theme::on_plate(…)` draws what stands on it, saseon's parts too, in the other
look.

## The gallery

`cargo xtask dev` opens it, and [saseon.xiyo.dev/gallery](https://saseon.xiyo.dev/gallery/) runs it in the browser. It has
three pages:

- **Library** has the language on its first page, the colours, the type, the form and the drawing. Every part follows, in
  nine groups by what it is for, with each of its examples live beside its name.
- **Examples** shows a few parts at work together.
- **Screens** has whole screens, as an app has them.

`/gallery/?group=status` or `SASEON_GROUP=status cargo xtask dev` opens the library at a group.
`/gallery/?part=checkbox&example=disabled`, or `SASEON_PART` and `SASEON_EXAMPLE`, draws one example alone.

On desktop, press **Cmd+Shift+F** on macOS or **Ctrl+Shift+F** on Windows and Linux to toggle the frame meter.
`SASEON_FPS=1 cargo xtask dev` starts with it visible. Scroll steadily to read the last second of gallery renders.
**FPS** counts render intervals per second, **MAX** is the longest interval and **SLOW** counts intervals longer
than 1.5 display refresh periods (assuming 60 Hz if unknown). The meter samples existing redraws, so pauses between
inputs can lower the reading. A gap of one second starts a new sample. It does not measure GPU presentation.

## Compare styles

Open **Screens → Styles** in the gallery or run `SASEON_SCREEN=styles cargo xtask dev`. Select a channel and change its
level in either panel. The two panels share their values. The preview alone takes the preset, palette, dark mode and
compact figures. Compare hides the reference, and Reset restores the initial choices and levels.

A scheme supplies the colours. A sheet supplies component defaults. Use either one by itself or combine them.

```rust
use saseon::button::{Button, ButtonVariants as _};
use saseon::space::Space;
use saseon::styles::{ButtonStyle, Preset};
use saseon::theme::{Fill, Scheme, in_scheme};

let sheet = Preset::Industrial.sheet()
    .primary(ButtonStyle::default().hover(Fill::Plate));
let command = Button::new("connect").label("Connect").primary()
    .appearance(ButtonStyle::default().padding(Space::Section));
let panel = in_scheme(&Scheme::SILSEON, sheet.scope(command));
```

Install defaults with `sheet.install(cx)` and clear them with `StyleSheet::default().install(cx)`. Each nested scope
overrides just the properties it supplies. Explicit choices such as a button's cut or a board's variant take priority.
Like `theme::in_mode`, a scope reaches parts at layout and paint. A colour already read outside the scope stays fixed.

| Where | What can change |
| --- | --- |
| `corners` | Shared edge for buttons, panels, selected rows, tabs and monitors. Choose `Corners::Cut`, `Square` or `Rounded` |
| `command`, `primary` | Rest, hover and pressed fills with their matching ink, corner, label step, icon size, gap and padding |
| `plate` | Corner, padding and gap |
| `readout` | Label, figures and unit steps, ink and gap |
| `instruments` | Board and shelf variant, meter ink, lamp text and gap, large strip and status bar |
| `outline_selection` | Outline selected list items and vertical tabs on the panel |
| `large_rows` | Default height and text steps of list items |

Command styles apply to ordinary and primary buttons. Destructive commands, guards, selections, window keys and dials
keep their own treatments. Keyboard focus, disabled behaviour and accessible names stay with the controls. The gallery
supplies an additional example, [Custom](gallery/src/screens/styles.rs), using the public builders.

Open `/gallery/?screen=desk&look=dark` or run `SASEON_SCREEN=desk SASEON_APPEARANCE=dark cargo xtask dev`.
The desk starts in Industrial. Choose a computer, use Place to open the spare column, then switch between Desk,
Settings and Log. The selection brackets travel between monitors in 200 ms. The rail index and page slide in
300 ms. A narrow window puts the tabs across the top and moves the page horizontally. Idle boards stay still.

Use `motion::PageSlide::new("content", index, Axis::Vertical, body)` under a vertical rail. Keep the id constant
across pages. The first page appears at rest. For content inside a scrolling column, add `.fit_content()`.
The active page alone receives input during a change. System reduced motion skips the transition.

The separate Neural preset is at `/gallery/?screen=desk&preset=neural&look=dark`. It uses the Lagoon palette by
default. The short stroke marks the local computer. The selected outline expands on a spring. Live links bend
slowly, disconnected links are dotted. The board stops its repeating motion when no links are live. Reduced
motion also disables the spring and the response to pointer proximity.

Use `Preset::Neural.sheet()` for the whole group or `Board::with_variant(BoardVariant::Neural)` for one board.
The positions and input targets use the same lattice as the Industrial dot field. The palette is independent,
so `?screen=desk&preset=neural&scheme=silseon` keeps the contours and changes the colours. The Industrial preset
uses `Button::panel_key` on the desk, while Neural uses a round `Button::dial`. Fluent, Minimal and Brutalist
use plates.

### Bring a palette

`Scheme::with_token` takes a token and its light and dark OKLCH values. For a stylesheet, enable the `shadcn` feature
of `saseon`. Its optional CSS tokenizer reads the [same kind of variables](https://ui.shadcn.com/docs/theming) as
shadcn/ui. Parse once and use the resulting scheme like any other.

```rust
use saseon::theme::{Scheme, shadcn};
use std::sync::LazyLock;

static CUSTOM: LazyLock<Scheme> = LazyLock::new(|| {
    shadcn::import(&Scheme::SASEON, include_str!("theme.css"))
        .expect("the bundled light and dark pairs are valid")
});
```

Both `:root` and `.dark` must contain `--primary` and `--primary-foreground`. The optional variables are
`--background` and `--foreground` together, `--muted`, `--muted-foreground`, `--accent` and `--ring`. Values must
be opaque `oklch(L C H)`. The primary pair supplies the accent and its ink, and primary also supplies the signal.
The shadcn hover surface (`--accent`) maps to `panel2`. Unsupported properties and selectors are ignored. A reference
such as `var(...)` in a supported colour is an error. No CSS is executed or fetched. Check both modes with
`saseon::test::pairs` before shipping a palette.

The desktop gallery reads `SASEON_THEME_CSS` once when the shadcn palette is first used, with
[emerald.css](gallery/src/screens/emerald.css) as the bundled example. Try a sheet across a complete screen too.
`SASEON_PRESET` takes `neural`, `industrial`, `minimal`, `fluent`, `brutalist` or `custom`.

```sh
SASEON_SCREEN=styles SASEON_THEME_CSS=./theme.css cargo xtask dev
SASEON_SCREEN=rig SASEON_SCHEME=shadcn SASEON_PRESET=fluent cargo xtask dev
```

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
`saseon::test`. Enable `test-support` on the same dependency to run `#[saseon::test]`.

```toml
[dev-dependencies]
saseon = { git = "https://github.com/bunny-holes/saseon", branch = "main", features = ["test-support"] }
```

## Working on saseon

`cargo xtask check` (Clippy) and `cargo xtask test` are the quick checks while a change is made, and `cargo xtask dev`
opens the gallery. `cargo xtask verify` is the one check: rustfmt, cargo-deny, the first two, the examples in the
documentation, then the homepage's build, tests and checks (Vite+, `vp`). `cargo xtask` lists the rest. See
[CONTRIBUTING.md](CONTRIBUTING.md).

saseon is 0.x and follows semver as Cargo reads it: a change that breaks an app is a new minor version. `CHANGELOG.md`
says what each release changes and, for a break, how to move.

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`). `saseon-kit`, `saseon-component-macros` and `saseon-gpui-macros` are Apache-2.0 alone, as GPUI and GPUI Kit are.
The compiled-in fonts are under OFL-1.1: saseon's own Saseon Stencil, Chakra Petch, Inter Tight and JetBrains Mono. The
icons saseon has not drawn are Lucide's, ISC (MIT for those Lucide took from Feather), in `assets/LICENSE-LUCIDE`.
`REUSE.toml` records every file.
