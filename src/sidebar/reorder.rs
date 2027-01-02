//! While a row is dragged, one target lies over its whole menu. From the row under the pointer it goes up to
//! the sibling of the dragged row, and takes that sibling and the rows it shows as one group. One [`Landing`]
//! places the insertion line and dispatches the drop, so nothing lands where no line stands. Edge scrolling
//! lives as long as the drag, including when the source row has scrolled out of the list.

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use gpui::{
    Anchor, App, AppContext as _, Bounds, Context, Div, ElementId, Entity, EntityId,
    InteractiveElement as _, IntoElement, ListState, ParentElement as _, Pixels, Render,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, anchored, canvas,
    div, point, px,
};
use gpui_base::{AutoScroll, TestSupportExt as _};

use crate::draw::Stroke;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, unit};

pub(super) type Move = Rc<dyn Fn(&ElementId, bool, &mut Window, &mut App)>;

/// Where a menu stands in its window, for the preview of a row that is carried over it.
pub(super) type Area = Rc<Cell<Bounds<Pixels>>>;

/// The row that is carried. It stays in its menu and under its parent.
pub(super) struct Drag {
    pub(super) menu: EntityId,
    pub(super) parent: Option<ElementId>,
    pub(super) source: ElementId,
    /// A hint only. Rows may have moved since the press or the last frame.
    pub(super) index: Cell<usize>,
    edge: OnceCell<Entity<Edge>>,
}

/// What a release at the pointer does.
pub(super) struct Landing {
    /// What the sibling the row lands beside does with it.
    pub(super) moved: Move,
    /// Past the last row the sibling shows, or else before the sibling.
    pub(super) after: bool,
    /// The insertion line, at that end of the sibling's group.
    pub(super) line: Bounds<Pixels>,
}

/// How thick the insertion line is.
pub(super) const LINE: Pixels = px(Stroke::Mark.px());

struct Visible {
    index: usize,
    bounds: Bounds<Pixels>,
    moved: Option<Move>,
}

/// Where the rows of a menu stand in the frame it last drew, from the top. A row out of view is not among them.
#[derive(Default)]
pub(super) struct Drawn(RefCell<Vec<Visible>>);

impl Drawn {
    /// Notes a row as it is laid out, each after the ones above it. A list that lays its rows out once more in
    /// the same frame starts over.
    pub(super) fn note(
        &self,
        index: usize,
        bounds: Bounds<Pixels>,
        moved: Option<Move>,
        window: &Window,
    ) {
        let mut rows = self.0.borrow_mut();
        if rows.last().is_some_and(|last| last.index >= index) {
            rows.clear();
        }
        if bounds.intersects(&window.content_mask().bounds) {
            rows.push(Visible {
                index,
                bounds,
                moved,
            });
        }
    }

    /// The row at the height `y`, to which the space above it belongs. Under them all it is the last one.
    pub(super) fn at(&self, y: Pixels) -> Option<(usize, Bounds<Pixels>)> {
        let rows = self.0.borrow();
        rows.iter()
            .find(|row| y < row.bounds.bottom())
            .or(rows.last())
            .map(|row| (row.index, row.bounds))
    }

    fn find<T>(&self, index: usize, read: impl FnOnce(&Visible) -> T) -> Option<T> {
        let rows = self.0.borrow();
        let at = rows.binary_search_by_key(&index, |row| row.index).ok()?;
        Some(read(&rows[at]))
    }

    /// Where `row` stands, if it is in view.
    pub(super) fn get(&self, row: usize) -> Option<Bounds<Pixels>> {
        self.find(row, |row| row.bounds)
    }

    /// Reuse the callback drawn this frame, including its absence. Only an offscreen row needs building.
    pub(super) fn callback(
        &self,
        row: usize,
        build: impl FnOnce() -> Option<Move>,
    ) -> Option<Move> {
        self.find(row, |row| row.moved.clone())
            .unwrap_or_else(build)
    }

