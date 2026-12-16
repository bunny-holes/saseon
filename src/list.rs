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

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::card::{NEW, Parts, dimmed};
use crate::draw::{Cut, focus_ring};
use crate::styled::{Side, ThemeStyled as _};
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{Disableable, Selectable};

/// A thing in a list: one row on the panel with a hair line under it, something at its start (an icon, a picture), its
/// name in one line and a line about it, and commands at its end. A new one carries an accent square before its name,
/// one out of reach has its name muted, a chosen one is filled with `panel2` with an ink bar at its start. With
/// [`Self::on_click`] the row is a button, one stop in the tab order. A disabled one ([`Disableable`]) is dimmed, out of
/// the tab order and deaf to the pointer.
#[derive(IntoElement)]
pub struct ListItem {
    parts: Parts,
    leading: Option<AnyElement>,
}

impl ListItem {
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

impl ParentElement for ListItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.parts.children.extend(elements);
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

impl RenderOnce for ListItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = self.parts.state;
        let words = self.parts.words(1, &theme);
        let actions = std::mem::take(&mut self.parts.actions);
        let children = std::mem::take(&mut self.parts.children);
        let off = self.parts.disabled;
        let interactive = self.parts.click.is_some() && !off;
        let (host, keyboard) = self.parts.host(window, cx);
        let row = host
            .flex()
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
                        .bg(theme.ink()),
                )
            })
            .when(state.new, |row| {
                row.child(div().flex_none().size(px(NEW)).bg(theme.accent()))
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
                row.hover(move |style| style.bg(theme.panel2()))
            })
            .when(keyboard, |row| {
                row.child(focus_ring(Cut::default(), theme.ring()))
            });
        dimmed(row, off)
    }
}
