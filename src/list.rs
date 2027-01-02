//! Lists: [`List`], many rows drawn as they come into view, with a selection the keys move and a search, over a
//! [`ListState`] the app's [`ListDelegate`] fills, as GPUI Kit's; and [`ListItem`], a thing in a list: one row with its
//! name, a line about it, and what can be done with it.

mod delegate;
mod state;

pub use delegate::ListDelegate;
/// What every list shares, as GPUI Kit re-exports it: the behaviour layer's list settings.
pub use gpui_base::ListSettings;
pub(crate) use state::init;
pub use state::{List, ListEvent, ListState};

/// What a list shows while its rows are coming, unless its delegate draws its own: three muted bars, as rows to be.
#[derive(IntoElement)]
pub(crate) struct Loading;

impl RenderOnce for Loading {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap(gpui::px(12.))
            .p(gpui::px(12.))
            .children([0.9_f32, 0.7, 0.8].map(|width| {
                div()
                    .h(gpui::px(12.))
                    .w(gpui::relative(width))
                    .bg(theme.panel2())
            }))
    }
}

use std::collections::HashMap;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, Interactivity, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use gpui_base::StyledExt as _;

use crate::card::{NEW, Parts, dimmed};
use crate::draw::{Chamfer, Outline, ROW_HOVER, Stroke, chosen_plate, hover_plate};
use crate::icon::Icon;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone, making, turned};
use crate::{Disableable, Selectable, Sizable, component::Size};

type MouseDown = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
type MouseEnter = Box<dyn Fn(&MouseMoveEvent, &mut Window, &mut App)>;
type Suffix = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// A thing in a list, as GPUI Kit's `ListItem`: one row on the panel with a hair line under it, what it holds as its
/// children, and with saseon's builders its name in one line ([`Self::title`]) and a line about it, something at its
/// start (an icon, a picture), and commands at its end. A new one carries an accent square before its name, one out of
/// reach has its name muted, a confirmed one shows its [`Self::check_icon`] at its end. With [`Self::on_click`] the row is
/// a button, one stop in the tab order. A disabled one ([`Disableable`]) is dimmed, out of the tab order and deaf to the
/// pointer. It takes any style and the pointer's handlers, as a div does.
///
/// It is [`Sizable`]: at Large it is the row of a thing among a few, such as a device, 76px high, its name in the display
/// face and the line about it, a fact, in the mono face; put a [`Readout`](crate::readout::Readout) at its end. At any
/// other size it is as high as what it holds, 52px at least with a title.
///
/// A chosen one turns over: it is the plate, cut at its top right, and all it holds is drawn as it stands on the plate
/// ([`crate::theme::on_plate`]). A colour the app put on a child itself stays as it is: an app takes that from
/// [`Theme::inverted`](crate::theme::Theme::inverted) while the row is chosen. In a [`List`], a [`crate::tree::Tree`] or a
/// [`crate::table::DataTable`] it need not, since `cx.theme()` is that theme there while the app draws a chosen row.
#[derive(IntoElement)]
pub struct ListItem {
    base: gpui::Stateful<gpui::Div>,
    style: StyleRefinement,
    parts: Parts,
    leading: Option<AnyElement>,
    size: Option<Size>,
    separator: bool,
    secondary_selected: bool,
    confirmed: bool,
    title_lines: usize,
    check_icon: Option<Icon>,
    accessibility_label: Option<SharedString>,
    suffix: Option<Suffix>,
    on_mouse_down: HashMap<MouseButton, MouseDown>,
    on_mouse_enter: Option<MouseEnter>,
}

