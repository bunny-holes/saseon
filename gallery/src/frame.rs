//! The gallery's window on a desktop: a strip at the foot that keeps the gallery out of the bottom left cut. saseon draws
//! the window's edge round it and the title strip with its keys above it. A phone and a browser draw the gallery with no
//! frame.

use gpui::{
    AnyView, Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
};
use saseon::ActiveTheme as _;
use saseon::window_border::WINDOW_CUT;

/// The gallery, or one part alone, above the foot of saseon's frame.
pub(crate) struct Framed {
    gallery: AnyView,
}

impl Framed {
    /// `gallery` in the frame.
    pub(crate) fn new(gallery: AnyView) -> Self {
        Self { gallery }
    }
}

impl Render for Framed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().child(self.gallery.clone()))
            // The gallery paints its ground to its edges; this strip, the cut's height, holds the cut corner.
            .child(
                div()
                    .flex_none()
                    .h(px(WINDOW_CUT))
                    .border_t_1()
                    .border_color(theme.hair()),
            )
    }
}
