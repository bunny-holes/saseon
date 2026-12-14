//! A thing among many, as a card in a grid or a row in a list: its picture, its name, a line about it and what can be
//! done with it, and whether it is new, out of reach or chosen.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};

use crate::a11y::static_text;
use crate::callback::Callback;
use crate::draw::{
    Border, Corner, Cut, cut_away, edged_plate, focus_ring, focus_visible, marks_inside_plate,
};
use crate::style::{Side, Styling as _};
use crate::text::Step;
use crate::theme::{Fill, Theme, Tone};

/// The side of the square that marks what is new, in the accent.
const NEW: f32 = 8.;

/// What a card or a row says of the thing it stands for, apart from its words.
#[derive(Clone, Copy, Default)]
struct State {
    new: bool,
    offline: bool,
    chosen: bool,
}

/// What a card and a row share: the name, the line under it, the slots and the action.
struct Parts {
    id: ElementId,
    title: SharedString,
    meta: Option<SharedString>,
    state: State,
    children: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    click: Option<Callback<ClickEvent>>,
}

impl Parts {
    fn new(id: ElementId, title: SharedString) -> Self {
        Self {
            id,
            title,
            meta: None,
            state: State::default(),
            children: Vec::new(),
            actions: Vec::new(),
            click: None,
        }
    }

    /// The name, up to `lines` lines, then the line about it.
    fn words(&mut self, lines: usize, theme: &Theme) -> impl IntoElement + use<> {
        let id = &self.id;
        let tone = if self.state.offline {
            Tone::Muted
        } else {
            Tone::Ink
        };
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .min_w_0()
            .child(static_text(
                ElementId::Name(format!("{id}-title").into()),
                self.title.clone(),
                div()
                    .step(Step::Strong)
                    .tone(tone, theme)
                    .clamp(lines)
                    .child(self.title.clone()),
            ))
            .when_some(self.meta.take(), |words, meta| {
                words.child(static_text(
                    ElementId::Name(format!("{id}-meta").into()),
                    meta.clone(),
                    div()
                        .step(Step::Small)
                        .tone(Tone::Muted, theme)
                        .truncate()
                        .child(meta),
                ))
            })
    }

    /// The box itself: its role, its name, whether it is chosen, and the action of a press on it.
    fn host(&mut self, window: &mut Window, cx: &mut App) -> (gpui::Stateful<gpui::Div>, bool) {
        let id = self.id.clone();
        let selector = id.clone();
        let host = div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .role(if self.click.is_some() {
                Role::Button
            } else {
                Role::Group
            })
            .aria_label(self.title.clone())
            .when(self.state.chosen, |host| host.aria_selected(true))
            .relative();
        let Some(click) = self.click.take() else {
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

/// A thing in a grid: a plate cut at one corner, a picture at its top if it has one, its name in two lines at most, a
/// line about it, more as children, and a row of small commands at the bottom. It fills the height its cell gives it,
/// its commands kept at the bottom, so the cards of a row in a grid stand as tall as each other. A new one carries an accent square in
/// its top left corner, one out of reach a dashed line, a chosen one an ink line with crosshairs. With
/// [`Self::on_click`] the whole card is a button: one stop in the tab order, its line ink under the pointer.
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
            cut: Cut::bottom_right(12.),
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

    /// Which corners are cut: the bottom right one, 12px, by default.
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

    /// Mark the thing chosen.
    #[must_use]
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.parts.state.chosen = chosen;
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

/// The colour of the line round a card or a row in `state`.
fn edge(state: State, theme: &Theme) -> Hsla {
    if state.chosen { theme.ink } else { theme.hair }
}

impl RenderOnce for Card {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let state = self.parts.state;
        let cut = self.cut;
        let words = self.parts.words(2, &theme);
        let actions = std::mem::take(&mut self.parts.actions);
        let children = std::mem::take(&mut self.parts.children);
        let interactive = self.parts.click.is_some();
        let (host, keyboard) = self.parts.host(window, cx);
        let line = if state.offline {
            Border::Dashed(edge(state, &theme))
        } else {
            Border::Solid(edge(state, &theme))
        };
        host.flex()
            .flex_col()
            .min_w_0()
            .h_full()
            .child(edged_plate(cut, Some(theme.panel), None))
            .when_some(self.media, |card, media| {
                card.child(
                    div()
                        .relative()
                        .w_full()
                        .overflow_hidden()
                        .when(state.offline, |media| media.opacity(0.6))
                        .child(media),
                )
            })
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(8.))
                    .p(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(words)
                            .children(children),
                    )
                    .when(!actions.is_empty(), |body| {
                        body.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(4.))
                                .children(actions),
                        )
                    }),
            )
            .child(cut_away(cut, theme.fill(self.behind).0))
            .child(edged_plate(cut, None, Some(line)))
            .when(state.chosen, |card| {
                card.child(marks_inside_plate(
                    &[Corner::TopLeft, Corner::BottomRight],
                    theme.ink,
                ))
            })
            .when(state.new, |card| {
                card.child(
                    div()
                        .absolute()
                        .top(px(6.))
                        .left(px(6.))
                        .size(px(NEW))
                        .bg(theme.accent),
                )
            })
            .when(interactive, |card| {
                card.hover(move |style| style.bg(theme.panel2))
            })
            .when(keyboard, |card| card.child(focus_ring(cut, theme.ink)))
    }
}

