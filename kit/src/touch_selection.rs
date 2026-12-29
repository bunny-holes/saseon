// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/touch_selection/handle.rs.
// Changed by saseon: the design layer gives the colour; the handles do not tell where they were painted, which only
// Kit's window text selection asks. Wrote the docs again.

//! The handles a finger drags at the ends of what it chose in an input: GPUI Kit's `SelectionHandles`, on the behaviour
//! layer's touch selection.

use std::rc::Rc;

use gpui::{
    App, Bounds, Hitbox, HitboxBehavior, Hsla, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, RenderOnce, Styled as _, TouchDragEvent,
    TouchPhase, Window, canvas, deferred,
};
use gpui_base::{SelectionEdge, TouchHandle, TouchSelectionSnapshot};

/// Reads the touch selection as it is laid out when the handles are painted.
type Source = Rc<dyn Fn(&App) -> Option<TouchSelectionSnapshot>>;
/// Hears which end the finger drags, from where it takes it to where it lets it go.
type OnDrag = Rc<dyn Fn(SelectionEdge, TouchPhase, Point<Pixels>, &mut App)>;

/// A handle at each end of an input's touch selection. They float over the input, as their knobs reach past its edge,
/// where its own clip would cut them.
///
/// They read where the ends are as they are painted, after the input was, so they stand on the text as it is now while
/// it scrolls. A handle takes the drag that begins on it before the window can scroll by it, and a tap on it does not
/// reach the text under it. A mouse drags it too, which is how it is tried without a touch screen.
#[derive(IntoElement)]
pub struct SelectionHandles {
    source: Source,
    on_drag: OnDrag,
    color: Hsla,
}

/// One handle, laid out for this frame.
struct LaidOut {
    edge: SelectionEdge,
    caret: Bounds<Pixels>,
    hitbox: Hitbox,
}

impl SelectionHandles {
    /// The handles, in `color`, of the selection `source` reads, each telling `on_drag` how it is dragged.
    pub fn new(
        color: Hsla,
        source: impl Fn(&App) -> Option<TouchSelectionSnapshot> + 'static,
        on_drag: impl Fn(SelectionEdge, TouchPhase, Point<Pixels>, &mut App) + 'static,
    ) -> Self {
        Self {
            source: Rc::new(source),
            on_drag: Rc::new(on_drag),
            color,
        }
    }

    /// A handle for each end that is in view of a selection that is not empty.
    fn layout(source: &Source, window: &mut Window, cx: &App) -> Vec<LaidOut> {
        let Some(selection) = source(cx).filter(|selection| !selection.is_empty()) else {
            return Vec::new();
        };
        let inside = Bounds::new(Point::default(), window.viewport_size());
        [SelectionEdge::Start, SelectionEdge::End]
            .into_iter()
            .filter(|edge| {
                selection.is_edge_visible(*edge) && inside.contains(&selection.edge(*edge).origin)
            })
            .map(|edge| {
                let caret = selection.edge(edge);
                LaidOut {
                    edge,
                    caret,
                    hitbox: window.insert_hitbox(
                        TouchHandle::hit_bounds(edge, caret),
                        HitboxBehavior::BlockMouse,
                    ),
                }
            })
            .collect()
    }

    /// A drag begins on the handle under the finger or the pointer. What follows goes to the end being dragged, so it
    /// keeps coming even when that handle is not laid out for a frame.
    fn listen(handles: &[LaidOut], source: &Source, on_drag: &OnDrag, window: &mut Window) {
        for handle in handles {
            let edge = handle.edge;
            // The touch offers its drag at once, before it can be a tap, a long press or a scroll.
            window.on_mouse_event({
                let (hitbox, on_drag) = (handle.hitbox.clone(), on_drag.clone());
                move |event: &TouchDragEvent, phase, window, cx| {
                    if !phase.bubble()
                        || event.phase != TouchPhase::Started
                        || window.default_prevented()
                        || !hitbox.is_hovered(window)
                    {
                        return;
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    on_drag(edge, TouchPhase::Started, event.position, cx);
                }
            });
            window.on_mouse_event({
                let (hitbox, on_drag) = (handle.hitbox.clone(), on_drag.clone());
                move |event: &MouseDownEvent, phase, window, cx| {
                    if !phase.bubble()
                        || event.button != MouseButton::Left
                        || !hitbox.is_hovered(window)
                    {
                        return;
                    }
                    cx.stop_propagation();
                    on_drag(edge, TouchPhase::Started, event.position, cx);
                }
            });
        }

        // Read as each event comes: the drag may have begun after this frame was painted.
        let dragged = {
            let source = source.clone();
            move |cx: &App| source(cx).and_then(|selection| selection.dragging())
        };
        window.on_mouse_event({
            let (on_drag, dragged) = (on_drag.clone(), dragged.clone());
            move |event: &TouchDragEvent, phase, _, cx| {
                if !phase.bubble() || event.phase == TouchPhase::Started {
                    return;
                }
                if let Some(edge) = dragged(cx) {
                    cx.stop_propagation();
                    on_drag(edge, event.phase, event.position, cx);
                }
            }
        });
        window.on_mouse_event({
            let (on_drag, dragged) = (on_drag.clone(), dragged.clone());
            move |event: &MouseMoveEvent, phase, _, cx| {
                if !phase.bubble() || event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                if let Some(edge) = dragged(cx) {
                    on_drag(edge, TouchPhase::Moved, event.position, cx);
                }
            }
        });
        window.on_mouse_event({
            let on_drag = on_drag.clone();
            move |event: &MouseUpEvent, phase, _, cx| {
                if !phase.bubble() || event.button != MouseButton::Left {
                    return;
                }
                if let Some(edge) = dragged(cx) {
                    on_drag(edge, TouchPhase::Ended, event.position, cx);
                }
            }
        });
    }
}

impl RenderOnce for SelectionHandles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            source,
            on_drag,
            color,
        } = self;
        let laid_out = source.clone();
        deferred(
            canvas(
                move |_, window, cx| Self::layout(&laid_out, window, cx),
                move |_, handles, window, _| {
                    for handle in &handles {
                        TouchHandle::paint(handle.edge, handle.caret, color, window);
                    }
                    Self::listen(&handles, &source, &on_drag, window);
                },
            )
            .absolute()
            .size_0(),
        )
        .with_priority(gpui_base::POPUP_PRIORITY)
    }
}
