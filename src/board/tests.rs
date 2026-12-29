use std::cell::RefCell;

use gpui::{
    AppContext as _, Context, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext,
    VisualTestContext, point, size,
};

use super::*;
use crate::assets::Assets;
use crate::button::{Button, ButtonVariants as _};
use crate::component::Size;
use crate::draw::{empty_ring, live_ring};
use crate::icon::{Icon, IconName};
use crate::space::Space;
use crate::test::SceneTest;
use crate::theme::{Scheme, ThemeMode};
use crate::{Placement, Sizable as _};

const COLUMNS: u16 = 4;

fn cell(column: u16, row: u16) -> Cell {
    Cell::new(column, row)
}

/// A piece in each look, one of them chosen, and a join of each kind.
fn desk(id: &'static str, theme: &crate::Theme) -> Board {
    let piece = |name: &'static str| Piece::new(format!("{id}-{name}"), name).stand(true);
    let cursor = Icon::new(IconName::Cursor)
        .with_size(Size::Small)
        .tone(Tone::OnAccent, theme);
    Board::new(id, COLUMNS, 2)
        .piece(
            cell(1, 0),
            piece("studio")
                .icon(IconName::Mac)
                .with_variant(PieceVariant::Accent)
                .mark(cursor),
        )
        .piece(
            cell(2, 0),
            piece("tower").icon(IconName::Windows).selected(true),
        )
        .piece(
            cell(0, 0),
            piece("laptop")
                .icon(IconName::Windows)
                .with_variant(PieceVariant::Offline),
        )
        .piece(
            cell(1, 1),
            piece("air")
                .icon(IconName::Mac)
                .with_variant(PieceVariant::Pending)
                .meta("482 913")
                .accessibility_label("air, waits for its code, 482 913"),
        )
        .join(Join::right(cell(1, 0)).words("2 ms"))
        .join(Join::right(cell(0, 0)).live(false).words("never drawn"))
        .join(Join::below(cell(1, 0)).words("3 ms"))
}

/// The board as it stands, then with slots over it, then a shelf, drawn one way.
struct States(BoardVariant);

impl Render for States {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let ring = |live: bool| {
            if live {
                live_ring(14., theme.muted()).into_any_element()
            } else {
                empty_ring(14., theme.muted()).into_any_element()
            }
        };
        let command = |id: &'static str, icon, name: &'static str| {
            Button::icon_only(id, icon, name)
                .ghost()
                .with_size(Size::Small)
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_by(Space::Section)
            .pad(Space::Margin)
            .fill(Fill::Panel, &theme)
            .child(
                desk("board", &theme)
                    .with_variant(self.0)
                    .accessibility_label("Desk"),
            )
            .child(
                desk("placing", &theme)
                    .with_variant(self.0)
                    .slot(cell(1, 0), Slot::taken("taken", "B1 is taken by studio"))
                    .slot(
                        cell(2, 0),
                        Slot::taken("refuses", "C1 is taken by tower").over(true),
                    )
                    .slot(
                        cell(3, 0),
                        Slot::free("free", "Put pi here").on_click(|_, _, _| {}),
                    )
                    .slot(
                        cell(3, 1),
                        Slot::free("under", "Put pi here").words("pi").over(true),
                    ),
            )
            .child(
                Shelf::new("shelf", COLUMNS)
                    .with_variant(self.0)
                    .accessibility_label("Found nearby")
                    .accessibility_description("1 waiting")
                    .piece(
                        Piece::new("new", "pi")
                            .icon(IconName::Cpu)
                            .with_variant(PieceVariant::New)
                            .mark(ring(true))
                            .action(command("ignore", IconName::Close, "Ignore pi"))
                            .action(command("place", IconName::ArrowUp, "Place pi")),
                    )
                    .piece(
                        Piece::new("aside", "kiosk")
                            .icon(IconName::Windows)
                            .with_variant(PieceVariant::Aside)
                            .mark(ring(false)),
                    )
                    .piece(
                        Piece::new("away", "loft")
                            .icon(IconName::Mac)
                            .with_variant(PieceVariant::New)
                            .lifted(true),
                    ),
            )
    }
}

/// What a test asks the place of, in either look.
const BOXES: [&str; 19] = [
    "board",
    "board-studio",
    "board-tower",
    "board-laptop",
    "board-air",
    "board-join-1-0-right",
    "board-join-1-0-below",
    "board-join-0-0-right",
    "placing",
    "taken",
    "refuses",
    "free",
    "under",
    "shelf",
    "new",
    "ignore",
    "place",
    "aside",
    "away",
];

crate::test::states!(|_, _| States(BoardVariant::Plates), (640., 720.), BOXES);

mod in_dots {
    use super::*;

    crate::test::states!(|_, _| States(BoardVariant::Dots), (640., 720.), BOXES);
}

/// Where a pointer is, and where nothing goes on: a wall on each side, one of them under a foot. The board is higher than
/// its cells make it.
struct Bounded(BoardVariant);