    /// The top of a line between `row` and the one above it: halfway from one to the other, or inside the only
    /// one of the two in view.
    pub(super) fn seam(&self, row: usize) -> Option<Pixels> {
        let above = row.checked_sub(1).and_then(|above| self.get(above));
        match (above, self.get(row)) {
            (Some(above), Some(below)) => Some((above.bottom() + below.top() - LINE) / 2.),
            (Some(above), None) => Some(above.bottom() - LINE),
            (None, below) => below.map(|below| below.top()),
        }
    }
}

/// The name of the carried row. It stands beside the menu, so the rows and the line between them can be read.
struct Preview {
    label: SharedString,
    menu: Area,
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let pointer = window.mouse_position();
        let mut host = self.menu.get();
        // Away from the menu there is nothing to keep clear, and it goes with the pointer.
        if pointer.x < host.left() || pointer.x > host.right() {
            host.origin.x = pointer.x;
            host.size.width = px(0.);
        }
        host.origin.y = pointer.y;
        host.size.height = px(0.);
        anchored()
            .anchor(Anchor::LeftCenter)
            .attach(host, Anchor::RightCenter)
            .offset(point(px(Space::Near.px()), px(0.)))
            .child(
                div()
                    .id("sidebar-drag-preview")
                    .debug_selector(|| "sidebar-drag-preview".to_owned())
                    .flex()
                    .max_w(super::DEFAULT_WIDTH)
                    .px(unit(8.))
                    .py(unit(4.))
                    .step(Step::Body)
                    .bg(theme.panel())
                    .text_color(theme.ink())
                    .rounded(crate::draw::Radius::Key)
                    .border_1()
                    .border_color(theme.ring())
                    .child(div().min_w_0().truncate().child(self.label.clone()))
                    .test_support(),
            )
    }
}

/// Lets `line` be carried. What takes it is the [`target`] of its menu.
pub(super) fn attach(
    line: Stateful<Div>,
    menu: EntityId,
    area: Area,
    parent: Option<ElementId>,
    source: ElementId,
    index: usize,
    label: SharedString,
) -> Stateful<Div> {
    let drag = Drag {
        menu,
        parent,
        source,
        index: Cell::new(index),
        edge: OnceCell::new(),
    };
    line.on_drag(drag, move |_, _, _, cx| {
        let (label, menu) = (label.clone(), area.clone());
        cx.new(|_| Preview { label, menu })
    })
}

/// The one target of a menu, over all its rows. A target of a row's own would keep the drag from the group
/// around it, since GPUI ends a drag at the first target under the pointer, even at one that turns it down.
pub(super) fn target(
    area: Area,
    landing: impl Fn(&Drag, &Window, &App) -> Option<Landing> + 'static,
) -> impl IntoElement {
    let landing = Rc::new(landing);
    let (allowed, shown) = (landing.clone(), landing.clone());
    let line: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
    let painted = line.clone();
    div()
        .absolute()
        .inset_0()
        .can_drop(move |data, window, cx| {
            data.downcast_ref::<Drag>()
                .is_some_and(|drag| allowed(drag, window, cx).is_some())
        })
        // GPUI asks for this style as it paints the target, under a pointer nothing else covers. The rows are
        // laid out by then, so the line is at the place they have in this frame, also after a scroll.
        .drag_over::<Drag>(move |style, drag, window, cx| {
            line.set(shown(drag, window, cx).map(|landing| landing.line));
            style
        })
        .on_drop(move |drag: &Drag, window, cx| {
            if let Some(Landing { moved, after, .. }) = landing(drag, window, cx) {
                moved(&drag.source, after, window, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _, _| area.set(bounds),
                move |_, (), window, cx| {
                    if let Some(mut line) = painted.take() {
                        // A row that is cut off at the edge of the view still shows its line there.
                        let view = window.content_mask().bounds;
                        line.origin.y = line.origin.y.min(view.bottom() - LINE).max(view.top());
                        window.paint_quad(gpui::fill(line, cx.theme().ring()));
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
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
            .filter(|drag| drag.menu == menu)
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

#[cfg(test)]
mod tests;