impl ListItem {
    /// A row with a stable id. What it shows are its children, or its [`Self::title`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            base: div().id(id.clone()),
            style: StyleRefinement::default(),
            parts: Parts::new(id, SharedString::default()),
            leading: None,
            size: None,
            separator: false,
            secondary_selected: false,
            confirmed: false,
            title_lines: 1,
            check_icon: None,
            accessibility_label: None,
            suffix: None,
            on_mouse_down: HashMap::new(),
            on_mouse_enter: None,
        }
    }

    /// The thing's name, in one line at the row's start, which is also the row's accessible name.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.parts.title = title.into();
        self
    }

    /// Give the title so many lines in place of one: a longer one goes on in the next, and ends in an ellipsis at the
    /// end of the last.
    #[must_use]
    pub fn title_lines(mut self, lines: usize) -> Self {
        self.title_lines = lines;
        self
    }

    /// Make the row a line between rows, which cannot be chosen.
    #[must_use]
    pub fn separator(mut self) -> Self {
        self.separator = true;
        self
    }

    /// The mark a confirmed row shows at its end; none unless set.
    #[must_use]
    pub fn check_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.check_icon = Some(icon.into());
        self
    }

    /// Show the row's [`Self::check_icon`]: the thing is the one taken.
    #[must_use]
    pub fn confirmed(mut self, confirmed: bool) -> Self {
        self.confirmed = confirmed;
        self
    }

    /// Outline the row in the hair line: the thing a menu was opened for.
    #[must_use]
    pub fn secondary_selected(mut self, selected: bool) -> Self {
        self.secondary_selected = selected;
        self
    }

    /// The name assistive technology reads for the row, in place of its title.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Something at the row's end, built as it is drawn: a button that clears, a count.
    #[must_use]
    pub fn suffix<F, E>(mut self, builder: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.suffix = Some(Box::new(move |window, cx| {
            builder(window, cx).into_any_element()
        }));
        self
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

    /// Run `handler` when `button` is pressed on the row, unless it is disabled or a separator.
    #[must_use]
    pub fn on_mouse_down(
        mut self,
        button: MouseButton,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down.insert(button, Box::new(handler));
        self
    }

    /// Run `handler` as the pointer moves over the row, unless it is disabled or a separator.
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_enter = Some(Box::new(handler));
        self
    }
}

impl ParentElement for ListItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.parts.children.extend(elements);
    }
}

impl Styled for ListItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl InteractiveElement for ListItem {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for ListItem {}

impl ListItem {
    /// Mark the thing chosen, as GPUI Kit's, without [`Selectable`] in scope.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.parts.state.chosen = selected;
        self
    }
}

/// Mark the thing chosen.
impl Selectable for ListItem {
    fn selected(mut self, selected: bool) -> Self {
        self.parts.state.chosen = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.parts.state.chosen
    }
}

/// Dim the row and take it out of the tab order and away from the pointer, even with a callback.
impl Disableable for ListItem {
    fn disabled(mut self, disabled: bool) -> Self {
        self.parts.disabled = disabled;
        self
    }
}

