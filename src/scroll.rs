//! A scroll area: an element that scrolls, with a scrollbar over its edge while the user scrolls.
//!
//! GPUI Kit's, taken into `saseon-kit`: [`ScrollableElement::overflow_y_scrollbar`] (and `_x_`, and both) on a `div`
//! keeps the element as the area that scrolls and lays a scrollbar over it; [`ScrollableElement::vertical_scrollbar`]
//! lays one over an element that scrolls by a handle of its own. The bar takes its colour from the theme's ink, as the
//! behaviour layer draws it in saseon's tokens; it shows while the area scrolls and under the pointer, and can be
//! dragged.
//!
//! A [`SmoothScrollHandle`] is a scroll handle whose area can glide to a child or an offset, for a list beside a long
//! page.
//!
//! The behaviour layer's own pieces stand here too, as GPUI Kit has them: a [`Scrollbar`] of an app's own handle, a
//! [`ScrollableMask`] that takes the wheel along one axis for a strip inside an area that scrolls the other way, a
//! [`ScrollBounce`] that stretches an area at its ends where the platform's own areas do, and [`AutoScroll`], the
//! timer that scrolls while a drag is held past an edge.
//!
//! ```
//! use saseon::{ParentElement as _, Styled as _, div, px};
//! use saseon::scroll::ScrollableElement as _;
//!
//! let rows = div().h(px(240.)).overflow_y_scrollbar().child("A long text");
//! # let _ = rows;
//! ```

mod smooth;

pub use gpui_base::{
    AutoScroll, HorizontalScrollClaim, RoundedFrameCover, ScrollBounce, ScrollBounceMotion,
    ScrollableMask, Scrollbar, ScrollbarAxis, ScrollbarEntrance, ScrollbarHandle, ScrollbarMode,
    ScrollbarMotion, ScrollbarPlacement, ScrollbarStyles, ScrollbarThumbStyle, ScrollbarTrackStyle,
    last_horizontal_scroll_claim,
};
pub use saseon_kit::scroll::{Scrollable, ScrollableElement};
pub use smooth::SmoothScrollHandle;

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

    /// A drag held near an edge scrolls toward it, faster the further past the edge, and not at all in the middle.
    #[test]
    fn a_drag_past_an_edge_scrolls_toward_it() {
        use gpui::{Bounds, point, size};

        use super::AutoScroll;

        let area = Bounds::new(point(px(0.), px(0.)), size(px(200.), px(400.)));
        assert_eq!(AutoScroll::compute_delta(px(200.), area), None);
        let near = AutoScroll::compute_delta(px(390.), area).expect("near the bottom it scrolls");
        let past = AutoScroll::compute_delta(px(480.), area).expect("past the bottom it scrolls");
        assert!(near > px(0.) && past > near);
        let up = AutoScroll::compute_delta(px(4.), area).expect("near the top it scrolls");
        assert!(up < px(0.));
    }

    /// A strip that scrolls sideways inside an area that scrolls down: the mask lies over the strip.
    mod strip {
        use gpui::{
            Axis, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
            ScrollHandle, StatefulInteractiveElement as _, Styled as _, Window, div, px,
        };

        use super::super::ScrollableMask;
        use crate::{ActiveTheme as _, styled::ThemeStyled as _, text::Step};

        struct Strip {
            handle: ScrollHandle,
        }

        impl Render for Strip {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let theme = cx.theme();
                div().size_full().p(px(8.)).bg(theme.ground()).child(
                    div()
                        .debug_selector(|| "strip".into())
                        .relative()
                        .w_full()
                        .h(px(32.))
                        .bg(theme.panel())
                        .child(
                            div()
                                .id("cells")
                                .size_full()
                                .flex()
                                .overflow_hidden()
                                .track_scroll(&self.handle)
                                .children((1..=12).map(|cell| {
                                    div()
                                        .debug_selector(move || format!("cell-{cell}"))
                                        .w(px(64.))
                                        .flex_none()
                                        .px(px(8.))
                                        .step(Step::Mono)
                                        .text_color(theme.ink())
                                        .child(format!("{cell}"))
                                })),
                        )
                        .child(ScrollableMask::new(Axis::Horizontal, &self.handle)),
                )
            }
        }

        crate::test::states!(
            |_, _| Strip {
                handle: ScrollHandle::new()
            },
            (200., 48.),
            ["strip", "cell-1", "cell-3"]
        );

        /// A sideways wheel over the strip moves its cells.
        #[gpui::test]
        fn a_sideways_wheel_moves_the_strip(cx: &mut gpui::TestAppContext) {
            use gpui::{Modifiers, ScrollDelta, ScrollEvent, TouchPhase, point};

            cx.update(|cx| {
                cx.set_global(crate::Theme::new(
                    &crate::theme::Scheme::SASEON,
                    crate::ThemeMode::Light,
                ));
            });
            let (_, mut window) = crate::test::open(cx, |_, _| Strip {
                handle: ScrollHandle::new(),
            });
            window.simulate_resize(gpui::size(px(200.), px(48.)));
            window.run_until_parked();
            let strip = window.debug_bounds("strip").expect("the strip is drawn");
            let before = window
                .debug_bounds("cell-1")
                .expect("the first cell is drawn");
            window.simulate_event(ScrollEvent {
                position: strip.center(),
                delta: ScrollDelta::Pixels(point(px(-40.), px(0.))),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                ..ScrollEvent::default()
            });
            window.run_until_parked();
            let after = window
                .debug_bounds("cell-1")
                .expect("the first cell is drawn");
            assert_eq!(after.origin.x, before.origin.x - px(40.));
        }
    }
}
