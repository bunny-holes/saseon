//! A desk of computers that share one keyboard and one pointer: a rail, a plate, rows, a strip of facts, a board in dots
//! and a line at the foot. Every one of them is a part of saseon's; nothing here draws a shape, names a colour or sets
//! the size of a letter.

use std::time::Duration;

use gpui::{
    AnyElement, AppContext as _, Axis, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use saseon::a11y::static_text;
use saseon::board::{Board, BoardVariant, Cell, Join, Piece, PieceVariant, Slot};
use saseon::button::{Button, ButtonVariants as _};
use saseon::description_list::DescriptionList;
use saseon::icon::{Icon, IconName};
use saseon::lamp::{Lamp, LampState};
use saseon::list::ListItem;
use saseon::plate::Plate;
use saseon::readout::Readout;
use saseon::space::Space;
use saseon::status_bar::StatusBar;
use saseon::styled::{Side, ThemeStyled as _};
use saseon::tab::{Tab, TabBar};
use saseon::text::Step;
use saseon::theme::{Fill, Tone};
use saseon::{ActiveTheme as _, Selectable as _, Sizable as _};

use super::settings::Settings;

/// How long the power is held.
const HOLD: Duration = Duration::from_millis(800);
/// The column at the left, and the width of a window under which it stands over the board.
const COLUMN: f32 = 320.;
const NARROW: f32 = 760.;
const COLUMNS: u16 = 4;
const ROWS: u16 = 3;

/// One computer of the desk.
struct Machine {
    name: &'static str,
    address: &'static str,
    /// How long the way to it takes, in milliseconds; none while it is away.
    latency: Option<u16>,
    icon: IconName,
    at: Cell,
}

/// What went on at the desk, the last first.
const LOG: [(&str, &str); 6] = [
    ("12:45", "The pointer went to desk-pc"),
    ("12:44", "The pointer came back from surface"),
    ("12:41", "surface was reached in 5 ms"),
    ("12:38", "thinkpad went away"),
    ("12:31", "kiosk was reached in 14 ms"),
    ("12:30", "Sharing began"),
];

/// What the app behind the screen keeps.
pub(super) struct Desk {
    /// The page the rail is on: the desk, the settings or the log.
    page: usize,
    /// The settings, made the first time their page is opened.
    settings: Option<Entity<Settings>>,
    sharing: bool,
    machines: Vec<Machine>,
    chosen: usize,
    /// Whether the one found nearby is being put in a cell.
    placing: bool,
}

const NEARBY: &str = "air-13";

impl Desk {
    pub(super) fn new() -> Self {
        let machine = |name, address, latency, icon, (column, row)| Machine {
            name,
            address,
            latency,
            icon,
            at: Cell::new(column, row),
        };
        Self {
            page: 0,
            settings: None,
            sharing: true,
            machines: vec![
                machine("studio-mac", "192.168.0.12", Some(0), IconName::Mac, (1, 1)),
                machine(
                    "desk-pc",
                    "192.168.0.21",
                    Some(3),
                    IconName::Windows,
                    (2, 1),
                ),
                machine("kiosk", "192.168.0.61", Some(14), IconName::Windows, (1, 0)),
                machine(
                    "surface",
                    "192.168.0.47",
                    Some(5),
                    IconName::Windows,
                    (2, 2),
                ),
                machine("thinkpad", "192.168.0.34", None, IconName::Windows, (0, 1)),
            ],
            chosen: 1,
            placing: false,
        }
    }

    /// The others: all but this computer, which is the first.
    fn others(&self) -> impl Iterator<Item = (usize, &Machine)> {
        self.machines.iter().enumerate().skip(1)
    }

    fn reached(&self) -> usize {
        self.others()
            .filter(|(_, machine)| self.sharing && machine.latency.is_some())
            .count()
    }

    fn choose(&mut self, machine: usize, cx: &mut Context<Self>) {
        self.chosen = machine;
        cx.notify();
    }

    fn rail(&self, cx: &Context<Self>) -> impl IntoElement {
        TabBar::new("rail")
            .axis(Axis::Vertical)
            .accessibility_label("Pages")
            .selected_index(self.page)
            .child(
                Tab::new()
                    .icon(IconName::Layout)
                    .accessibility_label("Desk"),
            )
            .child(
                Tab::new()
                    .icon(IconName::Settings)
                    .accessibility_label("Settings"),
            )
            .child(Tab::new().icon(IconName::Log).accessibility_label("Log"))
            .on_click(cx.listener(|desk, page: &usize, _, cx| {
                desk.page = *page;
                cx.notify();
            }))
    }

    /// This computer, and the one key that starts and stops the sharing.
    fn this(&self, cx: &Context<Self>) -> impl IntoElement {
        let this = &self.machines[0];
        let (fill, state, tip) = if self.sharing {
            (
                Fill::Accent,
                format!(
                    "Sharing with {} of {}",
                    self.reached(),
                    self.machines.len() - 1
                ),
                "Hold to stop sharing",
            )
        } else {
            (Fill::Panel2, "Not sharing".to_owned(), "Hold to share")
        };
        Plate::new("this", fill)
            .accessibility_label("This computer")
            .gap_by(Space::Tight)
            .child(static_text(
                "this-is",
                "This computer",
                div().step(Step::Mono).child("This computer"),
            ))
            .child(static_text(
                "this-name",
                this.name,
                div().step(Step::Banner).child(this.name),
            ))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap_by(Space::Gap)
                    .mt(px(Space::Near.px()))
                    .child(
                        div()
                            .child(static_text(
                                "this-state",
                                state.clone(),
                                div().step(Step::Body).child(state),
                            ))
                            .child(static_text(
                                "this-address",
                                this.address,
                                div().step(Step::Mono).child(this.address),
                            )),
                    )
                    .child(
                        Button::dial("power", IconName::Power, "Power")
                            .large()
                            .tooltip(tip)
                            .on_hold(
                                HOLD,
                                cx.listener(|desk, (): &(), _, cx| {
                                    desk.sharing = !desk.sharing;
                                    cx.notify();
                                }),
                            ),
                    ),
            )
    }

    fn rows(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .children(self.others().map(|(index, machine)| {
                let name = machine.name;
                let latency = machine.latency.filter(|_| self.sharing);
                ListItem::new(format!("row-{name}"))
                    .large()
                    .title(name)
                    .meta(machine.address)
                    .leading(Icon::new(machine.icon))
                    .offline(latency.is_none())
                    .selected(index == self.chosen)
                    .suffix(move |_, _| -> AnyElement {
                        match latency {
                            Some(latency) => Readout::new(format!("{name}-latency"))
                                .accessibility_label("Latency")
                                .value(latency.to_string())
                                .unit("ms")
                                .into_any_element(),
                            None => Lamp::new(format!("{name}-away"), LampState::Away, "Offline")
                                .into_any_element(),
                        }
                    })
                    .on_click(cx.listener(move |desk, _, _, cx| desk.choose(index, cx)))
            }))
    }

    /// What was found nearby and has no cell yet.
    fn nearby(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        if self.machines.iter().any(|machine| machine.name == NEARBY) {
            return None;
        }
        let command = if self.placing {
            Button::new("place").label("Cancel").primary()
        } else {
            Button::new("place").label("Place").plate()
        };
        Some(
            ListItem::new("nearby")
                .large()
                .title(NEARBY)
                .meta("Found nearby")
                .leading(Lamp::new("nearby-lamp", LampState::New, "New").ring_only())
                .action(command.on_click(cx.listener(|desk, _, _, cx| {
                    desk.placing = !desk.placing;
                    cx.notify();
                }))),
        )
    }

    fn column(&self, cx: &Context<Self>) -> gpui::Div {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap_by(Space::Inset)
            .pad(Space::Margin)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(static_text(
                        "place-name",
                        "Desk",
                        div().step(Step::Sign).child("Desk"),
                    ))
                    .child(static_text(
                        "where",
                        "At the office",
                        div()
                            .step(Step::Body)
                            .tone(Tone::Muted, theme)
                            .child("At the office"),
                    )),
            )
            .child(self.this(cx))
            .child(self.rows(cx))
            .children(self.nearby(cx))
    }

    /// The way between every two computers that stand side by side, or one over the other, with how long it takes.
    fn joins(&self) -> Vec<Join> {
        let stands = |at: Cell| self.machines.iter().find(|machine| machine.at == at);
        self.machines
            .iter()
            .flat_map(|machine| {
                let at = machine.at;
                [
                    (
                        Join::right(at),
                        stands(Cell::new(at.column() + 1, at.row())),
                    ),
                    (
                        Join::below(at),
                        stands(Cell::new(at.column(), at.row() + 1)),
                    ),
                ]
                .map(|(join, other)| {
                    let other = other?;
                    let way = machine.latency.zip(other.latency).filter(|_| self.sharing);
                    Some(match way {
                        Some((one, two)) => join.live(true).words(format!("{} ms", one.max(two))),
                        None => join.live(false),
                    })
                })
            })
            .flatten()
            .collect()
    }

    fn board(&self, cx: &Context<Self>) -> impl IntoElement {
        let live = |machine: &Machine| self.sharing && machine.latency.is_some();
        let pieces = self.machines.iter().enumerate().map(|(index, machine)| {
            let variant = match index {
                0 if self.sharing => PieceVariant::Accent,
                _ if live(machine) => PieceVariant::Default,
                _ => PieceVariant::Offline,
            };
            let piece = Piece::new(machine.name, machine.name)
                .with_variant(variant)
                .stand(true)
                .selected(index == self.chosen && !self.placing)
                .on_click(cx.listener(move |desk, _, _, cx| {
                    if index > 0 {
                        desk.choose(index, cx);
                    }
                }));
            (machine.at, piece)
        });
        let slots = (0..ROWS)
            .flat_map(|row| (0..COLUMNS).map(move |column| Cell::new(column, row)))
            .filter(|_| self.placing)
            .filter(|cell| !self.machines.iter().any(|machine| machine.at == *cell))
            .map(|cell| {
                let slot = Slot::free(
                    format!("slot-{}-{}", cell.column(), cell.row()),
                    format!("Put {NEARBY} here"),
                );
                let slot = slot.on_click(cx.listener(move |desk, _, _, cx| {
                    desk.machines.push(Machine {
                        name: NEARBY,
                        address: "192.168.0.52",
                        latency: Some(7),
                        icon: IconName::Mac,
                        at: cell,
                    });
                    desk.placing = false;
                    let placed = desk.machines.len() - 1;
                    desk.choose(placed, cx);
                }));
                (cell, slot)
            });
        Board::new("board", COLUMNS, ROWS)
            .with_variant(BoardVariant::Dots)
            .accessibility_label("Desk")
            .joins(self.joins())
            .pieces(pieces.collect::<Vec<_>>())
            .slots(slots.collect::<Vec<_>>())
            // All that the facts and the line at the foot leave, however wide the window is.
            .flex_1()
            .min_h_0()
    }

    fn facts(&self) -> impl IntoElement {
        let fastest = self
            .others()
            .filter_map(|(_, machine)| machine.latency)
            .min()
            .filter(|_| self.sharing)
            .map_or_else(|| "\u{2014}".to_owned(), |latency| format!("{latency} ms"));
        DescriptionList::strip()
            .item(
                "Connected",
                format!("{}/{}", self.reached(), self.machines.len() - 1),
                1,
            )
            .item("Keyboard on", self.machines[0].name, 1)
            .item("Fastest", fastest, 1)
            .item("Port", "24801", 1)
            .item("Cipher", "ML-KEM", 1)
    }

    /// What is going on now: whom the pointer is on, or the code the one that is placed is to be given.
    fn now(&self) -> impl IntoElement {
        let (what, whom) = if self.placing {
            ("Pick a cell for", NEARBY)
        } else {
            ("Pointer on", self.machines[self.chosen].name)
        };
        StatusBar::new()
            .large()
            .left(DescriptionList::strip().large().item(what, whom, 1))
            .when(self.placing, |bar| {
                bar.right(
                    Readout::new("code")
                        .accessibility_label("Pairing code")
                        .value("482913")
                        .grouped(3),
                )
            })
    }
}

