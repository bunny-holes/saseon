//! The examples of the board, its pieces and its shelf.

use saseon::a11y::static_text;
use saseon::board::{Board, BoardDrag, BoardVariant, Cell, Join, Piece, PieceVariant, Shelf, Slot};
use saseon::button::{Button, ButtonVariants as _};
use saseon::component::Size;
use saseon::draw::{empty_ring, live_ring};
use saseon::icon::IconName;
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::text::Step;
use saseon::theme::Tone;
use saseon::{ActiveTheme as _, Placement, Selectable as _, Sizable as _};
use saseon::{
    AnyElement, AppContext as _, Bounds, Context, InteractiveElement as _, IntoElement,
    MouseMoveEvent, ParentElement as _, Pixels, Point, Render, Styled as _, Window, canvas, div,
    point, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 6] = [
    "board",
    "placing",
    "shelf",
    "dots",
    "dots-placing",
    "pointer",
];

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
    variant: BoardVariant,
    /// Each piece by its name and where it stands. The first is the one the others stand round, and stays.
    pieces: Vec<(&'static str, Cell)>,
    chosen: usize,
    /// The piece the pointer has, and the cell it is over.
    held: Option<(usize, Cell)>,
    /// Whether a piece is still to be put in a cell.
    placing: bool,
}

