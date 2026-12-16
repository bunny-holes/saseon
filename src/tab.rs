//! Tabs that show pages: GPUI Kit's `tab::{TabBar, Tab}`. Along a row they are drawn as one box, the chosen tab filled
//! with the plate and a hair between the tabs, as a [`ToggleGroup`](crate::button::ToggleGroup) is. Down the side of a
//! window they are the draft's column of icons, the chosen one on `panel2` with a bar down its left edge.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px, svg,
};
use gpui_base as base;

use crate::button::height;
use crate::button::toggle_group::{Cell, Face, Host as _, Look, Select, tab_focus};
use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::theme::{ActiveTheme as _, Theme};
use crate::tooltip::{Placement, with_tooltip};
use crate::{Selectable, Sizable, Size};

/// One tab of a [`TabBar`]: its label, or its icon alone in a square cell, named by its tooltip. GPUI Kit's `Tab`, which
/// takes no id: the bar gives each tab its own from the bar's id and the tab's place.
#[derive(Default)]
pub struct Tab {
    label: Option<SharedString>,
    icon: Option<IconName>,
    name: Option<SharedString>,
    tip: Option<SharedString>,
    selected: bool,
    dot: bool,
}

impl Tab {
    /// A tab with nothing on it yet: give it a [`Self::label`], or an [`Self::icon`] and a [`Self::tooltip`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The words on the tab, which assistive technology reads too.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Show `icon` alone in a square tab, named by [`Self::tooltip`] or [`Self::aria_label`].
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The name assistive technology says, in place of the label or the tooltip: GPUI Kit's `aria_label`.
    #[must_use]
    pub fn aria_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Show a tooltip under the pointer and the keyboard focus. A tab with only an icon is named by it too.
    #[must_use]
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Mark the tab with a square of the accent in its top right corner, the draft's `badge`: something new waits on
    /// its page. The mark goes while the tab is chosen, its page then shown. Assistive technology is not told of it, as
    /// in the draft: put it in the tab's [`Self::aria_label`] where it matters. Only a tab down the side of a window
    /// ([`TabBar::axis`]) has the room for it.
    #[must_use]
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    /// What assistive technology reads for the tab: its name, else its label, else its tip.
    fn spoken(&self) -> SharedString {
        self.name
            .clone()
            .or_else(|| self.label.clone())
            .or_else(|| self.tip.clone())
            .unwrap_or_default()
    }
}

/// The tab that shows the page now, when the bar is given no [`TabBar::selected_index`].
impl Selectable for Tab {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

/// A row of [`Tab`]s that show pages, one of them chosen, or a column of them down the side of a window
/// ([`Self::axis`]): GPUI Kit's `TabBar`. It is the behaviour layer's `Tabs` of `Tab`s, a tab list that is one stop in
/// the tab order, entered on the chosen tab: the arrow keys along the bar and Home and End take only the focus, wrapping,
/// and Space or Return chooses the tab the focus is on, as the WAI-ARIA tabs pattern has it with manual activation; the
/// pointer chooses at once. A tab chosen again is reported again. The host owns the choice and gives it again on the
/// next render. Without [`Self::on_click`] it is a disabled specimen.
#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    name: SharedString,
    tabs: Vec<Tab>,
    selected: Option<usize>,
    size: Size,
    axis: Axis,
    select: Option<Callback<usize>>,
}