impl Render for Bounded {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let piece = |name: &'static str| Piece::new(name, name).stand(true);
        div().size_full().child(
            Board::new("board", 3, 1)
                .with_variant(self.0)
                .h_full()
                .piece(
                    cell(0, 0),
                    piece("walled")
                        .wall(Placement::Left)
                        .wall(Placement::Top)
                        .wall(Placement::Right)
                        .wall(Placement::Bottom),
                )
                .piece(
                    cell(1, 0),
                    piece("here")
                        .with_variant(PieceVariant::Accent)
                        .pointer(point(0., 0.9)),
                )
                .piece(cell(2, 0), Piece::new("off", "off").pointer(point(2., -1.))),
        )
    }
}

mod bounded_in_plates {
    use super::*;

    crate::test::states!(
        |_, _| Bounded(BoardVariant::Plates),
        (480., 200.),
        ["board", "walled", "here", "off"]
    );
}

mod bounded_in_dots {
    use super::*;

    crate::test::states!(
        |_, _| Bounded(BoardVariant::Dots),
        (480., 200.),
        ["board", "walled", "here", "off"]
    );
}

/// A board with one name of ten letters on it.
struct Named;

impl Render for Named {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            Board::new("board", COLUMNS, 1)
                .with_variant(BoardVariant::Dots)
                .piece(cell(0, 0), Piece::new("named", "studio-mac")),
        )
    }
}

/// In small cells a name in dots is as large as a row's, so that one of ten letters is whole there too.
#[test]
fn a_name_is_whole_in_small_cells_too() {
    for half in [4., 7.] {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let board = size(
            px(f32::from(COLUMNS) * dots::ACROSS * half),
            px(dots::DOWN * half),
        );
        let drawn = scene.draw(board, |_, cx| cx.new(|_| Named));
        let name = drawn
            .lines()
            .find(|line| line.starts_with("text"))
            .expect("the name is drawn");
        assert!(
            name.ends_with("glyphs 10"),
            "{half}px to a half step: {name}"
        );
    }
}

/// The drawing must not change the board's input or placement rules.
const LOOKS: [BoardVariant; 3] = [
    BoardVariant::Plates,
    BoardVariant::Dots,
    BoardVariant::Neural,
];

struct Network {
    live: bool,
}

impl Render for Network {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Board::new("network", 2, 1)
            .with_variant(BoardVariant::Neural)
            .piece(
                cell(0, 0),
                Piece::new("local", "studio-mac").with_variant(PieceVariant::Accent),
            )
            .piece(cell(1, 0), Piece::new("other", "desk-pc").selected(true))
            .join(Join::right(cell(0, 0)).live(self.live))
    }
}

#[gpui::test]
fn reduced_motion_and_disconnected_boards_need_no_new_frame(cx: &mut TestAppContext) {
    for (live, reduced) in [(false, false), (true, true)] {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Dark));
            cx.set_reduce_motion(reduced);
        });
        let (_, mut window) = crate::test::open(cx, |_, _| Network { live });
        window.run_until_parked();
        assert!(window.debug_bounds("local").is_some());
        assert_eq!(window.update(Window::simulate_next_frame), 0);
    }
}

/// What the app was told, in order.
type Told = Rc<RefCell<Vec<String>>>;

/// A board of two pieces, with a free cell to put something in when it is `placing`, that writes down what it is told.
struct Probe {
    told: Told,
    placing: bool,
    variant: BoardVariant,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let tell = |what: &'static str| {
            let told = Rc::clone(&self.told);
            move || told.borrow_mut().push(what.to_owned())
        };
        let (lifts, chooses, puts) = (tell("lift"), tell("choose"), tell("put"));
        let (nudges, drags) = (Rc::clone(&self.told), Rc::clone(&self.told));
        div().size_full().child(
            div().w(px(400.)).child(
                Board::new("board", COLUMNS, 2)
                    .with_variant(self.variant)
                    .piece(
                        cell(0, 0),
                        Piece::new("tower", "tower")
                            .on_lift(move |_, _, _| lifts())
                            .on_click(move |_, _, _| chooses())
                            .on_nudge(move |side: &Placement, _, _| {
                                nudges.borrow_mut().push(format!("{side:?}"));
                            }),
                    )
                    .piece(cell(1, 0), Piece::new("still", "still"))
                    .slots(self.placing.then(|| {
                        (
                            cell(2, 0),
                            Slot::free("free", "Put it here").on_click(move |_, _, _| puts()),
                        )
                    }))
                    .slots(
                        self.placing
                            .then(|| (cell(1, 0), Slot::taken("taken", "B1 is taken by still"))),
                    )
                    .on_drag(move |drag, _, _| {
                        let said = match drag {
                            BoardDrag::Over(at) => format!("over {}", named(*at)),
                            BoardDrag::Dropped(at) => format!("dropped {}", named(*at)),
                            BoardDrag::Cancelled => "cancelled".to_owned(),
                        };
                        drags.borrow_mut().push(said);
                    }),
            ),
        )
    }
}

