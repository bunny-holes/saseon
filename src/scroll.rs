//! A scroll area: an element that scrolls, with a scrollbar over its edge while it moves.
//!
//! GPUI Kit's, taken into `saseon-kit`: [`ScrollableElement::overflow_y_scrollbar`] (and `_x_`, and both) on a `div`
//! keeps the element as the area that scrolls and lays a scrollbar over it; [`ScrollableElement::vertical_scrollbar`]
//! lays one over an element that scrolls by a handle of its own. The bar takes its colour from the theme's ink, as the
//! behaviour layer draws it in saseon's tokens; it shows while the area scrolls and under the pointer, and can be
//! dragged.
//!
//! ```
//! use gpui::{ParentElement as _, Styled as _, div, px};
//! use saseon::scroll::ScrollableElement as _;
//!
//! let rows = div().h(px(240.)).overflow_y_scrollbar().child("A long text");
//! # let _ = rows;
//! ```

pub use gpui_base::{ScrollbarAxis, ScrollbarHandle};
pub use saseon_kit::scroll::{Scrollable, ScrollableElement};

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, IntoElement, Modifiers, ParentElement as _, Render,
        ScrollDelta, ScrollEvent, Styled as _, TouchPhase, Window, div, point, px,
    };

    use super::ScrollableElement as _;
    use crate::{ActiveTheme as _, styled::ThemeStyled as _, text::Step};

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = cx.theme();
            div().size_full().p(px(8.)).bg(theme.ground()).child(
                div()
                    .id("area")
                    .debug_selector(|| "area".into())
                    .h(px(104.))
                    .bg(theme.panel())
                    .overflow_y_scrollbar()
                    .children((1..=12).map(|row| {
                        div()
                            .debug_selector(move || format!("row-{row}"))
                            .h(px(24.))
                            .px(px(8.))
                            .step(Step::Body)
                            .text_color(theme.ink())
                            .child(format!("Row {row}"))
                    })),
            )
        }
    }

    crate::test::states!(
        |_, _| Probe,
        (200., 120.),
        ["area", "row-1", "row-12", "scrollbar-overlay"]
    );

    /// The wheel over the area moves its rows.
    #[gpui::test]
    fn the_wheel_scrolls_the_rows(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::ThemeMode::Light,
            ));
        });
        let (_, mut window) = crate::test::open(cx, |_, _| Probe);
        window.simulate_resize(gpui::size(px(200.), px(120.)));
        window.run_until_parked();
        let before = window
            .debug_bounds("row-1")
            .expect("the first row is drawn");
        // The wrapper the bar lies over is the part of the area that shows.
        let area = window
            .debug_bounds("scrollbar-overlay")
            .expect("the bar lies over the area");
        window.simulate_event(ScrollEvent {
            position: area.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-48.))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            ..ScrollEvent::default()
        });
        window.run_until_parked();
        let after = window
            .debug_bounds("row-1")
            .expect("the first row is drawn");
        assert_eq!(after.origin.y, before.origin.y - px(48.));
    }
}