impl TabBar {
    /// A bar with a stable id, along a row. Name it with [`Self::accessibility_label`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: SharedString::default(),
            tabs: Vec::new(),
            selected: None,
            size: Size::Medium,
            axis: Axis::Horizontal,
            select: None,
        }
    }

    /// The name assistive technology says for the bar: what its tabs show ("Pages", "Library").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Lay the tabs along a row ([`Axis::Horizontal`], as a bar starts) or down the side of a window
    /// ([`Axis::Vertical`]). It is the behaviour layer's `Tabs::axis`: its arrows follow the bar, Left and Right along a
    /// row and Up and Down down the side, and it tells assistive technology which way the bar runs. GPUI Kit's own
    /// `TabBar` runs along a row only.
    ///
    /// Down the side the bar is the draft's column of icons, 64px wide on the panel with a hair down its right edge:
    /// each tab is a 48px square showing its [`Tab::icon`] alone, its name in a tooltip at its right, and the chosen one
    /// is on `panel2` with a bar of the signal colour down its left edge. The column has one size, and as many tabs as
    /// fit its height.
    #[must_use]
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Add a tab.
    #[must_use]
    pub fn child(mut self, tab: Tab) -> Self {
        self.tabs.push(tab);
        self
    }

    /// Add tabs.
    #[must_use]
    pub fn children(mut self, tabs: impl IntoIterator<Item = Tab>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// The tab chosen, by its place: GPUI Kit's `selected_index`. Without it, the first tab [`Tab::selected`] is.
    #[must_use]
    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    /// Report the place of the tab chosen with the pointer or the keyboard, as GPUI Kit's bar does.
    #[must_use]
    pub fn on_click(mut self, select: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Box::new(select));
        self
    }
}

/// Draw a bar along a row at a size: 36px or 28px high, as a button of that size. A bar down the side has one size.
impl Sizable for TabBar {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for TabBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            !self.name.is_empty(),
            "a tab bar is read by its accessibility_label"
        );
        let theme = *cx.theme();
        let count = self.tabs.len();
        let axis = self.axis;
        let selected = self
            .selected
            .or_else(|| self.tabs.iter().position(|tab| tab.selected));
        let select: Option<Select> = self.select.map(|select| Rc::new(select) as Select);
        let look = Look {
            height: height(self.size),
            wrap: false,
        };
        let bar = self.id.clone();
        let cells = self
            .tabs
            .into_iter()
            .enumerate()
            .map(|(at, tab)| {
                let chosen = selected == Some(at);
                let id = ElementId::NamedInteger(format!("{bar}-tab").into(), at as u64);
                let face = Face {
                    id: id.clone(),
                    label: tab.label.clone(),
                    icon: tab.icon,
                    tip: tab.tip.clone(),
                    spoken: tab.spoken(),
                };
                debug_assert!(
                    !face.spoken.is_empty(),
                    "each tab is read by its aria_label, its label or its tooltip"
                );
                // The behaviour layer's tab, in the list's registry: it takes the pointer, Space and Return, the arrows,
                // Home and End, and the one stop in the tab order, and tells assistive technology it is chosen. Its focus
                // is its own: read it for the ring.
                let cell = Cell {
                    at,
                    chosen,
                    handle: tab_focus(&bar, &id, window, cx),
                    face,
                    select: select.clone(),
                    go: None,
                };
                let host = base::Tab::new(id)
                    .selected(chosen)
                    .accessibility_label(cell.face.spoken.clone())
                    .set_position(at + 1, count);
                match axis {
                    Axis::Horizontal => {
                        debug_assert!(
                            !tab.dot,
                            "a tab is marked with a dot only down the side of a window"
                        );
                        cell.draw(host, &look, &theme, window, cx)
                    }
                    Axis::Vertical => side_tab(host, cell, tab.dot, &theme, window, cx),
                }
            })
            .collect::<Vec<_>>();
        let list = base::Tabs::new(self.id.clone())
            .axis(axis)
            .aria_label(self.name);
        match axis {
            Axis::Horizontal => look
                .group(list, &theme, bar)
                .children(cells)
                .into_any_element(),
            Axis::Vertical => side(list, &theme, bar, cells),
        }
    }
}

/// A tab down the side of a window, and its icon: the draft's `size-12` and 22px.
const SIDE_TAB: f32 = 48.;
const SIDE_ICON: f32 = 22.;
/// The room round the tabs down the side: the draft's `p-2 md:py-4`, 8px from the column's sides and 16px from its ends,
/// and `gap-1` between them.
const SIDE_INSET: f32 = 8.;
const SIDE_END: f32 = 16.;
const SIDE_GAP: f32 = 4.;
/// The bar down the chosen tab's left edge: the draft's 3px, 8px short of the tab's top and bottom.
const MARK_WIDTH: f32 = 3.;
const MARK_INSET: f32 = 8.;
/// The dot of a tab whose page has something new: the draft's 8px square, 8px in from the tab's top and right edges.
const DOT: f32 = 8.;
const DOT_INSET: f32 = 8.;

