//! A board: a grid of cells things stand in ([`Board`], [`Piece`]), a line between the neighbours that are joined
//! ([`Join`]), what its cells say while something is being placed ([`Slot`]), and a shelf for what has no cell yet
//! ([`Shelf`]).
//!
//! What a piece is, what its marks mean and what a move does are the app's. The board tells it where the pointer takes
//! what was pressed and lets it go ([`Board::on_drag`]), a piece which way an arrow key would move it
//! ([`Piece::on_nudge`]), and the app gives the board again as it decided. It is not a
//! [`GridLayout`](crate::grid_layout::GridLayout), whose cards take any size and make room for each other: here one
//! thing stands in one cell.
//!
//! ```
//! use gpui::IntoElement;
//! use saseon::IconName;
//! use saseon::board::{Board, Cell, Join, Piece, PieceVariant};
//!
//! fn desk() -> impl IntoElement {
//!     Board::new("desk", 3, 1)
//!         .piece(Cell::new(0, 0), Piece::new("tower", "Tower").icon(IconName::Cpu))
//!         .piece(Cell::new(1, 0), Piece::new("laptop", "Laptop").with_variant(PieceVariant::Accent))
//!         .join(Join::right(Cell::new(0, 0)).words("2 ms"))
//! }
//! # let _ = desk;
//! ```

mod join;
mod piece;
mod shelf;
mod slot;

use std::rc::Rc;

use gpui::{
    App, Bounds, CursorStyle, Div, ElementId, Entity, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, Point, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, canvas, div, prelude::FluentBuilder as _, px, relative,
};

use crate::styled::{Side, ThemeStyled as _};
use crate::theme::{ActiveTheme as _, Fill, Tone};

pub use join::Join;
pub use piece::{Piece, PieceVariant};
pub use shelf::Shelf;
pub use slot::Slot;

/// A cell is four to three.
const CELL_ASPECT: f32 = 4. / 3.;
/// A piece stands in its cell with these margins, as shares of the cell's width: the same on both sides, and what is
/// left under it holds its stand or its commands.
const MARGIN_SIDE: f32 = 0.11;
const MARGIN_TOP: f32 = 0.105;
const MARGIN_BOTTOM: f32 = 0.195;
/// The board's line, which its cells stand inside of.
const LINE: f32 = 1.;

/// A cell of a [`Board`]: its column from the left and its row from the top, both from 0.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Cell {
    column: u16,
    row: u16,
}

impl Cell {
    /// The cell in `column` and `row`, both from 0.
    pub const fn new(column: u16, row: u16) -> Self {
        Self { column, row }
    }

    /// Its column, from 0 at the left.
    pub const fn column(self) -> u16 {
        self.column
    }

    /// Its row, from 0 at the top.
    pub const fn row(self) -> u16 {
        self.row
    }
}

/// What the pointer does with what was pressed, on the board or on a [`Shelf`] beside it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum BoardDrag {
    /// It moved with its button down, and is over this cell, or off the board.
    Over(Option<Cell>),
    /// It was let go over this cell, or off the board.
    Dropped(Option<Cell>),
    /// The press ended unheard: the pointer left the window, or came back to it with its button up.
    Cancelled,
}

type OnDrag = Rc<dyn Fn(&BoardDrag, &mut Window, &mut App)>;

/// A grid of cells, four to three, with dashed lines between them and a cross where they meet. [`Piece`]s stand in the
/// cells, a [`Join`] runs between two neighbours, and while something is being placed a [`Slot`] over each cell says
/// whether it can go there. It is as wide as the room it is given, and as tall as its cells make it.
#[derive(IntoElement)]
pub struct Board {
    id: ElementId,
    grid: Grid,
    name: Option<SharedString>,
    pieces: Vec<(Cell, Piece)>,
    joins: Vec<Join>,
    slots: Vec<(Cell, Slot)>,
    on_drag: Option<OnDrag>,
}

impl Board {
    /// An empty board of `columns` by `rows` cells, with a stable id.
    pub fn new(id: impl Into<ElementId>, columns: u16, rows: u16) -> Self {
        Self {
            id: id.into(),
            grid: Grid { columns, rows },
            name: None,
            pieces: Vec::new(),
            joins: Vec::new(),
            slots: Vec::new(),
            on_drag: None,
        }
    }

    /// The name assistive technology says for the board, which it reads as a group.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Stands `piece` in `cell`. Two may share a cell while one of them is moved over the other.
    #[must_use]
    pub fn piece(mut self, cell: Cell, piece: Piece) -> Self {
        self.pieces.push((cell, piece));
        self
    }

    /// Stands each piece in its cell.
    #[must_use]
    pub fn pieces(mut self, pieces: impl IntoIterator<Item = (Cell, Piece)>) -> Self {
        self.pieces.extend(pieces);
        self
    }

    /// Draws `join` between two neighbours, under the pieces.
    #[must_use]
    pub fn join(mut self, join: Join) -> Self {
        self.joins.push(join);
        self
    }

    /// Draws each join.
    #[must_use]
    pub fn joins(mut self, joins: impl IntoIterator<Item = Join>) -> Self {
        self.joins.extend(joins);
        self
    }

    /// Covers `cell` with `slot`, over the piece in it.
    #[must_use]
    pub fn slot(mut self, cell: Cell, slot: Slot) -> Self {
        self.slots.push((cell, slot));
        self
    }

    /// Covers each cell with its slot.
    #[must_use]
    pub fn slots(mut self, slots: impl IntoIterator<Item = (Cell, Slot)>) -> Self {
        self.slots.extend(slots);
        self
    }

