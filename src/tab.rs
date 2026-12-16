//! Tabs that show pages: GPUI Kit's `tab::{TabBar, Tab}`, drawn in saseon's look as one box, the chosen tab filled with
//! the plate and a hair between the tabs, as a [`ToggleGroup`](crate::button::ToggleGroup) is.

use std::rc::Rc;

use gpui::{
    App, Axis, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Window,
};
use gpui_base as base;

use crate::button::height;
use crate::button::toggle_group::{Cell, Face, Look, Select, tab_focus};
use crate::callback::Callback;
use crate::icon::IconNamed;
use crate::styled::StyledExt as _;
use crate::theme::ActiveTheme as _;
use crate::{Selectable, Sizable, component::Size};

/// One tab of a [`TabBar`]: its label, or its icon alone in a square cell, named by its tooltip. GPUI Kit's `Tab`, which
/// takes no id: the bar gives each tab its own from the bar's id and the tab's place.
#[derive(Default)]
pub struct Tab {
    label: Option<SharedString>,
    icon: Option<SharedString>,
    name: Option<SharedString>,
    tip: Option<SharedString>,
    selected: bool,
    size: Option<Size>,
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

    /// Show `icon` alone in a square tab, named by [`Self::tooltip`] or [`Self::accessibility_label`].
    #[must_use]
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
        self
    }

    /// The name assistive technology says, in place of the label or the tooltip: GPUI Kit's `aria_label`.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Show a tooltip under the pointer and the keyboard focus. A tab with only an icon is named by it too.
    #[must_use]
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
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

/// A row of [`Tab`]s that show pages, one of them chosen: GPUI Kit's `TabBar`. It is the behaviour layer's `Tabs` of
/// `Tab`s, a tab list that is one stop in the tab order, entered on the chosen tab: the arrow keys and Home and End take
/// only the focus, wrapping, and Space or Return chooses the tab the focus is on, as the WAI-ARIA tabs pattern has it
/// with manual activation; the pointer chooses at once. A tab chosen again is reported again. The host owns the choice
/// and gives it again on the next render. Without [`Self::on_click`] it is a disabled specimen.
#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    name: SharedString,
    tabs: Vec<Tab>,
    selected: Option<usize>,
    size: Size,
    select: Option<Callback<usize>>,
    style: gpui::StyleRefinement,
}

impl TabBar {
    /// A bar with a stable id. Name it with [`Self::accessibility_label`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: SharedString::default(),
            tabs: Vec::new(),
            selected: None,
            size: Size::Medium,
            select: None,
            style: gpui::StyleRefinement::default(),
        }
    }

    /// The name assistive technology says for the bar: what its tabs show ("Pages", "Library").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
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

/// A tab at a size. A bar draws its tabs at one height, so a size given to its tabs is the bar's: the largest of them,
/// over the bar's own [`TabBar::with_size`].
impl Sizable for Tab {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

/// Draw the bar at a size: 36px or 28px high, as a button of that size.
impl Sizable for TabBar {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for TabBar {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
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
        let selected = self
            .selected
            .or_else(|| self.tabs.iter().position(|tab| tab.selected));
        let select: Option<Select> = self.select.map(|select| Rc::new(select) as Select);
        let size = self
            .tabs
            .iter()
            .filter_map(|tab| tab.size)
            .max_by(|a, b| height(*a).total_cmp(&height(*b)))
            .unwrap_or(self.size);
        let look = Look {
            height: height(size),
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
                    icon: tab.icon.clone(),
                    tip: tab.tip.clone(),
                    spoken: tab.spoken(),
                };
                debug_assert!(
                    !face.spoken.is_empty(),
                    "each tab is read by its accessibility_label, its label or its tooltip"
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
                let tab = base::Tab::new(id)
                    .selected(chosen)
                    .accessibility_label(cell.face.spoken.clone())
                    .set_position(at + 1, count);
                cell.draw(tab, &look, &theme, window, cx)
            })
            .collect::<Vec<_>>();
        let list = base::Tabs::new(self.id.clone())
            .axis(Axis::Horizontal)
            .aria_label(self.name);
        look.group(list, &theme, bar)
            .refine_style(&self.style)
            .children(cells)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, MouseMoveEvent, PlatformInput, Render, Role,
        Styled as _, TestAppContext, VisualTestContext, div, point, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::icon::IconName;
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
}

#[cfg(test)]
mod size_tests {
    use gpui::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
        div, px, size,
    };

    use super::{Tab, TabBar};
    use crate::assets::Assets;
    use crate::test::SceneTest;
    use crate::theme::{Scheme, Theme, ThemeMode};
    use crate::{Sizable as _, component::Size};

    /// The part at each size, from the smallest.
    struct Sizes;

    impl Render for Sizes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(240.))
                .children(
                    [Size::XSmall, Size::Small, Size::Medium, Size::Large]
                        .into_iter()
                        .enumerate()
                        .map(|(at, size)| {
                            TabBar::new(("size", at))
                                .accessibility_label("Views")
                                .child(Tab::new().label("All").with_size(size))
                                .child(Tab::new().label("Kept"))
                                .selected_index(0)
                        }),
                )
        }
    }

    #[test]
    fn each_size_in_the_light_look() {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        insta::assert_snapshot!(
            "sizes",
            scene.draw(size(px(256.), px(200.)), |_, cx| cx.new(|_| Sizes))
        );
    }
}