/// Draws the column of a bar down the side on `list`, round its `tabs`.
fn side(list: base::Tabs, theme: &Theme, id: ElementId, tabs: Vec<AnyElement>) -> AnyElement {
    list.debug_selector(move || id.to_string())
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .gap(px(SIDE_GAP))
        .w(px(SIDE_TAB + 2. * SIDE_INSET))
        .py(px(SIDE_END))
        .bg(theme.panel)
        .children(tabs)
        // The hair over the column's last pixel, so that it takes no width from the tabs.
        .child(
            div()
                .absolute()
                .inset_0()
                .border_r_1()
                .border_color(theme.hair),
        )
        .into_any_element()
}

/// Draws `cell` on `host` as a tab down the side: its icon alone, muted until the pointer is on it or it is chosen; the
/// chosen tab on `panel2` with the signal's bar down its left edge; the `dot` while another tab is chosen; and its name
/// in a tip at its right, its tooltip or else what assistive technology reads.
fn side_tab(
    host: base::Tab,
    cell: Cell,
    dot: bool,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Cell {
        at,
        chosen,
        face,
        handle,
        select,
        go: _,
    } = cell;
    debug_assert!(
        face.icon.is_some(),
        "a tab down the side of a window shows an icon"
    );
    let theme = *theme;
    let name: SharedString = face.id.to_string().into();
    let tab = host
        .debug_selector({
            let name = name.clone();
            move || name.to_string()
        })
        .group(name.clone())
        .relative()
        .flex_none()
        .size(px(SIDE_TAB));
    let tab = if chosen {
        tab.bg(theme.panel2).child(
            div()
                .debug_selector({
                    let name = name.clone();
                    move || format!("{name}-mark")
                })
                .absolute()
                .left_0()
                .top(px(MARK_INSET))
                .bottom(px(MARK_INSET))
                .w(px(MARK_WIDTH))
                .bg(theme.signal),
        )
    } else {
        tab
    };
    let icon = face.icon.map(|icon| {
        let icon = svg()
            .path(icon.path())
            .flex_none()
            .size(px(SIDE_ICON))
            .text_color(if chosen { theme.ink } else { theme.muted });
        // The icon is what turns to the ink under the pointer, so the hover is the tab's but the style is the icon's.
        if chosen || select.is_none() {
            icon
        } else {
            icon.group_hover(name.clone(), move |style| style.text_color(theme.ink))
        }
    });
    let tab = tab.children(icon);
    let tab = if dot && !chosen {
        tab.child(
            div()
                .debug_selector(move || format!("{name}-dot"))
                .absolute()
                .top(px(DOT_INSET))
                .right(px(DOT_INSET))
                .size(px(DOT))
                .bg(theme.accent),
        )
    } else {
        tab
    };
    let Some(select) = select else {
        return tab.opacity(0.45).off();
    };
    let keyboard = focus_visible(&handle, window);
    let tab = tab.cursor_pointer();
    let tab = if keyboard {
        tab.child(focus_ring(Cut::default(), theme.ring))
    } else {
        tab
    };
    let tab = tab.acting(select, at, chosen);
    let tip = face.tip.unwrap_or(face.spoken);
    with_tooltip(tab, face.id, tip, Placement::Right, keyboard, window, cx).into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Keystroke, Modifiers, MouseMoveEvent, PlatformInput, Render,
        Role, TestAppContext, VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// A tab bar the keyboard and the pointer work, and one with icons, small.
    struct Pages {
        page: usize,
        view: usize,
        /// How many times the bar has reported a choice.
        heard: usize,
    }

    impl Render for Pages {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.))
                .p(px(10.))
                .child(
                    TabBar::new("pages")
                        .accessibility_label("Pages")
                        .selected_index(self.page)
                        .children(["One", "Two", "Three"].map(|label| Tab::new().label(label)))
                        .on_click(cx.listener(|this, at: &usize, _, cx| {
                            this.page = *at;
                            this.heard += 1;
                            cx.notify();
                        })),
                )
                .child(
                    TabBar::new("views")
                        .accessibility_label("View")
                        .small()
                        .children(
                            [
                                (IconName::Grid, "Grid"),
                                (IconName::Large, "Large"),
                                (IconName::List, "List"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(at, (icon, name))| {
                                Tab::new()
                                    .icon(icon)
                                    .tooltip(name)
                                    .selected(at == self.view)
                            }),
                        )
                        .on_click(cx.listener(|this, at: &usize, _, cx| {
                            this.view = *at;
                            cx.notify();
                        })),
                )
                .child(
                    TabBar::new("specimen")
                        .accessibility_label("Specimen")
                        .child(Tab::new().label("One"))
                        .child(Tab::new().label("Two").selected(true)),
                )
        }
    }

    const BOXES: [&str; 8] = [
        "pages",
        "pages-tab-0",
        "pages-tab-1",
        "pages-tab-2",
        "views",
        "views-tab-0",
        "specimen",
        "specimen-tab-1",
    ];

    fn open(cx: &mut TestAppContext, page: usize) -> (gpui::Entity<Pages>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        test::open(cx, move |_, _| Pages {
            page,
            view: 0,
            heard: 0,
        })
    }

    #[gpui::test]
    fn the_keyboard_moves_the_focus_along_the_tabs_and_space_chooses(cx: &mut TestAppContext) {
        let (pages, mut window) = open(cx, 1);
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        let page = |window: &mut VisualTestContext, at: u64| {
            window.update(|window, _| window.find(ElementId::NamedInteger("pages-tab".into(), at)))
        };
        let ring = |window: &mut VisualTestContext| window.debug_bounds("focus-ring").is_some();
        let second = page(&mut window, 1);
        assert_eq!(second.role(), Some(Role::Tab));
        assert_eq!(second.label(), Some("Two"));
        assert_eq!(second.selected(), Some(true));
        assert_eq!(page(&mut window, 0).selected(), Some(false));
        assert!(!ring(&mut window));
        // Tab enters the bar on the chosen tab, and the ring shows where the focus is.
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert_eq!(page(&mut window, 1).focused(), Some(true));
        assert!(ring(&mut window), "the focused tab draws the ring");
        // The arrows take only the focus, wrapping; the choice stays.
        window.simulate_keystrokes("right");
        window.run_until_parked();
        assert_eq!(page(&mut window, 2).focused(), Some(true));
        assert!(ring(&mut window), "the ring follows the focus");
        window.simulate_keystrokes("right");
        assert_eq!(page(&mut window, 0).focused(), Some(true));
        window.simulate_keystrokes("end");
        assert_eq!(page(&mut window, 2).focused(), Some(true));
        assert_eq!(pages.read_with(&window, |p, _| (p.page, p.heard)), (1, 0));
        // Space chooses the tab the focus is on; chosen again, it is reported again.
        window.update(|window, cx| window.press("space", cx));
        assert_eq!(pages.read_with(&window, |p, _| (p.page, p.heard)), (2, 1));
        window.update(|window, cx| window.press("space", cx));
        assert_eq!(pages.read_with(&window, |p, _| (p.page, p.heard)), (2, 2));
        window.simulate_keystrokes("home");
        assert_eq!(page(&mut window, 0).focused(), Some(true));
        assert_eq!(pages.read_with(&window, |p, _| p.page), 2);
        // The pointer chooses at once.
        let at = window.debug_bounds("pages-tab-1").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(pages.read_with(&window, |p, _| p.page), 1);
        assert_eq!(page(&mut window, 1).selected(), Some(true));
        // An icon tab is named by its tooltip, and chosen by `Tab::selected` when the bar has no index.
        let grid =
            window.update(|window, _| window.find(ElementId::NamedInteger("views-tab".into(), 0)));
        assert_eq!(grid.label(), Some("Grid"));
        assert_eq!(grid.selected(), Some(true));
    }

    #[gpui::test]
    fn a_tab_bar_without_a_callback_is_a_disabled_specimen(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, 0);
        window.run_until_parked();
        let two = window
            .update(|window, _| window.find(ElementId::NamedInteger("specimen-tab".into(), 1)));
        assert_eq!(two.role(), Some(Role::Tab));
        assert_eq!(two.selected(), Some(true));
        assert_eq!(two.disabled(), Some(true));
    }

    #[test]
    fn the_tabs_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(260.), px(150.)),
                |_, cx| {
                    cx.new(|_| Pages {
                        page: 1,
                        view: 2,
                        heard: 0,
                    })
                },
                |window, cx| {
                    // Under the pointer: "One", a tab not chosen.
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(30.), px(28.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }

    /// A bar down the side of a window that the keyboard and the pointer work, its last tab marked with a dot, and a
    /// specimen beside it whose tabs are named by their accessibility labels alone.
    struct Side {
        page: usize,
        /// How many times the bar has reported a choice.
        heard: usize,
    }

    impl Render for Side {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .h(px(200.))
                .child(
                    TabBar::new("side")
                        .accessibility_label("Sections")
                        .axis(Axis::Vertical)
                        .child(Tab::new().icon(IconName::Layout).tooltip("Layout"))
                        .child(Tab::new().icon(IconName::Settings).tooltip("Settings"))
                        .child(
                            Tab::new()
                                .icon(IconName::Log)
                                .tooltip("Log")
                                .aria_label("Log, new lines")
                                .dot(true),
                        )
                        .selected_index(self.page)
                        .on_click(cx.listener(|this, at: &usize, _, cx| {
                            this.page = *at;
                            this.heard += 1;
                            cx.notify();
                        })),
                )
                .child(
                    TabBar::new("still")
                        .accessibility_label("Specimen")
                        .axis(Axis::Vertical)
                        .child(Tab::new().icon(IconName::Grid).aria_label("Grid"))
                        .child(
                            Tab::new()
                                .icon(IconName::List)
                                .aria_label("List")
                                .selected(true),
                        ),
                )
        }
    }

    const SIDE_BOXES: [&str; 9] = [
        "side",
        "side-tab-0",
        "side-tab-0-mark",
        "side-tab-1",
        "side-tab-2",
        "side-tab-2-dot",
        "still",
        "still-tab-1",
        "still-tab-1-mark",
    ];

    fn open_side(cx: &mut TestAppContext) -> (gpui::Entity<Side>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        test::open(cx, |_, _| Side { page: 0, heard: 0 })
    }

    #[gpui::test]
    fn up_and_down_move_the_focus_down_the_side_and_space_chooses(cx: &mut TestAppContext) {
        let (side, mut window) = open_side(cx);
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_side",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &SIDE_BOXES)
            )
        );
        let tab = |window: &mut VisualTestContext, at: u64| {
            window.update(|window, _| window.find(ElementId::NamedInteger("side-tab".into(), at)))
        };
        let drawn = |window: &mut VisualTestContext, selector: &'static str| {
            window.debug_bounds(selector).is_some()
        };
        // Each tab is named by its tooltip, or by its accessibility label where it has one.
        assert_eq!(tab(&mut window, 0).label(), Some("Layout"));
        assert_eq!(tab(&mut window, 2).label(), Some("Log, new lines"));
        assert_eq!(tab(&mut window, 0).selected(), Some(true));
        // Tab enters the bar on the chosen tab; the ring shows, and its name at its right.
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert_eq!(tab(&mut window, 0).focused(), Some(true));
        assert!(
            drawn(&mut window, "focus-ring"),
            "the focused tab draws the ring"
        );
        let at = window.debug_bounds("side-tab-0").expect("drawn");
        let tip = window
            .debug_bounds("tip")
            .expect("the focused tab shows its name");
        assert!(
            tip.left() >= at.right() && tip.top() < at.bottom() && tip.bottom() > at.top(),
            "the name stands at the tab's right: {tip:?} beside {at:?}"
        );
        // Left and Right are not the column's: they leave the focus where it is.
        window.simulate_keystrokes("right");
        assert_eq!(tab(&mut window, 0).focused(), Some(true));
        // Down and Up take only the focus, wrapping; the choice stays.
        window.simulate_keystrokes("down");
        assert_eq!(tab(&mut window, 1).focused(), Some(true));
        window.simulate_keystrokes("down down");
        assert_eq!(tab(&mut window, 0).focused(), Some(true));
        window.simulate_keystrokes("up");
        assert_eq!(tab(&mut window, 2).focused(), Some(true));
        window.simulate_keystrokes("home");
        assert_eq!(tab(&mut window, 0).focused(), Some(true));
        window.simulate_keystrokes("end");
        assert_eq!(tab(&mut window, 2).focused(), Some(true));
        assert_eq!(side.read_with(&window, |s, _| (s.page, s.heard)), (0, 0));
        assert!(
            drawn(&mut window, "side-tab-2-dot"),
            "news waits on the last page"
        );
        // Space chooses the tab the focus is on: its page shows, so its dot goes, and the bar moves to it.
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(side.read_with(&window, |s, _| (s.page, s.heard)), (2, 1));
        assert_eq!(tab(&mut window, 2).selected(), Some(true));
        assert!(
            !drawn(&mut window, "side-tab-2-dot"),
            "the chosen tab has no dot"
        );
        assert!(drawn(&mut window, "side-tab-2-mark"));
        assert!(!drawn(&mut window, "side-tab-0-mark"));
        // The pointer chooses at once.
        let at = window.debug_bounds("side-tab-1").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(side.read_with(&window, |s, _| s.page), 1);
        assert_eq!(tab(&mut window, 1).selected(), Some(true));
        // A bar without a callback is a disabled specimen, its tabs named by their labels.
        let list =
            window.update(|window, _| window.find(ElementId::NamedInteger("still-tab".into(), 1)));
        assert_eq!(list.label(), Some("List"));
        assert_eq!(list.selected(), Some(true));
        assert_eq!(list.disabled(), Some(true));
    }

    /// Two frames in each look: the pointer on a tab, then the keyboard's focus, which GPUI draws without the pointer's
    /// hover.
    #[test]
    fn the_tabs_down_the_side_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let room = size(px(200.), px(200.));
            // Under the pointer: "Settings", a tab not chosen, whose icon turns to the ink.
            let pointer = scene.draw_after(
                room,
                |_, cx| cx.new(|_| Side { page: 0, heard: 0 }),
                |window, cx| {
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(32.), px(92.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            // The keyboard's focus on the chosen tab: its ring, and its name at its right.
            let keyboard = scene.draw_after(
                room,
                |_, cx| cx.new(|_| Side { page: 0, heard: 0 }),
                |window, cx| {
                    window
                        .dispatch_keystroke(Keystroke::parse("tab").expect("a key GPUI knows"), cx);
                },
            );
            insta::assert_snapshot!(
                format!("scene_side_{name}"),
                format!("the pointer on Settings\n{pointer}\nthe keyboard on Layout\n{keyboard}")
            );
        }
    }

    /// A bar given no name: assistive technology cannot say what its tabs show, so a debug build stops at it.
    struct Unnamed;

    impl Render for Unnamed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(TabBar::new("unnamed").child(Tab::new().label("One")))
        }
    }

    #[gpui::test]
    #[should_panic(expected = "a tab bar is read by its accessibility_label")]
    fn a_tab_bar_without_its_name_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = test::open(cx, |_, _| Unnamed);
        window.run_until_parked();
    }

    /// A tab down the side with words and no icon: the column has room for an icon alone, so a debug build stops at it.
    struct Worded;

    impl Render for Worded {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                TabBar::new("worded")
                    .accessibility_label("Sections")
                    .axis(Axis::Vertical)
                    .child(Tab::new().label("One")),
            )
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "a tab down the side of a window shows an icon")]
    fn a_tab_down_the_side_without_an_icon_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = test::open(cx, |_, _| Worded);
        window.run_until_parked();
    }

    /// A dot on a tab along a row, which has no room for it: a debug build stops at it.
    struct DotAlong;

    impl Render for DotAlong {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                TabBar::new("along")
                    .accessibility_label("Pages")
                    .child(Tab::new().label("One").dot(true)),
            )
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "a tab is marked with a dot only down the side of a window")]
    fn a_dot_on_a_tab_along_a_row_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = test::open(cx, |_, _| DotAlong);
        window.run_until_parked();
    }
}
