//! A part that shows more of itself when opened.

use gpui::{AnyElement, App, IntoElement, ParentElement, RenderOnce, Styled as _, Window};
use gpui_base as base;

use crate::space::Space;
use crate::styled::StyledExt as _;
use crate::styled::ThemeStyled as _;

/// GPUI Kit's `Collapsible` on the behaviour layer's: its children always, in a column, and its [`Self::content`] under
/// them only while [`Self::open`]. It holds no state: the app keeps whether it is open and opens it from one of its
/// children, such as a button with a chevron. It opens and closes in one frame.
///
/// ```
/// use saseon::{IntoElement, ParentElement as _};
/// use saseon::collapsible::Collapsible;
///
/// # fn view(open: bool) -> impl IntoElement {
/// Collapsible::new().open(open).child("Details").content("More to read")
/// # }
/// ```
#[derive(IntoElement, Default)]
pub struct Collapsible {
    open: bool,
    children: Vec<AnyElement>,
    content: Vec<AnyElement>,
    style: gpui::StyleRefinement,
}

impl Collapsible {
    /// A closed part with nothing in it yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether its content shows.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// What shows under its children while it is open.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content.push(content.into_any_element());
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Collapsible {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Collapsible {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut collapsible = base::Collapsible::new()
            .open(self.open)
            .flex()
            .flex_col()
            .gap_by(Space::Near)
            .refine_style(&self.style)
            .children(self.children);
        for content in self.content {
            collapsible = collapsible.content(content);
        }
        collapsible
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, InteractiveElement as _, Render, div, px};

    use super::*;
    use crate::theme::ActiveTheme as _;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(16.))
                .p(px(8.))
                .size_full()
                .bg(cx.theme().panel())
                .text_color(cx.theme().ink())
                .child(
                    Collapsible::new()
                        .open(true)
                        .child("Open")
                        .content(div().debug_selector(|| "shown".to_owned()).child("Shown")),
                )
                .child(
                    Collapsible::new()
                        .child("Closed")
                        .content(div().debug_selector(|| "hidden".to_owned()).child("Hidden")),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (200., 60.), ["shown", "hidden"]);
}