impl Desk {
    fn settings(&mut self, cx: &mut Context<Self>) -> Entity<Settings> {
        self.settings
            .get_or_insert_with(|| cx.new(|cx| Settings::new(cx)))
            .clone()
    }

    fn log() -> impl IntoElement {
        div()
            .id("desk-log")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_by(Space::Inset)
            .pad(Space::Section)
            .child(static_text(
                "log-name",
                "Log",
                div().step(Step::Sign).child("Log"),
            ))
            .children(LOG.map(|(at, what)| ListItem::new(at).title(what).meta(at)))
    }
}

impl Render for Desk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let narrow = window.viewport_size().width < px(NARROW);
        // A narrow window has no rail, and shows the desk.
        let other = match self.page {
            1 if !narrow => Some(self.settings(cx).into_any_element()),
            2 if !narrow => Some(Self::log().into_any_element()),
            _ => None,
        };
        let column = self.column(cx);
        let main = div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .pad_x(Space::Section)
                    .pad_y(Space::Inset)
                    .rule(Side::Bottom, Tone::Hair, &theme)
                    .child(self.facts()),
            )
            .child(self.board(cx))
            .child(self.now());
        div()
            .id("desk-screen")
            .size_full()
            .flex()
            .fill(Fill::Ground, &theme)
            .step(Step::Body)
            .map(|screen| {
                if narrow {
                    screen
                        .flex_col()
                        .overflow_y_scroll()
                        .child(column.flex_none())
                        .child(main.flex_none())
                } else if let Some(page) = other {
                    screen
                        .child(self.rail(cx))
                        .child(div().flex_1().min_w_0().h_full().child(page))
                } else {
                    screen
                        .child(self.rail(cx))
                        .child(
                            div()
                                .id("desk-column")
                                .w(px(COLUMN))
                                .flex_none()
                                .h_full()
                                .overflow_y_scroll()
                                .rule(Side::Right, Tone::Hair, &theme)
                                .child(column),
                        )
                        .child(main.flex_1().h_full())
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{Modifiers, TestAppContext, VisualTestContext, size};
    use saseon::test::{TestWindowExt, a11y_tree};
    use saseon::theme::{Scheme, Theme, ThemeMode};

    use super::*;

    fn open(cx: &mut TestAppContext, width: f32) -> (gpui::Entity<Desk>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (desk, window) = saseon::test::open(cx, |_, _| Desk::new());
        window.simulate_resize(size(px(width), px(800.)));
        window.run_until_parked();
        (desk, window)
    }

    fn click(window: &mut VisualTestContext, id: &'static str) {
        let at = window.debug_bounds(id).expect("it is drawn").center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    }

    #[gpui::test]
    fn the_row_and_the_piece_of_one_computer_are_chosen_together(cx: &mut TestAppContext) {
        let (desk, mut window) = open(cx, 1200.);
        insta::assert_snapshot!("desk", a11y_tree(&mut window));
        click(&mut window, "row-surface");
        assert_eq!(desk.read_with(&window, |desk, _| desk.chosen), 3);
        let tree = a11y_tree(&mut window);
        let after = tree
            .split("Pointer on")
            .nth(1)
            .expect("the line at the foot");
        assert!(after.contains("surface"), "{tree}");
        click(&mut window, "kiosk");
        assert_eq!(desk.read_with(&window, |desk, _| desk.chosen), 2);
    }

    #[gpui::test]
    fn each_tab_of_the_rail_opens_its_page(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, 1200.);
        for (tab, holds) in [
            ("rail-tab-1", "Share the clipboard"),
            ("rail-tab-2", "thinkpad went away"),
            ("rail-tab-0", "Found nearby"),
        ] {
            click(&mut window, tab);
            let tree = a11y_tree(&mut window);
            assert!(tree.contains(holds), "{tab}: {tree}");
        }
    }

    #[gpui::test]
    fn held_by_a_key_the_power_stops_the_sharing(cx: &mut TestAppContext) {
        let (desk, mut window) = open(cx, 1200.);
        // The rail is one stop, and the power the next.
        window.simulate_keystrokes("tab tab");
        let tree = a11y_tree(&mut window);
        let focused = tree.lines().find(|line| line.contains("focused"));
        assert!(focused.is_some_and(|line| line.contains("Power")), "{tree}");
        window.update(|window, cx| {
            let space = gpui::Keystroke::parse("space").expect("a key GPUI knows");
            window.dispatch_event(
                gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke: space,
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            );
        });
        window
            .executor()
            .advance_clock(HOLD + Duration::from_millis(10));
        window.update(TestWindowExt::render_frame);
        window.run_until_parked();
        assert!(!desk.read_with(&window, |desk, _| desk.sharing));
        let tree = a11y_tree(&mut window);
        assert!(
            tree.contains("Not sharing") && tree.contains("0/4"),
            "{tree}"
        );
    }

    #[gpui::test]
    fn what_was_found_is_placed_in_a_free_cell(cx: &mut TestAppContext) {
        let (desk, mut window) = open(cx, 1200.);
        click(&mut window, "place");
        let tree = a11y_tree(&mut window);
        assert!(tree.contains("Pairing code, 4 8 2, 9 1 3"), "{tree}");
        click(&mut window, "slot-3-0");
        assert_eq!(desk.read_with(&window, |desk, _| desk.machines.len()), 6);
        let tree = a11y_tree(&mut window);
        assert!(
            !tree.contains("Found nearby") && !tree.contains("Pairing code"),
            "{tree}"
        );
    }

    #[gpui::test]
    fn in_a_very_wide_window_the_board_leaves_the_line_at_the_foot_its_room(
        cx: &mut TestAppContext,
    ) {
        let (_, mut window) = open(cx, 2560.);
        let board = window.debug_bounds("board").expect("it is drawn");
        assert!(board.bottom() < px(800. - 80.), "{board:?}");
    }

    #[gpui::test]
    fn in_a_narrow_window_the_board_stands_under_the_column(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, 390.);
        let bounds =
            |window: &mut VisualTestContext, id| window.debug_bounds(id).expect("it is drawn");
        let plate = bounds(&mut window, "this");
        let board = bounds(&mut window, "board");
        assert!(plate.right() <= px(390.) && board.right() <= px(390.));
        assert!(plate.bottom() < board.top());
    }
}
