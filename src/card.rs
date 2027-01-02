//! A thing among many, as a card in a grid: its picture, its name, a line about it and what can be done with it, and
//! whether it is new, out of reach or chosen. A row in a list is a [`crate::list::ListItem`], which shares the parts
//! here.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _,
};

use crate::a11y::static_text;
use crate::callback::Callback;
use crate::draw::{
    Border, Chamfer, Corner, Cut, Fade, cut, cut_away, edged_plate, focus_ring, focus_visible,
    marks_inside_plate,
};
use crate::styled::ThemeStyled;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Theme, Tone};
use crate::{Disableable, Selectable};

/// The side of the square that marks what is new, in the accent.
pub(crate) const NEW: f32 = 8.;

/// What a card or a row says of the thing it stands for, apart from its words.
#[derive(Clone, Copy, Default)]
pub(crate) struct State {
    pub(crate) new: bool,
    pub(crate) offline: bool,
    pub(crate) chosen: bool,
}

/// What a card and a row share: the name, the line under it, the slots and the action.
pub(crate) struct Parts {
    pub(crate) id: ElementId,
    pub(crate) title: SharedString,
    pub(crate) meta: Option<SharedString>,
    pub(crate) state: State,
    pub(crate) children: Vec<AnyElement>,
    pub(crate) actions: Vec<AnyElement>,
    pub(crate) click: Option<Callback<ClickEvent>>,
    pub(crate) disabled: bool,
}

impl Parts {
    pub(crate) fn new(id: ElementId, title: SharedString) -> Self {
        Self {
            id,
            title,
            meta: None,
            state: State::default(),
            children: Vec::new(),
            actions: Vec::new(),
            click: None,
            disabled: false,
        }
    }

    /// The name, up to `lines` lines, then the line about it, each in its step.
    pub(crate) fn words(
        &mut self,
        lines: usize,
        (name, about): (Step, Step),
        theme: &Theme,
    ) -> impl IntoElement + use<> {
        let id = &self.id;
        let tone = if self.state.offline {
            Tone::Muted
        } else {
            Tone::Ink
        };
        div()
            .flex()
            .flex_col()
            .gap(unit(2.))
            .min_w_0()
            .child(static_text(
                ElementId::Name(format!("{id}-title").into()),
                self.title.clone(),
                div()
                    .step(name)
                    .tone(tone, theme)
                    .clamp(lines)
                    .child(self.title.clone()),
            ))
            .when_some(self.meta.take(), |words, meta| {
                words.child(static_text(
                    ElementId::Name(format!("{id}-meta").into()),
                    meta.clone(),
                    div()
                        .step(about)
                        .tone(Tone::Muted, theme)
                        .truncate()
                        .child(meta),
                ))
            })
    }

    /// The box itself: its role, its name, whether it is chosen, and the action of a press on it.
    pub(crate) fn host(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::Stateful<gpui::Div>, bool) {
        let base = div().id(self.id.clone());
        self.host_on(base, window, cx)
    }