impl Desk {
    fn new(placing: bool, variant: BoardVariant) -> Self {
        Self {
            variant,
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
                    stands(right).then(|| Join::right(at).words("2 ms").live(!self.placing)),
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
                let icon = if index == 2 {
                    IconName::Windows
                } else {
                    IconName::Mac
                };
                let piece = Piece::new(name, name);
                // Cells this small have no room for an icon beside a name in dots.
                let piece = if self.variant == BoardVariant::Dots {
                    piece
                } else {
                    piece.icon(icon)
                };
                let piece = piece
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
        div().w_full().max_w(px(WIDTH)).child(
            Board::new("desk", COLUMNS, ROWS)
                .with_variant(self.variant)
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

/// Three screens side by side and a pointer that goes from one to the next: the one at the left is away, so there it
/// comes to a wall.
struct Crossing {
    /// The screen the pointer is on, and where on it, as shares of it.
    at: (usize, Point<f32>),
    /// Whether it was taken past the left of the one in the middle.
    stopped: bool,
    board: Bounds<Pixels>,
}

const SCREENS: [&str; 3] = ["attic", "studio", "tower"];

impl Crossing {
    fn new() -> Self {
        Self {
            at: (1, point(0., 0.8)),
            stopped: true,
            board: Bounds::new(point(px(0.), px(0.)), saseon::size(px(1.), px(1.))),
        }
    }

    /// Takes the pointer where the one of the window is, by where that is in its cell: a screen is 24 of its cell's 32
    /// steps wide, from the fourth, and 16 of 28 high, from the fifth.
    fn moved(&mut self, to: Point<Pixels>) {
        let from = to - self.board.origin;
        let along = (from.x / self.board.size.width).clamp(0., 0.999) * 3.;
        let down = (from.y / self.board.size.height).clamp(0., 1.);
        let y = ((down * 28. - 5.) / 16.).clamp(0., 1.);
        self.stopped = along < 1. + 4. / 32.;
        if self.stopped {
            self.at = (1, point(0., y));
            return;
        }
        let screen = along as usize;
        let x = ((along.fract() * 32. - 4.) / 24.).clamp(0., 1.);
        self.at = (screen, point(x, y));
    }
}

impl Render for Crossing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let (on, at) = self.at;
        let pieces = SCREENS.into_iter().enumerate().map(|(index, name)| {
            let piece = Piece::new(name, name)
                .stand(true)
                .with_variant(match index {
                    0 => PieceVariant::Offline,
                    1 => PieceVariant::Accent,
                    _ => PieceVariant::Default,
                });
            let piece = if index == on {
                piece.pointer(at)
            } else {
                piece
            };
            let piece = if index == 1 && self.stopped {
                piece.wall(Placement::Left)
            } else {
                piece
            };
            (Cell::new(index as u16, 0), piece)
        });
        let (what, said) = if self.stopped {
            ("No way through", "attic is away".to_owned())
        } else {
            ("Pointer on", SCREENS[on].to_owned())
        };
        let place = cx.entity().downgrade();
        div()
            .w_full()
            .max_w(px(WIDTH))
            .flex()
            .flex_col()
            .gap_by(Space::Gap)
            .child(
                div()
                    .id("crossing")
                    .relative()
                    .on_mouse_move(cx.listener(|crossing, event: &MouseMoveEvent, _, cx| {
                        crossing.moved(event.position);
                        cx.notify();
                    }))
                    .child(
                        canvas(
                            move |bounds, _, cx| {
                                _ = place.update(cx, |crossing, _| crossing.board = bounds);
                            },
                            |_, (), _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(
                        Board::new("screens", 3, 1)
                            .with_variant(BoardVariant::Dots)
                            .accessibility_label("Screens")
                            .pieces(pieces)
                            .join(Join::right(Cell::new(0, 0)).live(false))
                            .join(Join::right(Cell::new(1, 0)).words("3 ms")),
                    ),
            )
            .child(static_text(
                "said",
                format!("{what}: {said}"),
                div()
                    .child(div().step(Step::Mono).tone(Tone::Muted, &theme).child(what))
                    .child(
                        div()
                            .step(Step::Heading)
                            .tone(Tone::Ink, &theme)
                            .child(said),
                    ),
            ))
    }
}

/// The board and what stands on it, made the first time it is drawn.
pub(super) fn prepare(example: &str, demo: &mut Demo, _: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() || example == "shelf" {
        return;
    }
    demo.held = Some(match example {
        "pointer" => cx.new(|_| Crossing::new()).into_any(),
        "dots" => cx.new(|_| Desk::new(false, BoardVariant::Dots)).into_any(),
        "dots-placing" => cx.new(|_| Desk::new(true, BoardVariant::Dots)).into_any(),
        _ => cx
            .new(|_| Desk::new(example == "placing", BoardVariant::Plates))
            .into_any(),
    });
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    if example == "shelf" {
        return shelf(cx).into_any_element();
    }
    let Some(held) = demo.held.clone() else {
        return div().into_any_element();
    };
    match held.downcast::<Desk>() {
        Ok(desk) => desk.into_any_element(),
        Err(held) => held
            .downcast::<Crossing>()
            .map_or_else(|_| div().into_any_element(), IntoElement::into_any_element),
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
    div().w_full().max_w(px(WIDTH)).child(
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
    use saseon::test::a11y_tree;
    use saseon::{TestAppContext, VisualTestContext};

    use super::super::Part;
    use super::super::tests::open;

    /// What the tree says of the piece `name`, and its cell by where it is drawn.
    fn column_of(window: &mut VisualTestContext, name: &'static str) -> i32 {
        let board = window.debug_bounds("desk").expect("the board is drawn");
        let piece = window.debug_bounds(name).expect("the piece is drawn");
        (f32::from(piece.center().x - board.left()) / (super::WIDTH / 4.)) as i32
    }

    #[saseon::test]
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

    #[saseon::test]
    fn a_free_cell_takes_what_is_placed(cx: &mut TestAppContext) {
        for example in ["placing", "dots-placing"] {
            let (_, mut window) = open(cx, Part::Board, example);
            assert!(window.debug_bounds("pi").is_none());

            let free = window.debug_bounds("slot-0-0").expect("A1 is free");
            window.simulate_click(free.center(), saseon::Modifiers::none());

            assert_eq!(column_of(&mut window, "pi"), 0);
            assert!(
                !a11y_tree(&mut window).contains("Taken by"),
                "with the piece in its cell the slots go"
            );
        }
    }

    #[saseon::test]
    fn the_pointer_goes_to_the_next_screen_and_comes_to_a_wall(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Board, "pointer");
        let mut to = |name: &'static str| {
            let screen = window.debug_bounds(name).expect("the screen is drawn");
            window.simulate_mouse_move(screen.center(), None, saseon::Modifiers::none());
            window.run_until_parked();
            a11y_tree(&mut window)
        };
        assert!(to("tower").contains("Pointer on: tower"));
        assert!(to("studio").contains("Pointer on: studio"));
        assert!(to("attic").contains("No way through: attic is away"));
    }
}