impl Sizable for ListItem {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

impl RenderOnce for ListItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let outer = *cx.theme();
        if self.separator {
            return self
                .base
                .py(unit(4.))
                .w_full()
                .child(div().h(px(1.)).w_full().bg(outer.hair()))
                .refine_style(&self.style)
                .into_any_element();
        }
        let state = self.parts.state;
        let titled = !self.parts.title.is_empty();
        let outlined =
            crate::styles::StyleSheet::current(cx).outline_selection == Some(true) && titled;
        let invert = state.chosen && !outlined;
        let theme = if invert { outer.inverted() } else { outer };
        let chamfer = if titled { Chamfer::Row } else { Chamfer::Key };
        let large = self.size.map_or_else(
            || {
                crate::styles::StyleSheet::current(cx)
                    .large_rows
                    .unwrap_or(false)
            },
            |size| size == Size::Large,
        );
        let steps = if large {
            (Step::Name, Step::Mono)
        } else {
            (Step::Strong, Step::Small)
        };
        let words = titled.then(|| self.parts.words(self.title_lines, steps, &theme));
        let actions = std::mem::take(&mut self.parts.actions);
        let children = std::mem::take(&mut self.parts.children);
        let off = self.parts.disabled;
        let interactive = self.parts.click.is_some() && !off;
        let roled = titled || self.parts.click.is_some();
        let (host, keyboard) = self.parts.host_on(self.base, window, cx);
        let suffix = self
            .suffix
            .map(|suffix| making(invert, cx, |cx| suffix(window, cx)));
        let check = self.check_icon.map(|icon| {
            // Read as what it marks unless the app named it.
            let icon = if icon.is_named() {
                icon
            } else {
                icon.accessibility_label("Selected")
            };
            div()
                .flex_none()
                .size(unit(16.))
                .when(self.confirmed, |slot| slot.child(icon.small()))
        });
        let row = host
            .when_some(self.accessibility_label, |row, label| {
                row.when(!roled, |row| row.role(gpui::Role::Group))
                    .aria_label(label)
            })
            .flex()
            .items_center()
            .w_full()
            .map(|row| {
                if large {
                    row.gap(unit(16.))
                        .min_h(unit(76.))
                        .px(unit(16.))
                        .py(unit(12.))
                } else {
                    row.gap(unit(12.))
                        .when(titled, |row| row.min_h(unit(52.)))
                        .px(unit(12.))
                        .py(unit(8.))
                }
            })
            .step(Step::Body)
            .map(|row| {
                if outlined {
                    let shape = Outline::current(cx, chamfer, true);
                    let border = state
                        .chosen
                        .then(|| crate::draw::Border::Solid(outer.signal()));
                    let fill = if state.chosen {
                        outer.panel2()
                    } else {
                        outer.panel()
                    };
                    row.child(shape.plate(Some(fill), border))
                } else if state.chosen {
                    // The line under the row keeps its room, with the plate over it.
                    row.tone(Tone::Ink, &theme)
                        .border_b(px(Stroke::Hair.px()))
                        .border_color(gpui::transparent_black())
                        .child(chosen_plate(chamfer, Stroke::Hair.px(), outer.plate()))
                } else {
                    // Among quiet edges the room between the rows parts them.
                    let row = row.rule(Side::Bottom, Tone::Hair, &theme);
                    if theme.is_quiet() {
                        row.border_color(gpui::transparent_black())
                    } else {
                        row.fill(Fill::Panel, &theme)
                    }
                }
            })
            .when(interactive && !state.chosen, |row| {
                // Keep the caller's group and hover handlers on the row itself.
                row.child(
                    div()
                        .absolute()
                        .inset_0()
                        .group(ROW_HOVER)
                        .child(hover_plate(chamfer, theme.panel2())),
                )
            })
            .when(!off, |row| {
                let row = self
                    .on_mouse_down
                    .into_iter()
                    .fold(row, |row, (button, handler)| {
                        row.on_mouse_down(button, move |event, window, cx| {
                            handler(event, window, cx);
                        })
                    });
                match self.on_mouse_enter {
                    Some(enter) => {
                        row.on_mouse_move(move |event, window, cx| enter(event, window, cx))
                    }
                    None => row,
                }
            })
            .when(self.secondary_selected && !off, |row| {
                row.child(
                    div()
                        .absolute()
                        .inset_0()
                        .border_1()
                        .border_color(theme.hair()),
                )
            })
            .when(state.new, |row| {
                row.child(div().flex_none().size(unit(NEW)).bg(theme.ring()))
            })
            .children(self.leading.map(|leading| div().flex_none().child(leading)))
            .child(div().flex_1().min_w_0().children(words).children(children))
            .children(check)
            .children(suffix)
            .when(!actions.is_empty(), |row| {
                row.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(unit(4.))
                        .children(actions),
                )
            })
            .when(keyboard, |row| {
                let shape = Outline::current(cx, chamfer, true);
                // The ring stands round the row, on what the row stands on.
                row.child(shape.focus(outer.ring()))
            })
            .refine_style(&self.style);
        turned(invert, dimmed(row, off))
    }
}
