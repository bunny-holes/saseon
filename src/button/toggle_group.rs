//! A choice of one among a few, drawn as one box: the chosen cell filled with the plate, a hair between the cells.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, Div, ElementId, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, RenderOnce, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, svg,
};
use gpui_base as base;

use crate::a11y::disabled;
use crate::button::{Toggle, height};
use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::keys;
use crate::theme::{ActiveTheme as _, SANS, Theme};
use crate::tooltip::{Placement, with_tooltip};
use crate::{Disableable, Sizable, Size};

/// A choice of one among a few, drawn as one box with a hair line round it and between its cells, the chosen cell
/// filled with the plate: GPUI Kit's `ToggleGroup` made `segmented` and `single`, which saseon's always is. Each cell is
/// a [`Toggle`], [`Toggle::checked`] when it is the choice: its label, or its icon alone in a square cell, named by its
/// tooltip. It is a radio group, the behaviour layer's `RadioGroup` of `Radio`s, one stop in the tab order: the arrow
/// keys choose the next or the previous cell, wrapping, and take the focus to it, and Home and End choose the first and
/// the last, as the WAI-ARIA radio group pattern has it. Read as tabs ([`Self::tabs`]) it is a tab list, which sets
/// [`keys::CHOICES`], so with [`crate::app::install`] the arrow keys ([`keys::SelectNext`], [`keys::SelectPrevious`]) move
/// it the same way. A cell chosen again is reported again. The host owns the choice and gives it again on the next
/// render. Without [`Self::on_click`] it is a disabled specimen. With
/// [`Self::wrap`] the cells stand apart, each in its own hair box, and run onto more lines when the row is narrow.
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    name: SharedString,
    items: Vec<Toggle>,
    size: Size,
    tabs: bool,
    wrap: bool,
    disabled: bool,
    select: Option<Callback<Vec<bool>>>,
}

impl ToggleGroup {
    /// A group with a stable id. Name it with [`Self::accessibility_label`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: SharedString::default(),
            items: Vec::new(),
            size: Size::Medium,
            tabs: false,
            wrap: false,
            disabled: false,
            select: None,
        }
    }

    /// The name assistive technology says for the group: what its cells choose ("Look", "View").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Add a cell. The first that is [`Toggle::checked`] is the choice.
    #[must_use]
    pub fn child(mut self, toggle: Toggle) -> Self {
        self.items.push(toggle);
        self
    }

    /// Add cells.
    #[must_use]
    pub fn children(mut self, toggles: impl IntoIterator<Item = Toggle>) -> Self {
        self.items.extend(toggles);
        self
    }

    /// Read the group as tabs that show pages, not as a choice of a value.
    #[must_use]
    pub fn tabs(mut self) -> Self {
        self.tabs = true;
        self
    }

    /// Set the cells apart, each in its own hair box, 4px between them, so that a long choice runs onto more lines
    /// in a narrow row instead of overflowing it.
    #[must_use]
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// Report the cells' state once one is chosen with the pointer or the keyboard, as GPUI Kit's group does: one
    /// `bool` a cell, `true` for the cell chosen and `false` for the rest. A cell chosen again is reported again, still
    /// chosen: the group always holds a choice.
    #[must_use]
    pub fn on_click(
        mut self,
        select: impl Fn(&Vec<bool>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.select = Some(Box::new(select));
        self
    }
}

/// Draw the group at a size: 36px or 28px high, as a button of that size.
impl Sizable for ToggleGroup {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Dim the group and take it out of the tab order, even with a callback.
impl Disableable for ToggleGroup {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Where the keyboard moves from a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    /// [`keys::SelectNext`]: → and ↓, wrapping past the last cell.
    Next,
    /// [`keys::SelectPrevious`]: ← and ↑, wrapping past the first.
    Previous,
    /// Home: the first cell.
    First,
    /// End: the last cell.
    Last,
}

impl Move {
    /// The move of a plain key the bindings leave to the view: Home and End.
    fn of_key(key: &str) -> Option<Self> {
        match key {
            "home" => Some(Self::First),
            "end" => Some(Self::Last),
            _ => None,
        }
    }

