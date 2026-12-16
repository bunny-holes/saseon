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

saseon follows the structure of [GPUI Kit](https://github.com/longbridge/gpui-kit) 1.0: a module for each part at the
crate's root, named as Kit names it, and Kit's shared builders as traits at the root, so an app that knows Kit knows
where everything is. The look is saseon's own.

| Module | What |
| --- | --- |
| crate root | `init`, `open_window`; GPUI Kit's traits: `Sizable` and `Size` (extra small, small, medium, large), `Disableable`, `Selectable`, `ThemeStyled`, `ActiveTheme` (`cx.theme()`), and the behaviour layer's `StyledExt`, `h_flex`, `v_flex`; and what Kit's root holds too, each also in its module: `Theme`, `ThemeMode`, `Icon`, `IconName`, `TitleBar`, `WindowBorder`, `Placement` |
| `theme` | `Scheme`: colour schemes in Skeleton's colour system (`saseon`, `silseon`, `gwangseon`); `Theme`: the tokens of one, light or dark (`ThemeMode`), the statuses (`success`, `warning`, `error` and the text on each), `signal` (the accent as text) and `selection`; `Tone` and `Fill`, colours by what they say; `Theme::sync_system_appearance` and `Theme::change`; `in_mode`, a subtree drawn in a mode of its own (a player dark in a light window); the three font families |
| `styled` | `ThemeStyled` (GPUI Kit's name for the look that follows the theme): saseon's look on any element by name, as `web/line.css` gives a page utilities: `fill(Fill)` (the box and the text it carries), `tone(Tone)`, `step(Step)`, `rule(Side, Tone)`, `tabular()` (numbers in figures of one width, so a count or a time that runs moves nothing), `clamp(lines)` (so many lines, the last ending in an ellipsis), and the steps of space: `gap_by`, `pad`, `pad_x`, `pad_y` |
| `space` | `Space`: one scale on a 4px grid with a name for each use (hair, tight, near, gap, inset, margin, section, wide); `bar`, the height of a bar of controls |
| `draw` | Cut-corner plates with solid or dashed borders, hatching, crosshair marks, focus rings, status rings |
| `text` | `Step`: the named steps of text (small, label, body, strong, lead, title, heading, figure, mono); the dash for an unknown value |
| `label` | `Label`: a line of words, `Label::title` (a wordmark), `Label::micro` (a small spaced mono line, drawn in the case it is given), `letter_spacing` (GPUI has no letter spacing) |
| `motion` | CSS `ease`, `ease-out`, `ease-in-out`, Tailwind's curve, and any `cubic-bezier`; `follow_system_reduce_motion`: the system's Reduce Motion, which every part's motion follows, kept as it changes |
| `a11y` | `disabled`: tells assistive technology an element is disabled, which GPUI's div cannot; `static_text`: reads a line as static text, which GPUI's plain text and a `Label` are not; `modal`: tells it a dialog is modal, and `hidden_when`: takes what is behind it out of the tree while it is open |
| `image` | `Recent`: an image cache that keeps the pictures drawn last within a budget of decoded bytes, scaled to the size they are drawn at; `within`, which stands it over a view, a list's rows included |
| `assets` | The icons and fonts, compiled in: `Assets`; `saseon::init` loads the fonts |
| `icon` | `IconName`, every icon; `Icon`, a glyph that stands alone as a status, read by its name |
| `button` | `Button` (one `ButtonVariant`: the default line, primary, plate, ghost, or danger for a command that destroys, filled, `.outline()` or a ghost; medium, small or extra small by `Sizable`; with or without its words; a choice by `Selectable`, filled while it is on); `Toggle`, a tag turned on and off; `ToggleGroup` (one of a few `Toggle`s, as one box, or set apart and wrapping) |
| `checkbox` | `Checkbox` (`checked`, `on_click` with the state asked for, a label beside it that turns it too; `Selectable` is checked) |
| `radio` | `Radio` and `RadioGroup` (one stop in the Tab order, the arrows choose; `selected_index`, `on_click` with the place chosen; down a column or `horizontal`) |
| `switch` | `Switch` (`on_change`, or `on_click`), and with `.label` and `.icon` a row with an icon and a title |
| `tab` | `TabBar` of `Tab`s, GPUI Kit's tabs that show pages (`selected_index`, `on_click` with the tab's place; medium or small by `Sizable`), drawn as a `ToggleGroup` is |
| `tag` | `Tag` (counted, toned, with a status dot) |
| `link`, `linked_text` | `Link`; `LinkedText` (text with parts that act, each a link the keyboard reaches) |
| `input` | `Input`, GPUI Kit's one line to type into, drawn from the behaviour layer's `InputState` the app holds (input methods, the text keys, undo, the clipboard, masking, a clear button, a prefix icon); `InputEvent`, `MaskPattern` |
| `slider` | `Slider` (seek and volume, with a kept part hatched past it) |
| `tooltip` | `Tooltip`, `with_tooltip` (a tooltip on any element, gone when the pointer leaves or presses and when the window goes to the back) and `Placement` |
| `notification` | `Notification` |
| `dialog` | `Dialog` (any body and commands over a scrim, modal to the keyboard too); `AlertDialog` (a question with two answers, `ok_text` and `cancel_text`, its go-ahead red before something that destroys; `on_close` after either answer, and alone for one the app leaves out, as in GPUI Kit) |
| `alert` | `Alert` and `AlertVariant`; `on_close`, its button named in the app's language by `close_label` |
| `card`, `list` | `Card` and `ListItem` (new, out of reach, chosen by `Selectable` and disabled by `Disableable`) |
| `progress`, `skeleton` | `Progress` (counted in cells, the rest hatched); `Skeleton` (the place of something still coming, held at its size) |
| `badge`, `surface` | `Badge` (a short label over a picture's corner); `Surface` (a picture's area that reports the pointer) |
| `message_scroller` | `MessageScroller` and its `MessageScrollerState` entity, as in GPUI Kit (a long list from the bottom that draws only the rows in view, each by the key the app gives it, follows new ones at the bottom, keeps its place when older ones come, tells the app the rows in view, and turns a page or goes to an end at a key) |
| `live_region` | GPUI Kit's `LiveRegion`: text assistive technology announces whenever it changes |
| `title_bar`, `window_border` | `TitleBar` (which `open_window` draws above the view, its Close doing what the app's Close does; with the keys a window chooses, or none with Kit's `window_controls(false)`, and Kit's `TITLE_BAR_HEIGHT`) and `Strip`, the plain title strip; `WindowBorder`, which the root draws round a window `open_window` opened, with the cut `set_window_border` asks for, and in a view as a picture of a window |
| `window` | `open_window` opens a window with the system's frame off, the root drawing `WindowBorder` round the window and `TitleBar` above the view, with the title and the keys the window can use, as its options ask (`titlebar: None` for no strip, `appears_transparent` for one the view draws), saseon's frame in its place, with the app's view under the behaviour layer's root, and gives the window and the view (`view` finds the view of such a window); on iOS and the web, which have no system frame, it opens the window as asked, under the same root; macOS without its rounded frame and lights, Windows without its rounded corners, border and shadow and with the cut corners cut away for the pointer too; pop-ups and floating windows (a notice, a picture in picture) that stay shown while the app is in the background |
| `app` | `install` and `Commands`, called once at start: the keys and menus of the system the app runs on, as a SwiftUI app has them (below); `Words` for their language, and `set_words` to write the menus again in another |
| `platform` | GPUI's `gpui_platform`, the crate behind `Application` on each system, with the features saseon picks: `application()`, and `web_init` and `single_threaded_web` in the browser; the status bar's colour on iOS; with `test-support`, the headless renderer and, on macOS, CoreText |
| `keys` | The keys of the controls as GPUI actions: focus, a dialog's Return and Escape, the arrows in choices, the editing keys and a text field's keys, and the key contexts a view sets for them |
| `test` | Behind the `test-support` feature, for an app's tests: the colour and contrast tables, the accessibility tree and boxes, and `SceneTest`, a frame drawn with no GPU and no window, all as text to snapshot; `marks`, what GPUI's dump of the tree leaves out (modal, hidden, disabled); `Still`, which fails a test when a box moves between the states it passes through; and GPUI Kit's UI test helpers, `TestWindowExt` (`window.press("enter", cx)`, clicks, hovers, drags) and the rest |

`kit/` is `saseon-kit`, the code taken from GPUI Kit under its Apache-2.0 licence, each file with where it came from and
what saseon changed: `Size` and `Sizable`, the bookkeeping of Kit's `MessageScrollerState`, `LiveRegion`, and the UI
test helpers. saseon re-exports what an app uses of it.

`Button::on_click`, `Switch::on_change`, `Checkbox::on_click`, `RadioGroup::on_click`, `Toggle::on_click`, `ToggleGroup::on_click`, `TabBar::on_click` and `AlertDialog::on_ok`,
`on_cancel` and `on_close` enable the controls. The caller owns the value and provides it again on the next render.
Without a handler a control stays disabled.

Run `cargo run --locked -p saseon-gallery` from this checkout. **Examples** opens six interactive cards.
**Library** shows the palette, type, drawing, controls, icons, dialog, fills and tones, the steps of text and of space. The working code is in
[examples.rs](gallery/src/gallery/examples.rs).

- `Button::icon_only(id, icon, name)` uses the name for assistive technology and the tooltip. Use `.tooltip(text)` to
  change the hint. Tab to a control or hover to read it. The root of each window `open_window` opens moves the focus on Tab and Shift-Tab.
- Each kind of choice is its own part, as in GPUI Kit: `TabBar` for pages, `RadioGroup` for one of a few,
  `Checkbox` for an option, `Toggle` for a tag turned on and off. Each tells assistive technology its role and state,
  and a group takes the arrows itself. `Button::selected(active)` fills a button while it is on, and
  `.expanded(open)` reports a disclosure.
- `.track_focus(&focus).autofocus()` takes focus once at mount. Give each control a stable, unique id. A button that
  shares the host's handle stays a Tab stop; `.tab_stop(false)` leaves it out, as a field's clear button is.
- `.guarded("Confirm removal")` requires a second activation. Escape, focus loss or clicking away cancels.
  Give each target a separate id. The example can be undone.
- `.on_hold(Duration::from_millis(800), action)` runs the action only once the button has been held that long, by the
  pointer, a finger or Space or Return; let go early and nothing runs. A ring stands in for the pointer and fills with
  the accent while it is held, whole at once under reduced motion. Say what holding does in its tooltip,
  `.tooltip("Hold to stop")`: assistive technology reads it after the name, and the button's value is how far the
  hold has come.
- `.danger()` (`ButtonVariants`) marks a command that removes, deletes or ends something, as GPUI Kit's danger variant
  does: filled red at rest, a step toward the panel under the pointer and toward the ink held down. With `.outline()`
  its words, icon and line are red at rest on the panel, and it takes the error fill under the pointer;
  `.danger_ghost()` is the same with no line at rest. A button has one variant, the last it is given, so a chain with
  `.danger()` in it ends with the danger variant it means. Disabled or with nothing to do, it has no red, a filled one
  on the plate. A choice (`.selected`) fills only while it is on, so on and off never look alike. With
  `.guarded(…)` it is red at rest and asks as any guard does. `AlertDialog::ok_variant(ButtonVariant::Danger)` draws the
  go-ahead of a question before something that destroys so, and its glyph's box in the same fill.
- `title_bar::strip(theme).rule(true).surface_opacity(0.72).build()` leaves icons and text opaque. Check contrast
  on the intended backdrop. Reserve the native controls' space on platforms that draw them. Only use
  `.window_control(area)` on real window buttons.
- An app's own boxes take saseon's look with `saseon::ThemeStyled`, never with a colour, a size or a weight:
  `div().fill(Fill::Panel, &theme).rule(Side::Bottom, Tone::Faint, &theme)`, and text with
  `.step(Step::Small).tone(Tone::Muted, &theme)`. A fill carries the colour of its text, and every fill and step is
  checked: the text on each fill reads 4.5:1 in every scheme and look, and each step stands as tall as its line. Cut a
  long text with `.clamp(2)`, never with GPUI's `line_clamp`, which leaves no ellipsis, and give its whole as its name.
- `TitleBar::new().on_close_window(on_close).preview(on_minimize, on_zoom)` draws the title strip in a picture of a
  window: the keys call the app instead of acting on the window, and the strip never moves it. **Examples** draws its
  window preview this way, in `WindowBorder`, as saseon draws the gallery's own window. `.keys([WindowKey::Close])` shows
  Close alone, for a window that never minimises or fills the screen, such as a picture in picture.
- Lay an app's boxes out on `saseon::space`: `div().pad_x(Space::Margin).gap_by(Space::Near)`, and a bar of medium
  buttons `space::bar(button::height(Size::Medium))` tall, so its screens line up with each other and with saseon's
  parts. Hold the place of what is still coming with a `Skeleton` of its size, and set numbers that run with
  `.tabular()`, so nothing moves when it comes or changes. Check it with `test::Still`: look at the boxes in each
  state a test passes through, and the test fails when one moves.
- Stand an `image::Recent` over a view that shows many pictures, with `image::within`, so it keeps only the pictures
  drawn last, each at the size it is drawn at.
- `saseon::init` sets Reduce Motion from the system; call `motion::follow_system_reduce_motion(cx)` once after it to
  keep it as the system's setting changes: every part's motion then stands still while the system asks for less, and an
  app's own motion asks `cx.reduce_motion()`.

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
saseon = { git = "https://github.com/bunny-holes/saseon", tag = "v0.5.0" }
# GPUI as saseon pins it, with no version here: it follows saseon.
gpui = { package = "saseon-gpui", git = "https://github.com/bunny-holes/saseon", tag = "v0.5.0" }

# In the workspace root's Cargo.toml, until a GPUI release has the window exit fix:
# [patch.crates-io], copied whole from saseon's Cargo.toml.
```

Keep the two lines on the same tag or branch, so they come from one commit. The second is named `gpui` because GPUI's
macros (`#[gpui::test]`, `#[derive(IntoElement)]`, `actions!`) write `::gpui::…` into the code they make, and Rust finds
a name with `::` in front only among the crates the app depends on itself, so `saseon::gpui` would not do.

The `[patch.crates-io]` table still has to be copied. Until a GPUI release has the window exit fix of
[zed-industries/gpui#427](https://github.com/zed-industries/gpui/pull/427) and iOS's return key as an Enter key press
([XIYO/gpui#3](https://github.com/XIYO/gpui/pull/3)), saseon takes every GPUI crate from 0.3.0 with those two fixes.
Cargo reads patches only from the root `Cargo.toml` of the workspace it builds, never from a dependency's, so saseon's
table does nothing for an app: the app copies it into its own workspace root. Without it, the title strip keeps its
hover after the pointer leaves the window, and on iOS Return in an input sends no `PressEnter`. The GPUI bump that
brings both fixes drops the table, here and in each app.

Under its parts saseon has the behaviour layer of [GPUI Kit](https://github.com/longbridge/gpui-kit), `gpui-base`
(Apache-2.0), pinned exactly in the same table and drawn in saseon's design. An app never sees it. Kit pins the same
GPUI, so the copied table changes Kit's GPUI too, and a GPUI bump comes with the Kit release that takes it.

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
        // A View reads the theme with `*cx.theme()`, with `saseon::ActiveTheme` in scope.
        cx.new(|_| MyView)
    });
});
```

Parts are used by their module's path, as in GPUI Kit: `saseon::draw::plate`, `saseon::switch::Switch`. GPUI Kit's
shared traits stand at the root (`saseon::Sizable`), to be brought in scope with `use … as _`, and so does what Kit's
root holds besides (`saseon::IconName`, `saseon::TitleBar`, `saseon::Placement`). There is no prelude. How the gallery
starts on each platform, and what each needs, is on the homepage.

### Keys and menus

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

## Check

`cargo xtask check`: rustfmt, clippy with warnings as errors, the tests (cargo-nextest), cargo-deny, then the homepage's
in `site/`: `vp build`, its Vitest tests (`vp test`), svelte-check (`vp run types`), and vite-plus's formatting, lint and
type check (`vp check`). saseon's own work is Rust in `xtask/`, the same command on
macOS, Linux and Windows; `cargo xtask` lists it.

A change of look is checked with the text the tests leave, kept with [insta](https://insta.rs) in `snapshots/` beside
them, cheapest first: the colour table of every scheme and look and the contrast of every pair the parts draw; each
View's accessibility tree and boxes in each state; and the scene of each state drawn with no GPU and no window, on any
OS. `cargo insta review` (or `INSTA_UPDATE=always`) accepts a change. An app checks its own the same way with
`saseon::test`; its `test-support` turns on GPUI's own too, for `#[gpui::test]`:

```toml
[dev-dependencies]
saseon = { git = "https://github.com/bunny-holes/saseon", tag = "v0.5.0", features = ["test-support"] }
```

Pictures are drawn only for the last comparison, a release or when asked: `cargo xtask compare [ref] --attach` (macOS)
draws the gallery headless on the base and on this checkout and attaches the ones that changed to the pull request.

## Homepage

`site/` is the page at saseon.xiyo.dev: SvelteKit with Tailwind CSS and Skeleton, built with vite-plus and drawn with
`web/`. It reads the colours, icons, fonts and the gallery's code from this repository when it is built, and sends no
script. In `site/`, `vp install` then `vp build` builds it into `site/build` with the draft from Burrow's `design/`
(checked out at `../burrow`, or `BURROW_DESIGN`) and the gallery's web build (`cargo xtask web`); `vp run deploy` checks
it and sends it to Cloudflare with wrangler. The pictures of the gallery are taken at a release with
`cargo xtask shots <macos|ios|linux|windows>`, and `cargo xtask webp` puts them on the page.

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`). The compiled-in fonts keep their own licence,
OFL-1.1 (`LICENSES/OFL-1.1.txt`): Chakra Petch, Inter Tight and JetBrains Mono. `REUSE.toml` records every file.