    /// [`Self::host`] made on `base`, a box that already has the id and may hold the caller's handlers. It is named by
    /// its title, unless it has none; one with neither a title nor an action has no role.
    pub(crate) fn host_on(
        &mut self,
        base: gpui::Stateful<gpui::Div>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::Stateful<gpui::Div>, bool) {
        let id = self.id.clone();
        let selector = id.clone();
        // A box with neither a name nor an action is only a box: what it holds is read in its place.
        let role = if self.click.is_some() {
            Some(Role::Button)
        } else {
            (!self.title.is_empty()).then_some(Role::Group)
        };
        let host = base
            .debug_selector(move || selector.to_string())
            .when_some(role, gpui::StatefulInteractiveElement::role)
            .when(!self.title.is_empty(), |host| {
                host.aria_label(self.title.clone())
            })
            .when(self.state.chosen, |host| host.aria_selected(true))
            .relative();
        let Some(click) = self.click.take().filter(|_| !self.disabled) else {
            return (host, false);
        };
        let focus = window
            .use_keyed_state(id, cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let keyboard = focus_visible(&focus, window);
        let click = Rc::new(click);
        let host = host
            .track_focus(&focus)
            .cursor_pointer()
            .on_click(move |event, window, cx| click(event, window, cx));
        (host, keyboard)
    }
}

/// `element`, dimmed and read as disabled when `disabled`, or else brought into view when Tab reaches it.
pub(crate) fn dimmed(element: gpui::Stateful<gpui::Div>, disabled: bool) -> AnyElement {
    if disabled {
        crate::a11y::disabled(element.fade(Fade::Disabled)).into_any_element()
    } else {
        crate::a11y::brought_into_view(element).into_any_element()
    }
}

/// A thing in a grid: a plate cut at one corner, a picture at its top if it has one, its name in two lines at most, a
/// line about it, more as children, and a row of small commands at the bottom. It fills the height its cell gives it,
/// its commands kept at the bottom, so the cards of a row in a grid stand as tall as each other. A new one carries an accent square in
/// its top left corner, one out of reach a dashed line, a chosen one an ink line with crosshairs. With
/// [`Self::on_click`] the whole card is a button: one stop in the tab order, its line ink under the pointer. A disabled
/// one ([`Disableable`]) is dimmed, out of the tab order and deaf to the pointer.
#[derive(IntoElement)]
pub struct Card {
    parts: Parts,
    media: Option<AnyElement>,
    cut: Cut,
    behind: Fill,
}

impl Card {
    /// A card with a stable id for the thing named `title`, which is also its accessible name.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            parts: Parts::new(id.into(), title.into()),
            media: None,
            cut: cut(Chamfer::Row),
            behind: Fill::Ground,
        }
    }

    /// The picture at the top: an image, or anything that fills the card's width and has its own height.
    #[must_use]
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// A line about the thing under its name, cut short when it is too long.
    #[must_use]
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.parts.meta = Some(meta.into());
        self
    }

    /// Which corners are cut: the top right one, by [`Chamfer::Row`], by default.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = cut;
        self
    }

    /// What the card stands on, which shows past its cut corner over the picture: the ground by default.
    #[must_use]
    pub fn on(mut self, behind: Fill) -> Self {
        self.behind = behind;
        self
    }

    /// Mark the thing new.
    #[must_use]
    pub fn new_mark(mut self, new: bool) -> Self {
        self.parts.state.new = new;
        self
    }

    /// Mark the thing out of reach: not kept here, or not there now.
    #[must_use]
    pub fn offline(mut self, offline: bool) -> Self {
        self.parts.state.offline = offline;
        self
    }

    /// Add a small command to the row at the bottom.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.parts.actions.push(action.into_any_element());
        self
    }

    /// Make the whole card a button that runs `click`.
    #[must_use]
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.parts.click = Some(Box::new(click));
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.parts.children.extend(elements);
    }
}

/// Mark the thing chosen.
impl Selectable for Card {
    fn selected(mut self, selected: bool) -> Self {
        self.parts.state.chosen = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.parts.state.chosen
    }
}

/// Dim the card and take it out of the tab order and away from the pointer, even with a callback.
impl Disableable for Card {
    fn disabled(mut self, disabled: bool) -> Self {
        self.parts.disabled = disabled;
        self
    }
}

/// The colour of the line round a card or a row in `state`.
pub(crate) fn edge(state: State, theme: &Theme) -> Hsla {
    if state.chosen {
        theme.ink()
    } else {
        theme.hair()
    }
}