/// A thing in a list: one row on the panel with a hair line under it, something at its start (an icon, a picture), its
/// name in one line and a line about it, and commands at its end. A new one carries an accent square before its name,
/// one out of reach has its name muted, a chosen one is filled with `panel2` with an ink bar at its start. With
/// [`Self::on_click`] the row is a button, one stop in the tab order.
#[derive(IntoElement)]
pub struct ListRow {
    parts: Parts,
    leading: Option<AnyElement>,
}

impl ListRow {
    /// A row with a stable id for the thing named `title`, which is also its accessible name.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            parts: Parts::new(id.into(), title.into()),
            leading: None,
        }
    }

    /// Something at the row's start: an icon, a small picture.
    #[must_use]
    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    /// A line about the thing under its name, cut short when it is too long.
    #[must_use]
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.parts.meta = Some(meta.into());
        self
    }

    /// Mark the thing new.
    #[must_use]
    pub fn new_mark(mut self, new: bool) -> Self {
        self.parts.state.new = new;
        self
    }

    /// Mark the thing out of reach.
    #[must_use]
    pub fn offline(mut self, offline: bool) -> Self {
        self.parts.state.offline = offline;
        self
    }

    /// Mark the thing chosen.
    #[must_use]
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.parts.state.chosen = chosen;
        self
    }

    /// Add a small command at the row's end.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.parts.actions.push(action.into_any_element());
        self
    }

    /// Make the row a button that runs `click`.
    #[must_use]
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.parts.click = Some(Box::new(click));
        self
    }
}

impl ParentElement for ListRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.parts.children.extend(elements);
    }
}

impl RenderOnce for ListRow {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let state = self.parts.state;
        let words = self.parts.words(1, &theme);
        let actions = std::mem::take(&mut self.parts.actions);
        let children = std::mem::take(&mut self.parts.children);
        let interactive = self.parts.click.is_some();
        let (host, keyboard) = self.parts.host(window, cx);
        host.flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .min_h(px(52.))
            .px(px(12.))
            .py(px(8.))
            .fill(
                if state.chosen {
                    Fill::Panel2
                } else {
                    Fill::Panel
                },
                &theme,
            )
            .rule(Side::Bottom, Tone::Hair, &theme)
            .when(state.chosen, |row| {
                row.child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(px(3.))
                        .bg(theme.ink),
                )
            })
            .when(state.new, |row| {
                row.child(div().flex_none().size(px(NEW)).bg(theme.accent))
            })
            .children(self.leading.map(|leading| div().flex_none().child(leading)))
            .child(div().flex_1().min_w_0().child(words).children(children))
            .when(!actions.is_empty(), |row| {
                row.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .children(actions),
                )
            })
            .when(interactive && !state.chosen, |row| {
                row.hover(move |style| style.bg(theme.panel2))
            })
            .when(keyboard, |row| {
                row.child(focus_ring(Cut::default(), theme.ink))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, Render, TestAppContext, VisualTestContext, size,
    };

    use super::*;
    use crate::assets::{Assets, Icon};
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};
    use crate::ui::chip::Chip;

    #[derive(Default)]
    struct Probe {
        played: Vec<&'static str>,
    }

    fn picture(theme: &Theme) -> impl IntoElement {
        div().h(px(60.)).bg(theme.muted)
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.global::<Theme>();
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
                                    Chip::icon_only("fresh-star", Icon::Star, "Star")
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
                                    .chosen(true),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            ListRow::new("row-new", "A new row")
                                .meta("Today")
                                .new_mark(true)
                                .on_click(play("row-new")),
                        )
                        .child(
                            ListRow::new("row-chosen", "A chosen row")
                                .meta("Yesterday")
                                .chosen(true)
                                .action(
                                    Chip::new("row-chosen-play", "Play").on_click(|_, _, _| {}),
                                ),
                        )
                        .child(ListRow::new("row-far", "A row out of reach").offline(true)),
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let at = window.debug_bounds("fresh").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        // Tab: the card, its star, then the row; Enter presses the row.
        window.update(Window::focus_next);
        window.update(Window::focus_next);
        testing::press(&mut window, "enter");
        assert_eq!(
            probe.read_with(&window, |p, _| p.played.clone()),
            ["fresh", "row-new"]
        );
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                testing::a11y_tree(&mut window),
                testing::boxes(&mut window, &BOXES)
            )
        );
    }

    #[test]
    fn the_cards_and_rows_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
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