    /// The cell this moves to from `at` among `count`, or `None` when there are none.
    fn from(self, at: usize, count: usize) -> Option<usize> {
        let last = count.checked_sub(1)?;
        Some(match self {
            Self::Next => {
                if at >= last {
                    0
                } else {
                    at + 1
                }
            }
            Self::Previous => {
                if at == 0 {
                    last
                } else {
                    at - 1
                }
            }
            Self::First => 0,
            Self::Last => last,
        })
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            !self.name.is_empty(),
            "a toggle group is read by its accessibility_label"
        );
        let theme = *cx.theme();
        let count = self.items.len();
        let handles = window.use_keyed_state(
            ElementId::Name(format!("{}-focus", self.id).into()),
            cx,
            |_, _| Vec::<FocusHandle>::new(),
        );
        let focus: Vec<FocusHandle> = handles.update(cx, |handles, cx| {
            while handles.len() < count {
                handles.push(cx.focus_handle());
            }
            handles[..count].to_vec()
        });
        let select: Option<Select> = self.select.filter(|_| !self.disabled).map(|select| {
            Rc::new(move |at: &usize, window: &mut Window, cx: &mut App| {
                let cells: Vec<bool> = (0..count).map(|each| each == *at).collect();
                select(&cells, window, cx);
            }) as Select
        });
        let selected = self.items.iter().position(|item| item.checked);
        // The one stop in the tab order of a tab list: the chosen cell, or the first when none is.
        let stop = selected.unwrap_or(0);
        let height = height(self.size);
        let look = Look {
            height,
            wrap: self.wrap,
        };
        let group_id = self.id.clone();
        let tabs = self.tabs;
        let cells = self
            .items
            .into_iter()
            .enumerate()
            .map(|(at, choice)| {
                let chosen = selected == Some(at);
                let id = choice.id.clone();
                let spoken = choice.spoken();
                debug_assert!(
                    !spoken.is_empty(),
                    "each toggle of a group is read by its accessibility_label, its label or its tooltip"
                );
                let handle = focus[at].clone();
                let cell = Cell {
                    at,
                    chosen,
                    choice,
                    spoken,
                    handle: handle.clone(),
                    select: select.clone(),
                    // Home and End choose the first and the last cell, and take the focus to it.
                    go: {
                        let focus = focus.clone();
                        let select = select.clone();
                        Rc::new(move |to: Move, at: usize, window: &mut Window, cx: &mut App| {
                            let (Some(select), Some(to)) = (select.as_ref(), to.from(at, count)) else {
                                return;
                            };
                            focus[to].focus(window, cx);
                            select(&to, window, cx);
                        })
                    },
                };
                if tabs {
                    // GPUI takes a tracked handle's own tab stop, not the element's.
                    let handle = handle.tab_stop(at == stop && select.is_some());
                    let tab = div()
                        .id(id)
                        .role(Role::Tab)
                        .aria_label(cell.spoken.clone())
                        .aria_selected(chosen);
                    let tab = if select.is_some() {
                        tab.track_focus(&handle)
                    } else {
                        tab
                    };
                    cell.draw(tab, &look, &theme, window, cx)
                } else {
                    // The behaviour layer's radio, in the group's registry: it takes the pointer, Space, the arrows
                    // and the one stop in the tab order, and tells assistive technology it is chosen.
                    let radio = base::Radio::new(id)
                        .checked(chosen)
                        .accessibility_label(cell.spoken.clone())
                        .set_position(at + 1, count)
                        .track_focus(&handle);
                    cell.draw(radio, &look, &theme, window, cx)
                }
            })
            .collect::<Vec<_>>();
        if tabs {
            let group = div()
                .id(self.id.clone())
                .role(Role::TabList)
                .aria_label(self.name)
                .key_context(keys::CHOICES);
            look.group(group, &theme, group_id)
                .children(cells)
                .into_any_element()
        } else {
            let group = base::RadioGroup::new(self.id.clone())
                .axis(Axis::Horizontal)
                .aria_label(self.name);
            look.group(group, &theme, group_id)
                .children(cells)
                .into_any_element()
        }
    }
}

/// How the group is drawn: its height, and whether its cells stand apart.
struct Look {
    height: f32,
    wrap: bool,
}

