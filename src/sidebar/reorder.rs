//! Drop targets are local to a menu and a parent. Edge scrolling lives as long
//! as the drag, including when the source row has scrolled out of the list.

use std::{cell::OnceCell, rc::Rc};

use gpui::{
    App, AppContext as _, Context, Div, ElementId, Entity, EntityId, InteractiveElement as _,
    IntoElement, ListState, ParentElement as _, Render, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, px, relative,
};
use gpui_base::AutoScroll;

use crate::draw::Stroke;
use crate::theme::ActiveTheme as _;

pub(super) type Move = Rc<dyn Fn(&ElementId, bool, &mut Window, &mut App)>;

struct Drag {
    scope: (EntityId, Option<ElementId>),
    source: ElementId,
    edge: OnceCell<Entity<Edge>>,
}

struct Preview(SharedString);

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.))
            .py(px(4.))
            .bg(cx.theme().panel())
            .text_color(cx.theme().ink())
            .border_1()
            .border_color(cx.theme().ring())
            .child(self.0.clone())
    }
}

pub(super) fn attach(
    line: Stateful<Div>,
    menu: EntityId,
    parent: Option<ElementId>,
    id: &ElementId,
    label: SharedString,
    moved: &Move,
    cx: &App,
) -> Stateful<Div> {
    let scope = (menu, parent);
    let drag = Drag {
        scope: scope.clone(),
        source: id.clone(),
        edge: OnceCell::new(),
    };
    let line = line.on_drag(drag, move |_, _, _, cx| cx.new(|_| Preview(label.clone())));
    if !cx.has_active_drag() {
        return line;
    }
    line.children([false, true].map(|after| {
        let scope = scope.clone();
        let id = id.clone();
        let moved = moved.clone();
        let target = div().absolute().left_0().right_0();
        let target = if after {
            target.top(relative(0.5)).bottom_0()
        } else {
            target.top_0().bottom(relative(0.5))
        };
        target
            .can_drop(move |data, _, _| {
                data.downcast_ref::<Drag>()
                    .is_some_and(|drag| drag.scope == scope && drag.source != id)
            })
            .drag_over::<Drag>(move |style, _, _, cx| {
                let width = px(Stroke::Mark.px());
                let style = style.border_color(cx.theme().ring());
                if after {
                    style.border_b(width)
                } else {
                    style.border_t(width)
                }
            })
            .on_drop(move |drag: &Drag, window, cx| moved(&drag.source, after, window, cx))
    }))
}

struct Edge {
    timer: AutoScroll,
    list: ListState,
}

pub(super) fn scroll(
    frame: Stateful<Div>,
    scroll: &ListState,
    menu: EntityId,
    owner: EntityId,
) -> Stateful<Div> {
    let scroll = scroll.clone();
    frame.on_drag_move::<Drag>(move |event, _, cx| {
        let Some(drag) = event
            .dragged_item()
            .downcast_ref::<Drag>()
            .filter(|d| d.scope.0 == menu)
        else {
            return;
        };
        let area = scroll.viewport_bounds();
        let position = event.event.position;
        let step = area
            .contains(&position)
            .then(|| AutoScroll::compute_delta(position.y, area))
            .flatten();
        if step.is_none() && drag.edge.get().is_none() {
            return;
        }
        let edge = drag.edge.get_or_init(|| {
            cx.new(|_| Edge {
                timer: AutoScroll::default(),
                list: scroll.clone(),
            })
        });
        edge.update(cx, |edge, cx| {
            edge.timer.set(step, cx, move |dy, edge, cx| {
                let before = -edge.list.scroll_px_offset_for_scrollbar().y;
                let distance = (before + dy)
                    .clamp(px(0.), edge.list.max_offset_for_scrollbar().y.max(px(0.)))
                    - before;
                if !cx.has_active_drag() || distance == px(0.) {
                    edge.timer.stop();
                    return;
                }
                edge.list.scroll_by(distance);
                App::notify(cx, owner);
            });
        });
    })
}
