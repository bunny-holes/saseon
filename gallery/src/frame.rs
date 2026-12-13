//! The gallery's window on a desktop: saseon's own frame round the gallery, the title strip with its keys at the top
//! and a strip at the foot that keeps the gallery out of the bottom left cut. A phone and a browser draw the gallery
//! with no frame.

use gpui::{
    Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
};
use saseon::text::micro;
use saseon::theme::Theme;
use saseon::ui::window_bar::WindowBar;
use saseon::ui::window_frame::{WINDOW_CUT, WindowFrame};

use crate::gallery::Gallery;

/// The gallery in saseon's frame.
pub(crate) struct Framed {
    gallery: Entity<Gallery>,
}

impl Framed {
    /// `gallery` in the frame.
    pub(crate) fn new(gallery: Entity<Gallery>) -> Self {
        Self { gallery }
    }
}

impl Render for Framed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        WindowFrame::new()
            .child(
                WindowBar::new(|_, window, _| window.remove_window())
                    .child(micro("SASEON").text_color(theme.ink)),
            )
            .child(div().flex_1().min_h_0().child(self.gallery.clone()))
            // The gallery paints its ground to its edges; this strip, the cut's height, holds the cut corner.
            .child(
                div()
                    .flex_none()
                    .h(px(WINDOW_CUT))
                    .border_t_1()
                    .border_color(theme.hair),
            )
    }
}
