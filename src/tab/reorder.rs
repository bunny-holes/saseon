//! Each half of a tab is a drop target. The same bounds place the insertion line and
//! dispatch the drop, including after scrolling the strip or changing its direction.

use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext as _, Axis, Context, ElementId, EntityId, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, px, relative,
};
use gpui_base::{LayoutDirection, Tab};

use crate::draw::Stroke;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Fill};

pub(super) type MoveTab = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

pub(super) struct Reorder {
    bar: EntityId,
    axis: Axis,
    rtl: bool,
    count: usize,
    callback: MoveTab,
}

struct Drag {
    bar: EntityId,
    from: usize,
}

struct Preview(SharedString);

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(12.))
            .py(px(6.))
            .step(Step::Body)
            .fill(Fill::Panel, cx.theme())
            .rounded(crate::draw::Radius::Key)
            .border_1()
            .border_color(cx.theme().ink())
            .child(self.0.clone())
    }
}

impl Reorder {
    pub(super) fn new(
        id: ElementId,
        axis: Axis,
        count: usize,
        callback: MoveTab,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        // An element id is only unique within a view. Scope the drag to this rendered bar.
        let bar = window
            .use_keyed_state((id, "reorder"), cx, |_, _| ())
            .entity_id();
        Self {
            bar,
            axis,
            rtl: LayoutDirection::global(cx).is_rtl(),
            count,
            callback,
        }
    }

    pub(super) fn attach(&self, tab: Tab, at: usize, label: SharedString) -> (Tab, AnyElement) {
        let drag = Drag {
            bar: self.bar,
            from: at,
        };
        // The base tab owns the initial press, including when it is inside a context menu.
        let tab = tab.on_drag(drag, move |_, _, _, cx| cx.new(|_| Preview(label.clone())));
        let targets = div()
            .absolute()
            .inset_0()
            .children([self.half(at, false), self.half(at, true)]);
        (tab, targets.into_any_element())
    }

    fn half(&self, at: usize, after: bool) -> impl IntoElement + use<> {
        let bar = self.bar;
        let count = self.count;
        let callback = Rc::clone(&self.callback);
        let axis = self.axis;
        let end = after ^ (axis == Axis::Horizontal && self.rtl);
        let half = div().absolute();
        let half = match (axis, end) {
            (Axis::Horizontal, false) => half.left_0().top_0().h_full().w(relative(0.5)),
            (Axis::Horizontal, true) => half.right_0().top_0().h_full().w(relative(0.5)),
            (Axis::Vertical, false) => half.top_0().left_0().w_full().h(relative(0.5)),
            (Axis::Vertical, true) => half.bottom_0().left_0().w_full().h(relative(0.5)),
        };
        half.can_drop(move |payload, _, _| {
            payload
                .downcast_ref::<Drag>()
                .is_some_and(|drag| drag.bar == bar && drag.from < count)
        })
        .drag_over::<Drag>(move |style, drag, _, cx| {
            if drag.bar != bar || drag.from >= count {
                return style;
            }
            let stroke = px(Stroke::Mark.px());
            match (axis, end) {
                (Axis::Horizontal, false) => style.border_l(stroke),
                (Axis::Horizontal, true) => style.border_r(stroke),
                (Axis::Vertical, false) => style.border_t(stroke),
                (Axis::Vertical, true) => style.border_b(stroke),
            }
            .border_color(cx.theme().ring())
        })
        .on_drop(move |drag: &Drag, window, cx| {
            let slot = at + usize::from(after);
            let to = slot - usize::from(drag.from < slot);
            if to != drag.from {
                callback(drag.from, to, window, cx);
            }
        })
    }
}