impl Look {
    /// Draws the group's box on `group`.
    fn group<E: Styled + InteractiveElement + IntoElement>(
        &self,
        group: E,
        theme: &Theme,
        id: ElementId,
    ) -> E {
        let group = group.debug_selector(move || id.to_string()).flex();
        let group = if self.wrap {
            group.flex_wrap().gap(px(4.))
        } else {
            group
                .flex_none()
                .h(px(self.height))
                .border_1()
                .border_color(theme.hair)
                .bg(theme.panel)
        };
        group
            .font_family(SANS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(if self.height < 36. { 12. } else { 14. }))
            .line_height(px(14.))
            .text_color(theme.ink)
    }
}

/// What a group's cell is drawn on: GPUI's element for a tab, the behaviour layer's `Radio` for a choice. Each takes
/// the action and being disabled its own way.
trait Host: Styled + ParentElement + StatefulInteractiveElement + IntoElement + 'static {
    /// Runs `select` on the pointer and Space, and for a radio on the arrow keys too. A cell `chosen` already is
    /// reported again when it is pressed.
    fn acting(self, select: Select, at: usize, chosen: bool) -> Self;
    /// Says to assistive technology that it does nothing.
    fn off(self) -> AnyElement;
    /// Whether the keys that move the choice are saseon's own ([`keys::SelectNext`], [`keys::SelectPrevious`]) rather
    /// than the behaviour layer's.
    const OWN_ARROWS: bool;
}

impl Host for Stateful<Div> {
    const OWN_ARROWS: bool = true;

    fn acting(self, select: Select, at: usize, _chosen: bool) -> Self {
        self.on_click(move |_, window, cx| select(&at, window, cx))
    }

    fn off(self) -> AnyElement {
        disabled(self).into_any_element()
    }
}

impl Host for base::Radio {
    const OWN_ARROWS: bool = false;

    fn acting(self, select: Select, at: usize, chosen: bool) -> Self {
        if chosen {
            // The layer's radio does nothing when the one already chosen is pressed; saseon's group reports it again.
            StatefulInteractiveElement::on_click(self, move |_, window, cx| select(&at, window, cx))
        } else {
            self.on_change(move |_, _, window, cx| select(&at, window, cx))
        }
    }

    fn off(self) -> AnyElement {
        self.disabled(true).into_any_element()
    }
}

/// Chooses the cell at an index: what the group reports, from the pointer or the keys.
type Select = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Moves the choice and the focus from the cell at an index.
type Go = Rc<dyn Fn(Move, usize, &mut Window, &mut App)>;

/// One cell of a group, before it is drawn.
struct Cell {
    at: usize,
    chosen: bool,
    choice: Toggle,
    spoken: SharedString,
    handle: FocusHandle,
    select: Option<Select>,
    go: Go,
}