fn named(cell: Option<Cell>) -> String {
    cell.map_or_else(
        || "nothing".to_owned(),
        |cell| format!("{} {}", cell.column(), cell.row()),
    )
}

fn probe(
    cx: &mut TestAppContext,
    placing: bool,
    variant: BoardVariant,
) -> (Told, VisualTestContext) {
    cx.update(|cx| {
        cx.set_global(crate::Theme::new(
            &crate::theme::Scheme::SASEON,
            crate::ThemeMode::Light,
        ));
    });
    let told = Told::default();
    let kept = Rc::clone(&told);
    let (_, window) = crate::test::open(cx, |_, _| Probe {
        told: kept,
        placing,
        variant,
    });
    window.simulate_resize(gpui::size(px(600.), px(400.)));
    window.run_until_parked();
    (told, window)
}

fn told(told: &Told) -> Vec<String> {
    std::mem::take(&mut told.borrow_mut())
}

fn middle_of(window: &mut VisualTestContext, selector: &'static str) -> Point<Pixels> {
    window
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
        .center()
}

const LEFT: MouseButton = MouseButton::Left;

/// Presses each key and lets it go, which is when a focused button answers Space and Return.
fn press(window: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        window.simulate_keystrokes(key);
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).expect("a key GPUI knows"),
        });
    }
}

#[gpui::test]
fn the_board_follows_what_is_pressed_and_says_where_it_is_let_go(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (kept, mut window) = probe(cx, false, look);
        let tower = middle_of(&mut window, "tower");
        // Three cells to the right and one down: the last of the eight.
        let there = tower + point(px(300.), px(75.));

        window.simulate_mouse_down(tower, LEFT, Modifiers::none());
        window.simulate_mouse_move(there, LEFT, Modifiers::none());
        window.simulate_mouse_up(there, LEFT, Modifiers::none());

        assert_eq!(told(&kept), ["lift", "over 3 1", "dropped 3 1"]);
    }
}

#[gpui::test]
fn off_the_board_there_is_no_cell(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (kept, mut window) = probe(cx, false, look);
        let tower = middle_of(&mut window, "tower");
        let off = point(px(500.), px(20.));

        window.simulate_mouse_down(tower, LEFT, Modifiers::none());
        window.simulate_mouse_move(off, LEFT, Modifiers::none());
        window.simulate_mouse_up(off, LEFT, Modifiers::none());

        assert_eq!(told(&kept), ["lift", "over nothing", "dropped nothing"]);
    }
}

#[gpui::test]
fn a_press_that_ends_unheard_is_cancelled_once(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (kept, mut window) = probe(cx, false, look);
        let tower = middle_of(&mut window, "tower");

        window.simulate_mouse_move(tower, None, Modifiers::none());
        assert_eq!(told(&kept), Vec::<String>::new(), "nothing is pressed");
        window.simulate_mouse_down(tower, LEFT, Modifiers::none());
        window.simulate_mouse_move(tower, None, Modifiers::none());
        window.simulate_mouse_move(tower, None, Modifiers::none());

        assert_eq!(told(&kept), ["lift", "cancelled"]);
    }
}

#[gpui::test]
fn the_keyboard_chooses_a_piece_and_moves_it(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (kept, mut window) = probe(cx, false, look);

        press(&mut window, "tab right up shift-left space enter");

        assert_eq!(told(&kept), ["Right", "Top", "choose", "choose"]);
    }
}

#[gpui::test]
fn a_free_cell_takes_a_press_and_the_keys_and_a_taken_one_nothing(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (kept, mut window) = probe(cx, true, look);
        let (free, taken) = (
            middle_of(&mut window, "free"),
            middle_of(&mut window, "taken"),
        );

        window.simulate_click(free, Modifiers::none());
        window.simulate_click(taken, Modifiers::none());
        let pressed: Vec<String> = told(&kept)
            .into_iter()
            .filter(|said| !said.starts_with("dropped"))
            .collect();
        assert_eq!(pressed, ["put"]);

        // The piece, then the free cell, then round to the piece again: the taken cell and the still piece are no stops.
        press(&mut window, "tab tab enter tab down");
        assert_eq!(told(&kept), ["put", "Bottom"]);
    }
}

#[test]
fn the_far_edge_belongs_to_the_last_cell() {
    let grid = Grid {
        columns: 5,
        rows: 3,
    };
    let board = Bounds::new(point(px(10.), px(10.)), gpui::size(px(500.), px(225.)));
    let at = |x: f32, y: f32| grid.cell_at(board, point(px(x), px(y)));

    assert_eq!(at(10., 10.), Some(cell(0, 0)));
    assert_eq!(at(109., 84.), Some(cell(0, 0)));
    assert_eq!(at(110., 85.), Some(cell(1, 1)));
    assert_eq!(at(509.9, 234.9), Some(cell(4, 2)));
    assert_eq!(at(9., 10.), None);
    assert_eq!(at(600., 10.), None);
}