impl RenderOnce for Card {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = self.parts.state;
        let cut = self.cut;
        let words = self.parts.words(2, (Step::Strong, Step::Small), &theme);
        let actions = std::mem::take(&mut self.parts.actions);
        let children = std::mem::take(&mut self.parts.children);
        let off = self.parts.disabled;
        let interactive = self.parts.click.is_some() && !off;
        let group = SharedString::from(format!("card-{}", self.parts.id));
        let (host, keyboard) = self.parts.host(window, cx);
        let line = |color| {
            Some(if state.offline {
                Border::Dashed(color)
            } else {
                Border::Solid(color)
            })
        };
        let card = host
            .group(group.clone())
            .flex()
            .flex_col()
            .min_w_0()
            .h_full()
            .child(edged_plate(cut, Some(theme.panel()), None))
            .when_some(self.media, |card, media| {
                card.child(
                    div()
                        .relative()
                        .w_full()
                        .overflow_hidden()
                        .when(state.offline, ThemeStyled::faint)
                        .child(media),
                )
            })
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(unit(8.))
                    .p(unit(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(unit(8.))
                            .child(words)
                            .children(children),
                    )
                    .when(!actions.is_empty(), |body| {
                        body.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(unit(4.))
                                .children(actions),
                        )
                    }),
            )
            .child(cut_away(cut, theme.fill(self.behind).0))
            .child(edged_plate(cut, None, line(edge(state, &theme))))
            .when(interactive && !state.chosen, |card| {
                card.child(
                    div()
                        .absolute()
                        .inset_0()
                        .invisible()
                        .group_hover(group, gpui::StyleRefinement::visible)
                        .child(edged_plate(cut, None, line(theme.edge()))),
                )
            })
            .when(state.chosen, |card| {
                card.child(marks_inside_plate(
                    &[Corner::TopLeft, Corner::BottomRight],
                    theme.ink(),
                ))
            })
            .when(state.new, |card| {
                card.child(
                    div()
                        .absolute()
                        .top(unit(6.))
                        .left(unit(6.))
                        .size(unit(NEW))
                        .bg(theme.ring()),
                )
            })
            .when(keyboard, |card| card.child(focus_ring(cut, theme.ring())));
        dimmed(card, off)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, MouseMoveEvent, PlatformInput, Render, TestAppContext,
        VisualTestContext, point, size,
    };

    use super::*;
    use crate::chip::Chip;
    use crate::list::ListItem;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, ThemeMode};
    use crate::{assets::Assets, icon::IconName};
    use gpui::px;

    /// A row whose name is longer than it is wide, in so many lines.
    struct Long(usize);

    impl Render for Long {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = ListItem::new("long").title_lines(self.0);
            let name = "A name that is far longer than the row it stands in is wide";
            div().w(px(200.)).child(row.title(name).meta("Now"))
        }
    }

    #[gpui::test]
    fn a_long_name_goes_on_in_as_many_lines_as_its_row_has_for_it(cx: &mut TestAppContext) {
        let [one, two] = [1, 2].map(|lines| {
            let (_, mut window) = test::open(cx, |_, _| Long(lines));
            let row = window.debug_bounds("long").expect("it is drawn");
            assert_eq!(row.size.width, px(200.));
            row.size.height
        });
        assert!(one < two, "{one} and {two}");
    }

    #[derive(Default)]
    struct Probe {
        played: Vec<&'static str>,
    }

    fn picture(theme: &Theme) -> impl IntoElement {
        div().h(px(60.)).bg(theme.muted())
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            let play = |name: &'static str| {
                cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                    this.played.push(name);
                    cx.notify();
                })
            };
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(12.))
                .w(px(420.))
                .h_full()
                .fill(Fill::Ground, &theme)
                .child(
                    div()
                        .flex()
                        .gap(px(12.))
                        .child(
                            div().w(px(190.)).child(
                                Card::new(
                                    "fresh",
                                    "A fresh one with a long name that takes two lines",
                                )
                                .media(picture(&theme))
                                .meta("12:04 · HD")
                                .cut(Cut::top_right(12.))
                                .new_mark(true)
                                .action(
                                    Chip::icon_only("fresh-star", IconName::Star, "Star")
                                        .on_click(|_, _, _| {}),
                                )
                                .on_click(play("fresh")),
                            ),
                        )
                        .child(
                            div().w(px(190.)).child(
                                Card::new("far", "One out of reach")
                                    .media(picture(&theme))
                                    .meta("Not kept")
                                    .offline(true)
                                    .selected(true),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            ListItem::new("row-new")
                                .title("A new row")
                                .meta("Today")
                                .new_mark(true)
                                .on_click(play("row-new")),
                        )
                        .child(
                            ListItem::new("row-chosen")
                                .title("A chosen row")
                                .meta("Yesterday")
                                .selected(true)
                                .action(
                                    Chip::new("row-chosen-play", "Play").on_click(|_, _, _| {}),
                                ),
                        )
                        .child(
                            ListItem::new("row-far")
                                .title("A row out of reach")
                                .offline(true),
                        ),
                )
        }
    }

    const BOXES: [&str; 6] = [
        "fresh",
        "far",
        "row-new",
        "row-chosen",
        "row-far",
        "focus-ring",
    ];

    #[gpui::test]
    fn a_card_and_a_row_are_pressed_with_the_pointer_and_the_keyboard(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let at = window.debug_bounds("fresh").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        // Tab: the card, its star, then the row; Enter presses the row.
        window.update(Window::focus_next);
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |p, _| p.played.clone()),
            ["fresh", "row-new"]
        );
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
    }

    /// A card and a row with a callback, disabled.
    #[derive(Default)]
    struct Off {
        played: Vec<&'static str>,
    }

    impl Render for Off {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let play = |name: &'static str| {
                cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                    this.played.push(name);
                    cx.notify();
                })
            };
            div()
                .flex()
                .flex_col()
                .w(px(240.))
                .child(
                    Card::new("card-off", "A card")
                        .disabled(true)
                        .on_click(play("card-off")),
                )
                .child(
                    ListItem::new("row-off")
                        .title("A row")
                        .disabled(true)
                        .on_click(play("row-off")),
                )
                .child(
                    ListItem::new("row-on")
                        .title("A row")
                        .on_click(play("row-on")),
                )
        }
    }

    #[gpui::test]
    fn a_disabled_card_or_row_is_dimmed_out_of_the_tab_order_and_deaf(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = test::open(cx, |_, _| Off::default());
        window.run_until_parked();
        let tree = test::a11y_tree(&mut window);
        assert!(tree.contains("Button \"A card\""), "{tree}");
        assert_eq!(
            test::marks(),
            "card-off  disabled\nrow-off   disabled\n",
            "both are read as disabled"
        );
        for id in ["card-off", "row-off"] {
            let at = window.debug_bounds(id).expect("drawn").center();
            window.simulate_click(at, Modifiers::none());
        }
        // Tab passes both and lands on the one row that is not disabled.
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |p, _| p.played.clone()),
            ["row-on"]
        );
    }

    /// The line goes along the cut, so it is a path.
    #[test]
    fn the_line_of_a_pressable_card_is_ink_under_the_pointer() {
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        let ink_lines = |pointer: (f32, f32)| {
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| cx.set_global(theme));
            let frame = scene.draw_after(
                size(px(420.), px(380.)),
                |_, cx| cx.new(|_| Probe::default()),
                move |window, cx| {
                    let position = point(px(pointer.0), px(pointer.1));
                    let moved = MouseMoveEvent {
                        position,
                        ..Default::default()
                    };
                    window.dispatch_event(PlatformInput::MouseMove(moved), cx);
                },
            );
            let ink = test::hex(theme.ink());
            let line = |line: &&str| {
                let words: Vec<_> = line.split_whitespace().collect();
                matches!(words[..], ["path", color, _, size, ..] if color == ink && size.starts_with("190x"))
            };
            frame.lines().filter(line).count()
        };
        // The other card is chosen, so its line is ink at rest.
        assert_eq!(ink_lines((415., 375.)), 1);
        assert_eq!(ink_lines((60., 90.)), 2);
    }

    #[test]
    fn the_cards_and_rows_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(420.), px(380.)), |_, cx| {
                cx.new(|_| Probe::default())
            });
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