impl Cell {
    /// Draws the cell on `cell`, which already has its id, role, name and state.
    fn draw<H: Host>(
        self,
        cell: H,
        look: &Look,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self {
            at,
            chosen,
            choice,
            spoken,
            handle,
            select,
            go,
        } = self;
        let height = look.height;
        let id = choice.id.clone();
        let selector = id.to_string();
        let fore = if chosen { theme.onplate } else { theme.ink };
        let cell = cell
            .debug_selector(move || selector)
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.));
        let cell = if look.wrap {
            cell.h(px(height))
                .border_1()
                .border_color(theme.hair)
                .bg(theme.panel)
        } else {
            cell.h_full()
        };
        let cell = if choice.icon.is_some() {
            cell.w(px(height + 2.))
        } else {
            cell.px(px(if height < 36. { 10. } else { 14. }))
        };
        let cell = if at > 0 && !look.wrap {
            cell.border_l_1().border_color(theme.hair)
        } else {
            cell
        };
        let cell = if chosen { cell.bg(theme.plate) } else { cell };
        let cell = cell.text_color(fore);
        let cell = match choice.icon {
            Some(icon) => cell.child(svg().path(icon.path()).size(px(16.)).text_color(fore)),
            None => cell.child(choice.label.clone().unwrap_or_else(|| spoken.clone())),
        };
        let Some(select) = select else {
            return cell.opacity(0.45).off();
        };
        let keyboard = focus_visible(&handle, window);
        let cell = cell.cursor_pointer();
        let cell = if chosen {
            cell
        } else {
            cell.hover(move |style| style.bg(theme.panel2))
        };
        let cell = if keyboard {
            cell.child(focus_ring(Cut::default(), theme.ring))
        } else {
            cell
        };
        let cell = cell.acting(select, at, chosen);
        let cell = if H::OWN_ARROWS {
            cell.on_action({
                let go = go.clone();
                move |_: &keys::SelectNext, window, cx| go(Move::Next, at, window, cx)
            })
            .on_action({
                let go = go.clone();
                move |_: &keys::SelectPrevious, window, cx| go(Move::Previous, at, window, cx)
            })
        } else {
            cell
        };
        let cell = cell.on_key_down(move |event: &KeyDownEvent, window, cx| {
            if let Some(to) = Move::of_key(&event.keystroke.key) {
                cx.stop_propagation();
                go(to, at, window, cx);
            }
        });
        match choice.tip {
            Some(tip) => with_tooltip(cell, id, tip, Placement::Bottom, keyboard, window, cx)
                .into_any_element(),
            None => cell.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, MouseMoveEvent, PlatformInput, Render, TestAppContext,
        VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::icon::IconName;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};

    struct Probe {
        look: usize,
        view: usize,
        speed: usize,
        /// How many times the look group has reported a choice.
        heard: usize,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.))
                .p(px(10.))
                .child(
                    ToggleGroup::new("look")
                        .accessibility_label("Look")
                        .children(["System", "Light", "Dark"].into_iter().enumerate().map(
                            |(at, label)| {
                                Toggle::new(("look", at))
                                    .label(label)
                                    .checked(at == self.look)
                            },
                        ))
                        .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                            this.look = chosen(cells);
                            this.heard += 1;
                            cx.notify();
                        })),
                )
                .child(
                    ToggleGroup::new("view")
                        .accessibility_label("View")
                        .with_size(Size::Small)
                        .children(
                            [
                                (IconName::Grid, "Grid"),
                                (IconName::Large, "Large"),
                                (IconName::List, "List"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(at, (icon, name))| {
                                Toggle::new(("view", at))
                                    .icon(icon)
                                    .tooltip(name)
                                    .checked(at == self.view)
                            }),
                        )
                        .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                            this.view = chosen(cells);
                            cx.notify();
                        })),
                )
                .child(
                    ToggleGroup::new("tabs")
                        .accessibility_label("Pages")
                        .tabs()
                        .child(Toggle::new("page-one").label("One"))
                        .child(Toggle::new("page-two").label("Two").checked(true)),
                )
                .child(
                    div().w(px(150.)).child(
                        ToggleGroup::new("speed")
                            .accessibility_label("Speed")
                            .with_size(Size::Small)
                            .wrap()
                            .children(
                                ["0.5×", "1×", "1.5×", "2×", "3×"]
                                    .into_iter()
                                    .enumerate()
                                    .map(|(at, label)| {
                                        Toggle::new(("speed", at))
                                            .label(label)
                                            .checked(at == self.speed)
                                    }),
                            )
                            .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                                this.speed = chosen(cells);
                                cx.notify();
                            })),
                    ),
                )
        }
    }

    /// The place of the cell a group reports chosen.
    fn chosen(cells: &[bool]) -> usize {
        assert_eq!(
            cells.iter().filter(|on| **on).count(),
            1,
            "one cell is chosen"
        );
        cells.iter().position(|on| *on).expect("one cell is chosen")
    }

    const BOXES: [&str; 12] = [
        "look", "look-0", "look-1", "look-2", "view", "view-0", "page-two", "speed", "speed-0",
        "speed-3", "speed-4", "tip",
    ];

    #[gpui::test]
    fn the_pointer_and_the_arrow_keys_choose_a_cell(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        let (probe, window) = cx.add_window_view(|_, _| Probe {
            look: 0,
            view: 0,
            speed: 1,
            heard: 0,
        });
        let mut window: VisualTestContext = window.clone();
        // Tab goes to the active window; the test platform opens one inactive.
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_idle",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        // What the behaviour layer records of a cell: its role, name, position and whether it is chosen (#59).
        let first = window.update(|window, _| window.find(("look", 0usize)));
        assert_eq!(first.role(), Some(Role::RadioButton));
        assert_eq!(first.label(), Some("System"));
        assert_eq!(first.checked(), Some(true));
        assert_eq!(first.selected(), Some(true));
        assert_eq!(first.focused(), Some(false));
        let at = window.debug_bounds("look-2").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(probe.read_with(&window, |p, _| p.look), 2);
        let third = window.update(|window, _| window.find(("look", 2usize)));
        assert_eq!(third.checked(), Some(true));
        assert_eq!(third.focused(), Some(true));
        assert_eq!(
            window.update(|window, _| window.find(("look", 0usize)).checked()),
            Some(false)
        );
        // The keyboard: the chosen cell is the group's one stop; the arrows move the choice and the focus, and wrap.
        window.simulate_keystrokes("right");
        assert_eq!(probe.read_with(&window, |p, _| p.look), 0);
        window.simulate_keystrokes("left");
        assert_eq!(probe.read_with(&window, |p, _| p.look), 2);
        window.simulate_keystrokes("home");
        assert_eq!(probe.read_with(&window, |p, _| p.look), 0);
        window.simulate_keystrokes("end");
        assert_eq!(probe.read_with(&window, |p, _| p.look), 2);
        // Space on the chosen cell reports it again.
        let heard = probe.read_with(&window, |p, _| p.heard);
        window.update(|window, cx| window.press("space", cx));
        assert_eq!(probe.read_with(&window, |p, _| p.heard), heard + 1);
        assert_eq!(probe.read_with(&window, |p, _| p.look), 2);
        // Tab leaves the group for the next one, landing on its chosen cell.
        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("down");
        assert_eq!(probe.read_with(&window, |p, _| p.view), 1);
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_keyboard",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        // A wrapped group is one stop too, and its arrows run past the line's end onto the next line.
        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("right right right");
        assert_eq!(probe.read_with(&window, |p, _| p.speed), 4);
        window.simulate_keystrokes("right");
        assert_eq!(probe.read_with(&window, |p, _| p.speed), 0);
    }

    #[test]
    fn the_moves_wrap_and_reach_the_ends() {
        assert_eq!(Move::Next.from(2, 3), Some(0));
        assert_eq!(Move::Previous.from(0, 3), Some(2));
        assert_eq!(Move::Next.from(0, 3), Some(1));
        assert_eq!(Move::Last.from(0, 3), Some(2));
        assert_eq!(Move::First.from(2, 3), Some(0));
        assert_eq!(Move::of_key("a"), None);
        assert_eq!(Move::Next.from(0, 0), None);
    }

    #[test]
    fn the_cells_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(260.), px(220.)),
                |_, cx| {
                    cx.new(|_| Probe {
                        look: 1,
                        view: 2,
                        speed: 3,
                        heard: 0,
                    })
                },
                |window, cx| {
                    // Under the pointer: "System", a cell not chosen.
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(40.), px(28.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }

    /// A group given no name: assistive technology cannot say what it chooses, so a debug build stops at it.
    struct UnnamedGroup;

    impl Render for UnnamedGroup {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                ToggleGroup::new("unnamed").child(Toggle::new("one").label("One").checked(true)),
            )
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "a toggle group is read by its accessibility_label")]
    fn a_toggle_group_without_its_name_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| UnnamedGroup);
        window.run_until_parked();
    }

    /// A group whose toggle has neither name, label nor tooltip: a debug build stops at it.
    struct UnnamedCell;

    impl Render for UnnamedCell {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                ToggleGroup::new("group")
                    .accessibility_label("Look")
                    .child(Toggle::new("bare").icon(IconName::Pulse).checked(true)),
            )
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(
        expected = "each toggle of a group is read by its accessibility_label, its label or its tooltip"
    )]
    fn a_toggle_without_a_name_in_a_group_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| UnnamedCell);
        window.run_until_parked();
    }

    /// A toggle on its own with neither name, label nor tooltip: a debug build stops at it.
    struct UnnamedToggle;

    impl Render for UnnamedToggle {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(Toggle::new("bare").icon(IconName::Pulse))
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(
        expected = "a toggle is read by its accessibility_label, its label or its tooltip"
    )]
    fn a_toggle_without_a_name_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| UnnamedToggle);
        window.run_until_parked();
    }
}