    /// Tells `drag` where the pointer goes with its button down, wherever in the window it was pressed, and where it is
    /// let go: a piece of the board and one of a shelf beside it are dragged the same way. The app keeps what is dragged
    /// (a piece says it was pressed with [`Piece::on_lift`]) and passes the rest by. The board hears it before what lies
    /// under the pointer, so `App::stop_propagation` in `drag` keeps a drop from pressing a control there.
    #[must_use]
    pub fn on_drag(mut self, drag: impl Fn(&BoardDrag, &mut Window, &mut App) + 'static) -> Self {
        self.on_drag = Some(Rc::new(drag));
        self
    }
}

impl RenderOnce for Board {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            grid,
            name,
            mut pieces,
            joins,
            slots,
            on_drag,
        } = self;
        let lifted = pieces.iter().any(|(_, piece)| piece.is_lifted());
        // What is drawn later lies on top: the piece in the hand goes over the one whose cell it is in.
        pieces.sort_by_key(|(_, piece)| piece.is_lifted());
        // A join down starts under what its upper piece stands on.
        let joins: Vec<(Join, f32)> = joins
            .into_iter()
            .map(|join| {
                let upper = pieces.iter().find(|(cell, _)| *cell == join.from());
                (join, upper.map_or(0., |(_, piece)| piece.drop()))
            })
            .collect();
        let words = joins
            .iter()
            .filter_map(|(join, drop)| join.words_over(&id, grid, *drop, &theme))
            .collect::<Vec<_>>();
        let follows = on_drag.map(|on_drag| {
            let held =
                window.use_keyed_state(ElementId::Name(format!("{id}-held").into()), cx, |_, _| {
                    false
                });
            follow_pointer(grid, held, on_drag, lifted)
        });
        let selector = id.to_string();
        div()
            .id(id)
            .debug_selector(move || selector)
            .when_some(name, |board, name| board.role(Role::Group).aria_label(name))
            .relative()
            .grid()
            .grid_cols(grid.columns)
            .grid_rows(grid.rows)
            .w_full()
            .aspect_ratio(CELL_ASPECT * f32::from(grid.columns) / f32::from(grid.rows))
            .fill(Fill::Panel2, &theme)
            .rule(Side::Around, Tone::Hair, &theme)
            .child(join::lines(grid, joins, &theme))
            .children(follows)
            .children(words)
            .children(
                pieces
                    .into_iter()
                    .map(|(cell, piece)| in_cell(cell).child(piece)),
            )
            // Over the pieces, so a taken cell's hatching lies on what stands in it.
            .children(
                slots
                    .into_iter()
                    .map(|(cell, slot)| in_cell(cell).child(slot)),
            )
    }
}

/// The box in the grid a piece stands in, which a slot covers.
fn in_cell(cell: Cell) -> Div {
    let line = |index: u16| i16::try_from(index).map_or(i16::MAX, |index| index + 1);
    div()
        .relative()
        .col_start(line(cell.column))
        .row_start(line(cell.row))
        .mx(relative(MARGIN_SIDE))
        .mt(relative(MARGIN_TOP))
        .mb(relative(MARGIN_BOTTOM))
}

/// How many cells a board has each way.
#[derive(Clone, Copy)]
struct Grid {
    columns: u16,
    rows: u16,
}

impl Grid {
    /// The cell `position` is in, on a board drawn in `board`: the whole of it, the room between the pieces too.
    fn cell_at(self, board: Bounds<Pixels>, position: Point<Pixels>) -> Option<Cell> {
        if !board.contains(&position) {
            return None;
        }
        let offset = position - board.origin;
        let index = |along: Pixels, length: Pixels, count: u16| {
            // On the board, so it is from 0 to the count; its far edge belongs to the last cell.
            ((along / length * f32::from(count)) as u16).min(count.saturating_sub(1))
        };
        Some(Cell::new(
            index(offset.x, board.size.width, self.columns),
            index(offset.y, board.size.height, self.rows),
        ))
    }
}

/// Hears the pointer for as long as this frame stands. The listeners are the window's, so a release off the board ends
/// the drag too. `held` keeps, from frame to frame, whether a press in the window is still down.
fn follow_pointer(
    grid: Grid,
    held: Entity<bool>,
    on_drag: OnDrag,
    lifted: bool,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |inner, (), window, _| {
            if lifted {
                window.set_window_cursor_style(CursorStyle::ClosedHand);
            }
            let board = inner.dilate(px(LINE));
            let clip = window.content_mask().bounds;
            let at = move |position: Point<Pixels>| {
                clip.contains(&position)
                    .then(|| grid.cell_at(board, position))
                    .flatten()
            };
            let pressed = held.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase.capture() && event.button == MouseButton::Left {
                    pressed.update(cx, |held, _| *held = true);
                }
            });
            // Ends the press, and says whether there was one.
            let let_go =
                |held: &Entity<bool>, cx: &mut App| held.update(cx, |held, _| std::mem::take(held));
            let (moving, drag) = (held.clone(), on_drag.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.capture() {
                    return;
                }
                if event.pressed_button == Some(MouseButton::Left) {
                    if *moving.read(cx) {
                        drag(&BoardDrag::Over(at(event.position)), window, cx);
                    }
                } else if let_go(&moving, cx) {
                    drag(&BoardDrag::Cancelled, window, cx);
                }
            });
            let (released, drop) = (held.clone(), on_drag.clone());
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase.capture() && event.button == MouseButton::Left && let_go(&released, cx) {
                    drop(&BoardDrag::Dropped(at(event.position)), window, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
                if phase.capture() && let_go(&held, cx) {
                    on_drag(&BoardDrag::Cancelled, window, cx);
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests;
