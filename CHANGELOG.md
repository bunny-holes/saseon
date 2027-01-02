# Changelog

Every release of saseon, newest first. The crate and the `web/` package share one version and one tag, `vX.Y.Z`. The
form is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions are
[Semantic Versioning](https://semver.org/spec/v2.0.0.html): before 1.0, a minor release may break what an app wrote, and
says so here with how to move.

## [Unreleased]

### Changed

- **Return in an `AlertDialog` presses the button that has the focus**, as in GPUI Kit's next release. It ran `on_ok`
  wherever the focus was, so a Return on Cancel went ahead. Over the window, a question whose go-ahead is anything but
  `ButtonVariant::Primary` opens on Cancel, so the first Return cancels: give a question that deletes
  `ButtonVariant::Danger`. An explicit `keys::Confirm` still goes ahead (#159).
- **The parts follow the faces of `Theme::set_typography`.** Buttons, fields, lists and the other parts were set in Inter
  Tight and JetBrains Mono whatever the app chose. Read the faces in use with `theme::sans()` and `theme::mono()`.
  `Step::font` gives a `SharedString`. Names and places keep saseon's own faces.

- **Saseon has no line language any more. Every part is an ordinary box**: soft corners, a hairline where it needs an
  edge, and a wide shadow under what floats. Cut corners, hatching, crosshair marks, selection brackets and hard shadows
  are gone, and so is every choice between looks. There is one look, and a `Scheme` colours it. Parts are drawn as GPUI
  quads in place of paths. To move:
  - `draw::Chamfer` is `draw::Radius` (`Key` 6px, `Row` 8px, `Plate` 10px), which `.rounded(…)` takes as it is. There is
    no `Window` step.
  - `draw::{Cut, cut, hatch, hatch_lines, brackets, marks_inside_plate}` and `theme::Hatch` are gone. `draw::plate`,
    `edged_plate`, `shadow` and `focus_ring` take a `Radius` or a length where they took a `Cut`.
  - Leave out `.cut(…)`. `Plate::radius` and `.rounded(…)` on a `Skeleton` say how round one is, and `Tag::rounded` and
    `Command::rounded` now do what they say.
  - `Card::on` is gone: nothing shows past a corner.
  - `styles::{Corner, Corners, Controls, Preset}` and the `corner` of each style are gone. Leave them out.
- **The system frames a window.** `WindowBorder`, the `window_border` module and `WindowExt::decorate` are gone, with the
  window's own corners, edges, shadow and resize strips. Open a window with `TitleBar::window_options()` and put a
  `TitleBar` first in the view: on macOS the system's three lights stand over it, and elsewhere it has the window's
  buttons at its right. `window.viewport_size()` is the room the view has.
- **`TitleBar` starts past the lights by itself** (`TitleBar::start`). `highlight_on_hover`, `maximized`, `preview`,
  `strip` and `Strip` are gone.
- The plate, which says what is chosen, is a step of the panel with the ink on it, in place of the ink itself. A hairline
  is surface 300 in light and 700 in dark, in place of 500. A fill under the pointer moves a tenth toward the ink.
- `Theme::raised` gives what floats a colour of its own, a step nearer than the panel.
- `Meter` is a plain bar with a mark at its limit, in place of a row of leaning strokes. `Progress` and `Slider` draw what
  is not yet in a plain colour.
- In `web/line.css` the steps are `--radius-key`, `--radius-row` and `--radius-plate`, and the utilities
  `rounded-key`, `rounded-row` and `rounded-plate` take the place of `cut-*`. `hatch`, `cross` and `brackets` are gone.

### Added

- `AlertDialog::cancel_first` focuses Cancel on opening. Return and Space activate the focused button, so Tab
  followed by Return confirms. Escape still cancels. Other dialogs keep their existing defaults.

- `Avatar::initials` accepts custom fallback text, including two syllables from a Korean name. Long initials shrink
  to fit the avatar. Screen readers still announce the full name.

- `SidebarMenuItem::request_reveal` brings one row of a tall group into view without moving keyboard focus.
  Scrolling by hand afterwards keeps the new position (#250).

### Fixed

- Avatar initials keep combining marks, decomposed Hangul syllables and joined emoji together.

- A cancel-first alert distinguishes Return from an explicit Confirm action, including keyboard shortcuts.

- Disabling Escape on a dialog also suppresses the app-wide Escape shortcut while that dialog has focus.

- Dropping on the children of an expanded sidebar row now moves a sibling to the nearest visible edge of the
  whole group. The insertion line follows that edge, and the drag preview shows the row name. Removing, disabling
  or moving the source to another parent during the drag cancels the drop.

- Sidebar buttons keep the first click when the pointer enters the row between pressing and releasing. Give the
  button the same ID in `suffix` and `actions`. Pressing it also leaves the row's selection and expansion alone.

- Sidebar menus scroll the entire selected row into view, including its border, when a selection toolbar reduces
  the available height (#251).

- Select fields keep short and virtualized lists inside the window at large text sizes. Home and
  End reach the first and last enabled options in a list without a search field. The active choice
  follows keyboard and external value changes until the pointer moves. Flat single-line lists use
  GPUI's uniform list so the first scroll can reach options that have never been drawn (#245).

- Long dropdowns, context menus and submenus fit the current window. The wheel and scrollbar
  reach every row. Arrow keys, Home and End keep the active row in view. A dropdown with one
  checked option opens on that value. Disabled commands report their state to assistive technology (#244).

- Popup menu rows expose their rendered labels, check states and bounds to `TestQueryExt` when test support is enabled.

- A virtual sidebar keeps the activated row in view when the selection opens a toolbar that reduces the list height.

- Dismissing a context menu leaves focus in a dialog opened by the chosen command.

- Parts grow with the window's text. Their heights, paddings, gaps, icons and text were fixed in pixels, so in
  a zoomed window the words outgrew the control round them. At the default text size nothing moves. Use
  `theme::unit` for an app's own measures. The window's own bar keeps its height.
- A `TabBar` and a `ToggleGroup` in a row give way to a narrow room: their words end in an ellipsis, and the
  counts beside them stay. An extra small one has 8px beside its words in place of 10. A `ButtonGroup`, a
  `Checkbox`, a `Radio` and a `Switch` give way too, and the buttons of a `Pagination` and an `AlertDialog`
  take another line.
- A press on a button, a toolbar or another control in `TitleBar` no longer starts moving the window, and
  two quick clicks on one no longer zoom it.
- A left or right padding set on `TitleBar` takes the place of the strip's own, as in GPUI Kit. It was
  added to the strip's 20px and 56px before.
- `TitleBar` keeps clear of the window's own corners by itself. Its content ends just short of the cut, 28px from the
  edge in place of 56, and at 8px in a window without one. Without the crosshair its keys start at 8px in place of 20.
- A disabled `Button`, tab or cell of a `ToggleGroup` shows its tooltip, as in GPUI Kit. One with only an icon
  told nobody what it was.
- A tab with an icon and a `prefix` or `suffix` is as wide as both. It was as wide as the icon's square, and a
  count ran over its edge.
- `Separator::horizontal` stays inside its margins, or the left and right edges it is placed by, as in
  GPUI Kit. It was as wide as its parent and ran past them.

- A sidebar tree row can display actions and a tooltip together without registering two hover listeners. (#239)

### Added

- `Sheet::slide()` moves a sheet in and out from its edge and fades the veil. The panel keeps its
  size and can turn back during entry. Reduced motion keeps opening and closing immediate (#252).

- The optional `hot-reload` feature forwards GPUI's Rust view hot reload for development builds (#247).

- `ListItem::title_lines` gives a long title more lines than one.
- `ButtonGroup::divider` parts buttons inside a group, in a row or a column, and `ButtonGroup::ghost` is a group
  without lines round its buttons.
- `Frame` is a whole window by what its parts are for: a sidebar, a sub-sidebar, a heading and the content. It sets
  their widths and the lines between them, leaves the sub-sidebar out of a narrow window and keeps clear of the
  window's cut corners. `Heading` is its title with what can be done.
- `TitleBar::side` stands content over a column at the window's left, and the column's line goes on through the strip.
- `Tab::badge` lays a `Badge`, a count or a dot, on the corner of a tab's icon.
- `window_border::content_size` is the room a window's view has inside the line of its edge. (`viewport_size` counts
  the line, 2px more.)

- `cargo xtask components [page] [light|dark|system]` opens GPUI Kit 1.2 and this checkout side by side.
  Use `components --list` for the page names or `check-components` to check the pair without opening windows.
  Both windows support search, folding groups, focus mode and a shared choice of colour schemes.
  The Instruments category covers Board, Lamp, Meter, Plate and Readout. (#231)

- Give `Toolbar` a spoken name with `aria_label`. Use `checkbox::CheckboxState`, `TestTextExt` and
  `test::texts` directly through Saseon. Controls now format debug selectors only when recorded. (#229)

- Enable `profiler` for GPUI frame timing or `capture` for offscreen rendering. The separate
  `driver` feature lets an internal desktop build opt into GPUI Kit's window driver. (#229)
- `SidebarMenu::from_rows` takes a shared outline and constructs row controls as they enter the
  viewport. It supports keyboard navigation, multiple selection and reordering among siblings.
  `ListDelegate::variable_item_height` and `Select::variable_item_height` support wrapped rows. (#228, #229)
- Set window and editor fonts with `Theme::set_typography`. Give a standalone label a native
  accessibility value with `Label::accessible`. Buttons can show their current key binding in a tooltip. (#229)
- Use the 1.2 chart, editor and diff APIs, including scatter and radial bar charts, full-width
  annotations, hidden hunk separators and `DatePickerState::date_formatter`. (#229)

- `saseon::component::icon_named!` generates an application's icon enum from SVG filenames. It accepts
  a directory relative to the app's manifest or a build-time environment variable and optional derives. (#226)
- Select several items or rows with `ListState::multiple(true)` or `TableState::multiple(true)`.
  Delegate keys keep the selection with its data across searches and sorting. Subscribe to
  `selection_events()` for changes. (#196)
- `TabBar::on_reorder` reports where to insert a dragged tab after removing it. Tabs and dock strips
  share six selection styles through `with_variant` and `DockSkin::set_tab_variant`. (#196)

### Changed

- Button tooltips prefer the top edge. A tooltip can switch sides or wrap to fit the available space.
  `Button::tooltip_placement` chooses the first side to try. (#231)

- **The separate `saseon-theme` and `saseon-test` packages are retired.** Replace
  `saseon_theme::` with `saseon::theme::`. For tests, enable `test-support` on the
  `saseon` dev-dependency and replace `saseon_test::` with `saseon::test::`. Existing
  application imports through `saseon` stay the same. (#228)
- Sectioned lists share their row measurements and locate items using cumulative section sizes.
  Switching palettes keeps the choice to follow the system appearance. Repeated draws reuse
  palette conversions, icon paths and the most recent scoped theme defaults. (#228)
- Default spinners and loading buttons rotate in the existing GPUI scene. Reduced motion
  keeps the mark still. An explicit tint on raw SVG data now applies to the glyph. (#229)

- **The internal package `saseon-kit-macros` is split.** If you imported it directly, use the root
  `saseon` derives and `saseon::plot::IntoPlot` instead. Existing `saseon` imports stay the same.
  `saseon-component-macros` follows Saseon releases and `saseon-gpui-macros` is pinned and released separately. (#226)
- **GPUI Base 1.2.0 keeps input undo and redo history across read-only and disabled states.** Replace the
  text with `set_value` when changing documents. The default overlay scrollbar appears on user scrolling
  and stays hidden on initial layout and programmatic jumps. Scroll before grabbing a hidden thumb.
  Text selection is exposed to assistive technology for unmasked inputs. The touch edit menu avoids the
  selection handles, and chart bands use the updated spacing. (#223)
- **Applications now declare only `saseon`. The separate `saseon-gpui` package is retired from future releases.**
  Remove the extra `gpui` dependency and any `extern crate saseon as gpui` line. Replace `gpui::` with `saseon::`,
  including `#[saseon::test]`. Use `saseon::prelude::*` for GPUI traits and derives and `saseon::component` for
  controls. The macros also work when Cargo renames the dependency. (#222)
- `saseon::init` supplies the default scheme in the system appearance when the app has not selected a theme.
  An explicit theme still takes precedence. The facade now exposes `TestSupportExt` at the root
  and the WebAssembly backend as `saseon::web`. Enable `inspector` for release-build reflection
  or `bench-support` for `#[saseon::bench]`. (#222)

## [0.7.0] - 2026-12-29

### Changed

- The gallery and Settings slide the previous page out beside the incoming page. `PageSlide::paired` tracks
  the outgoing index during the transition. Reversing direction brings the previous page back along the same path.
- The gallery library keeps the measured height of offscreen examples while scrolling, so it can skip drawing them.
  The development build optimises GPUI and Taffy.
- **Removed `Controls::Cut`.** Use `Controls::Instrument`, which the Minimal preset now uses too. (#215)
- A press on a group in the sidebar of `Settings` takes the page to it over a moment, where it jumped. So does a press on a
  part in the gallery's library, whose list now marks the part gone to, or the one at the top of the page. (#211)
- **saseon's own colours are brighter: an apricot signal on white panels and warm paper, where it was a burnt orange on cool
  greys.** The old ones are `palettes::ORANGE` and `palettes::WARM_GREY`. Move: an app that keeps them makes its scheme,
  `Scheme::new("mine", palettes::ORANGE, palettes::WARM_GREY)`. (#209)
- **Switches, checkboxes and radios are made anew, in one of three ways that an app picks with
  `StyleSheet::controls`:** `Instrument`, a dark case with a cell lit in it, unless told;
  `Block`, which stands out over a hard shadow while it is on; `Round`. They move as they change, and
  their check is thick enough to see. A switch is 52 by 26, where it was 42 by 22, and a checkbox and a radio 22, where
  they were 18; the other sizes grew alike. A style preset picks a way too. Move: a row that was as tall as a switch grows by
  4px. (#209)
- **`Tone::Accent` is the accent in the shade of `ring`.** The accent itself is a fill, and a bright one does not stand 3:1
  off the panel as a line. The mark of what is new, a slider's thumb, a rating and a progress circle take it. Move: a fill
  takes `Fill::Accent`. (#209)
- **`Scheme::ALL` holds six schemes.** Move: an array written `[&Scheme; 3]` becomes `[&Scheme; 6]`. (#209)
- The gallery has a strip under its header, on every page, with the colour, the shape and the look of the whole window.
  (#209)
- **What floats over the window casts a hard shadow in its own shape, at 45 degrees to the right and down.** `Popover`,
  `HoverCard`, menus, the lists of a `Select`, a `Combobox` and an `Input`, `DatePicker`, `ColorPicker`, `Dialog`,
  `AlertDialog`, `Sheet`, `Notification`, `popover_style` and the card dragged in a `GridLayout` cast a blurred rectangle,
  which did not know the corner is cut. The cut goes on in the shadow now, and what is under it shows through. A sheet's
  falls on the page, from whichever side it came. `Theme::shadow` is black at 15% in light and at 60% in dark, where it
  was 25% in both, and `Theme::deep_shadow`, under a dialog on its veil, 35% and 60%. The menus of `web/page.css` and the
  homepage's pictures of windows cast the same. Move: an app that draws a shadow of its own with these takes
  `draw::shadow` for a cut box, or a `BoxShadow` with no blur. (#204)
- Notifications stand 16px from each other, where it was 8, so the shadow of one ends before the next begins. In a
  closed stack each comes out from under the one before it by 10px. (#204)
- **`button::height` is no longer `const fn`.** Move: call it where a value is made at run time, not in a `const`.
- A size given in pixels (`Size::Size`) is drawn as GPUI Kit draws it: an `Avatar`, `Icon` and `Spinner` that side, a
  `Button` that high with a fifth of it at each side, a `Progress` bar that high, a `ProgressCircle` three quarters of
  it. Before, each was drawn at `Medium`.
- A height or other style given to a `SidebarHeader` or `SidebarFooter` is its content's, inside the row's padding, as
  GPUI Kit's; before, the padding was inside it.
- **The gallery opens on its library, which lists every part by what it is for.** That page held eighteen cards, colours
  and type in one pile with buttons and a message list, and no page listed the parts. Its first page is now the language.
  Nine groups follow (Actions, Choices, Fields, Navigation, Overlays, Status, Data, Content and Layout), with every
  example live beside its name. `/gallery/?group=status` or `SASEON_GROUP=status cargo xtask dev` opens it at a group. The
  cards that show several parts together are on the Examples page. (#199)
- The homepage's `/parts/` and the list beside each part's page follow the same groups, read out of
  `gallery/src/groups.rs`. A list calls a part by its first type, and the part's page names the rest. `NativeMenu`'s page
  is `/parts/native-menu/`, spelled as the others are; it was `/parts/native_menu/`. (#199)
- The Desk gallery screen centres the computers until Place opens the spare column. On small screens the board sits
  directly below the power panel. Compact boards leave latency readings in the device list to keep the joins clear.
- The dot board frames connected and offline monitors and leaves a clear band for their names. Selection and focus
  follow the outline of each monitor. On plate boards, names stay clear of offline hatching and centre vertically
  when there are no icons or marks. The Industrial power command follows the panel with `Button::panel_key`.
- The behaviour layer is now GPUI Kit 1.1.0 (`gpui-base`) on GPUI 0.3.0. Apps can use `SelectionKey`,
  `SelectionEvents` and `SelectionChange` from `saseon::component` with the tree's multiple selection. Screen readers
  can focus and activate links in rich text. On Windows and Linux, Ctrl+Insert copies from an input and
  Shift+Insert pastes into it. (#194)
- **A filled shape is a plate and has one cut, at its top right; a shape that is only a line is square.** `Dialog`,
  `AlertDialog`, `Popover`, `HoverCard`, menus, `Notification` and `Card` were cut at the bottom right, each by its own
  depth. A filled `Button` (primary, plate, danger and the like, and an armed guard) is cut too, the same at rest, under
  the pointer and held down: a press is told by colour alone. `GroupBox`'s filled look has the cut of a row. Move: a part
  that keeps its old corner takes it
  with `cut`, such as `.cut(Cut::bottom_right(18.))` on a `Dialog` or `.cut(Cut::default())` on a square `Button`.
- **What is chosen turns over, the same way in every part: it is the plate, cut at its top right, and what it holds is
  drawn in the other look.** The chosen `ListItem`, `Tree` row, `SidebarMenuItem`, settings page and tab down the side
  were a step off the panel with a bar. The chosen `Button` (`selected`), `Pagination` page, `Carousel` slide and
  `Calendar` day were filled with the accent, and the chosen row of a `DataTable` was tinted. The accent now says only
  that something is on, new or this one, and `panel2` that the pointer or the keys are there. saseon's parts on a chosen
  row follow by themselves, and so do an app's own colours read from `cx.theme()` while a `List`, a `Tree` or a
  `DataTable` asks its delegate for a chosen row, or in `ListItem::suffix`. Move: a colour an app reads elsewhere for a
  child of a chosen row comes from `cx.theme().inverted()`.
- An `Empty` place stands on a field of dots, which leave what it says clear.
- The faint rings (away, set aside) and a join that is down are drawn at 0.8 of `muted`, where it was 0.75: they keep 3:1
  on the ground as on a panel.
- A `GroupBox` given a height fills it: its fill or its frame takes all of it, where it kept to its content.
- **The web gallery's `start` takes a screen and a group of parts after the example, and a preset last:
  `start(part, example, screen, group, look, scheme, preset)`.** Move: a page that loads `saseon_gallery.js` itself passes
  `null` for each it does not ask for.
- The brackets round a chosen `Piece` are in the ink, and what stays of one on a `Shelf` while the pointer carries it is as
  faint as any picture that is no longer how things are, 0.6 where it was 0.4.
- **`Step::Figure` is set in saseon's own lettering, 40px on 40px; it was Chakra Petch, 34px on 40px.** Its figures are
  all one width, so a value that changes moves nothing. `OtpInput` shows its digits in the lettering, and `NumberInput`
  and `TimeField` theirs in figures of one width. Move: a line that keeps the old look takes `Step::Banner`.
- **`Step::ALL` holds thirteen steps.** Move: an array written `[Step; 9]` becomes `[Step; 13]`.
- The rings (`draw::live_ring` and the others) are drawn in the icons' line, 1.25 units of 24 and never under a pixel. At
  16px they were two thirds of one.
- `Stepper`: the steps that are done are plates and the step at hand alone is the accent.
- `Breadcrumb`: the places on the way are muted, and take the ink and a line under the pointer. They were links in the
  accent.
- The chosen card of a `GridLayout` is ringed in the ink. `SpeechButton` is filled with the accent while it listens, and
  is no longer selected: its name says what it does.
- `saseon::test`: a scene counts only the pieces of an outline that have a length, so a ring has the same `edges` wherever
  it stands and on every system. Move: accept the scenes with a ring in them again (`cargo insta review`).
- `theme::in_mode` is no change of the app's theme any more: what observes `Theme` hears nothing, where it was told in
  every frame.
- Filled buttons joined in a `ButtonGroup` or a `DropdownButton` stand a seam apart, where their shared line did not
  show, and are cut once, as one plate.
- What is disabled is faded alike in every part, to 0.45. A `Checkbox`, a `Radio` and a `Switch` went to 0.4, and a
  switch in a line with its label faded twice.
- The ring of a `ProgressCircle` that cannot say how far it is turns as a `Spinner` does, once in 800 ms, and a chart
  draws in over 300 ms, as a page slides.
- `web/`: the utility `brackets` is in the ink, as what is chosen is; it was in the accent. `[--c:var(--color-accent)]`
  beside it has it as it was.
- `web/`: a filled command (`cmd-primary`) has its corner cut, and `cmd-plate` is the plate's. A line command and a ghost
  stay square.
- On macOS saseon asks only for the AppKit and Foundation bindings it calls. The first build of an app gets shorter once
  `gpui-base` does the same; until then that turns all of them on.
- **Working on saseon: the one check is `cargo xtask verify`, which was `cargo xtask check`.** `check` is Clippy alone
  and `test` the tests, the quick ones; both came with the words all our repositories share. `cargo xtask dev` opens the
  gallery (it was `cargo run -p saseon-gallery`), and `cargo xtask site --deploy` sends the homepage (it was `vp run
  deploy`). `cargo xtask compare` draws the gallery's whole screens and every part's examples beside its window.
- **`IconName::ALL` is GPUI Kit's: every name, a `&'static [IconName]`; the glyphs saseon draws are
  `IconName::DRAWN`.** Move: `IconName::ALL` where saseon's own glyphs were meant becomes `IconName::DRAWN` (the same
  array as before).
- `IconName::path` and `IconName::bytes` are `const fn`.
- **`Theme::change` takes GPUI Kit's arguments: `(mode, window: Option<&mut Window>, cx)`, the mode a `ThemeMode`
  or `None` to follow the system again.** To move: `Theme::change(Some(mode), window, cx)` becomes
  `Theme::change(mode, Some(window), cx)`, and `Theme::change(None, window, cx)` becomes
  `Theme::change(None, Some(window), cx)`. With no window it follows the app's look.
- Every part's `icon` (and `check_icon`, `loading_icon`, `Avatar::placeholder`, `Chip::new`, `CornerLabel::new`,
  `Button::icon_only`) takes `impl Into<Icon>`, as GPUI Kit's: an `IconName`, an app's `IconNamed`, or an `Icon`,
  one made from SVG bytes (`Icon::data`) too, which the part draws in its own ink. Code that passed a name still
  compiles.
- `AccordionItem::title` takes any element, as GPUI Kit's; words still name the section, and a title drawn otherwise
  is named with `AccordionItem::accessibility_label`.
- `Switch` draws the focus ring when the keyboard reaches it, as every other control does. It had a faint shadow (#154).
- **`MessageScroller::with_jump_button_label` takes the words, as GPUI Kit's; the words made from the number of rows
  that came are `with_jump_button_count_label`.** Move: `.with_jump_button_label(|unseen| …)` becomes
  `.with_jump_button_count_label(|unseen| …)`.
- `MessageScroller::new` takes a renderer that makes any element, as GPUI Kit's: a row made as a `MessageRow` still
  goes by its key, any other by its place.
- The enums GPUI Kit leaves open to an exhaustive `match` are no longer `#[non_exhaustive]`: the events of `ListState`,
  `DatePickerState` and the variants and entries (`ButtonVariant`, `TabVariant`, `TagVariant`, `AlertVariant`,
  `CommandEntry`, `NotificationType`, `PanelStyle`, …), so a Kit app's `match` without a `_` arm builds.
- **`DatePickerEvent::Change` carries a `date_picker::DateTime`, the days with their times, as GPUI Kit's.** Move: `DatePickerEvent::Change(date)` becomes `DatePickerEvent::Change(value)` with
  `value.date()` where the days alone are wanted.
- **`Progress::new` takes only the id and `Progress::value` a number from 0 to 100, as GPUI Kit's; a bar with no
  knowing how far is `loading(true)`.** Move: `Progress::new(id, "Copy").value(Some(0.42))` becomes
  `Progress::new(id).accessibility_label("Copy").value(42.)`, and one with no value gets `.loading(true)`.
- **`Skeleton::new()` takes nothing, as GPUI Kit's; without an `accessibility_label` it is a picture assistive
  technology passes by, where it stopped a debug build.** Move: `Skeleton::new(id)` becomes `Skeleton::new().id(id)`,
  or `Skeleton::new()` where it is not named.
- **`Link::new` takes only the id, as GPUI Kit's: its words come with `Link::label`, or as its children.** A link with
  no label and no `accessibility_label` is named by its address. `Link` is `Styled`. Move: `Link::new(id, "Docs")`
  becomes `Link::new(id).label("Docs")`.
- **`Icon::new` takes only the glyph, as GPUI Kit's, and an icon with no `accessibility_label` is a picture beside
  words, which assistive technology passes by, where it stopped a debug build.** Its id is its glyph's path unless
  `Icon::id` gives another. `Icon` is `Styled`: a size or a colour the app sets is laid over it, the colour on the
  glyph too. Move: `Icon::new(id, IconName::Inbox)` becomes `Icon::new(IconName::Inbox).id(id)`, or
  `Icon::new(IconName::Inbox)` where one icon of that glyph is named in the window.
- **`ButtonVariant` has GPUI Kit's other variants: `Secondary`, `Info`, `Success`, `Warning`, `Link`, `Text` and
  `Custom(ButtonCustomVariant)`.** Move: a `match` on it names them or ends in `_`.
- **`Button::new` takes only the id, as GPUI Kit's, and the words come with `Button::label`.** A button with an icon and
  no words is drawn square, named by its tooltip or else by its icon. `Button` is `Styled` too: a width, a margin or a
  colour the app sets is laid over how it is drawn. Move: `Button::new(id, "Save")` becomes
  `Button::new(id).label("Save")`; `Button::icon_only` stays as it was.
- **`ToggleGroup` is GPUI Kit's: any number of cells on at once, each apart, unless `single()` and `segmented()`**,
  which make it a choice of one drawn as one box, as it was. `Toggle` and `ToggleGroup` take Kit's `ToggleVariants`
  (`ghost`, `outline`, `with_variant`; the line language draws a toggle in its hair line either way) and a style
  (`Styled`), `Toggle` Kit's `tooltip_show_delay` (saseon's tooltips keep the platform's delay), and a group's `child`
  and `children` take anything into a `Toggle`. Move: a group that chose one writes `.segmented().single()`; one with
  `.wrap()` writes `.single()`.
- **`ListItem` is GPUI Kit's: `ListItem::new(id)` takes no title**, and draws its children, styled as a div is
  (`Styled`, the pointer's handlers), with Kit's `separator`, `check_icon` and `confirmed`, `secondary_selected`,
  `accessibility_label`, `suffix`, `on_mouse_down` and `on_mouse_enter`. saseon's name in one line is `title`, beside
  `leading`, `meta`, `new_mark`, `offline` and `action`. A row with neither a title nor an action is read by what it
  holds. Move: `ListItem::new(id, title)` becomes `ListItem::new(id).title(title)`.
- **`Tree::new` is GPUI Kit's: `Tree::new(state, render_item)`**, with `tree::tree`, `context_menu` and
  `scroll_bounce`: each entry is the app's `ListItem`, which the tree marks selected, disabled or right-clicked.
  saseon's rows of labels are `Tree::labels`. Move: `Tree::new(&state)` becomes `Tree::labels(&state)`.
- **`Input`, `Textarea` and `Editor` open a menu at a right press**, as GPUI Kit's do: the spelling guesses, Cut, Copy,
  Paste and Select All, or what their `context_menu` builds (`Textarea` and `Editor` have it now too). Its builder takes
  saseon's `native_menu::NativeMenu`, and `default_context_menu` and `spelling_context_menu` take any
  `input::ContextMenuItems`, that menu among them. Move: a builder that named `gpui_base::input::NativeMenu` names
  `saseon::native_menu::NativeMenu`.
- **saseon is GPUI Kit's facade, so an app written for GPUI Kit 1.0 moves by its name** (`gpui_kit` to `saseon`). Its
  root re-exports GPUI (`saseon::div`, `saseon::Window`; `extern crate saseon as gpui;` works), `base`, `application`
  and `is_mobile` beside saseon's own, and `saseon::component` is Kit's `gpui_kit::component`. `saseon::Size` is now
  GPUI's `Size<T>`, as `gpui_kit::Size` is. Move: a part's size is `saseon::component::Size`; a test module that wrote
  `use saseon::test;` writes `use saseon::test as snap;` (or names what it takes), since `saseon::test` now also
  carries GPUI's `#[test]`.
- **`dock` is GPUI Kit's**: `Panel` has Kit's methods, all with defaults (`title` draws an element from
  `&mut self, window, cx`; `tab_name`, `title_style`, `title_suffix`, `toolbar_buttons`, `dropdown_menu`,
  `zoom_control`, `inner_padding`, `title_bar`), with `PanelView`, `PanelHandle`, `PanelStyle`, `TitleStyle`,
  `PanelControl`, `DockToggleEvent`, `DragPanelPreview` and the `ToggleZoom` and `ClosePanel` actions. `DockSkin` is
  Kit's handle with its settings: `DockSkin::new(cx)` inside the area's constructor, and `DockSkin::dock_area` gives
  `(area, skin)`. A group's strip ends in the chosen panel's toolbar and a menu that zooms and closes it, and a dock
  has a button that closes it. Move: `fn title(&self, cx) -> SharedString` becomes `fn tab_name(&self, cx) ->
  Option<SharedString>` (the words) and, if it draws more, `fn title(&mut self, window, cx) -> impl IntoElement`;
  take the area from `dock_area`'s pair.
- **`Input` is GPUI Kit's**, with all its builders: `prefix` and `suffix` take any element (`IconName` draws itself
  as a 16px glyph in the text's colour, so `.prefix(IconName::Search)` still works), `appearance`, `bordered`,
  `focus_bordered`, `h`, `h_full`, `readonly`, `mask_toggle` (an eye that shows and hides a masked text; saseon's is in
  the tab order, pressed while the text shows, and has one name in the app's words, `mask_toggle_label`; #114),
  `content_type` (`InputContentType`: the system's autofill and a password's secure role), `role`,
  `accessibility_id`, `aria_label`, `tab_index`, `on_paste`, `token`, `on_token_click`, `on_token_hover`,
  `context_menu`, with `Styled`, `Selectable` and `FocusableExt`. Read-only is now the input's to say, as in Kit: it
  writes `readonly` to its state on every draw. Move: an app that called `InputState::set_readonly` passes
  `.readonly(true)` to the `Input`.
- `InputGroup` with `InputGroupAddon` (`InputGroupAddonAlignment`), `InputGroupButton`, `InputGroupText`,
  `InputGroupInput` and `InputGroupTextarea`, as GPUI Kit has them: one hair-line frame round a text control and the
  icons, words and buttons beside it, ink while it has the focus and the error's line when `invalid`. `InputToken`
  draws a token in the text. `Textarea` has Kit's `appearance`, `bordered`, `readonly`, `aria_label`, `tab_index` and
  `Styled`; `Editor` takes a `GutterStyle`; `input` re-exports `StepAction`, `InputContentType`,
  `default_context_menu` and `spelling_context_menu`. `IconName::EyeOff` is new.
- **`searchable_list` is GPUI Kit's**: `SearchableListItem` and `SearchableListDelegate` are Kit's traits, ported
  into `saseon-kit`, with `SearchableVec`, `SearchableGroup` (sections with headers) and `SearchableListChange`. An item
  can draw its row (`render`, `render_highlighted`) and the field (`display_title`); a delegate has sections,
  `position`, an async `perform_search`, `render_item`, `render_section_header`, `is_item_enabled`, `is_item_checked`,
  `on_will_change` (which may change or refuse a choice) and `on_confirm`. Move: `perform_search(&mut self, query)`
  becomes `perform_search(&mut self, query, window, cx) -> Task<()>` (return `Task::ready(())`), and a delegate of
  its own writes `position` (`self.iter().position(|item| item.value() == value).map(|row| IndexPath::default().row(row))`).
- `Select` has GPUI Kit's `title_prefix`, `highlight_matches` (matched words in bold), `menu_max_h`, `appearance`,
  `scroll_bounce` (kept, saseon's lists stop at their ends), `Styled` and `FocusableExt`, and `select` has `Caret`,
  `SelectGroup`, `SelectDelegate`, `SelectItem` and `SearchableVec`. **`menu_width` takes a `Length`** (a `px(..)`
  still goes in). `Combobox` has the same with `check_icon`, `render_trigger` (`ComboboxTriggerContext`) and
  `footer`; `ComboboxState::selection` gives the items chosen with where they are, and `ComboboxChange` is a
  `SearchableListChange`.
- **`Dialog` is GPUI Kit's**: `Dialog::new(cx)` (an `id` builder for a view that draws more than one), `title` takes
  any element (plain words still name it), `trigger` opens it over the window and `content` draws its body from
  `DialogContent`, `DialogHeader`, `DialogTitle`, `DialogDescription` and `DialogFooter`, with `DialogClose` (cancels)
  and `DialogAction` (runs OK) round any button; `footer`, `button_props` (`DialogButtonProps`), `close_button`,
  `margin_top`, `centered`, `w`, `max_w`, `overlay`, `overlay_closable`, `keyboard`, `entrance` (`DialogEntrance`,
  kept: saseon's dialog is there at once), `ParentElement` and `Styled`. `on_ok` and `on_cancel` take the
  `&ClickEvent` and return whether the dialog closes; `on_close` runs once it has. The close button is drawn unless
  `close_button(false)`, and the description is read by assistive technology. Move: `Dialog::new(id, title)` becomes
  `Dialog::new(cx).id(id).title(title)`; `.on_ok(|(), window, cx| { …; window.close_dialog(cx) })` becomes
  `.on_ok(|_, window, cx| { …; true })`; `.on_close("Close", f)` becomes `.on_close(f)` with `f` taking a
  `&ClickEvent`; `width(320.)` takes pixels as before. `note`, `detail`, `action`, `focus_on_open` and `track_scroll`
  stay, saseon's own.
- **`AlertDialog` is GPUI Kit's**: `AlertDialog::new(cx)` asks with OK alone, and `confirm()` (or `show_cancel(true)`)
  adds Cancel; `icon`, `title` and `description` take any element (an `IconName` is drawn in its box and on the
  go-ahead, as before), and it has `trigger`, `content`, `footer`, `button_props`, `cancel_variant`, `width`,
  `close_button`, `keyboard`, `margin_top`, `centered`, `entrance`, `ParentElement` and `Styled`. `on_ok` and
  `on_cancel` return whether it closes. Move: add `.confirm()` where Cancel was drawn, write `AlertDialog::new(cx)`,
  and end `on_ok` and `on_cancel` with `true`.
- **A `Button` without `on_click` is live, as GPUI Kit's**: it takes the pointer, the keys and the focus, and only
  `.disabled(true)` dims it. That is what lets a plain button in `DialogClose`, `DialogAction` or a trigger answer.
  Move: a button meant to be unusable says `.disabled(true)`.
- **`Notification` is GPUI Kit's**: `info`, `success`, `warning` and `error` with their message, `NotificationType`
  (its icon in the success, warning or error fill), `title` over `message`, `action` (a button built with the
  notification's own `Context`, which `dismiss` closes from), `content`, `on_click` (a press closes it), `on_close`
  (once it has gone), `placement`, `delivery` (`NotificationDelivery`: the system's notification centre too, or
  alone, through `system` and `in_app_and_system`) and `Styled`; words alone push one (`push_notification("Saved",
  cx)`), and `(NotificationType, words)`. The window's layers hold each as a view of its own, stack them at each
  place, show as many as `theme.notification.max_items`, and give each a close button under the pointer. `Theme` has
  Kit's `notification: NotificationSettings` (`placement`, `margins`, `max_items`, `width`, `delivery`), which a new
  look keeps, and `Theme::update`. saseon's `icon`, `part` and `accessibility_label` stay. Move: a notification no
  longer needs an icon or a sentence; one without a sentence is read by its title and message, or its parts.
- `ListDelegate` has GPUI Kit's `render_initial`, `loading` and `render_loading`, `set_right_clicked_index`,
  `has_more`, `load_more_threshold` and `load_more`: a list asks for more rows as it nears its end, shows three muted
  bars while its rows are coming, and keeps the row a right press is on (`ListState::right_clicked_index`).
- Every module re-exports what GPUI Kit's re-exports of the behaviour layer: `input` its editor's decorations,
  completions, LSP providers, actions and rope types; `dock` its layout types; `styled`, `text`, `tooltip`,
  `popover`, `hover_card`, `slider`, `grid_layout` theirs. `component` has `Root`, `TITLE_BAR_HEIGHT`, `IconNamed` and
  `live_region`; `assets` has `IconName`; `progress` has `ProgressCircle`.
- The homepage reads as a short book: a masthead, a quiet title with the two install lines, four figures, twelve
  numbered chapters (the principles as a list, whole screens, the platforms, an index of every part, colour with its
  token table folded, type, form, dots, drawing, icons, saseon and GPUI Kit, how to begin) and a colophon. The modules
  list is gone; the parts index and the parts' pages say it.
- The gallery's web build is made for size (opt-level `s`, LTO, one codegen unit, no debug info or name section):
  16 MB, down from 30 MB, under the 25 MiB a host takes for one file.
- **GPUI Kit's names where saseon had its own** (#132). Move: rename the call.
  - `Button::expanded` is `Button::aria_expanded`.
  - `Dialog::on_confirm` is `Dialog::on_ok`, as `AlertDialog`'s already was.
  - `Progress::tone` is `Progress::color`, taking a `Tone` as `Spinner::color` does.
  - `Slider::axis` is no longer public: `Slider::horizontal()` and `Slider::vertical()`, Kit's, lay it out.
- `Select::icon`, `Combobox::icon`, `PopupMenuItem::icon` and `PopupMenu::menu_with_icon` take `impl IconNamed`, an
  app's own glyph too, as every other `.icon(…)` does. Nothing to move for an `IconName`.
- **`component::Size` has GPUI Kit's `Size::Size(Pixels)`**, a size in pixels, with Kit's `as_str`, `from_str`,
  `table_row_height`, `table_cell_padding`, `smaller`, `larger`, `max`, `min`, `input_px`, `input_py` and
  `From<Pixels>`, and Kit's `StyleSized` (at the root and in `component`) styles an input, a list or a table cell at a
  size. Move: a `match` on `Size` adds an arm for `Size::Size(_)` (saseon's parts draw it as `Medium`).
- Notifications are the behaviour layer's toasts, kept by its `ToastManager` and stacked by its `ToastStack` as GPUI
  Kit's are: the newest at the top right over the others, which show their edge; the pointer or the focus on the stack
  opens it and stops the five seconds. A toast fills the stack's width (360px), is an alert to assistive technology
  (it was a status), and stays through a short way out when it is taken away.

### Added

- The desktop gallery shows render FPS, the longest frame interval and a count of slow intervals in its footer.
  Toggle it with Cmd+Shift+F on macOS or Ctrl+Shift+F on Windows and Linux.
- `SidebarMenuItem::submenu_guide(false)` hides the line beside a submenu without changing its indentation.
  The Sidebar reference shows both settings.
- `scroll::SmoothScrollHandle`, a scroll handle whose area can glide: `glide_to_top_of_item` and `glide_to` take it to a
  child or an offset over 300ms, and up to 600ms for what is far off. The wheel, a hand on the scrollbar and a later glide
  take the area over from where it is, and under reduced motion it jumps. `target_item` is the child to mark in a list
  beside it. An element takes it with `track_scroll` as it takes a `ScrollHandle`. (#211)
- Three more schemes, saseon with another signal: `Scheme::JIKSEON` (직선, orange), `Scheme::GOKSEON` (곡선, coral) and
  `Scheme::NEUNGSEON` (능선, green), and their palettes, with `APRICOT` and `PAPER`. The web has them in `web/themes/`. (#209)
- `styles::Controls` and `StyleSheet::controls`. An app picks one way of making controls for itself or for a region, beside
  any scheme of its own. (#209)
- `draw::Lift`, how far a shadow falls: `Float` for a box beside its control, 10px, and `Dialog`, 16px. `draw::shadow`
  casts it for a box of an app's own, and `Plate::lift` for a plate that stands over a drawing, a map or a picture. In
  `web/line.css` they are `--lift-float`, `--lift-dialog`, `--shadow` and `--deep-shadow`, and the utilities
  `lift-float` and `lift-dialog`. (#204)
- `saseon-web`, the line language for pages a server writes, with no Tailwind, no Skeleton and nothing to build: one
  stylesheet of a scheme, the tokens of `line.css` and the parts of `web/page.css`, the script `web/page.js` and the
  fonts, compiled in. It is not published yet.
- GPUI Kit's builders saseon lacked: `Button::{role, accessibility_id, aria_selected, debug_selector}`,
  `Avatar::debug_selector`, `SidebarHeader::debug_selector`, `SidebarFooter::debug_selector`, `Popover::trigger_style`,
  `Editor::{appearance, aria_label}`, and a style on `TitleBar` and `Kbd` (`Styled`).
- At GPUI Kit's places: `component::{h_resizable, v_resizable, resizable_panel, ResizableState, …}`,
  `dialog::{Confirm, Cancel}`, and `locale` and `set_locale` at the root and in `component`.
- `BoardVariant::Neural` draws a network of nodes with breathing contours and flexible links. The board
  respects reduced motion. Selection settles on a spring. Try it with `?screen=desk&preset=neural`.
- `motion::PageSlide` slides a page along the navigation axis. The Industrial desk uses it for Desk, Settings and Log.
  Narrow windows now keep the three pages available across the top. The selection brackets travel between monitors,
  the spare column slides into place and meters follow new readings. Reduced motion skips these transitions.
- Apps can install a `styles::StyleSheet`, scope overrides to a group and use `Button::appearance` on one command.
  `StyleSheet::corners` sets a common edge for commands, panels, rows, tabs and monitors.
  The five presets leave colours to the app. Use `theme::in_scheme` for a local palette and `Scheme::with_token`
  for one light and dark pair. The optional `shadcn` feature reads literal OKLCH variables from CSS.
- The gallery's Styles screen puts two working panels side by side. Select a channel or adjust its level in either
  to see both change. Open it with `SASEON_SCREEN=styles cargo xtask dev` or `/gallery/?screen=styles`.
- **Whole screens in the gallery**, to begin an app from (`gallery/src/screens/`): a control desk, instruments with an
  alarm, settings, and every state a part has on one page. They are made of saseon's parts alone, with no shape, colour
  or size of a letter of their own, work with the keyboard and stand in a phone's window too. The gallery's Screens page
  shows each in every scheme and look, `/gallery/?screen=desk` one alone, and the homepage has a chapter of them.
- **saseon's own lettering, Saseon Stencil**, for the name of a place and for what is measured: a font cut as a stencil
  is, drawn for saseon (OFL-1.1). It has the capitals of the languages written in Latin letters, which small letters
  show, so a title is written `Desk` and read as a word; figures all one width with the signs beside them, a dash for a
  value not known and a space (U+2007) for a figure that is not there; and the marks and arrows an instrument needs.
  Korean is set in the system's font beside it, as bold. `saseon-assets` compiles it in (`fonts::STENCIL`) and
  `web/line.css` brings it (`font-stencil`). `cargo xtask lettering` makes the file from its drawing.
- `plate::Plate`, a box filled with a `Fill` and cut at its top right, for the one thing a window is about. What stands on
  it is drawn in the look that reads there: on the accent a button has its line and its words in dark ink, and a filled
  one turns over. `Theme::on(fill)` is that look, for any fill, and `theme::on_fill` draws an element in it.
- `Button::dial`, a round key: a ring round an icon, 36, 48 or 56px across. With `on_hold` its own ring fills from the
  mark at its top while it is held, by the pointer, a finger, Space or Return.
- `ListItem` at `Size::Large`, the row of a thing among a few, such as a device: 76px high, its name in the display face
  and a fact under it. `StatusBar` at `Size::Large` says what is going on now in words read from across the room, and so
  do the values of a `DescriptionList::strip` at `Size::Large`.
- `draw::brackets`, the four corners round what is chosen where it stands free.
- `readout::Readout`, one measured value: its figures in saseon's lettering, its unit small beside them on the same line,
  its name over them. It keeps room for the `widest` value it will show, so nothing beside it moves; a code is shown and
  read in groups (`grouped`), an old value says how old it is (`stale`), and one not known is a dash.
- `meter::Meter`, where a value stands in its range: a row of slanted strokes lit up to it. Past its `limit` they are
  thicker, lit or not. It has the role of a meter, with its value and its range.
- `lamp::Lamp`, what state a thing is in: on, waiting, away, new, failed or off (`LampState`), each a ring of its own
  shape with its word beside it, or only read (`ring_only`). `draw::WaitingRing` and `draw::failed_ring` are its new
  rings.
- `DescriptionList::strip` puts every pair in one row, each as wide as it is, a fact under its name.
- `Step::Sign` (50px, the name of a place), `Step::Banner` and `Step::Name` (36px and 18px, a thing's name) and
  `Step::Value` (14px mono, a fact that is looked for), and `Step::name`. `web/line.css` has every step as a utility:
  `step-sign`, `step-figure`, `step-body` and the rest.
- **A board in dots.** `Board::with_variant(BoardVariant::Dots)`, and `Shelf`'s, draws one field of faint dots on a lattice
  at 45 degrees and each `Piece` as a small screen of lit ones. Which dots are lit tells its state: all of them when it is
  there, hatching when it is away, every other one of its edge while it waits. A free `Slot` is an edge of small dots with
  a crosshair, and what stands in a taken one steps back to hatching. Plates stay the default. The dots fall on whole
  pixels of the screen, so each looks as the next, and get no larger than 8px: in a larger board the field goes on round
  the cells. In small cells a name is as large as in a row, 14px.
- `Piece::pointer` shows a pointer on a piece, and in dots those round it swell until they run together, still under
  Reduce Motion. `Piece::wall` shows a bar on a side where nothing goes on. `Board` takes a style, such as a height, and in
  dots the field goes on round its cells.
- `draw::field`, a field of dots for a place nothing stands in, `Theme::field`, its colour, and `draw::Dot`, how large a dot
  is by what it says. `web/line.css` has `--field`, `--dot-*` and the utility `dots-6`.
- `saseon::test`: a scene writes a picture repeated edge to edge as one line with how many `tiles` it is.
- `theme::on_plate`, which draws an element and what is in it as it stands on the plate, `Theme::inverted`, the theme it
  is drawn in, `Theme::floating`, that of a box which opens over the window from there, and `Theme::scope`, which has
  `cx.theme()` be a theme while something is made.
- Steps of form, named by their use, beside `Space` and `Step`: `draw::Chamfer` (how deep a corner is cut: a key, a row, a
  plate, the window), `draw::Stroke` (how thick a line is), `draw::Hatch`, `draw::Fade` (how much of itself a thing that
  is not now keeps) and `motion::Pace` (how long a change takes). `draw::cut` makes a plate's cut from a `Chamfer`, and
  `ThemeStyled::fade` draws a box as faint as a `Fade` says. `web/line.css` has the same steps as custom properties
  (`--cut-row`, `--stroke-mark`, `--pace-answer`, `--fade-disabled`), and `cut-tr-row` takes one.
- Features that leave parts out, so that an app compiles less: `parts` (every part no other one stands on, from
  `accordion` to `tree`), `chart`, `diff`, `carousel` and `speech`. All are on by default; an app that uses none of them
  takes saseon with `default-features = false`. The README says what each holds.
- `window::put_away(window, cx)` takes one window off the screen and keeps it, on macOS, as an app does that stays in the
  menu bar when its window is closed. `Window::activate_window` brings it back. `App::hide` hides every window of the app
  and lets the system show them all again. `window::is_put_away` says whether one is, and Cycle Through Windows passes it
  by. (#138)
- `live_picture`: a picture that changes in parts while it is shown, as another computer's screen, a camera or a game
  does. The app gives it as `Tile`s; one that is a clone of a tile shown before is not uploaded again, and one that is
  gone leaves the window's atlas. `LivePicture` draws all of it in its box, sharp where the box has its pixels,
  `LivePictureState::pixel_at` says which pixel a place in the window is on, and `Pointer` says what the pointer looks
  like over it: the system's, none, or one the app gives. On macOS the system itself shows that one, so it moves apart
  from the window's frames (#137); on Windows it is drawn in the window in place of the system's (#135).
- `board`: a grid of cells things stand in, for a reader to arrange. A `Board` holds a `Piece` in each cell, a `Join`
  between two neighbours (live with a word over it, or down) and, while something is being placed, a `Slot` over each
  cell that takes it or refuses. A `Shelf` beside it holds what has no cell yet. A piece is there, in the accent, not
  settled, out of reach, new or set aside (`PieceVariant`), stands on a foot if asked, and has small commands under it;
  the pointer picks it up and the arrow keys move it, and what a move does is the app's (`Board::on_drag`,
  `Piece::on_nudge`). (#165)
- `keys::pressed_key`: the key of the key event being handled by its place on the keyboard, left and right apart, for
  what is typed into elsewhere (macOS) (#135).
- `IconName` names GPUI Kit 1.0's whole icon catalog, 1830 names: saseon's glyphs, and Lucide 1.43.0's for the rest,
  their lines in the line's stroke (ISC; `assets/LICENSE-LUCIDE`). `Assets` still holds only saseon's; `AllAssets`
  holds every one and `icon_assets!(Extra, [Coffee, Bike])` only those named, as GPUI Kit's, at `saseon::assets`.
  `Assets::new` and `AllAssets::new` take Kit's endpoint and leave it.
- `IconNameExt`, GPUI Kit's: `IconName::Search.view(cx)`.
- `plot::IntoPlot`, GPUI Kit's derive that makes an app's own `Plot` an element, from the new crate
  `saseon-kit-macros` (`kit/macros/`, Apache-2.0, as Kit's code is). It finds saseon under the name the app gives it.
- `color_picker::ColorSelect`, GPUI Kit's colour field for forms: as tall and as framed as the inputs beside it, a
  square of the colour, its hex code and a chevron (or its `placeholder`, muted), opening the picker's palette. Both
  pickers are `Focusable`.
- `Toolbar::child` takes a `ToolbarGroup`, which is `Sizable` and an element of its own, as GPUI Kit's; a group given
  so is the toolbar's group, as with `Toolbar::group`.
- `TabBar::axis(Axis::Vertical)` runs a bar's tabs down the side of a window: a 64px column of icons on the panel, each
  tab named in a tooltip at its right, the chosen one a step off the panel with a bar of the signal colour down its left
  edge. Up and Down move the focus between them. `Tab::dot` marks one whose page has something new. GPUI Kit's `TabBar`
  runs along a row only (#116).
- `TabBar::child` and `children` take a tab's words or its glyph (`&str`, `String`, `SharedString`, `Icon`,
  `IconName` are `Into<Tab>`), as GPUI Kit's.
- `CommandItem` and `CommandGroup` are `Into<CommandEntry>`, as GPUI Kit's.
- `Size` and `DialogEntrance` are read and written with serde, as GPUI Kit's, for an action that carries one.
- `cut(Cut)` on `Button`, `Chip` and `Toggle`, square unless told, and on `Popover`, `Dialog`, `AlertDialog` and
  `Notification`, which keep their bottom right corner cut unless told: the app chooses the corners, as it does on a
  `Card`. The fill, the line and the focus ring go along the cut in every state (#134).
- `Button::icon` takes a `Spinner` or a `ProgressCircle` as well as a glyph (`button::ButtonIcon`,
  `ButtonIconVariant`), as GPUI Kit's; a spinner or a ring stays while the button is loading.
- `Button::on_hold(time, action)`: a button that runs only once it has been held for `time`, for a command that is hard
  to take back. The pointer, a finger, or Space or Return on the focused button holds it; let go early and nothing runs.
  A ring stands in for the pointer on it and fills with the accent over `time`, whole at once under reduced motion.
  Assistive technology reads its tooltip after its name ("Hold to stop") and how far the hold has come, 0 to 100 (#117).
- `Button::hold_hint` says for a moment that a hold ended early ("Keep holding"), in place of the tooltip and to
  assistive technology, while the button's icon swings, held still under reduced motion. `Button::on_let_go` tells the
  app (#131).
- `saseon::test::SceneTest::draw_after_waiting`, with `test-support`: draws the frame after the app's clock has moved on
  from the input, so what is halfway through its time shows (#117).
- `saseon_assets::hold` keeps SVG bytes in saseon's asset source under a path of their own, for a part to draw an
  icon made from bytes.
- `Input::list` offers a `ListState`'s rows under the input as the text is typed, as GPUI Kit's and an HTML
  `<input list>`: the list searches with the text, Down and Up go along the rows, Return chooses one (the delegate's
  `confirm` writes it) and Escape puts it away; Return with no row selected sends `PressEnter` with the typed text.
  It floats in saseon's box, as wide as the input.
- A long press on an `Input`, a `Textarea` or an `Editor` shows a handle at each end of the word it chose, which the
  finger drags, and in a row over them Cut, Copy, Paste and Select All, those that do something now, as GPUI Kit's do.
  It chose the word and showed nothing (#120).
- Text a finger chose in a selectable `TextView` has a row over it with Copy and Select All. It had its handles, and no
  way to copy it (#147).
- The menus of an input, at a right press and at a long one, have Cut, Copy, Paste and Select All in the words the app
  gives `app::install` and `app::set_words`. They were in English in every app (#120).
- `WindowExt::focused_input` and `has_focused_input` give the input that has the focus, whichever kind, as an
  `input::AnyInputState`, as GPUI Kit's; each input files itself as it is drawn. An app's own type that implements
  `WindowExt` adds the two methods. `TabBar::context_menu` opens a menu for a tab from its place, and
  `PopupMenu::link_with_icon` a link with its own icon.
- More of GPUI Kit's: `PopupMenuItem::element` and `PopupMenu::menu_element`, `menu_element_with_icon`,
  `menu_element_with_check` and `menu_element_with_disabled` draw a command's row; `PopupMenu::external_link_icon`;
  `PopupMenu::rebuild` makes an open menu again. `Tooltip::action` shows the key after the words, and
  `Tooltip::build` gives the tip as a view for GPUI's `tooltip`. `ThemeStyled::popover_style` gives an app's box the
  look of a floating one. `Icon::view`; `List` is `Styled`; a `SidebarHeader` or `SidebarFooter` opens a
  `dropdown_menu`; `Textarea::token`, `on_token_click` and `on_token_hover`.
- Glyphs for `TrendingUp`, `TrendingDown`, `Save`, `Image` and `AtSign`, and Kit's `Sparkles` draws `Spark`.
- More of GPUI Kit's builders: `Field::label_fn` and `Field::description_fn` draw the name and the line under it;
  `AccordionItem::title_style` and `content_style`; `SidebarMenuItem` is `Styled`, with `label_style` and
  `context_menu`; `QuestionnaireChoice::indicator_style`, `content_style`, `shortcut_style`, `render_indicator` and
  `render_shortcut`.
- GPUI Kit's `MessageScroller` builders: it is `Styled`, and `with_content_style`, `with_list_style` (its padding is
  the room around the rows, as `inset`), `with_row_style`, `with_jump_button_style` and `with_jump_button_renderer`
  refine its parts; `with_jump_button_transition` and `with_bottom_fade` are taken and not drawn.
- GPUI Kit's input builders: `NumberInput::suffix` holds an element after the value and `NumberInput::appearance(false)`
  draws it without its field; `Editor::readonly`, `Editor::on_paste` and `Editor` is `Styled`; `Textarea::on_paste`
  takes a paste before the text does when its handler answers true; `InputGroupButton::dropdown_caret`, and an
  `InputGroupButton` opens a `dropdown_menu` as a `Button` does.
- More of GPUI Kit's builders: `CommandItem::child`, a row drawn by the app, its words still naming and finding it;
  `Command` is `Styled` and `Sizable` (a large palette has a medium search field), and `Command::rounded` is taken and
  not drawn. `Slider::reverse` fills from the mark to the far end; `TimeField::invalid` lines the field in the danger
  tone; `Icon::rotate` turns a glyph or a picture; `ProgressCircle` holds children at its centre; `TabBar::max_width`.
  `Radio::disabled`, `Rating::disabled`, `ListItem::selected` and the tab variants (`pill`, `outline`, `segmented`,
  `underline`, `folder`, taken) work without their traits in scope, as Kit's.
- Every name of GPUI Kit's `IconName`: 56 glyphs drawn in saseon's lines (`Bell`, `Globe`, `File`, `CircleCheck`,
  `SortAscending`, the panels, the batteries and the rest), and Kit's names for 15 glyphs saseon already drew
  (`TriangleAlert` draws `Warn`, `StarFill` `StarFilled`, `RotateCw` `Refresh`, `WindowClose` `Close`, …), which
  `IconName::ALL` does not list again. `Github` is a branching line: saseon draws no brand.
- `PopupMenu`, `AccordionItem` and `SidebarMenuItem` take `when` and `map` while they are built, as GPUI Kit's.
- `DatePickerState::time_precision`, `hour_cycle`, `default_time`, `set_date_time` and `date_time`, as GPUI Kit's: a
  time field under the calendar, a day chosen keeping it open for the time, each change told as it happens.
  `DatePickerState::disabled_matcher` puts days out of reach, `set_year_range` bounds the year view, and
  `DatePickerState::number_of_months` sets the months unless the picker does. `DatePicker::appearance(false)` draws the
  field without its box, and `DateRangePreset::date_time` is a preset with its time.
- `Alert::info`, `Alert::success`, `Alert::warning` and `Alert::error`, `Alert::title`, `Alert::banner` and
  `Alert::visible`, as GPUI Kit's: a title over the words, read with them; a banner runs edge to edge, lined only below,
  without its title. An alert's words may be rich text (`text::markdown`), as `Alert::new` takes a `text::Text`, and
  `Alert` is `Styled`.
- `Checkbox::indeterminate`, as GPUI Kit's: a dash on the accent, read as mixed, which asks to be checked when pressed.
- `PopupMenu::submenu`, `PopupMenu::submenu_with_icon` and `PopupMenuItem::submenu`, as GPUI Kit's: a row that opens a
  menu of its own beside it, under the pointer or by Right, Return or Space, Left coming back; a command chosen there
  goes where the first menu's would and closes every menu. `PopupMenu::scrollable` and `PopupMenu::max_h` let the rows
  scroll, and `PopupMenu::check_side(Side::Right)` puts the options' checks at the end of their rows.
- `GroupBoxVariant::as_str` and `GroupBoxVariant::from_str`, GPUI Kit's names; `Rating::with_size` without `Sizable`
  in scope, as Kit's own; the questionnaire's parts are `Sizable`, taken and not used, as saseon draws one size.
- `Tab` has GPUI Kit's `disabled`, `prefix` and `suffix` and is `Styled`; `TabBar` has `prefix`, `suffix`,
  `track_scroll` (the tabs scroll across) and `menu`, taken and not drawn, as the bar scrolls. `tab::TabVariant` and
  `tab::TabVariants` give both Kit's `pill`, `outline`, `segmented`, `underline` and `folder`, which saseon takes and
  draws in its one look: the line language's box with the chosen tab filled.
- GPUI Kit's smaller builders: `Checkbox`, `Radio` and `Switch` take a `tooltip` (and `tooltip_show_delay`, taken and
  not used), and `Checkbox` and `Radio` hold children after their label; `Button::on_hover` hears the pointer come and
  go; `Spinner::ease` eases each turn; `Tag::rounded` and `Tag::rounded_full` are taken and not drawn, as a tag keeps
  its cut corner.
- `Popover` and `HoverCard` take children, drawn in the box after what `content` makes, and are `Styled`: a width or
  the room round what they hold is laid over the box's inside, as GPUI Kit's. `Popover::boundary` keeps the box inside
  other bounds than the window's; `Popover::arrow` is taken and not drawn, as the line language draws no arrow.
- More parts are `Styled`, as GPUI Kit's: `Avatar`, `Checkbox`, `Collapsible`, `Empty`, `EmptyHeader`,
  `EmptyContent`, `InputGroupButton`, `NumberInput`, `ProgressCircle`, `Radio`, `RadioGroup`, `Separator`, `Skeleton`,
  `Switch`, `TabBar`, `Toolbar` and `ToolbarGroup`. A width, a size or a margin the app sets is laid over how saseon
  draws them.
- `Button` has the rest of GPUI Kit's builders. `secondary` is outlined as the default is; `info`, `success` and
  `warning` are drawn as `danger` is, in the secondary, success and warning roles, filled or with `outline`; `link` is
  words in `signal`, underlined under the pointer, and `text` words in the ink, both with no line and no room round them;
  `custom(ButtonCustomVariant::new(cx).color(..).foreground(..).hover(..).active(..))` takes the app's own colours.
  `loading` turns a glyph in place of the icon (`loading_icon`, the loader unless told) and takes no press while keeping
  its look; `compact` halves the room round the words; `dropdown_caret` adds a caret; `active` lays a style over it
  held down. `tooltip_show_delay` and `tooltip_with_action` are taken, the tip shown alone. The toned words and fills
  meet 4.5:1 in every scheme and look.
- `questionnaire::QuestionnaireChoiceDescription`, GPUI Kit's second line for a choice the app composes itself: small
  and in the muted ink, as a choice's own description, or body text when large.
- `DatePicker::presets` puts GPUI Kit's `DateRangePreset`s in a column beside the calendar: `DateRangePreset::single`
  names a day and `DateRangePreset::range` a span, and a press on one chooses it, closes the calendar and sends
  `DatePickerEvent::Change`. Kit's `DateRangePreset::date_time` waits for a picker with a time. The gallery shows them.
- `Label` has GPUI Kit's builders: `id`, `secondary` (a second part in the muted ink), `masked` (a dot for each
  character) and `highlights`, which marks a search's words in `signal`, every place they are or, with
  `HighlightsMatch::Prefix`, only at the start (`label::HighlightsMatch`).
- `diff`, GPUI Kit's patch review: `DiffFile::parse` reads a unified patch (`parse_conflicts` a file with conflict
  markers), a `DiffState` holds its files, and `Diff` draws them split or unified, with folds, inline changes, hunk
  separators, conflicts and their resolution, decorations, gutter markers, annotations, line and text selection and
  copy, all taken into `saseon-kit` with Kit's tests. Drawn in the line language: the mono face on the panel, added
  lines tinted with the success role and removed ones with the error role, its buttons saseon's ghost buttons, the
  focus ring around it while the keys go to it (#154).
  `highlighter` is Kit's without a parser (`SyntaxHighlighter`, `Language`, `LanguageConfig`, `LanguageRegistry`), so
  a diff is not syntax-highlighted unless the app gives it `DiffState::with_syntax_highlighter`; Kit's
  `HighlightTheme` is its colour, which saseon's theme replaces. `IconName::ArrowDown` and
  `IconName::ChevronsUpDown` are new.
- `speech`, GPUI Kit's speech input: `SpeechState` (taken into `saseon-kit` with `SpeechRecognizer`,
  `RecognitionSession`, `SpeechSink`, `AudioInput`, `AudioSink`, `AudioFormat`, `SpeechError`, `SpeechEvent` and
  `SpeechStatus`) captures from the app's input, recognizes with its recognizer and reports the text; `SpeechButton`
  starts and stops it, `SpeechIndicator` moves with the voice inside it and `SpeechWaveform` draws the levels as bars or,
  `liquid`, a water surface, in the accent while it listens. saseon has no microphone or system recognizer yet, as Kit
  without its `speech` feature: the app gives both. `IconName::Mic` and `IconName::Square` are new.
- `setting`, GPUI Kit's settings, with Kit's builders: `Settings` (a sidebar of `SettingPage`s, under the headings of
  `SettingSection`s, with a search, beside the page on display), `SettingPage`, `SettingGroup`, `SettingItem` and
  `SettingField` (`switch`, `checkbox`, `number_input` with `NumberFieldOptions`, `input`, `dropdown`,
  `scrollable_dropdown`, `element` with `SettingFieldElement`, `render`; `default_value` and `on_reset`), with
  `SettingsState` (`set_selected_index`, `reveal_item`, `set_query`), `RenderOptions` and `SelectIndex`. A page shows
  a button that resets what it shows while a setting differs from its default, and one narrower than 480px sets each
  title over its field. Written in saseon, from its own parts: a revealed setting is tinted in the selection's fill
  for up to 10 seconds and named to assistive technology. `SidebarMenuItem` has Kit's `request_open`, and its `icon`
  takes an `Icon` as well as an `IconName`; `Icon` is `Clone`.
- `native_menu`, GPUI Kit's menu the system draws, popped up at a point and free to reach past the window's edge:
  `NativeMenu` with Kit's builders (`menu`, `menu_with_disabled`, `menu_with_check`, `menu_with_icon`,
  `menu_with_icon_disabled`, `menu_with_icon_and_disabled`, `separator`, `submenu`, `is_empty`, `show`) and
  `From<gpui::Menu>`; a command sends its action to what has the focus. macOS draws it with `AppKit` and Windows with
  Win32 (`saseon-os`'s `menu`, written for saseon; `saseon_core::native_menu`); Windows draws no icon yet. Elsewhere,
  and in a test window, saseon draws it as a `PopupMenu` at the point, where a submenu is its name over its commands.
- `Icon` has GPUI Kit's `Icon::default()`, `Icon::data` (an SVG of its own, drawn in its own colours) and
  `From<IconName>` (any `IconNamed`).
- `carousel`, GPUI Kit's slides shown one at a time, with Kit's builders: `Carousel` on a `CarouselState`
  (`with_axis`, `with_looping`, `with_selected_index`; `CarouselEvent::Change`), a `CarouselContent` of
  `CarouselItem`s, `CarouselPrevious` and `CarouselNext` outside the frame's edges, and a `CarouselPagination` of
  `CarouselPaginationItem`s. The frame, its track, the drag, the wheel, the trackpad's swipe and the loop are Kit's
  (`saseon_kit::carousel`); the arrows of its axis, Home and End move it. saseon draws the controls on its own
  `Button` (a chevron, or what the control holds), a number for each slide filled with the accent while it shows, and
  its cut ring round the frame while the keyboard holds the focus. `CarouselContent::snap_spring` sets the spring a
  slide snaps with, Kit's `spring_move` unless set.
- `Button` holds children, as GPUI Kit's does: what it holds is drawn in place of its words, which stay its accessible
  name.
- `attachment`, GPUI Kit's attached file, with Kit's builders: `Attachment` (a chip across or a card that stands;
  `on_click`, `on_remove`, `on_retry`, `progress`, `tooltip`, `status`) of `AttachmentMedia`, `AttachmentContent`
  (`AttachmentTitle`, `AttachmentDescription`) and `AttachmentActions`, in an `AttachmentStatus`, and
  `AttachmentGroup`, a row that scrolls across with ends that fade. Drawn in the line language: square, edged with a
  hair, dashed while pending and in the error's line when it failed; an upload is an accent bar along its foot, a busy
  picture is veiled under a ring or a spinner, and the close button shows at its corner under the pointer. Unlike
  Kit's, a failed card with words carries one Retry, after its description, and the ends of a group show and hide at
  once. The gallery has a page for it.
- `message`, `bubble` and `marker`, GPUI Kit's parts of a conversation, with Kit's builders: `Message` (an avatar,
  `MessageHeader`, `MessageContent`, `MessageFooter`, at the start or the end by `MessageAlignment`) in a
  `MessageGroup`; `Bubble` with its `BubbleContent`, `BubbleVariant`s, `BubbleReactions` on an edge and
  `BubbleGroup`; and `Marker` (`MarkerVariant`: plain, between hair lines or over one; `MarkerIcon`, `MarkerContent`,
  a spinner or shimmering words while `loading`). Drawn in the line language and square: one's own bubble in the
  accent, another's a step off the panel, the header, footer and markers muted at the label's step. The gallery has a
  page for them.
- `DataTable`, GPUI Kit's table of many rows, over a `TableState` the app's `TableDelegate` fills, with Kit's
  methods and their defaults: `Column` (`ColumnFixed`, `ColumnSort`), `ColumnGroup` rows over the header, sorting by
  one column or many (`multi_sort`, Shift adds a column), the selection of a row, a column or a cell (with a row
  header) and its `TableEvent`s, columns resized by their edge (pressed twice, `fit_column` fits one), moved by
  dragging their header, and fixed at either side; frozen rows, the delegate's context menu on the right button,
  `load_more` near the end, `visible_rows_changed`, `visible_columns_changed`, `dump` and `dump_range` for writing it
  out, and the keys: the arrows, Home and End, the page keys and Escape. It draws only the rows in view, on the panel
  in the line language: the names muted over an ink rule, a hair between rows, the selection filled, a selected cell
  ringed in the accent; a screen reader reads a table, or a grid when rows or cells are selected. The gallery's table
  page has it. Not yet: Kit's bounce at the ends of the scroll (`scroll_bounce` is kept and does nothing), and the
  groups over the header scroll with the columns, fixed ones too.
- `TitleBar::title_bar_options()` and `TitleBar::window_options()`, GPUI Kit's: the options of a window that draws its
  own `TitleBar`, so `open_window` puts no strip above it. (#132)
- `ComboboxState::add_selected_index`, `remove_selected_index`, `query` and `set_query`, GPUI Kit's. (#132)
- `virtual_list::{VirtualList, VirtualListScrollHandle, v_virtual_list, h_virtual_list}`, re-exported at the root as
  GPUI Kit does: the behaviour layer's list that makes and draws only the rows (or columns) in view.
- `scroll::{Scrollbar, ScrollableMask, ScrollBounce, AutoScroll}` and their styles and motions, re-exported as GPUI
  Kit does: a scrollbar on an app's own handle, a strip that scrolls one way inside an area that scrolls the other, the
  stretch at an area's ends, and the scroll while a drag is held past an edge.
- `text::{TextView, SelectableText}` and the rest of the behaviour layer's rich text, re-exported where GPUI Kit has
  them: Markdown and HTML laid out in saseon's steps and tokens (installed by `init` as the default `TextViewStyle`), and
  plain text a reader can select and copy.
- `color_picker::HslaSliders`, the sliders `ColorPickerState::sliders` gives.
- `nav_stack::{NavStack, NavStackState}`, the behaviour layer's navigation stack drawn in saseon's way: each page on
  the ground, a pushed page sliding in from the end over the one before and a popped one sliding out, along
  `motion::standard`; with the way forward again, and its events.
- `grid_layout::{grid_layout, GridLayout, GridLayoutState, GridArea, GridItem}`, the behaviour layer's grid of cards
  that are dragged and resized into place, drawn in saseon's way as GPUI Kit's `grid_layout` draws Kit's: the grid's
  gap, a dashed accent box where a card will land, a corner grip, a raised dragged card, and the accent ring on the
  chosen one.
- `shimmer::{ShimmerText, ShimmerStyle, ShimmerSpread}`, GPUI Kit's shimmering text taken into `saseon-kit`: words
  that say something is under way, with the page's ground or ink sweeping across them; still while the system reduces
  motion.
- `ToggleGroup::multiple`, GPUI Kit's group that is not `single`: any number of cells on at once, drawn on the
  behaviour layer's `ToggleGroup` (a toolbar) of `Toggle`s; `on_click` reports every cell's state after a press.
- `history::{History, UndoHistory}`, `list::ListSettings`, and at the root `ElementExt`, `AxisExt`, `LengthExt`,
  `Edges`, `InteractiveElementExt`, `OngoingScrollExt`, `FocusTrapElement`, `GlobalState`, `Measure`, `measure` and
  `measure_if`: the behaviour layer's helpers, at the places GPUI Kit re-exports them.
- `command::{Command, CommandState, CommandGroup, CommandItem, CommandEntry, CommandEvent}`, GPUI Kit's command
  palette on saseon's input and list rows: a search over commands in groups, each with its icon and the key bound to
  its action or a check; the arrows skip what cannot be chosen and go round, Return runs the action and then
  `on_confirm`, and Escape empties the search before `on_cancel`.
- `chart::{LineChart, AreaChart, BarChart, PieChart, RadarChart, CandlestickChart, SankeyChart}`, GPUI Kit's charts
  taken into `saseon-kit`, and `plot`, the behaviour layer's scales, shapes, axes and hover with Kit's tooltip: drawn in
  `plot::PlotColors`, which `init` sets from the theme (a chart's own colour the ink, the series the signal, the ink,
  success, warning and the muted ink, candles in success and error, lines in the hairline); the data draws in and the
  hover fades along `motion::standard`.
- `questionnaire`, GPUI Kit's questionnaire on the behaviour layer's: `Questionnaire`, `QuestionnaireItem`,
  `QuestionnaireTitle`, `QuestionnaireDescription`, `QuestionnaireChoices`, `QuestionnaireChoice`, `QuestionnaireInput`,
  `QuestionnaireError`, `QuestionnaireProgress`, `QuestionnaireActions` and its `QuestionnairePrevious`,
  `QuestionnaireSkip`, `QuestionnaireNext` and `QuestionnaireSubmit`, with the state and its types: questions one at a
  time, each choice a card with the checkbox's box or the radio's ring and its letter, chosen in the ink, under an
  error in the danger colour.
- `input::{Editor, EditorState}`, the behaviour layer's code editor framed as a field: the monospace face, line
  numbers in a gutter on the panel, the caret's line in `panel2`, a hair line round it that turns ink with the focus.
- `ThemeStyled::faint` draws a picture as a `Card` draws its own while it is out of reach. (#169)

### Fixed

- Pressing a button keeps its corner cuts at their resting depth on desktop and web. (#217)
- In the gallery library, clicking the current group returns to its heading and toggles its list.
  Its chevron toggles the list without moving the page.
- `ButtonGroup`, segmented toggle groups and horizontal tab bars share one outline. With cut corners, only the bottom left and top right of the group are cut.
- Settings stay in place when the page’s reset button appears or disappears. (#213)
- A `DescriptionList` takes its parent's width. Where nothing gave it one it shrank to its narrowest, and its rows were cut
  short. A separator between ruled rows is a band, where it was a third line beside two.
- The name of a `DataTable`'s column stands at the end of it where its values do. The line of a `Stepper` in a column stops
  short of the next step's square. The stop square of a `SpeechButton` shows under the pointer, where it had the colour of
  what it stood on.
- The line of a `Card` that can be pressed is ink under the pointer, along its cut, as its documentation says. Nothing of
  it showed (#145).
- A notification over the window keeps the pointer: a press on it, or on its action, was also one on what lies under it.
- Tab reaches a notification, after everything else in the window. It stays while it has the focus, its close button
  shown then too; Space and Return press it, Escape closes it, and the focus goes back to what had it before. One that is
  on its way out is not pressed again. (#166)
- Assistive technology reads the description of a form's `Field`, and its error, which is announced as it appears. A
  `DescriptionList` is read as one, its names as terms and its values as their definitions. (#167)
- A title longer than its `Dialog` wraps, where it ran out over the dialog's edge. (#168)
- The caret of a filled `Button` turns with its words and its icon under the pointer and while it is held down. (#170)
- Diff and Markdown examples use the bundled JetBrains Mono from the first frame, so they also open in the web gallery.
- An example of a part takes the width of its frame, up to its own. On a phone it was cut at the frame's edge, and those
  of `Diff` and `Settings` on a desktop too. (#199)
- On Linux a local program could cut an app off from D-Bus with a header field `zbus` did not know
  ([RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html)). `Cargo.lock` takes the corrected 5.19.1
  and 6.9.0, and `deny.toml` needs no exception. An app takes them with `cargo update`. (#193)
- A page scrolls to a `Card`, a `ListItem`, a row of a `Sidebar`, a step of a `Stepper`, a star of a `Rating`, a
  `LinkedText`, a `List`, a `Tree`, a `DataTable`, and a `Piece`, a `Slot` and a `Shelf` of a `Board` that Tab reaches out
  of sight, as it does to every other control (#156). A link in a `TextView` does not come into view yet (#202).
- `DatePicker` opens its calendar on what the field shows. The month in view, the day the arrow keys had gone to and the
  first day of a span stayed from the last time, so Return could choose a day nobody meant (#161).
- The English and Korean homepages show the public module paths for `assets::Assets`, `label::Label` and its methods,
  and `theme::Scheme`. A test fails on a name in the site's words that is not one of saseon's public ones. (#67)

## [0.6.0] - 2026-12-16

saseon is now a workspace of crates published together on crates.io, at one version, with `web/` on npm as `saseon`.
An app still depends on `saseon` alone; the others are what it is made of.

| Crate | What it holds |
| --- | --- |
| `saseon` | The parts, drawn in the line language, and the re-exports an app uses. |
| `saseon-core` | The behaviour under the parts, with no colour, size or shape: the window with no system frame, the keys and menus, the accessibility marks, hover, the pictures, the message list's state. |
| `saseon-theme` | Every colour: the schemes in OKLCH, the light and dark tokens, the space and text steps, with GPUI behind the `gpui` feature. |
| `saseon-assets` | The fonts and the icons, compiled in, and the asset source an app's own stands behind. |
| `saseon-test` | The text a test keeps instead of a picture, for any harness. |
| `saseon-kit` | The code taken from GPUI Kit, under its licence. |
| `saseon-os` | The calls to the system Rust cannot make safe. |
| `saseon-gpui` | GPUI as saseon pins it, under the name `gpui`. |

**An app now takes saseon from crates.io.** Move: in `Cargo.toml`, replace the git dependencies with

```toml
saseon = "0.6"
gpui = { package = "saseon-gpui", version = "0.6" }
```

and keep `[patch.crates-io]` in the app's workspace root for GPUI's three fixes (the README says what goes wrong
without them). A page takes the CSS with `npm i -D saseon` and imports `saseon/theme.css` and `saseon/line.css` as before.
saseon now follows semver: a minor release in 0.x may break, a patch release does not.

Old names and their new ones, all of which break:

| Before 0.6 | Now |
| --- | --- |
| `badge::Badge` | `corner_label::CornerLabel` |
| `tag::Tag` | `chip::Chip` |
| `theme.ink`, any `Theme` field | `theme.ink()`, the method of the same name |
| `theme.scheme.name` | `theme.scheme().name()` |
| `words.settings = …` (any `Words` field) | `Words::english(…).settings(…)`, the builder of the same name |
| `pair.what`, `pair.fore`, `pair.back`, `pair.need` | `pair.what()`, `pair.fore()`, `pair.back()`, `pair.need()` |
| `held.pictures`, `held.bytes` | `held.pictures()`, `held.bytes()` |
| `Input::aria_label`, `Tab::aria_label` | `accessibility_label` |
| `Slider::new(…).on_change(…)`, `Slide` | `Slider::new(&state)`, `SliderEvent` |
| `test::ROLES`, `test::SHADES`, `test::tokens()` | `Role::ALL`, `Shade::ALL`, `Theme::tokens()` |
| `.icon(IconName::X)` | the same, now `impl IconNamed` |

### Changed

- **`badge::Badge` is now `corner_label::CornerLabel`**, the label laid on a picture's corner, unchanged otherwise. The
  name `badge::Badge` is GPUI Kit's badge now (see Added). Move: `use saseon::corner_label::CornerLabel;` and
  `CornerLabel::new(…)`.
- **`tag::Tag` is now `chip::Chip`**, the small label a person acts on, unchanged otherwise; `Toggle` and `Card` draw
  with it. The name `tag::Tag` is GPUI Kit's tag now (see Added). Move: `use saseon::chip::Chip;` and `Chip::new(…)`.
- **`Theme`'s fields are private.** Each token is read by a method of the same name: `theme.ink` is `theme.ink()`,
  `theme.scheme.name` is `theme.scheme().name()`. `Theme::token(Token)` reads one by name and `Theme::tokens()` lists
  them all.
- **`app::Words`' fields are private.** An app writes a word over English's or Korean's with the method named after it:
  `Words::english("Example").settings("Preferences…")`.
- **`test::Pair`'s fields are private**: `Pair::new(what, fore, back, need)`, and `what()`, `fore()`, `back()` and
  `need()` read them. **`image::Held`'s too**: `held.pictures()` and `held.bytes()`.
- **`#[non_exhaustive]`** on `IconName`, `Tone`, `Fill`, `ButtonVariant`, `AlertVariant`, `Step`, `Space`, `Border`,
  `WindowKey`, `StandardMenu`, `Need`, `ControlEvent`, `styled::Side`, `Token`, `Danger`, `draw::Cut` and `Pairing`: a
  `match` on one in an app ends with `_ => …`, and a `Cut` is made with `Cut::new(…)` or its other constructors.
- **Every `.icon(…)` takes `impl IconNamed`** (Button, Toggle, Chip, Switch, Tab, Alert, AlertDialog, Notification,
  CornerLabel, Badge), as does `Input::prefix` and `Icon::new(id, icon)`: an `IconName` as before, or an app's own glyph
  (see Added). Nothing to move for an `IconName`.
- **`slider::Slider` draws a `SliderState` the app holds, as GPUI Kit's does**, on the behaviour layer's slider: any
  `min`, `max` and `step`, a range of two values, a vertical slider, and a mapping such as a logarithmic one
  (`ValueMapping`). `Slide` and `on_change` are gone: the app hears `SliderEvent::Change` while it is pulled and
  `SliderEvent::Release` once it is let go or a key moved it. `reach` (in the slider's values now) and `value_text`
  stay. Move: keep `cx.new(|_| SliderState::new().max(1.).step(0.05).default_value(v))` in the view, draw
  `Slider::new(&state).accessibility_label(name)`, and `cx.subscribe(&state, …)` where `on_change` was; `done: true`
  is `Release`. A slider without a callback is no longer dimmed: `disabled(true)` dims it.
- **`Input::aria_label` and `Tab::aria_label` are `accessibility_label`**, the name every part gives assistive
  technology. Move: rename the call.
- **`test::ROLES`, `test::SHADES` and `test::tokens` are gone**: `Role::ALL`, `Shade::ALL` and `Theme::tokens()` list
  the same.
- **`test::SceneTest` is `saseon_test::SceneTest<Saseon>`**, a scene with saseon's harness; it is made and used as
  before. A crate that tests without saseon's parts takes `saseon-test` and its `Bare` harness.
- The theme's colours are `saseon_theme::Oklch`, OKLCH as Skeleton writes it, turned into GPUI's `Hsla` with
  `to_hsla()` or `into()`; `Scheme`, `Palette`, `Role` and `Shade` keep their names and paths under `saseon::theme`.
- `Dialog` and, over the window, `AlertDialog` stand on the behaviour layer's dialog hosts (GPUI Kit's `Dialog` and
  `AlertDialog`), which hold the focus, its trap, Return and Escape and the modal flag; they are drawn as before. The
  dialog's accessibility node is now the host over the window, and an alert over the window is read as an alert dialog.
  Only the topmost of dialogs over dialogs is modal. A dialog drawn in a view lies over the whole window, drawn after
  the view, as one over the window does; toasts stay over every dialog.
- A tooltip's box is the behaviour layer's `Tooltip`, read by assistive technology as a tooltip with its words; it is drawn as before.

### Added

- A scheme of an app's own: `Palette::new(shades, contrast_dark, contrast_light, light_from)` and
  `Scheme::new(name, primary, surface)` with `.secondary(…)`, `.tertiary(…)`, `.success(…)`, `.warning(…)` and
  `.error(…)` are `const fn`, so `static MINE: Scheme = Scheme::new(…);` and `Theme::new(&MINE, mode)` work as the
  built-in schemes do. saseon's sixteen palettes are `saseon::theme::palettes`. An app that reads its colours at run
  time leaks the scheme (`Box::leak`) for its `&'static`.
- `saseon::test::pairs(theme)`, with `test-support`: every pair of colours saseon's parts draw in a theme, each with
  what it needs, so an app checks its own scheme as saseon checks its own (`pair.passes()`, `contrast_table`).
- An app's own glyphs: `IconNamed`, which `IconName` implements, for an enum of an app's own that names the SVGs its
  asset source holds, and `Assets::with(app_assets)`, which puts saseon's fonts and icons first and the app's behind
  them. `Icon::path(path)` draws any SVG of the asset source.
- `badge::Badge`, GPUI Kit's: a count, a dot or an icon laid on the corner of the elements it holds, with `count`,
  `max`, `dot`, `icon`, `color` (a `Fill`) and `Sizable`. A count is read as its number or as its
  `accessibility_label`.
- `tag::{Tag, TagVariant}`, GPUI Kit's: a short label that only says, filled in its variant's role or `outline`d, at
  two sizes. Kit's `Color` and `Custom` variants are left out, as saseon's colours come from the theme.
- `saseon_theme::kit::theme_set(name, schemes)`: saseon's schemes as a GPUI Kit theme file (`ThemeSet` JSON), for an
  app drawn with Kit's own parts.
- `saseon::app::Words` builders, one for each word.
- `Sizable` on `Checkbox`, `Radio`, `Switch`, `Tab`, `Icon`, `Progress` and `Alert`, as GPUI Kit's are, at four sizes
  each (Alert's XSmall is its Small). Medium, the default, is the size each had.
- `spinner::Spinner`, GPUI Kit's: three quarters of a ring that turns while something is busy, at four sizes, in a
  tone of the theme (`color`), still under reduced motion, read as its `accessibility_label`.
- `kbd::Kbd`, GPUI Kit's: a keystroke written as the system writes it (`⇧⌘P`, `Shift+Win+P`) in a small box, or
  words as they are (`Kbd::label`), with `outline`, `appearance`, the bindings of an action (`binding_for_action`
  and its kin) and `Kbd::format(key, os)`.
- `separator::Separator`, GPUI Kit's: a 1px line across or down, dashed or not, with a `label` in its middle and a
  tone of the theme (`color`).
- `breadcrumb::{Breadcrumb, BreadcrumbItem}`, GPUI Kit's: the places on the way, links up to the last, a chevron
  between each two, read as a navigation.
- `empty::{Empty, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle, EmptyDescription, EmptyContent}`, GPUI
  Kit's: what a place shows while it holds nothing, in a dashed box. Its title and line are read by their
  `accessibility_label`.
- `description_list::{DescriptionList, DescriptionItem, DescriptionText}`, GPUI Kit's: names and values in rows of
  `columns`, beside or over each other, `bordered`, with separators and `Sizable`.
- `avatar::{Avatar, AvatarGroup}`, GPUI Kit's, on the behaviour layer's avatar: a square picture, initials or a glyph,
  read as an image by its name; a group overlaps them and counts what its `limit` leaves out.
- `progress_circle::ProgressCircle`, GPUI Kit's, on the behaviour layer's progress: a ring filled from the top by its
  `value` (0 to 100), a quarter going round while `loading`, at four sizes, with `value_text`.
- `collapsible::Collapsible`, GPUI Kit's, on the behaviour layer's: children always, its `content` while `open`.
- `accordion::{Accordion, AccordionItem}`, GPUI Kit's, on the behaviour layer's: titled sections, `multiple` or one
  open at a time, `bordered`, at three heights; the app holds what is open and hears `on_toggle_click`. A title takes
  words, which name it, where Kit's takes any element.
- `button::ButtonGroup`, GPUI Kit's: `Button`s joined edge to edge across or down, `multiple`, `outline`,
  `compact`, `with_variant`, `Sizable` and `Disableable`, telling `on_click` which buttons are pressed.
- `pagination::Pagination`, GPUI Kit's, on the behaviour layer's: Previous, pages with ellipses, Next, as ghost buttons,
  `compact`, `visible_pages`, `Sizable` and `Disableable`, telling `on_click` the page to go to.
- `toolbar::{Toolbar, ToolbarGroup}`, GPUI Kit's, on the behaviour layer's: controls in a row or a column that the
  arrow keys go along, in named groups, sized by the toolbar.
- `popover::Popover`, GPUI Kit's, on the behaviour layer's: a box that opens from its trigger beside it, kept in
  the window, held by the app or by itself, read as a dialog; Escape or a press outside closes it. A `Button` that
  opens a popup is pressed for it without an action of its own and says whether what it opens shows.
- `hover_card::HoverCard`, GPUI Kit's, on the behaviour layer's: a box about its trigger that opens after the
  pointer rests on it and goes a little after it leaves, drawn as a popover's box.
- `menu::{PopupMenu, PopupMenuItem, DropdownMenu, ContextMenuExt, ContextMenu, ShowContextMenu}`, GPUI Kit's: a
  list of commands in a floating box, with lines, group names, icons, checks, a danger tone and the key of each
  action, which the arrows, Home, End, Return and Space go along and choose; opened from a button
  (`Button::dropdown_menu`) or by the right button and Shift-F10 (`context_menu`). Kit's submenus, scrolling and
  `menu_element` are not here yet.
- `button::DropdownButton`, GPUI Kit's: a button joined to a chevron that opens a menu of the rest, both in the
  split's variant, size and state.
- `select::{Select, SelectState, SelectEvent}` and `searchable_list::{SearchableListItem, SearchableListDelegate,
  SearchableVec}`, GPUI Kit's, on the behaviour layer's select root: a field that opens a list of items under it,
  searched when the state is `searchable`, read as a combo box with its value. `IndexPath`, Kit's, stands at the
  root. Kit's sections, `title_prefix` and `menu_max_h` are not here yet, and a search is not asynchronous.
- `combobox::{Combobox, ComboboxState, ComboboxEvent}`, GPUI Kit's: a field that shows the items chosen of a list,
  one or several (`multiple`), the list staying open while several are chosen. Kit's `render_trigger`, `footer` and
  chips for each item are not here yet.
- `sheet::Sheet` and `WindowExt::{open_sheet, open_sheet_at, has_active_sheet, close_sheet}`, GPUI Kit's, on the
  behaviour layer's sheet host: a panel along an edge of the window over the veil, its title, close button, body and
  footer, read as a dialog. Its title takes words, not any element as Kit's does; Kit's `resizable` is not here yet.
- `input::{Textarea, TextareaState}`, GPUI Kit's, on the behaviour layer's multi-line state: several lines framed
  as an input is, by the state's rows or growing between two counts.
- `input::{NumberInput, NumberInputEvent, NumberStep}`, GPUI Kit's, on the behaviour layer's spin button: a number
  with a minus and a plus, stepped by Up and Down too, kept between the state's `min` and `max`.
- `input::{OtpInput, OtpState, OtpEvent}`, GPUI Kit's, on the behaviour layer's: a one-time code in square cells,
  in groups, masked when the state is, read as a text input named "Code".
- `scroll::{ScrollableElement, Scrollable}`, GPUI Kit's scroll area taken into `saseon-kit`: `overflow_y_scrollbar`,
  `overflow_x_scrollbar` and `overflow_scrollbar` keep an element as the area that scrolls and lay the scrollbar over
  it; `vertical_scrollbar` lays one over an element that scrolls by its own handle. The bar is drawn in the theme's ink.
- `list::{List, ListState, ListDelegate, ListEvent}`, GPUI Kit's: many rows drawn only as they come into view, counted
  in sections with headers and footers, with a selection the keys move, Return to choose, Escape to let go, and a
  search field over the rows when the state is `searchable`. The rows are the app's, a `ListItem` or anything
  `Selectable`; the rows' positions are GPUI Kit's code, taken into `saseon-kit`.
- `table::{Table, TableHeader, TableBody, TableFooter, TableRow, TableHead, TableCell, TableCaption}`, GPUI Kit's
  table on the behaviour layer's table parts: a header of muted column names over an ink rule, rows with a hair
  between them, a footer a step off the panel and a caption; read by row and column. A cell's `text` is what a screen
  reader reads for it. `ChildElement`, GPUI Kit's, at the root: a child its parent tells its place and size.
- `tree::{Tree, TreeState, TreeItem, TreeEntry, TreeEvent}`, GPUI Kit's, on the behaviour layer's tree: items in
  folders drawn as rows set in by depth with a chevron before a folder, the selected one as a chosen `ListItem`; Up and
  Down move, Right and Left open and close, Return toggles. Only the rows in view are drawn.
- `rating::Rating`, GPUI Kit's: a row of stars, the first so many filled in the accent (or the tone given to
  `color`), each a toggle a press or Return sets the rating to; a press on the last filled one takes one away.
- `clipboard::Clipboard`, GPUI Kit's: a ghost button that writes its value (or what `value_fn` gives at the press) to
  the clipboard and shows a check for two seconds after; read as "Copy" unless told.
- `group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants}`, GPUI Kit's: related content under a muted title, on the
  panel, a step off it (`fill`) or in a hair frame (`outline`), with a small line under it; read as a group.
- `status_bar::StatusBar`, GPUI Kit's: small muted items on the panel under a hair, pinned to the start (`left`) and
  the end (`right`), with the children in the middle.
- `form::{Form, Field, v_form, h_form, field}`, GPUI Kit's: fields in a grid of columns, each control under or beside
  its name (a star when required), a muted line or the error under it, and a footer row of buttons; each field is read
  as a group named by its name.
- `stepper::{Stepper, StepperItem}`, GPUI Kit's: the steps of a task in a row or a column, squares with their number
  or an icon joined by a line, filled with the accent up to the step at hand; each step is a button that tells
  `on_click` its place. Read as a list; a step's words reach a screen reader by its `accessibility_label`.
- `sidebar::{Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem, SidebarHeader, SidebarFooter, SidebarToggleButton,
  SidebarCollapsible, SidebarItem, COLLAPSED_WIDTH}`, GPUI Kit's: an app's places down one side of its window, on the
  panel with a hair rule, folding to their icons (names in tooltips) or out of the window. Each row is a Tab stop; Up,
  Down, Home and End go along the rows, Right and Left open and close a submenu. `Collapsible` and `Side`, the
  behaviour layer's, stand at the root as in Kit.
- `resizable::{h_resizable, v_resizable, resizable_panel, resize_handle, resize_handle_appearance}`, GPUI Kit's, on
  the behaviour layer's groups and panels (`ResizablePanelGroup`, `ResizablePanel`, `ResizableState`, re-exported):
  dividers drawn as a hair line, with an ink mark across them while the pointer has them.
- `calendar::{Calendar, CalendarState, CalendarEvent, CalendarView, Date, Matcher, civil}`, GPUI Kit's, on the
  behaviour layer's calendar: a month of days, or several side by side, to choose a day or a span from, on the panel
  with a hair rule; the chosen day in the accent, a span on panel2 and today underlined. Its keys are the behaviour
  layer's (the arrows, Page Up and Page Down, Home, End, Return and Space). `civil` is jiff's, which its dates are in.
- `date_picker::{DatePicker, DatePickerState, DatePickerEvent}`, GPUI Kit's, on the behaviour layer's date picker:
  a field drawn as a select's, showing a day or a span in a `strftime` format, that opens a `Calendar` under it.
  Return or Space opens it, choosing closes it and sends `DatePickerEvent::Change`, Escape closes it.
- `time_field::{TimeField, TimeFieldState, TimeFieldEvent, TimePrecision, HourCycle, TimeSegment}`, on the behaviour
  layer's time field: a time of day drawn as an input is, the part the keys edit as the text field's selection. Digits
  type a part, Up and Down step it, Left, Right and Tab go between the parts, Backspace empties one.
- `color_picker::{ColorPicker, ColorPickerState, ColorPickerEvent}`, GPUI Kit's, on the behaviour layer's colour
  picker: a square of the colour, drawn as a field, that opens a palette under it (the app's `featured_colors`, then
  twelve of saseon's palettes at three shades) with the hex code in an input. Return or Space opens it, a colour
  chosen closes it and sends `ColorPickerEvent::Change`, Escape closes it.
- `dock::{DockSkin, Panel, panel_handle}`, GPUI Kit's, with the behaviour layer's `DockArea`, `DockLayout`,
  `DockPlacement`, `DockAreaState` and the panel registry re-exported (its `Panel` as `BasePanel`): panels in tabs and
  splits round a centre and up to three docks, each tab group a strip on panel2 with a hair under it, the shown tab on
  the panel; tabs drag to another group or to a side of one, the drop's place shown as the selection; the dividers and
  the docks' edges are `resizable`'s.

## [0.5.0] - 2026-12-16

### Added

- `saseon::test::system(cx, os)`, with `test-support`: lays every `TitleBar` out as on `os`, whatever system the test
  runs on, in a window or in a `SceneTest` (#108).
- A page for each part on the homepage, `/parts/` and `/parts/<part>/` in English and Korean, built as shadcn/ui's and
  Skeleton's are (#96): what the part is for and whether it answers to a GPUI Kit part, then installation, usage, its
  examples (each a live frame of the web gallery drawing that example alone, beside the Rust that draws it and what
  assistive technology is told), its builders with their defaults and traits, the keys its tests press, and the tokens
  it draws with and their contrast in each scheme and look. All of it is read out of the gallery, saseon's source and
  the snapshots when the site is built. All 29 parts have one: Button, Checkbox, Radio, Switch, Toggle, ToggleGroup,
  Tabs, Tag, Link, LinkedText, Input, Slider, Tooltip, Notification, Dialog, AlertDialog, Alert, Progress, Skeleton,
  Badge, Card, ListItem, Surface, MessageScroller, LiveRegion, Label, Icon, TitleBar and WindowBorder. A part that takes
  no focus says so, as its test shows, and one that draws with no colour of its own says that. A code block on the site
  selects whole on a click, to copy without a script.
- The gallery draws one part's example alone when asked (#96):
  `?part=checkbox&example=checked&look=dark&scheme=gwangseon` on the web, `SASEON_PART`, `SASEON_EXAMPLE`,
  `SASEON_APPEARANCE` and `SASEON_SCHEME` on the desktop. Each example keeps its accessibility tree and its scene as
  snapshots, and its keys as tests.
- `checkbox::Checkbox` and `radio::{Radio, RadioGroup}`, GPUI Kit's, on the behaviour layer's `Checkbox`, `Radio` and
  `RadioGroup` (#91). A checkbox is a box and its label, which turns it too; a radio is a ring and its label, and a
  group is one stop in the Tab order whose arrows choose, round from either end. Both are drawn in a switch's tokens
  (off, the panel in a hair line; on, the accent in an ink line with a check or a dot), dim when disabled
  (`Disableable`), and have one size. `Checkbox` is `Selectable` (selected is checked), as in Kit.
- `Disableable` on `ListItem`, `Card`, `Link`, `Slider` and `Input`, as GPUI Kit's list item, link, slider and input
  take `disabled` (#91). A disabled row, card or slider is dimmed (0.45, as a disabled tag), a disabled link is drawn
  muted; each is read as disabled, out of the tab order and deaf to the pointer and the keys, even with its callback.
  `Input::disabled` writes it to the `InputState` it draws, as Kit's does.
- `saseon-kit` (`kit/`), a crate of the workspace under GPUI Kit's licence, Apache-2.0, for the code saseon takes from
  Kit (#57). Each file says in its header the Kit version, commit and path it came from and what saseon changed, and
  `REUSE.toml` records it. It holds `Size` and `Sizable`, and Kit's UI test helpers behind `test-support`.
- GPUI Kit's shared traits stand at saseon's root (#57): `Sizable` and `Size` (`with_size`, `xsmall`, `small`,
  `large`), `Disableable` and `Selectable` from the behaviour layer, `StyledExt`, and `ActiveTheme` (`cx.theme()`).
  `Button`, `Tag`, `Toggle`, `ToggleGroup`, `Switch`, `Card` and `ListItem` take them. What Kit's root holds besides
  stands at saseon's too, each still in its module: `Theme`, `ThemeMode`, `Icon`, `IconName`, `TitleBar`,
  `WindowBorder` and `Placement`.
- `saseon::test` gives GPUI Kit's UI test helpers (#57): `TestWindowExt` (`window.press("enter", cx)`, `click`,
  `hover`, `scroll`, `drag_to`, `input`), `TestQueryExt`, `TestEventExt`, `TestInput`, `TestAppContextExt` and the
  rest.
- `button::Toggle`, a tag turned on and off, built as Kit's is (#57): `Toggle::new(id)`, then `label`, `icon`,
  `tooltip` and `checked`; `on_click` reports the state a press asks for. A `ToggleGroup`'s cells are `Toggle`s.
- `Button::outline`, GPUI Kit's modifier, and `ButtonVariant::DangerGhost` (`danger_ghost`), saseon's own (#57): a
  command that destroys drawn outlined or as a ghost, where `ButtonVariant::Danger` is filled.
- `Switch::on_change`, GPUI Kit's name for what a switch reports; `on_click` stays as its other name (#57).
- `TitleBar::on_close_window`, what the Close key does; without it the key closes the window, as in GPUI Kit (#57).
- `AlertDialog::on_close`, GPUI Kit's, where the app takes the dialog away (#57). It runs after `on_ok` or `on_cancel`,
  and alone for an answer the app leaves out: Cancel and Escape without `on_cancel`, the go-ahead without `on_ok`. A
  dialog given one answer needs it, so a debug build stops at one drawn without it.
- A debug build stops at a `ToggleGroup`, `Toggle`, `Skeleton`, `Icon` or `Notification` drawn with no name for
  assistive technology (#57), as an `AlertDialog` without its icon or title does. Their names are builders now, as in
  GPUI Kit (`accessibility_label`, and a toggle's label or tooltip), where they were the constructors' arguments.
- `AlertDialog::cancel_text`, GPUI Kit's name, and `Alert::close_label`, saseon's own, name the Cancel button and the
  close button in the app's language; "Cancel" and "Dismiss" until they are given (#57).
- `label::Label`, a line of words that takes any style, with `Label::title`, `Label::micro` and `letter_spacing` (#57).
- A tooltip can stand left of its host: `Placement::Left` (#57).
- `WindowExt`, GPUI Kit's, opens dialogs and notifications over a window (#60): `window.open_dialog`,
  `open_alert_dialog`, `has_active_dialog`, `close_dialog`, `close_dialog_by_id`, `close_all_dialogs`,
  `push_notification`, `remove_notification`, `remove_notification1` and `clear_notifications`. A plugin of the
  behaviour layer's root, which `init` registers, holds them for each window and draws them over the app's view, in
  saseon's design; the bookkeeping is Kit's, in `saseon-kit`. A dialog's close button, Escape and the scrim close it,
  and closing gives the focus back to what had it. `Dialog::title`, `dialog::DialogId`, and on `Notification` Kit's
  `id`, `id1` and `autohide`: a notification goes away after five seconds unless told not to.
- GPUI Kit's `TitleBar::window_controls(visible)` and `title_bar::TITLE_BAR_HEIGHT` (40px, saseon's strip) (#60).
- `saseon::test::open` opens a test window as `open_window` does, under the behaviour layer's root with saseon
  started, and makes it the one the keys go to (#60).

- `message_scroller::MessageScroller` and its `MessageScrollerState` entity (#54, #61): a long list that starts at the
  bottom, as a conversation does, on GPUI's `list`, built as GPUI Kit's `MessageScroller` and drawn in saseon's design.
  It makes, lays out and draws only the rows in view. Around them it lays out, but does not paint, a 2,000px margin of
  rows, and keeps their sizes, so a later frame lays out only the rows in view and those it has not measured: a frame
  makes as many rows for 100,000 as for 100. A change of the list's width, as in each frame of a window resize, drops
  every size kept, and that frame lays out the whole margin again. The app makes the state with
  `cx.new(|cx| MessageScrollerState::new(count, cx))` and tells it each change with Kit's methods: `append`, `prepend`,
  `splice`, `remeasure_items` and `reset`, which notify the state as Kit's do; only the rows named, and the rows next to
  them whose room changes, are measured again. How it keeps the list, following its tail and holding the rows in view in
  place when rows come before them, is Kit's `MessageScrollerState`, in `saseon-kit`. Each row comes as a `MessageRow`
  with a key the app gives it, such as its message's id, so what the row keeps (its state, its focus, its place for
  assistive technology) stays with it when rows come before it or go. It follows new rows while at the bottom and stays
  put above it (`is_following_tail`, `is_scrolled_up`), where a key to the bottom counts the rows that came after the
  last one while the reader was scrolled up and are still there (`unseen`; rows put in between are not counted, and rows
  taken from those are counted no more) or shows when the app holds newer rows (`newer`): Kit's `jump_button`, in
  saseon's words and look, `with_jump_button_label` making its words from that count, and `on_jump_to_latest` running
  after a press. Rows put before the first one leave the rows in view where they were. `on_reach_first` runs after a
  frame that brings the view within five rows of the first one, or shows every row, and again when rows came before it
  and the view is still there, so a short page asks for the next and an empty one does not; `on_reach_last` runs when
  the view comes back to the bottom. Both read where the view is from the list after each frame's layout, so the wheel,
  the scrollbar and the state's own moves reach the ends alike. A scroll notifies the state only when it changes whether
  the list is scrolled up or follows its tail: the wheel's at once, the scrollbar's or a row's asking to be shown after
  the next layout. `on_visible_range_change` runs after a frame that shows other rows than the frame before, with the
  first and, past it, the last row any part of which is in view, and `visible_range` gives them at any time: only the
  rows drawn are looked at, so it costs the same for 100,000 rows as for 100, and a frame that shows the same rows runs
  nothing; after a `reset`, or a `splice` among the rows in view or before them, the next frame tells them even at the
  same places, as other rows stand there, and `visible_range` is `None` until it does. A row counts as shown as the list
  paints it, so a row that asks to be scrolled into view, which lays the rows out again, is told where the frame left
  it, and a row cut off by what holds the list is not shown. A hook goes with the frame it was given in: a list made
  without one runs none, and the state keeps none, so a hook may hold the view that holds the state. `scroll_to_end`,
  `scroll_to_item` and `item_count` are Kit's: they go to the bottom, put a row at the top, and tell how many rows there
  are. `scroll_page_up`, `scroll_page_down` and `scroll_to_start` are saseon's own: a page is 0.9 of the view and at
  most the 2,000px measured above it, so a view taller than 2,222px turns 2,000px each way; until the list's next
  layout, a page goes no farther than what the pages and the wheel turned since left of that margin, and the wheel stops
  at its edge. The start is the top. A `head` stands before the first row, such as a mark that the conversation starts
  there; a head that comes while the view is at the very top shows. `inset` and `gap` give the room around the rows and
  between them; the list's first item, which is no row, and its last row carry the inset, as Kit's list padding rides on
  its first and last rows, so it counts in how far the list scrolls. A scrollbar from the behaviour layer stands at the right edge (`scrollbar`, Kit's): saseon's thumb,
  `muted` and square, `ink` under the pointer or held, over the rows while the list scrolls and for two seconds after,
  and for two seconds when a long list first shows at its bottom. Assistive technology reads a list with its
  `accessibility_label` and each row as an item, "k of n" among the rows the state holds, the head not counted, and is
  told only of the rows drawn; the keys bound to the state's moves bring others into view. A `LiveRegion` tells it of
  the rows that come while the reader is scrolled up, in the words of the key. The gallery's Library shows ten thousand
  lines in MESSAGE LIST.
- `live_region::LiveRegion`, GPUI Kit's (#61): text assistive technology announces whenever it changes, politely or
  (`assertive`) at once, without moving the focus. It lives in `saseon-kit`.
- The behaviour layer under the parts draws in saseon's theme, light and dark (#56). After `saseon::init`, each theme
  the app sets (with `Theme::sync_system_appearance`, `Theme::change` or its own `set_global`) hands its mode and
  colours to it, and `in_mode` hands its mode over for the subtree it draws. Each of the layer's eighteen colours takes
  the saseon token that does the same work: the panel and the ink, `panel2` for its quieter fills, `muted`, `signal` for
  a link, the danger fill, `hair` for its lines, the accent for its focus ring, and `selection`. A table for each scheme
  and look lists them with the contrast of every pair the layer can draw, each over what it needs but one: its focus
  ring on a quieter fill (`panel2`) is under 3:1 in some schemes. The layer 1.0.0 draws its ring only round a resize
  handle, never on that fill, so a part on it that draws one there waits for the pair to be mended (#59). Nothing saseon
  draws changes.
- `ButtonVariants::danger` marks a command that destroys (#49, #57): filled with the error fill, outlined with
  `Button::outline`, or a ghost with `danger_ghost`. At rest the words, icon and line of an outlined one or a ghost are
  red (error 800 in light, 400 in dark, which read on the panel, `panel2` and the ground). Under the pointer an outlined
  one or a ghost fills, and a filled one takes a step toward the panel (error 700 and 400); held down, any takes a step
  toward the ink (error 950 and 50), with `onplate` on each fill. A choice (`selected`, `pressed`) fills only while it
  is on; off, it steps to `panel2` and the ground and stays red, so on and off differ at rest, under the pointer, held
  down and under the keyboard. Disabled or with nothing to do, it has no red: a filled one is on the plate, an outlined
  one keeps its line and a ghost stays bare. The keyboard's ring is as before; the line keeps the red where the button
  is outlined and takes its words' colour on a fill. With `guarded` it is red at rest and armed as before.
  `danger_on_hover` and a window's Close key are as they were. `AlertDialog::ok_variant(ButtonVariant::Danger)` draws
  the go-ahead of a question before something that destroys so, and its glyph's box in the error fill. The contrast
  tables have six new pairs (the danger tone on `panel`, `panel2` and `ground`, and `onplate` on the error fill at rest,
  under the pointer and held down), each over 4.5:1 in every scheme and look. In the gallery, the Library shows danger
  buttons under CONTROLS (a choice among them) and asks its ASK question so, and the Examples' guarded removal is one.
- Tokens for what apps drew in colours of their own (#36): `success`, `warning` and `error`, each readable as text on the
  panel and a fill of its own, with `onsuccess`, `onwarning` and `onerror` for the text on it; `signal`, the accent dark
  enough to be read as text and to stand 3:1 on `panel2`, where the accent is too light; and `selection`, what is chosen
  in a field. They are fields of `Theme` like the others (`theme.signal`), and `Theme::on_pair` gives the colour of text
  on any `Theme::pair`. `web/line.css` pairs them the same way, with a
  Tailwind colour each (`text-signal`, `bg-error`), and the homepage lists them. Every scheme and look keeps them over
  their need: the contrast tables have their ten new pairs.
- `theme::Tone` and `theme::Fill` name a colour by what it says, and `Theme::tone` and `Theme::fill` give it: a fill
  comes with the colour of its text.
- `text::Step`, the named steps of text (small, label, body, strong, lead, title, heading, figure, mono), so an app stops
  setting sizes and weights itself.
- `styled::StyledExt`, saseon's look on any element by name: `fill`, `tone`, `step` and `rule`. It is what
  `web/line.css` gives a page as utilities, for an app's own boxes. The gallery's Library shows it in FILLS & TONES and
  TEXT STEPS.
- 26 icons in the same 24-unit line: `Search`, `Star`, `StarFilled`, `Folder`, `Play`, `Pause`, `Pip`, `Fullscreen`,
  `ExitFullscreen`, `Volume`, `Mute`, `Speed`, `Grid`, `List`, `Large`, `Sort`, `Refresh`, `Download`, `Check`, `Eye`,
  `Asterisk`, `Similar`, `Spark`, `Heart`, `Forward` and `Rewind`.
- Controls apps drew themselves (#36), each in the gallery's Library (CHOOSING, TYPING, SLIDERS), with its tree, boxes,
  keyboard use and scene in both looks as snapshots:
  - `button::ToggleGroup`: one of a few drawn as one box, the chosen cell filled with the plate and a hair line
    between the cells, as a radio group or a tab list, as GPUI Kit's group is when `segmented` and `single`. Its cells
    are `Toggle`s, words or an icon named by its tooltip, each with its id; one stop in the tab order. It sets
    `keys::CHOICES`, so the arrows (`SelectNext`, `SelectPrevious`) choose and take the focus along, wrapping, and Home
    and End go to the ends. `on_click` reports the cells as Kit's does, one `bool` each. `ToggleGroup::wrap` sets the
    cells apart, each in its own hair box, so that a long choice runs onto more lines in a narrow row.
  - `tag::Tag` and `button::Toggle`: a small labelled command or toggle among others: on (the plate), a count past a
    hair line, a square status dot, a tone for the line and the label, an icon, or only an icon with a name.
  - `link::Link`: words in the signal colour, underlined, that open an address or run an action, with a tooltip.
  - `input::Input`: one line to type into, GPUI Kit's (#58). The app holds the behaviour layer's `InputState`, which
    keeps the text and does the typing: input methods with the composed text underlined, the text keys of the system
    saseon was built for (by character, word, line and the whole text, Shift to select, the deletions), Undo and Redo
    with a run of typing undone at once, the clipboard, masking (from assistive technology and the clipboard too) and
    a `MaskPattern`. It sends `InputEvent::Change`, `PressEnter`, `Focus` and `Blur`. `Input::new(&state)` draws it in
    saseon's line, 36px or 28px high by `Sizable`, with a `prefix` icon, a clear button (`cleanable`, named by
    `clear_label`) and an `aria_label` when asked. Return says `PressEnter` and goes on, so inside a `keys::DIALOG` it
    is the dialog's `Confirm` too; Escape empties a state made with `clean_on_escape` and goes on to `keys::Cancel`
    otherwise. The software keyboard's return key is labelled by `InputState::input_action`.
  - `slider::Slider`: a value from 0 to 1, played in ink, kept in the hair colour, the rest hatched, marked by an
    accent bar. The pointer presses and pulls past the edges; the arrows step, Page Up and Page Down step by ten, Home
    and End go to the ends. Each move says whether it is done, so a player seeks only on letting go.
- `ButtonVariants::plate` fills a button with the plate: the one command that goes ahead, as the line language draws
  it. A button's size by `Sizable` (`Medium` 36px, `Small` 28px, `XSmall` 24px); `Button::accessibility_label` gives
  assistive technology another name than the label; `Button::tooltip_placement` floats the tooltip at another side.
- `tooltip::with_tooltip` is public: a tooltip under the pointer and the keyboard focus on any element, at the side
  `Placement` says.
- Boxes and windows apps drew themselves (#36), in the gallery's Library (NOTICES, CARDS & ROWS, DIALOG & DARK), each
  with its tree, boxes, keyboard use and scene in both looks as snapshots:
  - `dialog::Dialog`: the ask dialog's frame with any body (its children) and any commands, a title, a note, a
    line under it and a close button, over the scrim. It is modal to assistive technology and to the keyboard: it sets
    `keys::DIALOG`, Tab and Shift-Tab (`FocusNext`, `FocusPrevious`) go round its own controls, Escape (`Cancel`) and a
    press on the scrim close it, and Return (`Confirm`) runs `on_confirm`, its default command, from anywhere inside it.
    It takes the focus as it opens. `track_scroll` hands the body's scrolling to the app.
  - `alert::Alert`: a notice strip across a view, edged in the colour of its `AlertVariant` (information, success,
    warning, error), with commands and a close button (`on_close`, named in the app's language by `close_label`); a
    status or an alert to assistive technology.
  - `card::Card` and `list::ListItem`: a thing in a grid or a list, with a picture or something at its start,
    its name, a line about it and commands; new (an accent square), out of reach (a dashed line, a muted name) and
    chosen (an ink line and crosshairs, or a bar); the whole of it a button with `on_click`. A card's cut is the app's
    to choose, and `draw::cut_away` cuts the picture under it. A card fills the height its cell gives it with its
    commands at the bottom, so the cards of a grid row stand as tall as each other.
  - `progress::Progress`: done in ink or a tone, the rest hatched, counted in cells, hatched whole when there is no
    knowing how far.
  - `linked_text::LinkedText`: text that wraps as text does, with parts in the signal colour that act (the times in
    a comment), each reported by its place; read whole as static text. Each part is a link in the Tab order, named by
    its words, that the pointer, Enter and Space press (#42); the part the keyboard is on is set in ink on the
    selection colour and lined, which moves nothing.
  - `surface::Surface`: an area that shows what the app draws, a picture or a video, and reports the pointer on
    it (press, pull, let go, click) and its size; scrolls and pinches come through `InteractiveElement`. It draws
    nothing and is not a control: a group with a name, out of the tab order.
  - `theme::in_mode`: a subtree drawn in a mode of its own, a player dark in a light window, the scheme kept.
  - `open_window` opens pop-ups (`WindowKind::PopUp`) and floating windows (`WindowKind::Floating`) with their frame
    off: on macOS a pop-up stays a panel that does not take the app forward, and both stay shown while the app is in
    the background. `WindowBorder::cut` gives a window another cut, such as a picture in picture's at its top right.
  - `test::marks` gives what GPUI's dump of the tree leaves out: the elements marked modal, hidden or disabled.
- Four contrast pairs for what these draw under the pointer: the plate lightened, and the statuses on `panel2`. A link
  belongs on a panel: on the page's ground `signal` does not reach 4.5:1 in every scheme.
- What an app needs to hold still, follow the system, change its language and keep its memory (#42), each with its
  snapshots, and the parts in the gallery's Library:
  - `app::set_words` writes the menu bar again in new `Words`, as an app does when its people choose another language
    while it runs. The items, their keys and what each does stay as `app::install` set them, the app's own included.
  - `motion::follow_system_reduce_motion` follows the system's Reduce Motion where the behaviour layer, which reads it
    at `saseon::init`, does not: each time it changes on macOS, and at start and each change on iOS. Every part that
    moves (a tip fading in, the new ring sweeping out) then stands still: a tip shows at once and asks for no frame. The
    gallery calls it. `saseon-os` holds the call Rust cannot make safe: watching the setting on macOS and iOS.
  - `TitleBar::keys` and `WindowKey` choose which of Close, Minimize and the third key a window's strip shows, in the
    system's order: a picture in picture shows Close alone. The keys shown take the bank's cut corners.
  - `space::Space`, one scale of space on a 4px grid with a name for each use (`Hair` 2, `Tight` 4, `Near` 8, `Gap` 12,
    `Inset` 16, `Margin` 20, `Section` 24, `Wide` 32), `StyledExt`'s `gap_by`, `pad`, `pad_x` and `pad_y` to lay it on
    a box, and `space::bar`, the height of a bar of controls. The Library's SPACE card shows them.
  - `StyledExt::tabular` sets a box's numbers in figures of one width (`tnum`), so a count or a time that runs keeps its
    width and moves nothing after it.
  - `skeleton::Skeleton`: the place of something still coming, a picture or a card, held at the size its parent gives
    it: the panel crossed by faint hatch lines, cut as the thing is, with words in the middle if it has any; `still`
    leaves the hatch out for a place that stays empty. Read as an image with its name.
  - `badge::Badge`: a short label over a corner of a picture (its length, its state, a mark that it was seen), on
    the veil or on a fill of its own, all of one height, `Near` in from the `draw::Corner` given. It takes no room,
    sets its figures at one width, and is read as its words or its name.
  - `Tag::count_room` (and `Toggle::count_room`) keeps room for a count of so many figures, so a tag whose count grows
    from 9 to 10 keeps its width and moves nothing beside it.
  - `test::Still` fails a test when a box moves: it looks at the boxes it names in each state the test passes
    through, tells which moved and from where to where, and makes a table of the states to snapshot. `Still::rows`
    holds only a box's top and height, for one that may widen with its window, and `Still::corners` only its top left
    corner, for one that grows downward as it fills.
  - `image::Recent`, an image cache that keeps the pictures drawn last within a budget of decoded bytes and lets the
    rest go from memory and from every window's atlas; `Recent::fitting` scales each picture down off the main thread
    so its longer side is at most the size it is drawn at, `preload` starts a picture before a list scrolls to it, and
    `held` says what it keeps. `image::within` stands it over a view: unlike `gpui::image_cache`, it holds the cache
    while a list lays its rows out, so a picture in a list row is loaded once, through it, and not again into GPUI's
    own cache, which keeps everything until the app quits.
- `StyledExt::clamp(lines)` keeps a box's text to so many lines, the last ending in an ellipsis (`…`) where the text is
  cut: the draft's `line-clamp-2` (#44). GPUI's own `line_clamp` stops the text at the end of the last line and adds
  nothing, so a cut name ended mid-word. FILLS & TONES in the gallery's Library shows a text clamped to two lines, and
  CARDS & ROWS a card whose name is too long for its two.

### Changed

- **Breaking: `open_window` draws the title strip itself, as the window's options ask (#119).** A window opened with
  `WindowOptions::default()` had saseon's edge and no strip, so the pointer could not move, minimise, zoom or close it
  until its view put `TitleBar` first in its rows. Now saseon's `TitleBar` stands above the view, the scrim under a
  dialog covering it as before: `titlebar.title` in it, in capitals as a micro label and read as written, then Close,
  Minimize when the window minimises (`is_minimizable`) and the third key when it resizes (`is_resizable`).
  `titlebar: None` has no strip, and `appears_transparent: true`, which asks GPUI for a title bar the app draws, as GPUI
  Kit's `TitleBar::title_bar_options` does, leaves it to the view. The strip's Close does what the app's Close does
  (`Commands::on_close`), and so does that of any `TitleBar` without `on_close_window`, which closed the window
  whatever the app said. To move: take the `TitleBar` out of the view's rows and give the title in
  `WindowOptions::titlebar`. A view whose strip holds more than the title (an icon, the app's own controls) keeps its
  `TitleBar` and opens its window with `titlebar: Some(TitlebarOptions { appears_transparent: true, .. })`.
- **Breaking: the site's checks are Vitest tests, run with `vp test` after `vp build`, and its type check is
  `vp run types` (#105).** `site/scripts/check.mjs` and the site's `build` and `check` scripts are gone. To move: run
  `vp build`, `vp test`, `vp run types` and `vp check` in `site/`, as `cargo xtask check` does. The tests check the words
  in both languages, the extractor that reads the part pages out of the Rust, and the built pages: both languages,
  the alternates, no script, and each part's examples and tables. Vite+ 1.10.0 (Vite 8.4, Vitest 5.1.2 pinned for
  `vp test`), Svelte 5.61, svelte-check 4.8 and the message format plugin 4.6.4. TypeScript stays at 6.0.3: svelte-check
  and SvelteKit take 7.1 and later, and 7.0.2 is the latest.
- **Breaking: the shell scripts are gone; saseon's own work is `cargo xtask`, and the site builds itself with `vp build`
  (#103).** One command on macOS, Linux and Windows, run from the repository, and no package manager is named: Vite+
  stands for it. To move:

  | Was | Now |
  | --- | --- |
  | `scripts/check.sh` | `cargo xtask check` |
  | `scripts/compare.sh [ref] [--attach]` | `cargo xtask compare [ref] [--attach]` |
  | `scripts/gallery-web.sh` | `cargo xtask web` (into `target/web`, or `--out <folder>`) |
  | `scripts/gallery-ios.sh [install\|shots]` | `cargo xtask ios [install\|shots]` |
  | `cargo test -p saseon-gallery --lib -- --ignored macos_pictures` | `cargo xtask shots macos` (the test stays) |
  | `scripts/gallery-linux-shots.sh` | `cargo xtask shots linux` (Xvfb, xwd and ImageMagick) |
  | `scripts/gallery-windows-shots.ps1` | `cargo xtask shots windows` (in the signed-in person's session) |
  | `scripts/shots.sh` | `cargo xtask webp` |
  | `scripts/site.sh` | `vp install`, then `vp build` in `site/`, into `site/build` |
  | `scripts/site.sh deploy` | `vp run deploy` in `site/`, which checks first |
  | `pnpm --dir site …` | `vp install`, `vp build`, `vp test`, `vp run types`, `vp check` in `site/` |

  `wrangler.jsonc` moved into `site/` and sends `site/build`; `target/site` is no longer made. `SASEON_SITE_ONLY=1`
  builds the page without the gallery and the draft, as `cargo xtask check` does. The web install line reads
  `vp add -D "saseon@github:…"`.
- **Breaking: the web gallery's `start` takes what the page's address asks for, `start(part, example, look, scheme)`,
  each a string or `null` (#96).** To move: a page that loads `saseon_gallery.js` itself passes them, as
  `gallery/web/index.html` does from `URLSearchParams`, or four `null`s for the whole gallery in the system's look.
- **Breaking: `ButtonRole`, `Button::role` and `Button::pressed` are gone (#91).** Each kind of choice is its own part,
  as in GPUI Kit, and tells assistive technology its role itself. To move:
  - `.role(ButtonRole::Tab)` on a row of buttons: `tab::TabBar::new(id).accessibility_label(name)` with a
    `Tab::new().label(…)` each, `.selected_index(at)` and `.on_click(|at, …|)`.
  - `.role(ButtonRole::Radio)`: `radio::RadioGroup::new(id)` (or `horizontal`) with a `Radio::new(id).label(…)` each,
    `.selected_index(Some(at))` and `.on_click(|at, …|)`; drop the `keys::CHOICES` context and the arrow handlers,
    which the group takes.
  - `.role(ButtonRole::Check).selected(on)`: `checkbox::Checkbox::new(id).label(…).checked(on).on_click(|on, …|)`.
  - `.role(ButtonRole::Toggle).pressed(on)`: `button::Toggle::new(id).label(…).checked(on).on_click(|on, …|)`.
  - A button that only looks chosen keeps `.selected(on)`: it fills while on and reports `selected`.
- **Breaking for a user of `ToggleGroup::tabs()`: tabs that show pages are `tab::TabBar` of `tab::Tab`s, GPUI Kit's
  structure (#91).** `ToggleGroup` is a choice of a value only. The bar is drawn as the group drawn as tabs was, box for
  box and colour for colour, and its keys are the same (the arrows, Home and End take the focus, Space or Return
  chooses). To move, write `TabBar::new(id).accessibility_label(name).selected_index(at)` with
  `.child(Tab::new().label(words))`, or `Tab::new().icon(icon).tooltip(name)`, for each `Toggle`, and `on_click` takes
  the chosen tab's place, `&usize`, in place of the cells' `&Vec<bool>`. A `Tab` takes no id: the bar gives each one
  `"{id}-tab-{place}"`. `Tab::selected(true)` chooses a tab where the bar is given no `selected_index`.
- **Breaking for a caller of `Button::danger_on_hover`: it is gone (#53).** It drew the error fill only under the
  pointer, half of what `Button::danger()` does. To move, call `.danger()`, which is red at rest too and steps under
  the pointer and held down. A window's Close key keeps its hover, which comes from
  `window_control(WindowControlArea::Close)`.
- **Breaking for an app that disables an `InputState` itself: `Input` now writes whether it is disabled to the state
  each time it is drawn, as GPUI Kit's input does (#91)**, so a `state.set_disabled(true, cx)` is undone by the next
  frame. To move, give it to the input: `Input::new(&state).disabled(true)`.
- `Switch`, `Badge`, `Alert`, `Icon` and `Progress` say in their docs that they have one size, so they are not
  `Sizable` as GPUI Kit's are; each takes the trait when it has a second size (#91).
- **Breaking: saseon's look by name is `ThemeStyled`, GPUI Kit's name for the look that follows the theme (#91).**
  `StyledExt` is now the behaviour layer's, as in Kit: `h_flex`, `v_flex`, `paddings`, `margins`, `corner_radii`,
  beside the free `h_flex()` and `v_flex()`; all three stand in `saseon::styled` and at the root. To move, write
  `use saseon::ThemeStyled as _;` (or `saseon::styled::ThemeStyled`) where `StyledExt` was imported for `fill`,
  `tone`, `step`, `rule`, `tabular`, `clamp`, `gap_by` or `pad*`; the methods are the same.
- **Breaking for an app that draws its window's edge: the behaviour layer's root draws `WindowBorder` round every
  window `open_window` opened with the system's frame off (#60)**, in the plugin's `decorate`, as GPUI Kit's root
  draws Kit's window border. To move, drop the `WindowBorder::new()` round the view's rows and lay the rows out in a
  `div().size_full().flex().flex_col()`: `TitleBar`, the content, the foot. A window that drew another edge says so
  once it is open, with `window_border::set_window_border(window, cx, |border| border.cut(…).marks(false))`.
  `WindowBorder` in a view still draws, as a picture of a window. On X11 and Wayland, a press on a band 4px along the
  edge now resizes the window, with Kit's code in `saseon-kit`.
- **Breaking for an app that names the window's keys: `TitleBar::labels` takes the third key's two names (#52).** The
  key goes into full screen and out of it on macOS, and maximizes and restores elsewhere, and is now read by what it
  does at the time: the strip picks the name from the window as it picks the key's sign. Until given, the names are
  the system's, Full Screen and Exit Full Screen on macOS, and Maximize and Restore elsewhere. To move, add the name
  that brings the window back: `.labels(close, minimize, zoom)` is `.labels(close, minimize, zoom, restore)`, and an
  app that picked `zoom` from the window itself passes both and lets the strip pick.
- **Breaking for an app that binds or sends saseon's focus and dialog keys: Tab and the dialog's keys are the behaviour
  layer's (#60).** `keys::FocusNext` and `keys::FocusPrevious` are gone: Tab and Shift-Tab are `gpui_base::Root`'s, so
  they move the focus in a window `open_window` opened, under its root, and a `Dialog` keeps them inside with the
  layer's focus trap. `keys::Confirm` and `keys::Cancel` are the layer's `ui::Confirm` and `ui::Cancel`, and Return in a
  dialog is bound by `init`, no longer by `app::install`. To move: open windows with `saseon::open_window` (a test
  with `saseon::test::open`), and match the action names `root::Tab`, `root::TabPrev`, `ui::Confirm` and
  `ui::Cancel` where you matched `saseon::FocusNext`, `saseon::FocusPrevious`, `saseon::Confirm` and `saseon::Cancel`.
- **Breaking for an app that draws a dialog or a toast in its view: they open over the window (#60).** A `Dialog`, an
  `AlertDialog` and a `Notification` drawn in a view still draw, as a specimen, but the app no longer holds whether
  they are open. To move, drop the view's `open` flag and the `.when(open, |root| root.child(dialog))`, and open it
  from what opened it: `window.open_dialog(cx, |dialog, _, _| dialog.title("Settings").child(…).action(…))`, where
  `Dialog::new(id, title)` was; `window.open_alert_dialog(cx, |alert, _, _| alert.title(…).on_ok(…))`; and
  `window.push_notification(Notification::new()…, cx)`. A command closes its dialog with `window.close_dialog(cx)`;
  the close button, Escape and the scrim close it without the app, after running `on_close`, whose name is "Close"
  until it is given. An `AlertDialog` opened so closes after either answer. Drop the `hidden_when` that hid the view
  behind the dialog and the code that gave the focus back.
- **Breaking for an app's scene tests: `test::SceneTest::new` starts saseon with `init`**, as an app does before it
  opens a window (#60). A test that set what `init` sets keeps its values only when it sets them after `new`.
- **Breaking for every app: the GPUI patch moves to `11050f9d` (XIYO/gpui#4), so an app copies the new
  `[patch.crates-io]` table (#50).** It is v0.3.0 with the two fixes it had and a third: on Windows a window opened
  hidden with `focus: false` is shown without being activated. To move, copy the table from saseon's `Cargo.toml` into
  the app's workspace root, with every crate at the new `rev`, and in the app's `Cargo.lock` put the new commit in place
  of `aad5fd7b4c806488f2ce999d95bf7017582034b0`; an app that keeps the old `rev` has two GPUIs and does not build.

- **Breaking for an app with a message list: `message_list` is `message_scroller`, built as GPUI Kit's
  `MessageScroller` (#61).** The state is an entity, its changes are Kit's methods, and `ListChange` is gone. Every
  move and change takes the state's context and notifies it, so the view that holds it no longer calls `cx.notify()`
  after one. To move, write for each old use:

  | Before | Now |
  | --- | --- |
  | `use saseon::message_list::{ListChange, MessageList, MessageListState, MessageRow}` | `use saseon::message_scroller::{MessageRow, MessageScroller, MessageScrollerState}` |
  | `MessageListState::new(n)`, kept as a value | `cx.new(\|cx\| MessageScrollerState::new(n, cx))`, kept as an `Entity<MessageScrollerState>` |
  | `state.apply(ListChange::Appended(k))` | `state.update(cx, \|state, cx\| state.append(k, cx))` |
  | `ListChange::Prepended(k)` | `prepend(k, cx)` |
  | `ListChange::Inserted { at, count }` | `splice(at..at, count, cx)` |
  | `ListChange::Removed { at, count }` | `splice(at..at + count, 0, cx)` |
  | `ListChange::Changed { at, count }` | `remeasure_items(at..at + count, cx)` |
  | `ListChange::Reset(n)` | `reset(n, cx)` |
  | `state.scroll_to_end()`, `scroll_to_start()`, `scroll_to_item(i)`, `scroll_page_up()`, `scroll_page_down()` | the same with `cx` last, in `state.update(cx, \|state, cx\| …)` |
  | `state.unseen()`, `is_scrolled_up()`, `item_count()` | `state.read(cx).unseen()` and so on |
  | `MessageList::new(id, &state, render_row)` | `MessageScroller::new(id, state.clone(), render_row)` |
  | `.name(label)` | `.accessibility_label(label)` |
  | `.jump(label, Some(pressed))` | `.with_jump_button_label(label).on_jump_to_latest(pressed)` |
  | `.jump(label, None)` | `.with_jump_button_label(label)` |
  | no `.jump(…)` | `.jump_button(false)`: the key now comes unless told, as in Kit |
  | a size-0 `canvas` on each row that notes the rows painted | `.on_visible_range_change(\|rows, window, cx\| …)`, or `state.read(cx).visible_range()`, `None` until a frame shows the rows |

  `splice` and `remeasure_items` take rows as the state counts them, the head not counted, and return `false`, changing
  nothing, for a range outside the list, as Kit's do, where `apply` cut a range that ran past the last row there. The
  inset now rides on the list's first item, which is no row, and on its last row, so the room above and below the rows
  is as it was, and the scrollbar and the list's bottom count it.

- **Breaking for every app that types: one line to type into is GPUI Kit's `input::Input` now, drawn from an
  `input::InputState` the app holds, and `text_field` is gone (#58).** The behaviour layer's state keeps the text and
  does the typing, and saseon draws it as the field was drawn: every box is where it was, and every scene is as it was
  but that the caret is drawn beside a selection too, and the selection, of the same colour and place, is a path where
  it was a rectangle. To move, hold the state where the app held the field and draw it in `render`:

  | Was | Is |
  | --- | --- |
  | `text_field::{TextField, FieldEvent}` | `input::{Input, InputState, InputEvent}` |
  | `cx.new(\|cx\| TextField::new(id, cx))`, drawn as a child | `cx.new(\|cx\| InputState::new(window, cx))`, drawn as `Input::new(&state).id(id)` |
  | `.placeholder(…)`, `set_placeholder(…, cx)` | `InputState::placeholder(…)`, `set_placeholder(…, window, cx)` |
  | `.masked()` | `InputState::masked(true)` |
  | `.action(TextInputAction::…)` | `InputState::input_action(…)` |
  | `.name(…)`, `set_name(…, cx)` | `Input::aria_label(…)`, given in each frame |
  | `.icon(IconName::Search)` | `Input::prefix(IconName::Search)` |
  | `.clearable(name)`, `set_clear_name(…, cx)` | `Input::cleanable(true).clear_label(name)`, and `InputState::clean_on_escape()` for Escape to empty it |
  | `.size(Size::Small)` | `Input::small()`, or `with_size` (`Sizable`) |
  | `text()` | `value()`: the text, masked or not |
  | `set_text(…, cx)` | `set_value(…, window, cx)`, which sends nothing and forgets what Undo would put back, as `set_text` did |
  | `clear(window, cx)` | `clean(window, cx)` |
  | `FieldEvent::Changed` | `InputEvent::Change` |
  | `FieldEvent::Submitted` | `InputEvent::PressEnter { .. }` |
  | `FieldEvent::Cleared` | `InputEvent::Change`, with an empty `value()` |
  | `keys::TEXT_FIELD` | `keys::INPUT`, the behaviour layer's `"Input"` |
  | `keys::text::*` | gone: the behaviour layer's `input` actions, which `saseon::init` binds |
  | `keys::{Undo, Redo, Cut, Copy, Paste, SelectAll}` | `input::{Undo, Redo, Cut, Copy, Paste, SelectAll}`, the behaviour layer's own, where Kit puts them: `input::Undo` and so on in a keymap too, where it was `saseon::Undo` |

  What else changes, each as GPUI Kit's input does it:
  - On iOS the return key, the software keyboard's and a hardware keyboard's, sends `PressEnter` as on the other
    systems: GPUI commits what an input method is composing, then presses Enter, and inserts no line break, so the
    text and the selection stay. GPUI there takes a line break alone that dictation or a paste brings as Return too,
    so it sends `PressEnter` instead of going into the text. **It no longer lowers the keyboard: an app that wants it
    down calls `window.blur(cx)` on `PressEnter`.**
  - `Change` comes when an input method commits, not at each step of a syllable, so a list filtered as Korean is
    typed catches up as each syllable is committed.
  - The Edit menu's six items stay on while an input has the focus: it takes them all, and does nothing where there
    is nothing to do. A read-only input takes only Copy and Select All.
  - A masked input reads to assistive technology as a password input with no value, where it was a text input that
    read a mark for each character; its marks are • where they were *.
  - The clear button follows its input in the accessibility tree where it was inside it. An input also reads its text
    as a `TextRun` and takes `SetValue`.
  - On a Mac, Home and End go to the ends of the line, and ⌃D no longer deletes forward. On an iPad's keyboard and in
    a browser on a Mac, an input's word and line keys are those of Windows and Linux (Control-←, Home, End), the layer
    binding them for the system saseon was built for, where they were the Mac's (⌥←, ⌘←); the Edit menu's keys there
    stay ⌘.
  - Escape in an input still reaches it before `keys::Cancel`: saseon binds the layer's Escape inside `keys::INPUT`
    after its own Cancel, which would otherwise come first.
  - Return in an input inside a dialog sends `InputEvent::PressEnter` too, after the dialog's `keys::Confirm` has run,
    where `FieldEvent::Submitted` did not come there. An app that does the same on `on_confirm` and on `PressEnter`
    does it twice: keep one.
  - The clear button shows only while the input can be edited, and a press beside the text of a disabled input does
    not put the focus in it.

- **Breaking for every app: saseon takes GPUI Kit's structure, names and builders (#57).** Each part is a module of
  its own at the crate's root, named as Kit names it, and `saseon::ui` is gone; Kit's shared traits, and what else
  Kit's root holds, stand at the root. A part is built as Kit builds it where that changes nothing drawn. Nothing saseon
  draws is different: every scene, box, accessibility tree and contrast table is as it was. To move, write the new
  path, name or builder for each old one below, and bring the traits a call uses into scope (`use
  saseon::{Disableable as _, Selectable as _, Sizable as _, ActiveTheme as _}; use saseon::button::ButtonVariants as
  _;`), since their methods are no longer the parts' own.

  **Some changes are silent: a button's chain with `.danger()` in it can compile as it is and draw differently. A
  button now has one variant, the last it is given, as in Kit, where `.danger()` was laid over whatever kind the button
  had. Search the app for `.danger()` and write each chain as below:**
  - **`.danger()` alone was outlined red; it is now filled red. Write `.danger().outline()`.**
  - **`.ghost().danger()` was a red ghost; it is now filled red. Write `.danger_ghost()`.**
  - **`.danger().primary()`, `.danger().plate()` and `.danger().ghost()` lose their red, the variant after `.danger()`
    taking its place. Write `.danger()` for the first two and `.danger_ghost()` for the third.**
  - **`.primary().danger()` written as `.danger()` looks the same while it can be used. Disabled, or with no
    `on_click`, it is now drawn on the plate where it was on the accent, as `.plate().danger()` was: a danger button
    that cannot be used is on the plate, whatever it was before.**

  | Was | Is |
  | --- | --- |
  | `ui::button::{Button, ButtonRole}` | `button::{Button, ButtonRole}` |
  | `ButtonSize::{Regular, Small, Tiny}`, `.size(…)` | `Size::{Medium, Small, XSmall}`, `.with_size(…)`; `.small()` stays (`Sizable`) |
  | `ButtonSize::…::height()` | `button::height(Size::…)`, still a `const fn` |
  | `Button`'s `.primary()`, `.plate()`, `.ghost()` | the same, from `button::ButtonVariants` (or `.with_variant(ButtonVariant::…)`); a button has one variant, the last given |
  | **`Button`'s `.danger()`, outlined red** | **`.danger().outline()`; `.danger()` alone is filled red** |
  | `.plate().danger()` | `.danger()` |
  | **`.primary().danger()`** | **`.danger()`; disabled or with no `on_click`, on the plate where it was on the accent** |
  | **`.ghost().danger()`** | **`.danger_ghost()`; as it is written, it is filled red** |
  | **`.danger().primary()`, `.danger().plate()`, `.danger().ghost()`** | **`.danger()`, `.danger()`, `.danger_ghost()`; as they are written, they have no red** |
  | `.name(…)` on `Button`, `Chip`, `Badge`, `Link` | `.accessibility_label(…)` |
  | `.disabled(…)` on any part | the same, from `Disableable` |
  | `Button::selected(…)` | `Selectable::selected` |
  | `.tip(…)`, `.tip_at(…)` on a part | `.tooltip(…)`, `.tooltip_placement(…)` |
  | `ui::tip::{Tip, TipAt, TipLabel, with_tip}` | `tooltip::{Tooltip, Placement, TooltipLabel, with_tooltip}`; `Tooltip::at` is `placement`; `Placement` is GPUI Kit's, also `saseon::Placement` |
  | `ui::toggle::Toggle` | `switch::Switch`; `.on_change(…)` as it was, or its other name `.on_click(…)` |
  | `ui::option_row::OptionRow::new(icon, title)` | `switch::Switch::new(title).label(title).icon(icon)` |
  | `ui::segmented::Segmented::new(id, name)` | `button::ToggleGroup::new(id).accessibility_label(name)` |
  | `Choice::text(label)`, `Choice::icon(icon, name)`, `Choice::id(id)`, `Choice::tip(text)` | a `button::Toggle` each, given with `.child(…)` or `.children(…)`: `Toggle::new(id).label(label)`, `Toggle::new(id).icon(icon).tooltip(name)`, `.tooltip(text)`; a cell had the id `{group}-{place}`, now `Toggle::new((group, place))` |
  | `Segmented::selected(Some(at))` | `.checked(true)` on that cell |
  | `Segmented::on_select(\|at: &usize, …\|)` | `ToggleGroup::on_click(\|cells: &Vec<bool>, …\|)`, `true` for the cell chosen |
  | `ui::chip::Chip` | `tag::Tag`; one with `.chosen(on)` is a `button::Toggle`, `Toggle::new(id).label(label).checked(on)` (or `.icon(icon).tooltip(name)` for `Chip::icon_only(id, icon, name)`), whose `on_click` takes `&bool`, the state asked for |
  | `ui::toast::Toast::new(icon, say).part(…)` | `notification::Notification::new().icon(icon).accessibility_label(say).part(…)` |
  | `ui::ask_dialog::AskDialog::new(Question { icon, title, detail, yes })` | `dialog::AlertDialog::new().icon(icon).title(title).description(detail).ok_text(yes)`, and `.cancel_text(…)` for Cancel in the app's language; `Question` is gone |
  | `AskDialog::danger()` | `AlertDialog::ok_variant(ButtonVariant::Danger)` |
  | `AskDialog::on_answer(\|yes: &bool, …\|)` | `AlertDialog::on_ok(\|_: &ClickEvent, …\|)` and `on_cancel(…)`; Return and Escape give a keyboard `ClickEvent`. Give both, as `on_answer` took both; one alone needs `on_close`, which runs after either answer and alone for the one left out |
  | `ui::dialog::Dialog` | `dialog::Dialog` |
  | `ui::banner::{Banner, Notice}` | `alert::{Alert, AlertVariant}`; `.notice(…)` is `.with_variant(…)`, `.on_dismiss(name, \|(): &(), …\|)` is `.on_close(\|_: &ClickEvent, …\|).close_label(name)`; without `close_label` its button is named "Dismiss" |
  | `ui::card::{Card, ListRow}`, `.chosen(…)` | `card::Card`, `list::ListItem`, `Selectable::selected` |
  | `ui::placeholder::Placeholder::new(id, name)` | `skeleton::Skeleton::new(id).accessibility_label(name)` |
  | `ui::window_frame::{WindowFrame, WINDOW_CUT}` | `window_border::{WindowBorder, WINDOW_CUT}`, or `saseon::WindowBorder` |
  | `ui::window_bar::{WindowBar, WindowKey}` | `title_bar::{TitleBar, WindowKey}`, or `saseon::TitleBar` |
  | `WindowBar::new(on_close)` | `TitleBar::new().on_close_window(on_close)`; without it Close closes the window |
  | `ui::title_bar::{title_bar, TitleBar}` | `title_bar::{strip, Strip}` |
  | `ui::StatusMark::new(id, icon, name)` | `icon::Icon::new(id, icon).accessibility_label(name)`, or `saseon::Icon` |
  | `assets::Icon` | `icon::IconName`, or `saseon::IconName` |
  | `ui::{badge, link, linked_text, message_list, progress, slider, surface}::…` | `badge::…`, `link::…` and so on, the same names; `message_list` is `message_scroller` now (#61, above) |
  | `ui::text_field::{TextField, FieldEvent}` | `input::{Input, InputState, InputEvent}`, in the entry above (#58) |
  | `style::{Styling, Side}` | `styled::{StyledExt, Side}`, or `saseon::StyledExt` |
  | `space::Spacing` (`gap_by`, `pad`, `pad_x`, `pad_y`) | the same methods, on `StyledExt` |
  | `text::{title, micro}`, `text::spaced_line(text, em)` | `label::Label::{title, micro}`, `Label::new(text).letter_spacing(em)` |
  | `theme::Look`, `Theme::look` | `theme::ThemeMode`, `Theme::mode`; `saseon::ThemeMode` and `saseon::Theme` too |
  | `theme::{follow_look, hold_look}` | `Theme::sync_system_appearance`, `Theme::change` |
  | `theme::{in_look, InLook}` | `theme::{in_mode, InMode}` |
  | `cx.global::<Theme>()` | `cx.theme()`, with `ActiveTheme` in scope (the first still works) |
  | `window::open(cx, options, build)` | `saseon::open_window(options, cx, build)` (and `window::open_window`), in GPUI Kit's order |
  | `callback::Callback<E>` | private: write `Box<dyn Fn(&E, &mut Window, &mut App)>` |
  | `motion::follow_system` | `motion::follow_system_reduce_motion` (below) |
  | `testing::…` | `test::…` |
  | `testing::press(&mut cx, "tab enter")` | `cx.update(\|window, cx\| window.press("tab", cx))` for each key, then `cx.run_until_parked()`, with `test::TestWindowExt` in scope |

- **Breaking** for an app on iOS or the web that opens its window with `cx.open_window`: open it with
  `saseon::open_window`, as on a desktop (#57). There it opens the window as asked, with no frame to take off, and puts
  the view under the behaviour layer's root, as everywhere, so Tab, Shift-Tab and copying work the same. GPUI stretches
  only a window's root to the window, so the view's outermost element says `.size_full()`, as on a desktop.
- **Breaking** for an app that calls `motion::follow_system`: it is `follow_system_reduce_motion`, and reads less
  (#57). `saseon::init` already sets Reduce Motion from the system through the behaviour layer
  (`gpui_base::apply_system_reduce_motion`): once on macOS and Windows, and on Linux from the desktop portal, following
  it as it changes. `follow_system_reduce_motion` adds what the layer does not: on macOS it reads the setting again each
  time it changes, through the layer, and on iOS, which the layer does not read, it reads it now and each time it
  changes. It no longer reads Windows' setting a second time, and no longer writes "off" on Linux and Android, so on
  Linux the layer keeps following the portal whenever the call comes. To move, rename the call and keep it after
  `init`.

- **Breaking** for an app that keeps what `saseon::window::open` gives: it is now `(AnyWindowHandle, Entity<V>)`, the
  window and the view `build` made, as GPUI Kit's `open_window` gives them, where it was `WindowHandle<V>` (#56). The
  view stands under the root of the behaviour layer, where that layer keeps what it needs of each window (moving the
  focus on Tab and Shift-Tab and copying the text selected in its parts, behind saseon's own keys, and what floats over
  the window). To move, keep the two where the app kept the handle, and write
  `window.update(cx, |_, window, cx| view.update(cx, |view, cx| …))` where it wrote
  `handle.update(cx, |view, window, cx| …)`, `view.read(cx)` for `handle.read(cx)`, and
  `window.update(cx, |_, window, _| window.remove_window())` to close it.
- **Breaking, and silent: `AnyWindowHandle::downcast::<V>()` on a window `saseon::window::open` opened still compiles,
  and now gives `None`**, the window's root being the behaviour layer's (#56). To move, search the app for
  `.downcast::<` on every window handle, whether it came from `cx.windows()`, `cx.active_window()` or
  `window.window_handle()`, and write `saseon::window::view::<V>(window, cx)` in its place. `view` reads saseon's own
  table of the windows `open_window` opened, so it finds the view anywhere: inside that window's update, and in an
  action a key runs there, where GPUI holds the window out of `cx.windows()` and a read through the handle fails too.
- **Breaking** for an app whose window's view fills the window without saying so: the view `saseon::open_window` opens
  is no longer the window's root but a child of the behaviour layer's, as in GPUI Kit, and GPUI stretches only a
  window's root to the window (#56). The root's box is a block as big as the window, so a view that sets no size is
  still as wide as the window, but only as tall as what it holds; one placed absolutely is as small as what it holds.
  To move, give the outermost element of such a view `.size_full()`, or `.h_full()` where it sets its width, as Kit's
  views do; a view whose outermost element is a `WindowBorder` has it already. `test::SceneTest` draws a view as
  `open_window` puts it, so a test's probe that should fill the window says so too.
- **Breaking** for every app: `saseon::assets::load_fonts` is gone; call `saseon::init(cx)` once at start in its place,
  before `saseon::app::install` and the first `saseon::open_window` (#56). It loads the same fonts and starts the
  behaviour layer under the parts. Without it nothing panics, but the text falls back to the system's fonts and the
  layer draws in Kit's colours, so `open_window` asserts it in a debug build. A test that drew with the real fonts
  calls it too: `cx.update(saseon::init)` where it had `cx.update(saseon::assets::load_fonts)`.
- saseon stands on [GPUI Kit](https://github.com/longbridge/gpui-kit)'s behaviour layer, `gpui-base` 1.0.0 (Apache-2.0),
  pinned exactly beside GPUI and never handed to an app (#56). Kit pins the same GPUI, so the `[patch.crates-io]` table
  an app copies changes Kit's GPUI too and needs no change; `Cargo.lock` still has one `gpui`. A GPUI bump now comes
  with the Kit release that takes it. saseon builds 33 to 61 more crates, by platform (61 on macOS and iOS, 56 on
  Windows, 47 on the web, 33 on Linux). GPUI is now built with its default features everywhere, as it already was on
  Windows: they change nothing elsewhere, and its Windows manifest is still put in once.
- `button::Button` is the behaviour layer's `Button` drawn in saseon's look (#59): the focus, the Tab order, Enter and
  Space, the pointer and what assistive technology reads of it (its role, name and disabled) come from `gpui-base`. What
  it draws, its builders, `guarded` and the danger steps are as they were. `tooltip::with_tooltip` takes any element
  that has an id, children and a style, not only a `div`.
- `button::ToggleGroup` is the behaviour layer's `RadioGroup` of `Radio`s drawn in saseon's look (#59): the one stop in
  the Tab order, the arrow keys, Space, the pointer and what assistive technology reads of it come from `gpui-base`. A
  screen reader now hears each cell's place ("2 of 3"), the group's orientation, and `selected` beside `toggled`. Home
  and End, and a cell chosen again being reported again, stay saseon's. The arrows no longer go through
  `keys::SelectNext` and `keys::SelectPrevious` in a group of choices.
- **Breaking for a user of a `ToggleGroup` read as `tabs()`: the arrow keys, Home and End take only the focus along the
  tabs, and Space or Return chooses the tab the focus is on (#59).** The list is the behaviour layer's `Tabs` of `Tab`s
  drawn in saseon's look, the WAI-ARIA tabs pattern with manual activation, where it was saseon's own list whose arrows
  chose at once through `keys::SelectNext` and `keys::SelectPrevious`. The pointer still chooses at once, a tab chosen
  again is still reported again, and the focus ring follows the focus. A screen reader now hears each tab's place ("2 of
  3") and the list's orientation. An app changes no code; tell its users to press Space or Return on a tab.
- **Breaking for code that writes a `Theme` out field by field or takes one apart: it has a ninth new field, `ring`,
  the focus ring (#59).** It is the accent a step darker in light (primary 600) and the accent in dark (primary 400), so
  it stands 3:1 on `panel2` as well as on the panel in every scheme: the accent on `panel2` was 2.68:1 in gwangseon
  light and 2.82:1 in saseon light. Every focus ring is drawn in it, saseon's own (`draw::focus_ring`, in the ink until
  now) and the behaviour layer's (`ring`, the accent until now), and so is the web's `:focus-visible` (`--ring`, and
  Tailwind's `ring` colour), which was the accent. Build a `Theme` with `Theme::new`, end a pattern that takes one apart
  with `..`, and draw an app's own focus ring with `focus_ring(cut, theme.ring)`.
- `link::Link` is the behaviour layer's `Link` drawn in saseon's look (#59): the focus, the Tab order, Enter, the pointer
  and what assistive technology reads of it (its role, its name, and that a link with nothing to do does nothing) come
  from `gpui-base`. An address is opened through the layer's `open_with`, with the system, as before. What it draws and
  its builders are as they were.
- `switch::Switch` is the behaviour layer's `Switch` drawn in saseon's look (#59): the focus, the Tab order, Space and
  Enter, the pointer and what assistive technology reads of it (its role, name, state and disabled) come from
  `gpui-base`. What it draws, its builders and its callback are as they were.
- `button::Toggle` is the behaviour layer's `Toggle` drawn as saseon's tag (#59): the focus, the Tab order, Space and
  Enter, the pointer and what assistive technology reads of it (pressed, its name and disabled) come from `gpui-base`.
  What it draws, its builders and `on_click` are as they were.
- `tag::Tag` is the behaviour layer's `Button` drawn in saseon's look (#59), as a `Toggle` already is its `Toggle`: the
  focus, the Tab order, Enter and Space, the pointer and what assistive technology reads of it (its role, its name and
  that a tag with nothing to do is disabled) come from `gpui-base`. What it draws and its builders are as they were.
- An armed guard's line, with the keyboard on it, takes the colour of its words (`onplate`) instead of the ink, which
  hardly showed on the error fill in dark (1.35:1).
- **Breaking** for exhaustive `Icon` matches: add arms for the 26 new icons. `Icon::ALL` now holds 51.
- `progress::Progress` is the behaviour layer's `Progress` drawn in saseon's look (#59): its role, its name and its
  value come from `gpui-base`, which reads the value as a percentage, from 0 to 100, where saseon's read from 0 to 1. A
  screen reader says the same; `value_text` is read as before. `Progress::value` still takes 0 to 1.
- **Breaking** for code that writes a `Theme` out field by field or takes one apart: it has eight more fields (`signal`,
  `success`, `onsuccess`, `warning`, `onwarning`, `error`, `onerror`, `selection`). Build one with `Theme::new`, and end
  a pattern that takes one apart with `..`. A `Theme` is now past clippy's size for passing by value
  (`large_types_passed_by_value`): a function that takes `Theme` takes `&Theme`. `title_bar` and `TitleBar::new` take
  `&Theme`: write `title_bar(cx.global::<Theme>())` or `title_bar(&theme)`.

### Fixed

- saseon's tests pass on Windows and Linux as on macOS (#108). A `TitleBar` lays its controls out for the system the
  app runs on as GPUI says it is (`platform_info`), read when it is drawn, where it was the system saseon was built
  for; an app sees no change. The tests name the system: the title bar's keep the controls of macOS, Windows and Linux
  alike, the gallery's and the parts' are laid out as on macOS, and the input's press the word and line keys of the
  system they are built for, which the behaviour layer binds.
- `cargo xtask shots windows` takes its pictures through `saseon_os::picture` (#107): the calls to the system that
  Rust cannot make safe stay in `os/`, as AGENTS.md has it, and xtask forbids `unsafe`.
- Every text file is checked out with LF, on Windows too (`.gitattributes`, #107). With Git for Windows' `core.autocrlf`
  the sources came out with CRLF and the test that reads `web/line.css` failed.
- Tab and Shift-Tab go past a disabled `Input` (#98), as `Input::disabled` says. The behaviour layer's state stays a
  tab stop whatever it is drawn as, so the focus landed on the input and stayed there. Now the key goes on from it the
  way it came, and if every stop is disabled, the focus is let go (in a dialog it stays on the dialog).
- Rows put before the first one (`prepend`, or `splice` at the start) leave the rows in view where they were in a
  `MessageScroller` with a vertical inset too (#72). The first row carried the room above the rows, so the old first row
  lost it to the new one and the rows in view moved up by the inset less half the gap: 10px for `.inset(x, px(16.))`
  and `.gap(px(12.))`. The room is now the list's first item, which is no row and stays first, so no row's room changes.
  When the view shows that room, the first row in view keeps its place and the rows that came are measured above it in
  the same frame. An app that moved the room to a wrapping element (`.inset(x, px(0.))`) can give it back to `inset`.
- A window `open_window` opens on Windows is never seen in the system's frame (#50). GPUI showed it as it made it, and
  saseon took DWM's frame, border, shadow and rounding off and gave it its region only then, so the square frame could
  show for a moment. It now opens hidden, as on macOS, and is shown as `options` asked once its frame is off: zoomed or
  full screen if asked, and taking the keyboard focus or not. A window opened with `focus: false`, such as a notice,
  no longer takes the focus when it shows, as it did on Windows.
- A page turned in the frame of a jump (`scroll_to_end`, `scroll_to_start`, `scroll_to_item`, `reset`) turns from the
  place jumped to (#66). It turned from where the last layout had been, past the margin measured there, among rows
  counted as nothing: in a 1,200px view whose top and bottom had been in view, a jump to row 500 and a page up showed
  row 53. The page now waits for the list's next layout, which measures the margin at the place jumped to, and the list
  asks for one more frame. While the list is not laid out (hidden, or its view's last frame used again) the page waits
  with it.
- The wheel counts in how far a page may go, and stops at the margin the last layout measured (#66). A page went 0.9 of
  the view from wherever the wheel had left it, and two turns of 1,500px in one frame took a 1,200px view from row 970
  to row 55: GPUI's list turns the wheel from where its last frame drew the view, and past the margin counts the rows it
  has not measured as nothing. Until the list's next layout, a page now goes no farther than what the pages and the
  wheel turned since left of that margin, and the wheel stops at its edge; the next layout measures the margin anew
  there.
- Calling `saseon::init` a second time changes nothing (#57). It started the table of the windows `open_window` opened
  again, empty, so `window::view` lost every window open until then.
- A window `open_window` opened leaves that table when it closes even in an app that never called `init` (#57). In a
  release build, where nothing asserts `init`, a closed window's view stayed in the table.

- `Button` and `Icon` draw their icons. GPUI draws an `svg()` only in the colour set on the icon itself, not in
  the one its parent's text has, so every icon of these two was blank in a window and in the gallery's pictures. The
  icon now takes the colour the label has at rest, under the pointer and while pressed.
- A `Card`'s name cut at its two lines, and a `ListItem`'s at its one, ends in an ellipsis instead of stopping
  mid-word: both set it with `StyledExt::clamp` (#44). The name is still read whole, as the card's or the row's name.
- A tip goes when its host is pressed, and when the window stops being the active one, not only when the pointer moves
  off (#44). A click on the window bar's Minimize key minimised the window before any pointer move came, so its name
  was still drawn when the window came back, and stayed until the pointer moved. A pressed host's tip comes again when
  the pointer leaves and comes back, and so does one put away by the window going to the back.
- The window bar's strip and its keys let go of the pointer the same way: the strip's fill and the key lit under the
  pointer are gone when the window comes back from being minimised (#44).
- A `Button` given the host's focus handle with `track_focus` stays in the Tab order. GPUI takes a shared handle's own
  flag for that, and a handle made with `cx.focus_handle()` is not a stop, so Tab passed the button by. The button now
  says itself: `Button::tab_stop(false)` leaves it out, as a text field's clear button is.

- Entering or leaving empty title strip space now updates the whole background, including when the pointer starts
  over the strip or leaves through the top window edge. The previous fill could persist until a child control
  requested a redraw. (#25)

### Changed

- **Apps take GPUI through saseon now, and the GPUI release is written in saseon only** (gpui -> saseon -> the apps).
  Nothing an app wrote breaks today, but an app that keeps its own GPUI pin must change it by hand with saseon's at
  every GPUI bump. To move: drop the app's `gpui`, `gpui_platform`, `gpui_platform_apple` and `gpui_platform_ios`
  dependencies and add `gpui = { package = "saseon-gpui", git = "https://github.com/bunny-holes/saseon", branch = "main" }`
  beside `saseon`, on the same branch or tag. Write `saseon::platform::` where the app wrote `gpui_platform::`
  (`application`, `current_platform`, `current_headless_renderer`, `web_init`, `single_threaded_web`),
  `gpui_platform_apple::` (`AppleTextSystem`) or `gpui_platform_ios::` (`ios::set_status_bar_style`,
  `StatusBarContentStyle`), and let saseon's `test-support` in the dev-dependencies stand for GPUI's own. `use gpui::…`
  and GPUI's macros stay as they are. Keep the copied `[patch.crates-io]` table in the workspace root: Cargo reads
  patches only there. (#34)
- The gallery takes GPUI only through saseon, as an app does, and the homepage's Dependencies step shows the two lines an
  app writes and says why the patch table is copied. (#34)
- **Breaking** for apps: until a GPUI release has the window exit fix of zed-industries/gpui#427 and iOS's return key
  as an Enter key press (XIYO/gpui#3), saseon takes GPUI 0.3.0 with those two fixes. Copy the `[patch.crates-io]`
  table from saseon's `Cargo.toml` into the app's own, and again when its `rev` changes, as it did for the second fix.
  Without it, the title strip keeps its hover after the pointer leaves the window, and on iOS Return in an input sends
  no `PressEnter`. An app's own text input on iOS now gets Return as an `enter` key press, not as a line break
  inserted: it binds `enter` to what Return does there, as it already does on macOS. GPUI there cannot tell Shift with
  Return, so an input that breaks a line on `shift-enter` cannot break one from an iOS keyboard. (#27, #58)
- `TitleBar` sets its own fill and `hover` again, as before #25. GPUI now repaints the hover on empty space and
  clears it on window exit, so the group surface and the synthetic pointer move after exit are gone. The fill runs
  under the bottom rule again. (#27)
- **Breaking** for exhaustive `Icon` matches. Add arms for `Minimize`, `Maximize` and `Restore`.
  `Icon::ALL` now contains 25 icons. (#23)
- The title strip uses `panel2` on hover so muted labels remain readable across the six built-in looks. (#23)

### Added

- `app::install(cx, Commands::new(name))`, called once at start, gives an app the keys and menus a SwiftUI app has
  from the system, so it writes none of its own (#32, #37):
  - On macOS, the menu bar: the application menu (About *name*, Services, Hide *name* ⌘H, Hide Others ⌥⌘H, Show All,
    Quit *name* ⌘Q), File (Close ⌘W), Edit (Undo ⌘Z, Redo ⇧⌘Z, Cut, Copy, Paste and Select All as GPUI's OS actions),
    View (Enter Full Screen ⌃⌘F), Window (Minimize ⌘M, Zoom, Cycle Through Windows ⌘\` and ⇧⌘\` back, Bring All to
    Front, and the system's list of windows) and Help. ⌃⌘Space opens Emoji & Symbols, whose item `AppKit` adds to Edit
    itself. Settings… ⌘,, New Window ⌘N, Find… ⌘F and *name* Help ⌘? are there only when the app gives an action for
    them (`Commands::settings`, `new_window`, `find`, `help`).
  - On Windows and Linux, no menu bar: Alt-F4 closes the window, F11 makes it fill the screen, F1 is Help, Control-N
    and Control-F New Window and Find when given; Linux adds Control-W and Control-Q.
  - On every system, the keys of the new `keys` module: Tab and Shift-Tab move the focus, Escape is `keys::Cancel`,
    Return in a dialog (`keys::DIALOG`) is `keys::Confirm`, the arrows in a choice group or list (`keys::CHOICES`)
    are `keys::SelectNext` and `SelectPrevious`, the editing keys are `input::Undo` … `input::SelectAll` (Command on
    macOS and iOS, Control elsewhere), and an input (`keys::INPUT`) has the behaviour layer's keys, which
    `saseon::init` binds: by character, word, line and the whole text, Shift to select, and the deletions.
  - Quit runs what `Commands::on_quit` gives (`App::quit` until then) and Close what `on_close` gives (closing the
    window until then). An app adds its own menus with `menu`, items in the standard ones with `items`, and keys with
    `keys`, which come after saseon's. `Words::english` and `Words::korean` hold the menus' words; an app writes
    others over them. The Dock's Quit and the system's stay GPUI's and `AppKit`'s.
- `AskDialog` answers `true` on Return and `false` on Escape while the focus is inside it; Space presses the focused
  button. (#37)
- The gallery calls `app::install`: Quit and Close on the keys of each system, Event trace included, Help opens the
  homepage, Tab moves the focus without the gallery's own key handler, and the arrows move along the column choices
  of Examples. (#32, #37)
- `saseon-gpui` (`gpui/`), a crate of the workspace that re-exports GPUI whole, for an app to depend on under the name
  `gpui`. GPUI's macros write `::gpui::…` into the code they make, and only a crate the app depends on itself under that
  name answers it, so a re-export inside saseon would not do. (#34)
- `platform`: GPUI's `gpui_platform` with the features saseon picks (CoreText on macOS, Wayland and X11 on Linux, one
  thread in the browser) and the status bar's colour on iOS; with `test-support`, the headless renderer and, on macOS,
  `AppleTextSystem`. It is not on Android, whose platform is an app's own. An app that still has its own `gpui_platform`
  gets these features with it. `test-support` now turns on GPUI's own test support and the platform's too. (#34)
- `window::open` opens a window with no system frame, for `WindowFrame` and `WindowBar` to draw saseon's in its
  place, with the options and the build an app gives `App::open_window`. It keeps the title, the bounds, whether the
  window is shown and focused, and whether it resizes and minimises. On macOS, where GPUI gives every window the titled
  frame with the rounded corners and the lights, the frame comes off once the window is open, before it is shown, with
  its content's size and place kept, its shadow, and full screen for a window that resizes; then it is zoomed or made
  full screen as asked. On Windows the window has saseon's shape and nothing of the system's round it (#46): DWM draws
  no rounded corners, no border and no shadow, which all went round the window's rectangle, past the cut, and the
  window takes the shape `WindowFrame` draws as its region, a pixel wider at each cut for the slanted line's smoothing,
  so the cut corners are cut for the eye and for the pointer alike and a press there reaches what is behind. The region
  follows the window as it moves, resizes, changes scale or fills its screen. It also cuts away the invisible border
  Windows keeps round a resizable window, so the window resizes from bands along the inside of its edges and its cuts,
  as wide as that border at the window's scale. An app that took the frame off itself can drop that code. saseon still
  forbids `unsafe`; the calls Rust cannot make safe, for the Windows frame, are in the new `saseon-os` crate of the
  workspace.
- The gallery opens its desktop window with `window::open` and draws saseon's frame: the title strip with the keys, the
  cut corners, and a strip at the foot that holds the bottom left cut. The system's lights and the room the header kept
  for them are gone. The window preview in Examples is drawn with the same `WindowFrame` and `WindowBar`, in place of
  a strip made of `TitleBar` and icon buttons: maximized, it fills its hatched desk. Its rule and fill switches went
  with the old strip, and so did the trace's PREVIEW fill.
- `ui::window_frame::WindowFrame` draws the edge of a window that has no system frame: the draft's window plate, cut
  by `WINDOW_CUT` at the top right and bottom left, its line in ink, crosshairs in the square corners, and the rows
  stacked inside the line, the crosshairs over them. `over` covers the whole window, as the veil under a dialog does.
  A window that fills its screen, maximised or full screen, has no cut on every system, and `maximized` draws a
  picture of a window as one (#46). It is Burrow's window edge, moved here so every app draws the same one.
- `ui::window_bar::WindowBar` is the title strip of such a window: the strip that changes fill as one under the
  pointer, edge to edge inside the frame's line and along its cut corner, the window's Close, Minimize and Full Screen (Maximize off macOS) where
  the system puts its own (at the left on macOS, at the right elsewhere), and the handle that moves the window, with the
  app's title on it: off Windows the whole strip but the controls, its ends too. The controls are saseon's own, not the
  system's lights: three keys in one plate cut as the window is, a seam between each two, every sign drawn in ink at all
  times. The key under the pointer lights in ink, the key held down takes the accent, and its name shows under it. A
  press on a key never moves the window. A double click on the handle does what the system does on its own title bars,
  never full screen: on macOS what "Double-click a window's title bar" in the system settings says (Fill, Zoom, Minimize
  or nothing), on Windows Maximize or Restore, elsewhere Maximize. Close calls the app; Minimize and the third key act
  on the window. On macOS the third key does what the system's green button does: the window fills a space of its own,
  full screen, and the key brings it back. On Windows the system clicks Minimize and Maximize, so Maximize restores a
  maximized window and offers the snap layouts. The third key shows the sign that restores while the window is full
  screen (macOS) or maximized, read from the window. `labels` names the controls in the app's language, and
  `maximized` shows the sign that restores in a picture of the strip. The fill under the pointer is square in a window
  that fills its screen, as the frame is (#46). `preview` draws the strip in a picture of a
  window: Minimize and the third key call the app instead of acting on the window, and the strip moves nothing. It is
  Burrow's title bar, moved here so every app draws the same one, with the hover it lacked.
- The homepage is in English at `/` and Korean at `/ko/`, with a link at the top to switch languages. (#29)
- The desktop gallery's optional `trace` feature shows time-stamped pointer events, focus, activation, paint
  and fill changes in a separate window. Latest returns to the top and Clear resets the history. Tests can
  observe control bounds and accepted activations with `testing::ControlTrace`. (#25)

- Open Examples in the gallery to try window controls, icon tools, selection, disclosure, guarded removal and
  appearance. The original cards are under Library. (#23)
- `Button` supports icon-only commands, pointer and keyboard tips, a shared focus handle, initial focus, roles,
  selection, pressed and expanded states, guarded activation, danger hover and native window hit areas. (#23)
- `TitleBar` supports a bottom rule and background opacity. `text::title` and `ui::StatusMark` provide a compact
  wordmark and an accessible status icon. (#23)

- `ui::title_bar::title_bar(theme)` fills the whole title strip with the panel's hover colour under the pointer.
  The gallery keeps this strip above the scrolling cards and places the native macOS window buttons on it. (#20)
- `ui::button::Button` offers outlined, primary and ghost buttons with hover, press, keyboard focus and disabled
  states. `Toggle` and `OptionRow` accept `on_change`, and `AskDialog` accepts `on_answer`. Without handlers they
  stay disabled. Try them in the gallery to change the look, flip switches and reset an example. (#21)
- `testing::SceneTest::draw_after` accepts input after layout and before recording a frame. (#20, #21)

- `a11y::modal(element)`: tells assistive technology that a dialog is modal, and `a11y::hidden_when(hidden, element)`:
  while `hidden` is true, takes an element and everything inside it out of what assistive technology is shown, such as
  the content behind an open dialog. GPUI 0.3.0's div can say neither. Each writes one AccessKit flag on the element's
  own node, beside `disabled`, and keeps its id, role, name, children, box and drawing as they were; `hidden_when` with
  `false` writes nothing. The element needs an id and a role (a dialog's for `modal`), and must be the element that
  has them, not a component or view that draws one inside itself. Neither moves focus or holds the pointer: that stays
  the app's. GPUI's tree dump leaves both flags out, so test them on the node an element writes. `AskDialog` is not
  marked modal: whether it is shown over a window is up to the app. (#18)

## [0.4.0] - 2026-12-11

### Added

- `saseon::testing`, behind the new `test-support` feature, for an app's dev-dependencies: text a test can snapshot
  instead of a picture. `hex`, `palette_table` and `token_table` write a scheme's and a theme's colours;
  `contrast`, `Need`, `Pair` and `contrast_table` give WCAG's ratio of what is drawn on what, against 4.5:1 for text
  and 3:1 for large text and for lines, rings and marks; `a11y_tree` writes what a screen reader is told, without the
  ids and times that change from run to run; `boxes` writes where `debug_selector` boxes stand; `SceneTest` draws a
  view with no GPU and no window, on any OS, and writes everything the frame drew, in order, with its colour and place.
  Each format is written down in its doc, and a change to one will be marked as a break. (#9)
- `a11y::static_text(id, text, element)`: reads a line to assistive technology as static text where it stands. GPUI
  0.3.0 puts no plain text in the accessibility tree, and neither do `micro` and `spaced_line`, so a screen reader
  skipped notices, hints and lines drawn with them. It is AccessKit's `Label` with `text` as its value, as GPUI's own
  `Text` writes it, and takes no box of its own, so what it wraps stands and draws as it did. (#15)
- `AskDialog` reads its detail as static text under its title, as the draft's paragraph is read. `Toast` and `Tip` are
  read as before: the toast's status says its sentence, and the tip stays out of the tree, as in the draft, since its
  host's name says it. The gallery reads its own lines.
- `scripts/compare.sh [ref] --attach`: the last comparison. It draws the gallery headless with Metal on the base and on
  this checkout, in every scheme and look, and attaches only the pictures that changed to the pull request.

### Changed

- A change of look is checked with snapshots of that text, kept in the repository: each scheme's colour table, the
  contrast of every pair the parts draw, and each View's accessibility tree, boxes and scene in each of its states.
  The test against `web/` also checks that `line.css` pairs every token as `Theme::new` does, and its hover mixes as
  `Theme::hover`. Pictures are made only for the last comparison; the homepage's pictures from the other platforms are
  taken at a release.
- The contrast test now covers the lines, rings and marks too, at 3:1.
- Every line, ring and mark the parts draw stands 3:1 off the panel, in every scheme and look (#10). `hair` is surface
  500 in both looks (it was 400 in light and 600 in dark), so a switch's line while off, the dividers, the hatching and
  the crosshairs are a step darker in light and a step lighter in dark; in `web/line.css`, `--hair` is
  `var(--color-surface-500)`. The offline and empty rings keep 75% of their colour, not 60%, on the homepage too. And
  saseon's primary-500, the accent in light, is a little deeper: `oklch(0.66 0.19 41)`, `#ed5f1e` (it was 0.67,
  `#f16222`), in `src/theme.rs` and `web/themes/saseon.css`. No token was added and nothing an app calls changed.
- Muted text stands 4.5:1 on the ground too, in every scheme and look (#13). saseon's surface-600, `muted` in light, is
  a little deeper: `oklch(0.47 0.008 286)`, `#5a5a5f` (it was 0.51, `#65656b`), in `src/theme.rs` and
  `web/themes/saseon.css`; its secondary and tertiary, which are its surface greys, change with it. The muted lines on
  the grey stock, the homepage's and the draft's, were 3.89:1 in saseon light, and muted on a panel goes from 5.28 to
  6.27.
- The homepage writes its step numbers and module names in ink, not in the accent, which text cannot stand on at 4.5:1
  in the light looks. A test of the crate reads the classes of `site/src` and keeps the contrast of every colour the
  homepage writes text in, on what it stands on, in every scheme and look.

## [0.3.1] - 2026-12-11

### Added

- `hold_look(look, window, cx)`: holds one look whatever the system's, or with `None` lets go so the theme follows the
  window's look again, and draws every window again. For an app that lets its people choose light, dark or the
  system's look while it runs. (#5)

### Changed

- `follow_look` keeps following the window while a look is held and keeps to the held look; its `hold` is the look
  the app holds when the window opens. Before, a window opened with `None` went on following the system even after
  another call held a look.
- The homepage's light and dark step shows `hold_look`.

## [0.3.0] - 2026-12-11

### Added

- `Scheme`: a colour scheme in Skeleton's colour system, as it is. Seven roles (primary, secondary, tertiary, success,
  warning, error, surface), each eleven OKLCH shades from 50 to 950 with the colour text takes on each.
  `Scheme::color` and `Scheme::contrast` read them in sRGB. (#1)
- Three schemes come with it, named after lines: `saseon`, the default and the colours saseon was drawn in; `silseon`;
  and `gwangseon`. `Scheme::ALL` lists them.
- `Theme::new(scheme, look)` pairs a scheme's shades into the tokens, one shade for light and one for dark, the same
  pairs `web/line.css` makes. `Theme` keeps the `scheme` and `look` it was made from.
- `Look`, light or dark, taken from GPUI's `WindowAppearance`; a vibrant appearance is the look it is vibrant in.
- `follow_look(scheme, hold, window, cx)`: sets the theme for the window's look and again each time the system's look
  changes, or holds one look. An app no longer writes this itself. (#3)
- `web/themes/`: the same schemes as Skeleton themes (`saseon.css`, `silseon.css`, `gwangseon.css`), in the same
  OKLCH numbers as `src/theme.rs`; a test fails when the two differ. `data-theme="silseon"` on any box draws that box
  in the scheme.
- Gallery: `SASEON_SCHEME` draws it in another scheme, beside `SASEON_APPEARANCE`.
- Homepage: the colour section shows each scheme in its own colours, seven palettes of eleven shades, and every token as
  the pair of shades `Theme::new` takes, checked against `line.css` when the page is built. Each platform's picture of
  the gallery is drawn inside a frame of its platform.

### Changed

- **Breaking:** `micro` draws its text in the case it is given; it no longer upper-cases it. Case belongs to a
  language, and GPUI maps it with none, so the caller and its translations give it. The web's `.micro` keeps
  `text-transform: uppercase`, which a browser maps by the page's `lang`. (#2)
- **Breaking:** `Theme::light()` and `Theme::dark()` are gone; `Theme::new(&Scheme::SASEON, Look::Light)` and
  `Look::Dark` give the same sRGB colours. Only anti-aliased edges can change, by one step in 255.
- `web/theme.css` takes its colours from `themes/saseon.css` and keeps only what is not a colour: the radii and the
  root backgrounds. `line.css` declares its tokens on `[data-theme]` too, so a box in another scheme gets that scheme's
  tokens, and `--onaccent` is the contrast colour of the accent's own shade in light and in dark.

### Moving from 0.2

- `cx.set_global(Theme::light())` becomes `cx.set_global(Theme::new(&Scheme::SASEON, Look::Light))`.
- An app's own code that follows the window's appearance becomes `follow_look(&Scheme::SASEON, None, window, cx)`.
- `micro("Port")` becomes `micro("PORT")`, or the case the line's language writes it in.

## [0.2.0] - 2026-12-11

### Added

- `web/`: the line language for pages built with Tailwind CSS v4 and Skeleton v5. `theme.css` holds the palettes (the
  OKLCH colours `src/theme.rs` was converted from), `line.css` the tokens, the base, the commands and fields, and the
  utilities for cut corners, hatching, crosshair marks and selection brackets. Both moved from Burrow's draft with its
  owner's leave; the draft uses them from here.
- `gallery/`: every part in one window, an app of its own (not published), on macOS, Windows, Linux, iOS and the web;
  the smallest whole app that uses saseon. Scripts take its pictures on each platform, and `scripts/shots.sh` puts
  them on the homepage.
- The homepage at [saseon.xiyo.dev](https://saseon.xiyo.dev) (`site/`): SvelteKit, Tailwind CSS and Skeleton on
  vite-plus, drawn with `web/`, prerendered and sending no script. The principles, the colour tokens, the type, the
  drawing parts, the icons, the modules, the gallery and how to use it, all read from this repository when it is built;
  Burrow's draft at `/draft/` and the gallery's web build at `/gallery/`. `scripts/site.sh deploy` sends it.
- `Icon::ALL` is public, so an app can show every icon.
- The licence texts REUSE reads (`LICENSES/`, `REUSE.toml`).

### Changed

- Web: a command's hover uses `:not(:disabled)`, so a link drawn as a command gets it too, and `<code>` is the mono
  face in the colour around it instead of Skeleton's tinted chip.

## [0.1.0] - 2026-12-11

### Added

- The line language, taken out of Burrow (`crates/burrow-ui/src/shared`) so other apps can use it:
  - `theme`: the colour tokens, light and dark, and the three font families.
  - `draw`: cut-corner plates with solid or dashed borders, hatching, crosshair marks, focus rings and status rings.
  - `text`: `micro`, `spaced_line` (GPUI has no letter spacing) and the dash for an unknown value.
  - `motion`: CSS `ease`, `ease-out`, `ease-in-out`, Tailwind's curve and any `cubic-bezier`.
  - `a11y`: `disabled`, which GPUI's div cannot tell assistive technology.
  - `assets`: the icons and fonts (Chakra Petch, Inter Tight, JetBrains Mono), compiled in.
  - `callback`: `Callback<Event>`, the shape a View reports its input through.
  - `ui`: `Toggle`, `OptionRow`, `Tip`, `Toast` and `AskDialog`.
- GPUI from crates.io, pinned exactly at `=0.3.0`.

[Unreleased]: https://github.com/bunny-holes/saseon/compare/v0.7.0...HEAD
[0.7.0]: https://github.com/bunny-holes/saseon/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/bunny-holes/saseon/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/bunny-holes/saseon/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/bunny-holes/saseon/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/bunny-holes/saseon/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/bunny-holes/saseon/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/bunny-holes/saseon/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/bunny-holes/saseon/releases/tag/v0.1.0
