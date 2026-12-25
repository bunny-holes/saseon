//! The examples of the board, its pieces and its shelf.

use gpui::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div, px,
};
use saseon::board::{Board, BoardDrag, Cell, Join, Piece, PieceVariant, Shelf, Slot};
use saseon::button::{Button, ButtonVariants as _};
use saseon::component::Size;
use saseon::draw::{empty_ring, live_ring};
use saseon::icon::IconName;
use saseon::{ActiveTheme as _, Placement, Selectable as _, Sizable as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["board", "placing", "shelf"];

/// The keys the page lists, each with what it does by the name of its words.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus"),
    ("← → ↑ ↓", "move_piece"),
    ("Return", "press"),
];

const COLUMNS: u16 = 4;
const ROWS: u16 = 2;
const WIDTH: f32 = 520.;

/// A board whose pieces go where they are taken: what the app behind a board keeps.
struct Desk {
    /// Each piece by its name and where it stands. The first is the one the others stand round, and stays.
    pieces: Vec<(&'static str, Cell)>,
    chosen: usize,
    /// The piece the pointer has, and the cell it is over.
    held: Option<(usize, Cell)>,
    /// Whether a piece is still to be put in a cell.
    placing: bool,
}

impl Desk {
    fn new(placing: bool) -> Self {
        Self {
            pieces: vec![
                ("studio", Cell::new(1, 0)),
                ("tower", Cell::new(2, 0)),
                ("laptop", Cell::new(1, 1)),
            ],
            chosen: 1,
            held: None,
            placing,
        }
    }

    /// Puts the piece in `to`, unless another stands there.
    fn put(&mut self, piece: usize, to: Cell) {
        if !self.pieces.iter().any(|(_, cell)| *cell == to) {
            self.pieces[piece].1 = to;
        }
    }

    fn dragged(&mut self, drag: BoardDrag) {
        match (drag, self.held) {
            (BoardDrag::Over(Some(cell)), Some((piece, _))) => self.held = Some((piece, cell)),
            (BoardDrag::Dropped(cell), Some((piece, last))) => {
                self.held = None;
                self.put(piece, cell.unwrap_or(last));
            }
            (BoardDrag::Cancelled, _) => self.held = None,
            _ => {}
        }
    }

    fn nudged(&mut self, piece: usize, toward: Placement) {
        let at = self.pieces[piece].1;
        let (column, row) = match toward {
            Placement::Left => (at.column().checked_sub(1), Some(at.row())),
            Placement::Right => (Some(at.column() + 1), Some(at.row())),
            Placement::Top => (Some(at.column()), at.row().checked_sub(1)),
            Placement::Bottom => (Some(at.column()), Some(at.row() + 1)),
        };
        if let (Some(column), Some(row)) = (column, row)
            && column < COLUMNS
            && row < ROWS
        {
            self.put(piece, Cell::new(column, row));
        }
        self.chosen = piece;
    }

    /// A join between every two pieces that stand side by side, or one under the other.
    fn joins(&self) -> Vec<Join> {
        let stands = |cell| self.pieces.iter().any(|(_, at)| *at == cell);
        self.pieces
            .iter()
            .flat_map(|&(_, at)| {
                let right = Cell::new(at.column() + 1, at.row());
                let below = Cell::new(at.column(), at.row() + 1);
                [
                    stands(right).then(|| Join::right(at).words("2 ms")),
                    stands(below).then(|| Join::below(at).live(false)),
                ]
            })
            .flatten()
            .collect()
    }
}

impl Render for Desk {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pieces: Vec<(Cell, Piece)> = self
            .pieces
            .iter()
            .enumerate()
            .map(|(index, &(name, at))| {
                let held = self.held.filter(|(piece, _)| *piece == index);
                let piece = Piece::new(name, name)
                    .icon(if index == 2 {
                        IconName::Windows
                    } else {
                        IconName::Mac
                    })
                    .with_variant(match index {
                        0 => PieceVariant::Accent,
                        1 => PieceVariant::Default,
                        _ => PieceVariant::Offline,
                    })
                    .stand(true)
                    .selected(index == self.chosen && !self.placing)
                    .on_click(cx.listener(move |desk, _, _, cx| {
                        desk.chosen = index;
                        cx.notify();
                    }));
                let piece = if index == 0 {
                    piece
                } else {
                    piece
                        .lifted(held.is_some())
                        .on_lift(cx.listener(move |desk, _, _, cx| {
                            desk.chosen = index;
                            desk.held = Some((index, desk.pieces[index].1));
                            cx.notify();
                        }))
                        .on_nudge(cx.listener(move |desk, side: &Placement, _, cx| {
                            desk.nudged(index, *side);
                            cx.notify();
                        }))
                };
                (held.map_or(at, |(_, over)| over), piece)
            })
            .collect();
        let slots: Vec<(Cell, Slot)> = (0..ROWS)
            .flat_map(|row| (0..COLUMNS).map(move |column| Cell::new(column, row)))
            .filter(|_| self.placing)
            .map(|cell| {
                let id = format!("slot-{}-{}", cell.column(), cell.row());
                let slot = match self.pieces.iter().find(|(_, at)| *at == cell) {
                    Some((name, _)) => Slot::taken(id, format!("Taken by {name}")),
                    None => Slot::free(id, "Put pi here").on_click(cx.listener(
                        move |desk, _, _, cx| {
                            desk.pieces.push(("pi", cell));
                            desk.placing = false;
                            desk.chosen = 3;
                            cx.notify();
                        },
                    )),
                };
                (cell, slot)
            })
            .collect();
        div().w(px(WIDTH)).child(
            Board::new("desk", COLUMNS, ROWS)
                .accessibility_label("Desk")
                .joins(self.joins())
                .pieces(pieces)
                .slots(slots)
                .on_drag(cx.listener(|desk, drag, _, cx| {
                    desk.dragged(*drag);
                    cx.notify();
                })),
        )
    }
}

