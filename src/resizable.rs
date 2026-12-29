//! Panels side by side or one over another, with a divider between each two that a drag moves: GPUI Kit's
//! `resizable`, on the behaviour layer's, its dividers drawn in saseon's lines.
//!
//! ```
//! use saseon::{IntoElement, ParentElement as _, px};
//! use saseon::resizable::{h_resizable, resizable_panel};
//!
//! # fn view() -> impl IntoElement {
//! h_resizable("layout")
//!     .child(resizable_panel().size(px(220.)).child("Files"))
//!     .child(resizable_panel().child("Page"))
//! # }
//! ```

use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, IntoElement, ParentElement as _, Pixels, Render, Styled as _,
    deferred, div, prelude::FluentBuilder as _, px,
};
pub use gpui_base::{
    HandleEdge, ResizablePanel, ResizablePanelEvent, ResizablePanelGroup, ResizableState,
    ResizeHandle, resizable_panel,
};
use gpui_base::{ResizeHandleContext, ResizeHandleRenderer, ResizeHandleState};

use crate::theme::ActiveTheme as _;

/// How thick the mark on a divider is across it, while the pointer has it.
const MARK: f32 = 3.;

/// A row of panels with a divider between each two, GPUI Kit's `h_resizable`: the behaviour layer's group with
/// saseon's dividers. Keep its sizes with `with_state` and an `Entity<ResizableState>` the app holds.
pub fn h_resizable(id: impl Into<ElementId>) -> ResizablePanelGroup {
    gpui_base::h_resizable(id).with_handle_appearance(resize_handle_appearance())
}

/// A column of panels with a divider between each two, GPUI Kit's `v_resizable`.
pub fn v_resizable(id: impl Into<ElementId>) -> ResizablePanelGroup {
    gpui_base::v_resizable(id).with_handle_appearance(resize_handle_appearance())
}

/// A divider of its own for an edge no group owns, such as an app's side bar, in saseon's lines: GPUI Kit's
/// `resize_handle`. What a drag resizes is the app's: give it a payload with `on_drag` and follow it with
/// `on_drag_move`.
pub fn resize_handle<T: 'static, E: 'static + Render>(
    id: impl Into<ElementId>,
    axis: Axis,
) -> ResizeHandle<T, E> {
    gpui_base::resize_handle(id, axis).with_appearance(resize_handle_appearance())
}

/// How saseon draws a divider: a hair line at rest; under the pointer a short ink mark across it, longer once pressed
/// and longest while it is dragged. It moves in one frame.
pub fn resize_handle_appearance() -> ResizeHandleRenderer {
    Rc::new(|handle, _, cx| Some(divider(handle, cx)))
}

/// How long the mark is at each step of the pointer's hold: none at rest, so a dock of many dividers stays quiet.
fn mark(state: ResizeHandleState) -> f32 {
    match state {
        ResizeHandleState::Hovered => 20.,
        ResizeHandleState::Pressed => 28.,
        ResizeHandleState::Dragging => 44.,
        ResizeHandleState::Idle => 0.,
    }
}

/// The hair line and, while the pointer has it, the mark centred on it.
fn divider(handle: &ResizeHandleContext, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let axis = handle.axis();
    let length = mark(handle.state());
    let line = div()
        .flex_none()
        .flex()
        .bg(if handle.is_active() {
            theme.ink()
        } else {
            theme.hair()
        })
        .map(|line| match axis {
            Axis::Horizontal => line.w(px(1.)).h_full().items_center(),
            Axis::Vertical => line.h(px(1.)).w_full().items_start().justify_center(),
        });
    if length == 0. {
        return line.into_any_element();
    }
    let overhang: Pixels = px((MARK - 1.) / -2.);
    let mark = div().flex_none().bg(theme.ink()).map(|mark| match axis {
        Axis::Horizontal => mark.w(px(MARK)).h(px(length)).ml(overhang),
        Axis::Vertical => mark.h(px(MARK)).w(px(length)).mt(overhang),
    });
    // A divider at its container's edge would have the mark's outer half clipped: drawn after the tree, it keeps it.
    line.child(match handle.edge() {
        Some(_) => deferred(mark).into_any_element(),
        None => mark.into_any_element(),
    })
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, Modifiers, MouseButton, Render, TestAppContext, Window,
        point,
    };

    use super::*;
    use crate::theme::{Scheme, ThemeMode};

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let pane = |name: &'static str| {
                div()
                    .debug_selector(move || name.to_owned())
                    .size_full()
                    .bg(cx.theme().panel())
                    .child(name)
            };
            div().size_full().bg(cx.theme().ground()).child(
                h_resizable("layout")
                    .child(
                        resizable_panel()
                            .size(px(120.))
                            .flex_none()
                            .child(pane("files")),
                    )
                    .child(
                        resizable_panel().child(
                            v_resizable("page")
                                .child(
                                    resizable_panel()
                                        .size(px(80.))
                                        .flex_none()
                                        .child(pane("page")),
                                )
                                .child(resizable_panel().child(pane("log"))),
                        ),
                    ),
            )
        }
    }

    crate::test::states!(|_, _| Probe, (360., 200.), ["files", "page", "log"]);

    #[gpui::test]
    fn a_drag_moves_the_divider(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, mut window) = crate::test::open(cx, |_, _| Probe);
        window.simulate_resize(gpui::size(px(360.), px(200.)));
        window.run_until_parked();
        let width = |window: &mut gpui::VisualTestContext| {
            window
                .debug_bounds("files")
                .expect("the files pane is drawn")
                .size
                .width
        };
        let before = width(&mut window);
        let at = point(before + px(1.), px(100.));
        window.simulate_mouse_move(at, None, Modifiers::none());
        window.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        for x in [140., 160., 180.] {
            window.simulate_mouse_move(
                point(px(x), px(100.)),
                Some(MouseButton::Left),
                Modifiers::none(),
            );
        }
        window.simulate_mouse_up(
            point(px(170.), px(100.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        window.run_until_parked();
        assert!(
            width(&mut window) > before,
            "{before:?} -> {:?}",
            width(&mut window)
        );
    }
}
