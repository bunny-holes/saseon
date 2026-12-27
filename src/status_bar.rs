//! A status bar: a row of small muted items along the bottom of a window or a pane.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_base::{LogicalStyledExt as _, StyledExt as _};

use crate::space::Space;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{Sizable, component::Size};

/// A row along the bottom of a window or a pane, GPUI Kit's `StatusBar`: small muted items on the panel under a hair,
/// in three regions. [`Self::left`] and [`Self::right`] pin items to the start and the end (mirrored right to left);
/// `child` adds to the middle, which is centred between both ends, at the end after only a start, and at the start
/// otherwise, so a bar of children alone reads as a row.
///
/// It is [`Sizable`]: at Large it says what is going on now in words read from across the room, in the display face and
/// the ink, with room round them; at any other size it is the row of small facts.
#[derive(IntoElement)]
pub struct StatusBar {
    style: StyleRefinement,
    left: Vec<AnyElement>,
    right: Vec<AnyElement>,
    children: Vec<AnyElement>,
    size: Size,
}

impl StatusBar {
    /// An empty bar.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            left: Vec::new(),
            right: Vec::new(),
            children: Vec::new(),
            size: Size::Medium,
        }
    }

    /// An item at the start, after the ones there.
    #[must_use]
    pub fn left(mut self, child: impl IntoElement) -> Self {
        self.left.push(child.into_any_element());
        self
    }

    /// An item at the end, after the ones there.
    #[must_use]
    pub fn right(mut self, child: impl IntoElement) -> Self {
        self.right.push(child.into_any_element());
        self
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

/// Items in the middle.
impl ParentElement for StatusBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for StatusBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Sizable for StatusBar {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for StatusBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (has_left, has_right) = (!self.left.is_empty(), !self.right.is_empty());
        let large = self.size == Size::Large;
        let gap = if large { Space::Section } else { Space::Near };
        let region = || {
            div()
                .flex_row_dir(cx)
                .overflow_hidden()
                .items_center()
                .gap_by(gap)
        };
        div()
            .flex_row_dir(cx)
            .items_center()
            .gap_by(gap)
            .fill(Fill::Panel, &theme)
            .rule(Side::Top, Tone::Hair, &theme)
            .map(|bar| {
                if large {
                    bar.pad_y(Space::Inset)
                        .pad_x(Space::Section)
                        .step(Step::Heading)
                        .tone(Tone::Ink, &theme)
                } else {
                    bar.pad_y(Space::Tight)
                        .pad_x(Space::Near)
                        .step(Step::Small)
                        .tone(Tone::Muted, &theme)
                }
            })
            .refine_style(&self.style)
            .when(has_left, |bar| bar.child(region().children(self.left)))
            .child(
                region()
                    .flex_1()
                    .when(has_left && has_right, gpui::Styled::justify_center)
                    .when(has_left && !has_right, gpui::Styled::justify_end)
                    .children(self.children),
            )
            .when(has_right, |bar| bar.child(region().children(self.right)))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, InteractiveElement as _, Render, px};

    use super::*;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_end()
                .gap(px(8.))
                .bg(cx.theme().ground())
                .child(
                    div().debug_selector(|| "both".into()).child(
                        StatusBar::new()
                            .left("main")
                            .left("2 changes")
                            .child("Saved")
                            .right("Ln 12, Col 4")
                            .right("UTF-8"),
                    ),
                )
                .child(
                    div()
                        .debug_selector(|| "children".into())
                        .child(StatusBar::new().child("Ready")),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (360., 96.), ["both", "children"]);
}