/// The board and what stands on it, made the first time it is drawn.
pub(super) fn prepare(example: &str, demo: &mut Demo, _: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_none() && example != "shelf" {
        let placing = example == "placing";
        demo.held = Some(cx.new(|_| Desk::new(placing)).into_any());
    }
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    if example == "shelf" {
        return shelf(cx).into_any_element();
    }
    match demo.held.clone().map(gpui::AnyEntity::downcast::<Desk>) {
        Some(Ok(desk)) => desk.into_any_element(),
        _ => div().into_any_element(),
    }
}

fn shelf(cx: &Context<Demo>) -> impl IntoElement {
    let muted = cx.theme().muted();
    let command = |id: &'static str, icon, name: &'static str| {
        Button::icon_only(id, icon, name)
            .ghost()
            .with_size(Size::Small)
            .on_click(|_, _, _| {})
    };
    div().w(px(WIDTH)).child(
        Shelf::new("shelf", COLUMNS)
            .accessibility_label("Found nearby")
            .accessibility_description("1 waiting")
            .piece(
                Piece::new("pi", "pi")
                    .icon(IconName::Cpu)
                    .with_variant(PieceVariant::New)
                    .action(command("ignore-pi", IconName::Close, "Ignore pi"))
                    .action(command("place-pi", IconName::ArrowUp, "Place pi")),
            )
            .piece(
                Piece::new("kiosk", "kiosk")
                    .icon(IconName::Windows)
                    .with_variant(PieceVariant::Aside)
                    .mark(empty_ring(14., muted))
                    .action(command("restore-kiosk", IconName::Undo, "Restore kiosk")),
            )
            .piece(
                Piece::new("tablet", "tablet")
                    .icon(IconName::Mac)
                    .with_variant(PieceVariant::Aside)
                    .mark(live_ring(14., muted))
                    .action(command("undo-tablet", IconName::Undo, "Take tablet back")),
            ),
    )
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};
    use saseon::test::a11y_tree;

    use super::super::Part;
    use super::super::tests::open;

    /// What the tree says of the piece `name`, and its cell by where it is drawn.
    fn column_of(window: &mut VisualTestContext, name: &'static str) -> i32 {
        let board = window.debug_bounds("desk").expect("the board is drawn");
        let piece = window.debug_bounds(name).expect("the piece is drawn");
        (f32::from(piece.center().x - board.left()) / (super::WIDTH / 4.)) as i32
    }

    #[gpui::test]
    fn the_arrows_move_the_focused_piece_and_a_taken_cell_stops_it(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Board, "board");

        // The one that stays has the first stop, then the tower.
        window.simulate_keystrokes("tab tab right");
        assert_eq!(column_of(&mut window, "tower"), 3);
        window.simulate_keystrokes("left left");
        assert_eq!(
            column_of(&mut window, "tower"),
            2,
            "the studio stands in the way"
        );
    }

    #[gpui::test]
    fn a_free_cell_takes_what_is_placed(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Board, "placing");
        assert!(window.debug_bounds("pi").is_none());

        let free = window.debug_bounds("slot-0-0").expect("A1 is free");
        window.simulate_click(free.center(), gpui::Modifiers::none());

        assert_eq!(column_of(&mut window, "pi"), 0);
        assert!(
            !a11y_tree(&mut window).contains("Taken by"),
            "with the piece in its cell the slots go"
        );
    }
}
